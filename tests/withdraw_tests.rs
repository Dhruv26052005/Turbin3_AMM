mod utils;

use utils::*;
use amm::cpmm;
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
    let user_lp = load_token_account(&ctx.svm, ctx.user_lp_token);
    let user_a = load_token_account(&ctx.svm, ctx.user_token_a);
    let user_b = load_token_account(&ctx.svm, ctx.user_token_b);
    let vault_a = load_token_account(&ctx.svm, ctx.addresses.vault_a);
    let vault_b = load_token_account(&ctx.svm, ctx.addresses.vault_b);
    let treasury_a = load_token_account(&ctx.svm, ctx.addresses.treasury_vault_a);
    let treasury_b = load_token_account(&ctx.svm, ctx.addresses.treasury_vault_b);
    let expected_withdraw = cpmm::calculate_withdraw_amount(1_000_000, 1_000_000, 250_000).unwrap();

    assert_eq!(pool.reserve_a, 750_000);
    assert_eq!(pool.reserve_b, 750_000);
    assert_eq!(pool.lp_supply, 750_000);
    assert_eq!(user_lp.amount, 750_000);
    assert_eq!(user_a.amount, 999_250_000);
    assert_eq!(user_b.amount, 999_250_000);
    assert_eq!(vault_a.amount, 750_000);
    assert_eq!(vault_b.amount, 750_000);
    assert_eq!(treasury_a.amount, 0);
    assert_eq!(treasury_b.amount, 0);
    assert_eq!(expected_withdraw, 250_000);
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

    let before_pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    let before_user_lp = load_token_account(&ctx.svm, ctx.user_lp_token).amount;
    assert!(!send_ix(&mut ctx.svm, &ctx.user, ix));
    let after_pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(before_pool.reserve_a, after_pool.reserve_a);
    assert_eq!(before_pool.reserve_b, after_pool.reserve_b);
    assert_eq!(before_pool.lp_supply, after_pool.lp_supply);
    assert_eq!(before_user_lp, load_token_account(&ctx.svm, ctx.user_lp_token).amount);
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

    let before_pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    let before_user_lp = load_token_account(&ctx.svm, ctx.user_lp_token).amount;
    assert!(!send_ix(&mut ctx.svm, &evil, ix));
    let after_pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(before_pool.reserve_a, after_pool.reserve_a);
    assert_eq!(before_pool.reserve_b, after_pool.reserve_b);
    assert_eq!(before_pool.lp_supply, after_pool.lp_supply);
    assert_eq!(before_user_lp, load_token_account(&ctx.svm, ctx.user_lp_token).amount);
}
