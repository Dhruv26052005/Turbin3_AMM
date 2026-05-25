mod utils;

use utils::*;
use solana_signer::Signer;

#[test]
fn successful_liquidity_deposit() {
    let mut ctx = create_test_context();
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        initialize_pool_ix(ctx.payer.pubkey(), ctx.mint_a, ctx.mint_b, &ctx.addresses, 30, LP_DECIMALS)
    ));

    let ix = deposit_liquidity_ix(
        ctx.user.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        ctx.user_token_a,
        ctx.user_token_b,
        ctx.user_lp_token,
        &ctx.addresses,
        1_000_000,
        1_000_000,
        999,
    );

    assert!(send_ix(&mut ctx.svm, &ctx.user, ix));

    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool.reserve_a, 1_000_000);
    assert_eq!(pool.reserve_b, 1_000_000);
    assert_eq!(pool.lp_supply, 1_000_000);

    let lp_mint = load_mint(&ctx.svm, ctx.addresses.lp_mint);
    assert_eq!(lp_mint.supply, 1_000_000);

    let user_lp = load_token_account(&ctx.svm, ctx.user_lp_token);
    assert_eq!(user_lp.amount, 1_000_000);
}

#[test]
fn zero_amount_deposit_rejected() {
    let mut ctx = create_test_context();
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        initialize_pool_ix(ctx.payer.pubkey(), ctx.mint_a, ctx.mint_b, &ctx.addresses, 30, LP_DECIMALS)
    ));

    let ix = deposit_liquidity_ix(
        ctx.user.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        ctx.user_token_a,
        ctx.user_token_b,
        ctx.user_lp_token,
        &ctx.addresses,
        0,
        1_000,
        1,
    );

    assert!(!send_ix(&mut ctx.svm, &ctx.user, ix));
}

#[test]
fn insufficient_balance_deposit_rejected() {
    let mut ctx = create_test_context();
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        initialize_pool_ix(ctx.payer.pubkey(), ctx.mint_a, ctx.mint_b, &ctx.addresses, 30, LP_DECIMALS)
    ));

    let ix = deposit_liquidity_ix(
        ctx.user.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        ctx.user_token_a,
        ctx.user_token_b,
        ctx.user_lp_token,
        &ctx.addresses,
        1_500_000_000,
        1_000_000,
        1,
    );

    assert!(!send_ix(&mut ctx.svm, &ctx.user, ix));
}
