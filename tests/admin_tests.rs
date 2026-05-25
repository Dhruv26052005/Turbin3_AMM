mod utils;

use utils::*;
use solana_keypair::Keypair;
use solana_native_token::LAMPORTS_PER_SOL;
use solana_signer::Signer;

#[test]
fn invalid_authority_rejected_on_deposit() {
    let mut ctx = create_test_context();
    assert!(send_ix(
        &mut ctx.svm,
        &ctx.payer,
        initialize_pool_ix(ctx.payer.pubkey(), ctx.mint_a, ctx.mint_b, &ctx.addresses, 30, LP_DECIMALS)
    ));

    let attacker = Keypair::new();
    ctx.svm.airdrop(&attacker.pubkey(), 5 * LAMPORTS_PER_SOL).unwrap();

    let ix = deposit_liquidity_ix(
        attacker.pubkey(),
        ctx.mint_a,
        ctx.mint_b,
        ctx.user_token_a,
        ctx.user_token_b,
        ctx.user_lp_token,
        &ctx.addresses,
        1,
        1,
        1,
    );

    assert!(!send_ix(&mut ctx.svm, &attacker, ix));
}
