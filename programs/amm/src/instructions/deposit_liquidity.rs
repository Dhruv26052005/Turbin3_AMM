use anchor_lang::prelude::*;
use anchor_spl::token::{mint_to, transfer_checked, MintTo, TransferChecked};

use crate::{errors::AmmError, ix_accounts::DepositLiquidity, utils::{initial_liquidity, proportional_liquidity}};

pub fn handle(ctx: Context<DepositLiquidity>, amount_a: u64, amount_b: u64, min_lp_out: u64) -> Result<()> {
    require!(amount_a > 0 && amount_b > 0, AmmError::ZeroAmount);

    require_keys_eq!(ctx.accounts.user_token_a.mint, ctx.accounts.pool.mint_a, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.user_token_b.mint, ctx.accounts.pool.mint_b, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.user_lp_token_account.mint, ctx.accounts.pool.lp_mint, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.token_mint_a.key(), ctx.accounts.pool.mint_a, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.token_mint_b.key(), ctx.accounts.pool.mint_b, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.vault_a.mint, ctx.accounts.pool.mint_a, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.vault_b.mint, ctx.accounts.pool.mint_b, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.vault_a.owner, ctx.accounts.pool_authority.key(), AmmError::InvalidAuthority);
    require_keys_eq!(ctx.accounts.vault_b.owner, ctx.accounts.pool_authority.key(), AmmError::InvalidAuthority);

    let minted_lp = if ctx.accounts.pool.lp_supply == 0 {
        initial_liquidity(amount_a, amount_b)?
    } else {
        proportional_liquidity(
            ctx.accounts.pool.reserve_a,
            ctx.accounts.pool.reserve_b,
            ctx.accounts.pool.lp_supply,
            amount_a,
            amount_b,
        )?
    };

    require!(minted_lp >= min_lp_out, AmmError::SlippageExceeded);
    require!(minted_lp > 0, AmmError::InsufficientLiquidity);

    transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.user_token_a.to_account_info(),
                to: ctx.accounts.vault_a.to_account_info(),
                mint: ctx.accounts.token_mint_a.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        amount_a,
        ctx.accounts.token_mint_a.decimals,
    )?;

    transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.user_token_b.to_account_info(),
                to: ctx.accounts.vault_b.to_account_info(),
                mint: ctx.accounts.token_mint_b.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        amount_b,
        ctx.accounts.token_mint_b.decimals,
    )?;

    let pool_key = ctx.accounts.pool.key();
    let authority_bump = [ctx.accounts.pool.authority_bump];
    let signer_seed = &[b"authority".as_ref(), pool_key.as_ref(), &authority_bump];
    mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.lp_mint.to_account_info(),
                to: ctx.accounts.user_lp_token_account.to_account_info(),
                authority: ctx.accounts.pool_authority.to_account_info(),
            },
            &[signer_seed],
        ),
        minted_lp,
    )?;

    ctx.accounts.pool.reserve_a = ctx.accounts.pool.reserve_a.checked_add(amount_a).ok_or(error!(AmmError::CalculationOverflow))?;
    ctx.accounts.pool.reserve_b = ctx.accounts.pool.reserve_b.checked_add(amount_b).ok_or(error!(AmmError::CalculationOverflow))?;
    ctx.accounts.pool.lp_supply = ctx.accounts.pool.lp_supply.checked_add(minted_lp).ok_or(error!(AmmError::CalculationOverflow))?;

    Ok(())
}
