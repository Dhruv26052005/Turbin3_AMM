use anchor_lang::prelude::*;

use crate::{errors::AmmError, ix_accounts::UpdateFees, state::FEE_DENOMINATOR};

pub fn handle(ctx: Context<UpdateFees>, new_fee_bps: u16) -> Result<()> {
    require!(new_fee_bps < FEE_DENOMINATOR as u16, AmmError::InvalidFeeBps);
    ctx.accounts.pool.fee_bps = new_fee_bps;
    Ok(())
}