use anchor_lang::prelude::*;

pub const FEE_DENOMINATOR: u64 = 10_000;

#[account]
#[derive(Default)]
pub struct PoolState {
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub lp_mint: Pubkey,
    pub vault_a: Pubkey,
    pub vault_b: Pubkey,
    pub treasury_vault_a: Pubkey,
    pub treasury_vault_b: Pubkey,
    pub authority: Pubkey,
    pub authority_bump: u8,
    pub pool_bump: u8,
    pub fee_bps: u16,
    pub locked: bool,
    pub reserve_a: u64,
    pub reserve_b: u64,
    pub lp_supply: u64,
}

impl PoolState {
    pub const SPACE: usize = 8 + (32 * 8) + 1 + 1 + 2 + 1 + 8 + 8 + 8;
}
