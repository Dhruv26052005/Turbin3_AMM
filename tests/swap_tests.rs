mod utils;

use utils::*;
use amm::cpmm;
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

    let fee = cpmm::calculate_fee(100_000, 30).unwrap();
    let amount_out = cpmm::calculate_swap_output(1_000_000, 1_000_000, 100_000, 30).unwrap();
    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    let user_source_after = load_token_account(&ctx.svm, ctx.user_token_a).amount;
    let user_dest_after = load_token_account(&ctx.svm, ctx.user_token_b).amount;
    let vault_a = load_token_account(&ctx.svm, ctx.addresses.vault_a);
    let vault_b = load_token_account(&ctx.svm, ctx.addresses.vault_b);
    let treasury_a = load_token_account(&ctx.svm, ctx.addresses.treasury_vault_a);

    assert_eq!(user_source_before - user_source_after, 100_000);
    assert_eq!(user_dest_after - user_dest_before, amount_out);
    assert_eq!(vault_a.amount, 1_000_000 + (100_000 - fee));
    assert_eq!(vault_b.amount, 1_000_000 - amount_out);
    assert_eq!(treasury_a.amount, fee);
    assert_eq!(pool.reserve_a, 1_000_000 + (100_000 - fee));
    assert_eq!(pool.reserve_b, 1_000_000 - amount_out);

    assert_eq!(load_token_account(&ctx.svm, ctx.addresses.treasury_vault_b).amount, 0);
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

    let before_pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    let before_user_a = load_token_account(&ctx.svm, ctx.user_token_a).amount;
    let before_user_b = load_token_account(&ctx.svm, ctx.user_token_b).amount;
    let before_treasury_a = load_token_account(&ctx.svm, ctx.addresses.treasury_vault_a).amount;
    assert!(!send_ix(&mut ctx.svm, &ctx.user, ix));
    let after_pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(before_pool.reserve_a, after_pool.reserve_a);
    assert_eq!(before_pool.reserve_b, after_pool.reserve_b);
    assert_eq!(before_pool.lp_supply, after_pool.lp_supply);
    assert_eq!(before_user_a, load_token_account(&ctx.svm, ctx.user_token_a).amount);
    assert_eq!(before_user_b, load_token_account(&ctx.svm, ctx.user_token_b).amount);
    assert_eq!(before_treasury_a, load_token_account(&ctx.svm, ctx.addresses.treasury_vault_a).amount);
}
