use anchor_lang::prelude::*;
use anchor_spl::token::{transfer_checked, TransferChecked};

use crate::{cpmm::{calculate_fee, calculate_swap_output}, errors::AmmError, ix_accounts::Swap};

pub fn handle(ctx: Context<Swap>, amount_in: u64, min_amount_out: u64, a_to_b: bool) -> Result<()> {
    require!(amount_in > 0, AmmError::ZeroAmount);
    require!(!ctx.accounts.pool.locked, AmmError::PoolLocked);

    let (reserve_in, reserve_out, source_vault, destination_vault, treasury_vault, source_decimals, destination_decimals) = if a_to_b {
        require_keys_eq!(ctx.accounts.user_source.mint, ctx.accounts.pool.mint_a, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.user_destination.mint, ctx.accounts.pool.mint_b, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.token_mint_a.key(), ctx.accounts.pool.mint_a, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.token_mint_b.key(), ctx.accounts.pool.mint_b, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.vault_a.mint, ctx.accounts.pool.mint_a, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.vault_b.mint, ctx.accounts.pool.mint_b, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.treasury_vault_a.key(), ctx.accounts.pool.treasury_vault_a, AmmError::InvalidMint);
        (
            ctx.accounts.pool.reserve_a,
            ctx.accounts.pool.reserve_b,
            ctx.accounts.vault_a.to_account_info(),
            ctx.accounts.vault_b.to_account_info(),
            ctx.accounts.treasury_vault_a.to_account_info(),
            ctx.accounts.token_mint_a.decimals,
            ctx.accounts.token_mint_b.decimals,
        )
    } else {
        require_keys_eq!(ctx.accounts.user_source.mint, ctx.accounts.pool.mint_b, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.user_destination.mint, ctx.accounts.pool.mint_a, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.token_mint_a.key(), ctx.accounts.pool.mint_a, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.token_mint_b.key(), ctx.accounts.pool.mint_b, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.vault_a.mint, ctx.accounts.pool.mint_a, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.vault_b.mint, ctx.accounts.pool.mint_b, AmmError::InvalidMint);
        require_keys_eq!(ctx.accounts.treasury_vault_b.key(), ctx.accounts.pool.treasury_vault_b, AmmError::InvalidMint);
        (
            ctx.accounts.pool.reserve_b,
            ctx.accounts.pool.reserve_a,
            ctx.accounts.vault_b.to_account_info(),
            ctx.accounts.vault_a.to_account_info(),
            ctx.accounts.treasury_vault_b.to_account_info(),
            ctx.accounts.token_mint_b.decimals,
            ctx.accounts.token_mint_a.decimals,
        )
    };

    require!(reserve_in > 0 && reserve_out > 0, AmmError::InsufficientLiquidity);

    let fee = calculate_fee(amount_in, ctx.accounts.pool.fee_bps)?;
    let net_amount_in = amount_in.checked_sub(fee).ok_or(error!(AmmError::CalculationOverflow))?;
    let amount_out = calculate_swap_output(reserve_in, reserve_out, amount_in, ctx.accounts.pool.fee_bps)?;
    require!(amount_out > 0, AmmError::InsufficientLiquidity);
    require!(amount_out >= min_amount_out, AmmError::SlippageExceeded);
    require!(reserve_out > amount_out, AmmError::InsufficientLiquidity);

    transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.user_source.to_account_info(),
                to: source_vault,
                mint: if a_to_b {
                    ctx.accounts.token_mint_a.to_account_info()
                } else {
                    ctx.accounts.token_mint_b.to_account_info()
                },
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        net_amount_in,
        source_decimals,
    )?;

    if fee > 0 {
        transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from: ctx.accounts.user_source.to_account_info(),
                    to: treasury_vault,
                    mint: if a_to_b {
                        ctx.accounts.token_mint_a.to_account_info()
                    } else {
                        ctx.accounts.token_mint_b.to_account_info()
                    },
                    authority: ctx.accounts.user.to_account_info(),
                },
            ),
            fee,
            source_decimals,
        )?;
    }

    let pool_key = ctx.accounts.pool.key();
    let authority_bump = [ctx.accounts.pool.authority_bump];
    let signer_seed = &[b"authority".as_ref(), pool_key.as_ref(), &authority_bump];
    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: destination_vault,
                to: ctx.accounts.user_destination.to_account_info(),
                mint: if a_to_b {
                    ctx.accounts.token_mint_b.to_account_info()
                } else {
                    ctx.accounts.token_mint_a.to_account_info()
                },
                authority: ctx.accounts.pool_authority.to_account_info(),
            },
            &[signer_seed],
        ),
        amount_out,
        destination_decimals,
    )?;

    if a_to_b {
        ctx.accounts.pool.reserve_a = ctx.accounts.pool.reserve_a.checked_add(net_amount_in).ok_or(error!(AmmError::CalculationOverflow))?;
        ctx.accounts.pool.reserve_b = ctx.accounts.pool.reserve_b.checked_sub(amount_out).ok_or(error!(AmmError::CalculationOverflow))?;
    } else {
        ctx.accounts.pool.reserve_b = ctx.accounts.pool.reserve_b.checked_add(net_amount_in).ok_or(error!(AmmError::CalculationOverflow))?;
        ctx.accounts.pool.reserve_a = ctx.accounts.pool.reserve_a.checked_sub(amount_out).ok_or(error!(AmmError::CalculationOverflow))?;
    }

    Ok(())
}
