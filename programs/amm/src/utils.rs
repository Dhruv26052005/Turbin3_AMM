use anchor_lang::prelude::*;

use crate::{errors::AmmError, state::FEE_DENOMINATOR};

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
    checked_sqrt((amount_a as u128) * (amount_b as u128))
}

pub fn proportional_liquidity(
    reserve_a: u64,
    reserve_b: u64,
    total_lp_supply: u64,
    amount_a: u64,
    amount_b: u64,
) -> Result<u64> {
    require!(reserve_a > 0 && reserve_b > 0, AmmError::InsufficientLiquidity);
    require!(total_lp_supply > 0, AmmError::InsufficientLiquidity);

    let lp_from_a = (amount_a as u128)
        .checked_mul(total_lp_supply as u128)
        .ok_or(error!(AmmError::CalculationOverflow))?
        / reserve_a as u128;
    let lp_from_b = (amount_b as u128)
        .checked_mul(total_lp_supply as u128)
        .ok_or(error!(AmmError::CalculationOverflow))?
        / reserve_b as u128;

    let minted_lp = lp_from_a.min(lp_from_b);
    u64::try_from(minted_lp).map_err(|_| error!(AmmError::CalculationOverflow))
}

pub fn proportional_withdraw(
    reserve: u64,
    total_lp_supply: u64,
    lp_amount: u64,
) -> Result<u64> {
    require!(total_lp_supply > 0, AmmError::InsufficientLiquidity);

    let out = (reserve as u128)
        .checked_mul(lp_amount as u128)
        .ok_or(error!(AmmError::CalculationOverflow))?
        / total_lp_supply as u128;

    u64::try_from(out).map_err(|_| error!(AmmError::CalculationOverflow))
}

pub fn swap_output(reserve_in: u64, reserve_out: u64, amount_in: u64, fee_bps: u16) -> Result<u64> {
    require!(fee_bps < FEE_DENOMINATOR as u16, AmmError::InvalidFeeBps);

    let fee_denominator = FEE_DENOMINATOR as u128;
    let amount_in_after_fee = (amount_in as u128)
        .checked_mul(fee_denominator - fee_bps as u128)
        .ok_or(error!(AmmError::CalculationOverflow))?;
    let denominator = (reserve_in as u128)
        .checked_mul(fee_denominator)
        .ok_or(error!(AmmError::CalculationOverflow))?
        .checked_add(amount_in_after_fee)
        .ok_or(error!(AmmError::CalculationOverflow))?;
    let output = (reserve_out as u128)
        .checked_mul(amount_in_after_fee)
        .ok_or(error!(AmmError::CalculationOverflow))?
        / denominator;

    u64::try_from(output).map_err(|_| error!(AmmError::CalculationOverflow))
}
