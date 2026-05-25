mod utils;

use utils::*;
use amm::cpmm;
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
        deposit_liquidity_ix(
            ctx.user.pubkey(),
            ctx.mint_a,
            ctx.mint_b,
            ctx.user_token_a,
            ctx.user_token_b,
            ctx.user_lp_token,
            &ctx.addresses,
            2_000_000,
            2_000_000,
            1,
        )
    ));

    let after_deposit = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(after_deposit.reserve_a, 2_000_000);
    assert_eq!(after_deposit.reserve_b, 2_000_000);
    assert_eq!(after_deposit.lp_supply, 2_000_000);
    assert_eq!(load_token_account(&ctx.svm, ctx.user_lp_token).amount, 2_000_000);

    let initial_k = after_deposit.reserve_a as u128 * after_deposit.reserve_b as u128;
    let swap_fee = cpmm::calculate_fee(100_000, 30).unwrap();
    let swap_output = cpmm::calculate_swap_output(2_000_000, 2_000_000, 100_000, 30).unwrap();

    assert!(send_ix(
        &mut ctx.svm,
        &ctx.user,
        swap_ix(ctx.user.pubkey(), ctx.mint_a, ctx.mint_b, ctx.user_token_a, ctx.user_token_b, &ctx.addresses, 100_000, 1, true)
    ));

    let after_swap = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(after_swap.reserve_a, 2_000_000 + (100_000 - swap_fee));
    assert_eq!(after_swap.reserve_b, 2_000_000 - swap_output);
    assert_eq!(load_token_account(&ctx.svm, ctx.addresses.treasury_vault_a).amount, swap_fee);
    assert_eq!(load_token_account(&ctx.svm, ctx.addresses.treasury_vault_b).amount, 0);
    assert!(after_swap.reserve_a as u128 * after_swap.reserve_b as u128 >= initial_k);

    let lp_balance_before = load_token_account(&ctx.svm, ctx.user_lp_token).amount;
    let withdraw_lp = lp_balance_before / 2;
    let expected_amount_a = cpmm::calculate_withdraw_amount(after_swap.reserve_a, after_swap.lp_supply, withdraw_lp).unwrap();
    let expected_amount_b = cpmm::calculate_withdraw_amount(after_swap.reserve_b, after_swap.lp_supply, withdraw_lp).unwrap();
    let user_a_before = load_token_account(&ctx.svm, ctx.user_token_a).amount;
    let user_b_before = load_token_account(&ctx.svm, ctx.user_token_b).amount;
    let vault_a_before = load_token_account(&ctx.svm, ctx.addresses.vault_a).amount;
    let vault_b_before = load_token_account(&ctx.svm, ctx.addresses.vault_b).amount;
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
            withdraw_lp,
            1,
            1,
        )
    ));

    let final_pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    let final_k = final_pool.reserve_a as u128 * final_pool.reserve_b as u128;
    assert_eq!(load_token_account(&ctx.svm, ctx.user_lp_token).amount, lp_balance_before - withdraw_lp);
    assert_eq!(load_token_account(&ctx.svm, ctx.user_token_a).amount, user_a_before + expected_amount_a);
    assert_eq!(load_token_account(&ctx.svm, ctx.user_token_b).amount, user_b_before + expected_amount_b);
    assert_eq!(load_token_account(&ctx.svm, ctx.addresses.vault_a).amount, vault_a_before - expected_amount_a);
    assert_eq!(load_token_account(&ctx.svm, ctx.addresses.vault_b).amount, vault_b_before - expected_amount_b);
    assert_eq!(final_pool.lp_supply, after_swap.lp_supply - withdraw_lp);
    assert_eq!(load_token_account(&ctx.svm, ctx.addresses.treasury_vault_a).amount, swap_fee);
    assert!(final_k > 0);
    assert!(final_k <= after_swap.reserve_a as u128 * after_swap.reserve_b as u128);
}
