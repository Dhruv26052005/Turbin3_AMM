#![allow(unexpected_cfgs)]

use anchor_lang::prelude::*;

pub mod errors;
pub mod cpmm;
pub mod ix_accounts;
pub mod instructions;
pub mod state;
pub mod utils;

declare_id!("8aMvjX47Co33VEuAhAWVLGvCe5X7CVnVXtp6Em9ZfaDr");

#[cfg(target_os = "solana")]
#[program]
pub mod amm_program {
    use super::*;
    use crate::ix_accounts::{DepositLiquidity, InitializePool, SetLocked, Swap, UpdateAuthority, UpdateFees, WithdrawLiquidity};

    pub fn initialize_pool(ctx: Context<InitializePool>, fee_bps: u16, lp_decimals: u8) -> Result<()> {
        instructions::initialize_pool::handle(ctx, fee_bps, lp_decimals)
    }

    pub fn deposit_liquidity(ctx: Context<DepositLiquidity>, amount_a: u64, amount_b: u64, min_lp_out: u64) -> Result<()> {
        instructions::deposit_liquidity::handle(ctx, amount_a, amount_b, min_lp_out)
    }

    pub fn withdraw_liquidity(ctx: Context<WithdrawLiquidity>, lp_amount: u64, min_amount_a: u64, min_amount_b: u64) -> Result<()> {
        instructions::withdraw_liquidity::handle(ctx, lp_amount, min_amount_a, min_amount_b)
    }

    pub fn swap(ctx: Context<Swap>, amount_in: u64, min_amount_out: u64, a_to_b: bool) -> Result<()> {
        instructions::swap::handle(ctx, amount_in, min_amount_out, a_to_b)
    }

    pub fn update_fees(ctx: Context<UpdateFees>, new_fee_bps: u16) -> Result<()> {
        instructions::update_fees::handle(ctx, new_fee_bps)
    }

    pub fn set_locked(ctx: Context<SetLocked>, locked: bool) -> Result<()> {
        instructions::set_locked::handle(ctx, locked)
    }

    pub fn update_authority(ctx: Context<UpdateAuthority>, new_authority: Pubkey) -> Result<()> {
        instructions::update_authority::handle(ctx, new_authority)
    }
}

#[cfg(not(target_os = "solana"))]
pub mod amm_program {}

pub use state::PoolState;
