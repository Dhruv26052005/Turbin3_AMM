mod utils;

use utils::*;
use solana_signer::Signer;

#[test]
fn lifecycle_preserves_invariants() {
    let mut ctx = create_test_context();
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        initialize_pool_ix(ctx.payer.pubkey(), ctx.mint_a, ctx.mint_b, &ctx.addresses, 30, LP_DECIMALS)
    ));

    assert!(send_ix(
        &mut ctx.svm,
        &ctx.user,
        deposit_liquidity_ix(ctx.user.pubkey(), ctx.mint_a, ctx.mint_b, ctx.user_token_a, ctx.user_token_b, ctx.user_lp_token, &ctx.addresses, 2_000_000, 2_000_000, 1)
    ));

    let initial_pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    let initial_k = initial_pool.reserve_a as u128 * initial_pool.reserve_b as u128;

    assert!(send_ix(
        &mut ctx.svm,
        &ctx.user,
        swap_ix(ctx.user.pubkey(), ctx.mint_a, ctx.mint_b, ctx.user_token_a, ctx.user_token_b, &ctx.addresses, 100_000, 1, true)
    ));

    let after_swap = load_pool_state(&ctx.svm, ctx.addresses.pool);
    let after_k = after_swap.reserve_a as u128 * after_swap.reserve_b as u128;
    assert!(after_k >= initial_k);

    let lp_balance_before = load_token_account(&ctx.svm, ctx.user_lp_token).amount;
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.user,
        withdraw_liquidity_ix(ctx.user.pubkey(), ctx.mint_a, ctx.mint_b, ctx.user_lp_token, ctx.user_token_a, ctx.user_token_b, &ctx.addresses, lp_balance_before / 2, 1, 1)
    ));

    let final_pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    let final_k = final_pool.reserve_a as u128 * final_pool.reserve_b as u128;
    assert!(final_k > 0);
    assert!(final_k <= after_k);
}
