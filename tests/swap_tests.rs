mod utils;

use utils::*;
use solana_signer::Signer;

#[test]
fn successful_swap() {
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

    let user_source_before = load_token_account(&ctx.svm, ctx.user_token_a).amount;
    let user_dest_before = load_token_account(&ctx.svm, ctx.user_token_b).amount;

    let ix = swap_ix(
        ctx.user.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        ctx.user_token_a,
        ctx.user_token_b,
        &ctx.addresses,
        100_000,
        90_000,
        true,
    );

    assert!(send_ix(&mut ctx.svm, &ctx.user, ix));

    let user_source_after = load_token_account(&ctx.svm, ctx.user_token_a).amount;
    let user_dest_after = load_token_account(&ctx.svm, ctx.user_token_b).amount;
    assert_eq!(user_source_before - user_source_after, 100_000);
    assert!(user_dest_after > user_dest_before);

    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool.reserve_a, 1_100_000);
    assert!(pool.reserve_b < 1_000_000);
}

#[test]
fn slippage_swap_rejected() {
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

    let ix = swap_ix(
        ctx.user.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        ctx.user_token_a,
        ctx.user_token_b,
        &ctx.addresses,
        100_000,
        999_999,
        true,
    );

    assert!(!send_ix(&mut ctx.svm, &ctx.user, ix));
}
