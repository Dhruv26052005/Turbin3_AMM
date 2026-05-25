use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::{errors::AmmError, state::PoolState};

#[derive(Accounts)]
#[instruction(fee_bps: u16, lp_decimals: u8)]
pub struct InitializePool<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(
        init,
        payer = payer,
        space = PoolState::SPACE,
        seeds = [b"pool", token_mint_a.key().as_ref(), token_mint_b.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, PoolState>,

    /// CHECK: PDA authority for vault and LP mint signing.
    #[account(seeds = [b"authority", pool.key().as_ref()], bump)]
    pub pool_authority: UncheckedAccount<'info>,

    #[account(
        init,
        payer = payer,
        token::mint = token_mint_a,
        token::authority = pool_authority,
        seeds = [b"vault-a", pool.key().as_ref()],
        bump
    )]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = payer,
        token::mint = token_mint_b,
        token::authority = pool_authority,
        seeds = [b"vault-b", pool.key().as_ref()],
        bump
    )]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = payer,
        token::mint = token_mint_a,
        token::authority = pool_authority,
        seeds = [b"treasury-a", pool.key().as_ref()],
        bump
    )]
    pub treasury_vault_a: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = payer,
        token::mint = token_mint_b,
        token::authority = pool_authority,
        seeds = [b"treasury-b", pool.key().as_ref()],
        bump
    )]
    pub treasury_vault_b: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = payer,
        mint::decimals = lp_decimals,
        mint::authority = pool_authority,
        mint::freeze_authority = pool_authority,
        seeds = [b"lp-mint", pool.key().as_ref()],
        bump
    )]
    pub lp_mint: Account<'info, Mint>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct DepositLiquidity<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(mut, constraint = user_token_a.owner == user.key() @ AmmError::InvalidAuthority)]
    pub user_token_a: Account<'info, TokenAccount>,

    #[account(mut, constraint = user_token_b.owner == user.key() @ AmmError::InvalidAuthority)]
    pub user_token_b: Account<'info, TokenAccount>,

    #[account(mut, constraint = user_lp_token_account.owner == user.key() @ AmmError::InvalidAuthority)]
    pub user_lp_token_account: Account<'info, TokenAccount>,

    #[account(mut, constraint = vault_a.key() == pool.vault_a @ AmmError::InvalidMint)]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(mut, constraint = vault_b.key() == pool.vault_b @ AmmError::InvalidMint)]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(mut, constraint = lp_mint.key() == pool.lp_mint @ AmmError::InvalidMint)]
    pub lp_mint: Account<'info, Mint>,

    #[account(mut, constraint = !pool.locked @ AmmError::PoolLocked)]
    pub pool: Account<'info, PoolState>,

    /// CHECK: PDA authority for the vaults and LP mint.
    #[account(seeds = [b"authority", pool.key().as_ref()], bump = pool.authority_bump)]
    pub pool_authority: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct WithdrawLiquidity<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(mut, constraint = user_lp_token_account.owner == user.key() @ AmmError::InvalidAuthority)]
    pub user_lp_token_account: Account<'info, TokenAccount>,

    #[account(mut, constraint = user_token_a.owner == user.key() @ AmmError::InvalidAuthority)]
    pub user_token_a: Account<'info, TokenAccount>,

    #[account(mut, constraint = user_token_b.owner == user.key() @ AmmError::InvalidAuthority)]
    pub user_token_b: Account<'info, TokenAccount>,

    #[account(mut, constraint = vault_a.key() == pool.vault_a @ AmmError::InvalidMint)]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(mut, constraint = vault_b.key() == pool.vault_b @ AmmError::InvalidMint)]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(mut, constraint = lp_mint.key() == pool.lp_mint @ AmmError::InvalidMint)]
    pub lp_mint: Account<'info, Mint>,

    #[account(mut, constraint = !pool.locked @ AmmError::PoolLocked)]
    pub pool: Account<'info, PoolState>,

    /// CHECK: PDA authority for the vaults and LP mint.
    #[account(seeds = [b"authority", pool.key().as_ref()], bump = pool.authority_bump)]
    pub pool_authority: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Swap<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(mut, constraint = user_source.owner == user.key() @ AmmError::InvalidAuthority)]
    pub user_source: Account<'info, TokenAccount>,

    #[account(mut, constraint = user_destination.owner == user.key() @ AmmError::InvalidAuthority)]
    pub user_destination: Account<'info, TokenAccount>,

    #[account(mut, constraint = vault_a.key() == pool.vault_a @ AmmError::InvalidMint)]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(mut, constraint = vault_b.key() == pool.vault_b @ AmmError::InvalidMint)]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(mut)]
    pub pool: Account<'info, PoolState>,

    /// CHECK: PDA authority for the vaults.
    #[account(seeds = [b"authority", pool.key().as_ref()], bump = pool.authority_bump)]
    pub pool_authority: UncheckedAccount<'info>,

    #[account(mut, constraint = treasury_vault_a.key() == pool.treasury_vault_a @ AmmError::InvalidMint)]
    pub treasury_vault_a: Account<'info, TokenAccount>,

    #[account(mut, constraint = treasury_vault_b.key() == pool.treasury_vault_b @ AmmError::InvalidMint)]
    pub treasury_vault_b: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct UpdateFees<'info> {
    pub authority: Signer<'info>,

    #[account(mut, constraint = pool.authority == authority.key() @ AmmError::InvalidAuthority)]
    pub pool: Account<'info, PoolState>,
}

#[derive(Accounts)]
pub struct SetLocked<'info> {
    pub authority: Signer<'info>,

    #[account(mut, constraint = pool.authority == authority.key() @ AmmError::InvalidAuthority)]
    pub pool: Account<'info, PoolState>,
}

#[derive(Accounts)]
pub struct UpdateAuthority<'info> {
    pub authority: Signer<'info>,

    #[account(mut, constraint = pool.authority == authority.key() @ AmmError::InvalidAuthority)]
    pub pool: Account<'info, PoolState>,
}
