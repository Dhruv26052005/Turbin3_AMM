use anchor_lang::prelude::*;

use crate::{errors::AmmError, ix_accounts::InitializePool};

pub fn handle(ctx: Context<InitializePool>, fee_bps: u16, _lp_decimals: u8) -> Result<()> {
    require!(fee_bps < crate::state::FEE_DENOMINATOR as u16, AmmError::InvalidFeeBps);
    require_keys_neq!(ctx.accounts.token_mint_a.key(), ctx.accounts.token_mint_b.key(), AmmError::IdenticalMints);

    let pool = &mut ctx.accounts.pool;
    pool.authority = ctx.accounts.payer.key();
    pool.mint_a = ctx.accounts.token_mint_a.key();
    pool.mint_b = ctx.accounts.token_mint_b.key();
    pool.lp_mint = ctx.accounts.lp_mint.key();
    pool.vault_a = ctx.accounts.vault_a.key();
    pool.vault_b = ctx.accounts.vault_b.key();
    pool.treasury_vault_a = ctx.accounts.treasury_vault_a.key();
    pool.treasury_vault_b = ctx.accounts.treasury_vault_b.key();
    pool.authority_bump = ctx.bumps.pool_authority;
    pool.pool_bump = ctx.bumps.pool;
    pool.fee_bps = fee_bps;
    pool.locked = false;
    pool.reserve_a = 0;
    pool.reserve_b = 0;
    pool.lp_supply = 0;

    Ok(())
}
