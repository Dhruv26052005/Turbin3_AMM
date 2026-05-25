mod utils;

use utils::*;
use amm::cpmm;
use anchor_lang::prelude::Pubkey;
use solana_keypair::Keypair;
use solana_native_token::LAMPORTS_PER_SOL;
use solana_signer::Signer;

fn init_pool(ctx: &mut TestContext) {
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        initialize_pool_ix(ctx.payer.pubkey(), ctx.mint_a, ctx.mint_b, &ctx.addresses, 30, LP_DECIMALS)
    ));
}

fn deposit_liquidity(ctx: &mut TestContext, amount_a: u64, amount_b: u64) {
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.user,
        deposit_liquidity_ix(
            ctx.user.pubkey(),
            ctx.mint_a,
            ctx.mint_b,
            ctx.user_token_a,
            ctx.user_token_b,
            ctx.user_lp_token,
            &ctx.addresses,
            amount_a,
            amount_b,
            1,
        )
    ));
}

#[test]
fn successful_fee_update() {
    let mut ctx = create_test_context();
    init_pool(&mut ctx);

    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        update_fees_ix(ctx.payer.pubkey(), &ctx.addresses, 75)
    ));

    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool.fee_bps, 75);
    assert_eq!(pool.authority, Pubkey::new_from_array(ctx.payer.pubkey().to_bytes()));
    assert!(!pool.locked);
}

#[test]
fn unauthorized_fee_update_rejected() {
    let mut ctx = create_test_context();
    init_pool(&mut ctx);

    let attacker = Keypair::new();
    ctx.svm.airdrop(&attacker.pubkey(), 5 * LAMPORTS_PER_SOL).unwrap();

    assert!(!send_ix(
        &mut ctx.svm,
        &attacker,
        update_fees_ix(attacker.pubkey(), &ctx.addresses, 75)
    ));

    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool.fee_bps, 30);
    assert_eq!(pool.authority, Pubkey::new_from_array(ctx.payer.pubkey().to_bytes()));
}

#[test]
fn locked_pool_blocks_deposit_and_swap_but_allows_withdrawal() {
    let mut ctx = create_test_context();
    init_pool(&mut ctx);
    deposit_liquidity(&mut ctx, 1_000_000, 1_000_000);

    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        set_locked_ix(ctx.payer.pubkey(), &ctx.addresses, true)
    ));

    let locked_pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert!(locked_pool.locked);
    assert_eq!(locked_pool.reserve_a, 1_000_000);
    assert_eq!(locked_pool.reserve_b, 1_000_000);
    assert_eq!(locked_pool.lp_supply, 1_000_000);

    let deposit_attempt = deposit_liquidity_ix(
        ctx.user.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        ctx.user_token_a,
        ctx.user_token_b,
        ctx.user_lp_token,
        &ctx.addresses,
        10_000,
        10_000,
        1,
    );
    let swap_attempt = swap_ix(
        ctx.user.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        ctx.user_token_a,
        ctx.user_token_b,
        &ctx.addresses,
        10_000,
        1,
        true,
    );

    assert!(!send_ix(&mut ctx.svm, &ctx.user, deposit_attempt));
    assert!(!send_ix(&mut ctx.svm, &ctx.user, swap_attempt));

    let before_withdraw_pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    let before_user_lp = load_token_account(&ctx.svm, ctx.user_lp_token).amount;
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.user,
        withdraw_liquidity_ix(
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
        )
    ));

    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    let expected_withdraw = cpmm::calculate_withdraw_amount(1_000_000, 1_000_000, 250_000).unwrap();
    assert_eq!(expected_withdraw, 250_000);
    assert_eq!(pool.reserve_a, before_withdraw_pool.reserve_a - expected_withdraw);
    assert_eq!(pool.reserve_b, before_withdraw_pool.reserve_b - expected_withdraw);
    assert_eq!(pool.lp_supply, before_withdraw_pool.lp_supply - 250_000);
    assert!(pool.locked);
    assert_eq!(load_token_account(&ctx.svm, ctx.user_lp_token).amount, before_user_lp - 250_000);
}

#[test]
fn successful_authority_update() {
    let mut ctx = create_test_context();
    init_pool(&mut ctx);

    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        update_authority_ix(ctx.payer.pubkey(), &ctx.addresses, ctx.user.pubkey())
    ));

    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool.authority, Pubkey::new_from_array(ctx.user.pubkey().to_bytes()));

    assert!(!send_ix(
        &mut ctx.svm,
        &ctx.payer,
        update_fees_ix(ctx.payer.pubkey(), &ctx.addresses, 100)
    ));
    let pool_after_old_authority = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool_after_old_authority.fee_bps, 30);

    assert!(send_ix(
        &mut ctx.svm,
        &ctx.user,
        update_fees_ix(ctx.user.pubkey(), &ctx.addresses, 100)
    ));
    let pool_after_new_authority = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool_after_new_authority.fee_bps, 100);
    assert_eq!(pool_after_new_authority.authority, Pubkey::new_from_array(ctx.user.pubkey().to_bytes()));
}

#[test]
fn invalid_authority_update_rejected() {
    let mut ctx = create_test_context();
    init_pool(&mut ctx);

    let attacker = Keypair::new();
    ctx.svm.airdrop(&attacker.pubkey(), 5 * LAMPORTS_PER_SOL).unwrap();

    assert!(!send_ix(
        &mut ctx.svm,
        &attacker,
        update_authority_ix(attacker.pubkey(), &ctx.addresses, attacker.pubkey())
    ));

    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool.authority, Pubkey::new_from_array(ctx.payer.pubkey().to_bytes()));
    assert_eq!(pool.fee_bps, 30);
    assert!(!pool.locked);
}
