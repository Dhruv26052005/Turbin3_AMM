mod utils;

use utils::*;
use amm::cpmm;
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
    let user_a = load_token_account(&ctx.svm, ctx.user_token_a);
    let user_b = load_token_account(&ctx.svm, ctx.user_token_b);
    let vault_a = load_token_account(&ctx.svm, ctx.addresses.vault_a);
    let vault_b = load_token_account(&ctx.svm, ctx.addresses.vault_b);
    let treasury_a = load_token_account(&ctx.svm, ctx.addresses.treasury_vault_a);
    let treasury_b = load_token_account(&ctx.svm, ctx.addresses.treasury_vault_b);
    let minted_lp = cpmm::calculate_lp_mint(0, 0, 0, 1_000_000, 1_000_000).unwrap();

    assert_eq!(pool.reserve_a, 1_000_000);
    assert_eq!(pool.reserve_b, 1_000_000);
    assert_eq!(pool.lp_supply, minted_lp);

    let lp_mint = load_mint(&ctx.svm, ctx.addresses.lp_mint);
    assert_eq!(lp_mint.supply, minted_lp);

    let user_lp = load_token_account(&ctx.svm, ctx.user_lp_token);
    assert_eq!(user_lp.amount, minted_lp);
    assert_eq!(user_a.amount, 999_000_000);
    assert_eq!(user_b.amount, 999_000_000);
    assert_eq!(vault_a.amount, 1_000_000);
    assert_eq!(vault_b.amount, 1_000_000);
    assert_eq!(treasury_a.amount, 0);
    assert_eq!(treasury_b.amount, 0);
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
    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool.reserve_a, 0);
    assert_eq!(pool.reserve_b, 0);
    assert_eq!(pool.lp_supply, 0);
    assert_eq!(load_token_account(&ctx.svm, ctx.user_token_a).amount, 1_000_000_000);
    assert_eq!(load_token_account(&ctx.svm, ctx.user_token_b).amount, 1_000_000_000);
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
    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool.reserve_a, 0);
    assert_eq!(pool.reserve_b, 0);
    assert_eq!(pool.lp_supply, 0);
    assert_eq!(load_token_account(&ctx.svm, ctx.user_token_a).amount, 1_000_000_000);
    assert_eq!(load_token_account(&ctx.svm, ctx.user_token_b).amount, 1_000_000_000);
}
