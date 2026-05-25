use anchor_lang::prelude::*;

use crate::ix_accounts::UpdateAuthority;

pub fn handle(ctx: Context<UpdateAuthority>, new_authority: Pubkey) -> Result<()> {
    ctx.accounts.pool.authority = new_authority;
    Ok(())
}