mod utils;

use utils::*;
use anchor_lang::prelude::Pubkey;
use solana_signer::Signer;

#[test]
fn successful_pool_initialization() {
    let mut ctx = create_test_context();
    let ix = initialize_pool_ix(
        ctx.payer.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        &ctx.addresses,
        30,
        LP_DECIMALS,
    );

    assert!(send_ix(&mut ctx.svm, &ctx.payer, ix));

    let pool = load_pool_state(&ctx.svm, ctx.addresses.pool);
    assert_eq!(pool.mint_a, Pubkey::new_from_array(ctx.mint_a.to_bytes()));
    assert_eq!(pool.mint_b, Pubkey::new_from_array(ctx.mint_b.to_bytes()));
    assert_eq!(pool.lp_mint, Pubkey::new_from_array(ctx.addresses.lp_mint.to_bytes()));
    assert_eq!(pool.vault_a, Pubkey::new_from_array(ctx.addresses.vault_a.to_bytes()));
    assert_eq!(pool.vault_b, Pubkey::new_from_array(ctx.addresses.vault_b.to_bytes()));
    assert_eq!(pool.treasury_vault_a, Pubkey::new_from_array(ctx.addresses.treasury_vault_a.to_bytes()));
    assert_eq!(pool.treasury_vault_b, Pubkey::new_from_array(ctx.addresses.treasury_vault_b.to_bytes()));
    assert_eq!(pool.authority, Pubkey::new_from_array(ctx.payer.pubkey().to_bytes()));
    assert_eq!(pool.fee_bps, 30);
    assert!(!pool.locked);
    assert_eq!(pool.reserve_a, 0);
    assert_eq!(pool.reserve_b, 0);
    assert_eq!(pool.lp_supply, 0);

    let lp_mint = load_mint(&ctx.svm, ctx.addresses.lp_mint);
    assert_eq!(lp_mint.supply, 0);

    let treasury_a = load_token_account(&ctx.svm, ctx.addresses.treasury_vault_a);
    let treasury_b = load_token_account(&ctx.svm, ctx.addresses.treasury_vault_b);
    assert_eq!(treasury_a.amount, 0);
    assert_eq!(treasury_b.amount, 0);
    assert_eq!(treasury_a.mint, ctx.mint_a);
    assert_eq!(treasury_b.mint, ctx.mint_b);
}
