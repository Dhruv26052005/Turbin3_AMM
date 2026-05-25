mod utils;

use utils::*;
use solana_keypair::Keypair;
use solana_native_token::LAMPORTS_PER_SOL;
use solana_signer::Signer;

#[test]
fn successful_withdrawal() {
    let mut ctx = create_test_context();
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        initialize_pool_ix(ctx.payer.pubkey(), ctx.mint_a, ctx.mint_b, &ctx.addresses, 30, LP_DECIMALS)
    ));
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.user,
        deposit_liquidity_ix(ctx.user.pubkey(), ctx.mint_a, ctx.mint_b, ctx.user_token_a, ctx.user_token_b, ctx.user_lp_token, &ctx.addresses, 1_000_000, 1_000_000, 1)
    ));

    let ix = withdraw_liquidity_ix(
        ctx.user.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        ctx.user_lp_token,
        ctx.user_token_a,
        ctx.user_token_b,
        &ctx.addresses,
        250_000,
        200_000,
        200_000,
    );

    assert!(send_ix(&mut ctx.svm, &ctx.user, ix));

    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool.reserve_a, 750_000);
    assert_eq!(pool.reserve_b, 750_000);
    assert_eq!(pool.lp_supply, 750_000);
}

#[test]
fn slippage_withdrawal_rejected() {
    let mut ctx = create_test_context();
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        initialize_pool_ix(ctx.payer.pubkey(), ctx.mint_a, ctx.mint_b, &ctx.addresses, 30, LP_DECIMALS)
    ));
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.user,
        deposit_liquidity_ix(ctx.user.pubkey(), ctx.mint_a, ctx.mint_b, ctx.user_token_a, ctx.user_token_b, ctx.user_lp_token, &ctx.addresses, 1_000_000, 1_000_000, 1)
    ));

    let ix = withdraw_liquidity_ix(
        ctx.user.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        ctx.user_lp_token,
        ctx.user_token_a,
        ctx.user_token_b,
        &ctx.addresses,
        250_000,
        300_000,
        300_000,
    );

    assert!(!send_ix(&mut ctx.svm, &ctx.user, ix));
}

#[test]
fn invalid_authority_withdraw_rejected() {
    let mut ctx = create_test_context();
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        initialize_pool_ix(ctx.payer.pubkey(), ctx.mint_a, ctx.mint_b, &ctx.addresses, 30, LP_DECIMALS)
    ));
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.user,
        deposit_liquidity_ix(ctx.user.pubkey(), ctx.mint_a, ctx.mint_b, ctx.user_token_a, ctx.user_token_b, ctx.user_lp_token, &ctx.addresses, 1_000_000, 1_000_000, 1)
    ));

    let evil = Keypair::new();
    ctx.svm.airdrop(&evil.pubkey(), 5 * LAMPORTS_PER_SOL).unwrap();

    let ix = withdraw_liquidity_ix(
        evil.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        ctx.user_lp_token,
        ctx.user_token_a,
        ctx.user_token_b,
        &ctx.addresses,
        1,
        1,
        1,
    );

    assert!(!send_ix(&mut ctx.svm, &evil, ix));
}
