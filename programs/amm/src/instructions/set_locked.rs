use anchor_lang::prelude::*;

use crate::ix_accounts::SetLocked;

pub fn handle(ctx: Context<SetLocked>, locked: bool) -> Result<()> {
    ctx.accounts.pool.locked = locked;
    Ok(())
}