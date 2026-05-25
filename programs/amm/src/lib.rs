use anchor_lang::prelude::*;

pub mod errors;
pub mod ix_accounts;
pub mod instructions;
pub mod state;
pub mod utils;

use ix_accounts::{DepositLiquidity, InitializePool, Swap, WithdrawLiquidity};

declare_id!("8aMvjX47Co33VEuAhAWVLGvCe5X7CVnVXtp6Em9ZfaDr");

#[cfg(target_os = "solana")]
#[program]
pub mod amm_program {
    use super::*;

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
}

#[cfg(not(target_os = "solana"))]
pub mod amm_program {}

pub use state::PoolState;
