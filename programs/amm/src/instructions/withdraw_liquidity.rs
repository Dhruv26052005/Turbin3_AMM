use anchor_lang::prelude::*;
use anchor_spl::token::{burn, transfer_checked, Burn, TransferChecked};

use crate::{cpmm::calculate_withdraw_amount, errors::AmmError, ix_accounts::WithdrawLiquidity};

pub fn handle(ctx: Context<WithdrawLiquidity>, lp_amount: u64, min_amount_a: u64, min_amount_b: u64) -> Result<()> {
    require!(lp_amount > 0, AmmError::ZeroAmount);
    require!(ctx.accounts.lp_mint.supply > 0, AmmError::InsufficientLiquidity);
    require!(ctx.accounts.user_lp_token_account.amount >= lp_amount, AmmError::InsufficientLiquidity);
    require_keys_eq!(ctx.accounts.user_token_a.mint, ctx.accounts.pool.mint_a, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.user_token_b.mint, ctx.accounts.pool.mint_b, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.user_lp_token_account.mint, ctx.accounts.pool.lp_mint, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.token_mint_a.key(), ctx.accounts.pool.mint_a, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.token_mint_b.key(), ctx.accounts.pool.mint_b, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.vault_a.mint, ctx.accounts.pool.mint_a, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.vault_b.mint, ctx.accounts.pool.mint_b, AmmError::InvalidMint);
    require_keys_eq!(ctx.accounts.vault_a.owner, ctx.accounts.pool_authority.key(), AmmError::InvalidAuthority);
    require_keys_eq!(ctx.accounts.vault_b.owner, ctx.accounts.pool_authority.key(), AmmError::InvalidAuthority);

    let total_lp_supply = ctx.accounts.lp_mint.supply;
    let amount_a = calculate_withdraw_amount(ctx.accounts.pool.reserve_a, total_lp_supply, lp_amount)?;
    let amount_b = calculate_withdraw_amount(ctx.accounts.pool.reserve_b, total_lp_supply, lp_amount)?;

    require!(amount_a >= min_amount_a, AmmError::SlippageExceeded);
    require!(amount_b >= min_amount_b, AmmError::SlippageExceeded);

    burn(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Burn {
                mint: ctx.accounts.lp_mint.to_account_info(),
                from: ctx.accounts.user_lp_token_account.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        lp_amount,
    )?;

    let pool_key = ctx.accounts.pool.key();
    let authority_bump = [ctx.accounts.pool.authority_bump];
    let signer_seed = &[b"authority".as_ref(), pool_key.as_ref(), &authority_bump];

    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.vault_a.to_account_info(),
                to: ctx.accounts.user_token_a.to_account_info(),
                mint: ctx.accounts.token_mint_a.to_account_info(),
                authority: ctx.accounts.pool_authority.to_account_info(),
            },
            &[signer_seed],
        ),
        amount_a,
        ctx.accounts.token_mint_a.decimals,
    )?;

    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.vault_b.to_account_info(),
                to: ctx.accounts.user_token_b.to_account_info(),
                mint: ctx.accounts.token_mint_b.to_account_info(),
                authority: ctx.accounts.pool_authority.to_account_info(),
            },
            &[signer_seed],
        ),
        amount_b,
        ctx.accounts.token_mint_b.decimals,
    )?;

    ctx.accounts.pool.reserve_a = ctx.accounts.pool.reserve_a.checked_sub(amount_a).ok_or(error!(AmmError::CalculationOverflow))?;
    ctx.accounts.pool.reserve_b = ctx.accounts.pool.reserve_b.checked_sub(amount_b).ok_or(error!(AmmError::CalculationOverflow))?;
    ctx.accounts.pool.lp_supply = ctx.accounts.pool.lp_supply.checked_sub(lp_amount).ok_or(error!(AmmError::CalculationOverflow))?;

    Ok(())
}
