use anchor_lang::prelude::*;

#[error_code]
pub enum AmmError {
    #[msg("amount must be greater than zero")]
    ZeroAmount,
    #[msg("fee basis points must be below 10_000")]
    InvalidFeeBps,
    #[msg("pool is locked")]
    PoolLocked,
    #[msg("token mint does not match the pool")]
    InvalidMint,
    #[msg("token account owner does not match the required authority")]
    InvalidAuthority,
    #[msg("slippage limit exceeded")]
    SlippageExceeded,
    #[msg("pool does not have enough liquidity")]
    InsufficientLiquidity,
    #[msg("calculation overflow")]
    CalculationOverflow,
    #[msg("pool mints must be different")]
    IdenticalMints,
}
