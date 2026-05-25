use anchor_lang::prelude::*;

use crate::errors::AmmError;
use crate::cpmm;

pub fn checked_sqrt(value: u128) -> Result<u64> {
    if value == 0 {
        return Ok(0);
    }

    let mut low = 1u128;
    let mut high = value;
    let mut answer = 0u128;

    while low <= high {
        let mid = (low + high) / 2;
        let square = mid.checked_mul(mid).ok_or(error!(AmmError::CalculationOverflow))?;
        if square == value {
            answer = mid;
            break;
        }

        if square < value {
            answer = mid;
            low = mid + 1;
        } else {
            high = mid.saturating_sub(1);
        }
    }

    u64::try_from(answer).map_err(|_| error!(AmmError::CalculationOverflow))
}

pub fn initial_liquidity(amount_a: u64, amount_b: u64) -> Result<u64> {
    cpmm::calculate_lp_mint(0, 0, 0, amount_a, amount_b)
}

pub fn proportional_liquidity(
    reserve_a: u64,
    reserve_b: u64,
    total_lp_supply: u64,
    amount_a: u64,
    amount_b: u64,
) -> Result<u64> {
    cpmm::calculate_lp_mint(reserve_a, reserve_b, total_lp_supply, amount_a, amount_b)
}

pub fn proportional_withdraw(
    reserve: u64,
    total_lp_supply: u64,
    lp_amount: u64,
) -> Result<u64> {
    cpmm::calculate_withdraw_amount(reserve, total_lp_supply, lp_amount)
}

pub fn swap_output(reserve_in: u64, reserve_out: u64, amount_in: u64, fee_bps: u16) -> Result<u64> {
    cpmm::calculate_swap_output(reserve_in, reserve_out, amount_in, fee_bps)
}
