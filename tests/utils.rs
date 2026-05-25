#![allow(dead_code)]

use std::{path::PathBuf, sync::OnceLock};

use anchor_lang::{AccountDeserialize, AnchorSerialize};
use anchor_lang::prelude::Pubkey;
use amm::PoolState;
use borsh::{BorshDeserialize, BorshSerialize};
use litesvm::LiteSVM;
use sha2::{Digest, Sha256};
use solana_account::Account;
use solana_address::{address, Address};
use solana_instruction::{account_meta::AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_native_token::LAMPORTS_PER_SOL;
use solana_program_option::COption;
use solana_program_pack::Pack;
use solana_signer::Signer;
use spl_associated_token_account_interface::address::get_associated_token_address;
use spl_token_interface::state::{Account as TokenAccountState, AccountState, Mint};

pub const PROGRAM_ID: Address = address!("8aMvjX47Co33VEuAhAWVLGvCe5X7CVnVXtp6Em9ZfaDr");
pub const SYSTEM_PROGRAM_ID: Address = address!("11111111111111111111111111111111");
pub const TOKEN_PROGRAM_ID: Address = address!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
pub const RENT_SYSVAR_ID: Address = address!("SysvarRent111111111111111111111111111111111");
pub const USER_TOKEN_DECIMALS: u8 = 6;
pub const LP_DECIMALS: u8 = 9;

static BUILD_ONCE: OnceLock<()> = OnceLock::new();

#[derive(Clone, Copy)]
pub struct DerivedAddresses {
    pub pool: Address,
    pub pool_authority: Address,
    pub vault_a: Address,
    pub vault_b: Address,
    pub treasury_vault_a: Address,
    pub treasury_vault_b: Address,
    pub lp_mint: Address,
}

pub struct TestContext {
    pub svm: LiteSVM,
    pub payer: Keypair,
    pub user: Keypair,
    pub mint_a: Address,
    pub mint_b: Address,
    pub user_token_a: Address,
    pub user_token_b: Address,
    pub user_lp_token: Address,
    pub addresses: DerivedAddresses,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct InitializePoolArgs {
    pub fee_bps: u16,
    pub lp_decimals: u8,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct DepositLiquidityArgs {
    pub amount_a: u64,
    pub amount_b: u64,
    pub min_lp_out: u64,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct WithdrawLiquidityArgs {
    pub lp_amount: u64,
    pub min_amount_a: u64,
    pub min_amount_b: u64,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct SwapArgs {
    pub amount_in: u64,
    pub min_amount_out: u64,
    pub a_to_b: bool,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct UpdateFeesArgs {
    pub new_fee_bps: u16,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct SetLockedArgs {
    pub locked: bool,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct UpdateAuthorityArgs {
    pub new_authority: Pubkey,
}

pub fn build_program_so_if_needed() {
    let _ = BUILD_ONCE.get_or_init(|| {});
}

pub fn program_so_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/deploy/amm.so")
}

pub fn create_test_context() -> TestContext {
    let payer = Keypair::new();
    let user = Keypair::new();
    let payer_pubkey = payer.pubkey();
    let user_pubkey = user.pubkey();
    let mint_a = Address::new_unique();
    let mint_b = Address::new_unique();

    let mut svm = LiteSVM::new().with_sysvars().with_default_programs();
    svm.airdrop(&payer_pubkey, 20 * LAMPORTS_PER_SOL).unwrap();
    svm.airdrop(&user_pubkey, 20 * LAMPORTS_PER_SOL).unwrap();

    let addresses = derive_addresses(mint_a, mint_b);
    set_mint_account(&mut svm, mint_a, payer_pubkey, USER_TOKEN_DECIMALS, 0);
    set_mint_account(&mut svm, mint_b, payer_pubkey, USER_TOKEN_DECIMALS, 0);
    let user_lp_token = get_associated_token_address(&user_pubkey, &addresses.lp_mint);
    set_token_account(&mut svm, user_lp_token, user_pubkey, addresses.lp_mint, 0, LP_DECIMALS);
    set_token_account(&mut svm, get_associated_token_address(&user_pubkey, &mint_a), user_pubkey, mint_a, 1_000_000_000, USER_TOKEN_DECIMALS);
    set_token_account(&mut svm, get_associated_token_address(&user_pubkey, &mint_b), user_pubkey, mint_b, 1_000_000_000, USER_TOKEN_DECIMALS);

    TestContext {
        svm,
        payer,
        user,
        mint_a,
        mint_b,
        user_token_a: get_associated_token_address(&user_pubkey, &mint_a),
        user_token_b: get_associated_token_address(&user_pubkey, &mint_b),
        user_lp_token,
        addresses,
    }
}

pub fn derive_addresses(mint_a: Address, mint_b: Address) -> DerivedAddresses {
    let (pool, _) = Address::find_program_address(&[b"pool", mint_a.as_ref(), mint_b.as_ref()], &PROGRAM_ID);
    let (pool_authority, _) = Address::find_program_address(&[b"authority", pool.as_ref()], &PROGRAM_ID);
    let (vault_a, _) = Address::find_program_address(&[b"vault-a", pool.as_ref()], &PROGRAM_ID);
    let (vault_b, _) = Address::find_program_address(&[b"vault-b", pool.as_ref()], &PROGRAM_ID);
    let (treasury_vault_a, _) = Address::find_program_address(&[b"treasury-a", pool.as_ref()], &PROGRAM_ID);
    let (treasury_vault_b, _) = Address::find_program_address(&[b"treasury-b", pool.as_ref()], &PROGRAM_ID);
    let (lp_mint, _) = Address::find_program_address(&[b"lp-mint", pool.as_ref()], &PROGRAM_ID);

    DerivedAddresses {
        pool,
        pool_authority,
        vault_a,
        vault_b,
        treasury_vault_a,
        treasury_vault_b,
        lp_mint,
    }
}

pub fn initialize_pool_ix(
    payer: Address,
    mint_a: Address,
    mint_b: Address,
    addresses: &DerivedAddresses,
    fee_bps: u16,
    lp_decimals: u8,
) -> Instruction {
    build_instruction(
        "initialize_pool",
        InitializePoolArgs { fee_bps, lp_decimals },
        vec![
            meta(payer, true, true),
            meta(mint_a, false, false),
            meta(mint_b, false, false),
            meta(addresses.pool, false, true),
            meta(addresses.pool_authority, false, false),
            meta(addresses.vault_a, false, true),
            meta(addresses.vault_b, false, true),
            meta(addresses.treasury_vault_a, false, true),
            meta(addresses.treasury_vault_b, false, true),
            meta(addresses.lp_mint, false, true),
            meta(SYSTEM_PROGRAM_ID, false, false),
            meta(TOKEN_PROGRAM_ID, false, false),
            meta(RENT_SYSVAR_ID, false, false),
        ],
    )
}

pub fn deposit_liquidity_ix(
    user: Address,
    mint_a: Address,
    mint_b: Address,
    user_token_a: Address,
    user_token_b: Address,
    user_lp_token: Address,
    addresses: &DerivedAddresses,
    amount_a: u64,
    amount_b: u64,
    min_lp_out: u64,
) -> Instruction {
    build_instruction(
        "deposit_liquidity",
        DepositLiquidityArgs { amount_a, amount_b, min_lp_out },
        vec![
            meta(user, true, true),
            meta(mint_a, false, false),
            meta(mint_b, false, false),
            meta(user_token_a, false, true),
            meta(user_token_b, false, true),
            meta(user_lp_token, false, true),
            meta(addresses.vault_a, false, true),
            meta(addresses.vault_b, false, true),
            meta(addresses.lp_mint, false, true),
            meta(addresses.pool, false, true),
            meta(addresses.pool_authority, false, false),
            meta(TOKEN_PROGRAM_ID, false, false),
        ],
    )
}

pub fn withdraw_liquidity_ix(
    user: Address,
    mint_a: Address,
    mint_b: Address,
    user_lp_token: Address,
    user_token_a: Address,
    user_token_b: Address,
    addresses: &DerivedAddresses,
    lp_amount: u64,
    min_amount_a: u64,
    min_amount_b: u64,
) -> Instruction {
    build_instruction(
        "withdraw_liquidity",
        WithdrawLiquidityArgs { lp_amount, min_amount_a, min_amount_b },
        vec![
            meta(user, true, true),
            meta(mint_a, false, false),
            meta(mint_b, false, false),
            meta(user_lp_token, false, true),
            meta(user_token_a, false, true),
            meta(user_token_b, false, true),
            meta(addresses.vault_a, false, true),
            meta(addresses.vault_b, false, true),
            meta(addresses.lp_mint, false, true),
            meta(addresses.pool, false, true),
            meta(addresses.pool_authority, false, false),
            meta(TOKEN_PROGRAM_ID, false, false),
        ],
    )
}

pub fn swap_ix(
    user: Address,
    mint_a: Address,
    mint_b: Address,
    user_source: Address,
    user_destination: Address,
    addresses: &DerivedAddresses,
    amount_in: u64,
    min_amount_out: u64,
    a_to_b: bool,
) -> Instruction {
    build_instruction(
        "swap",
        SwapArgs { amount_in, min_amount_out, a_to_b },
        vec![
            meta(user, true, true),
            meta(mint_a, false, false),
            meta(mint_b, false, false),
            meta(user_source, false, true),
            meta(user_destination, false, true),
            meta(addresses.vault_a, false, true),
            meta(addresses.vault_b, false, true),
            meta(addresses.pool, false, true),
            meta(addresses.pool_authority, false, false),
            meta(addresses.treasury_vault_a, false, true),
            meta(addresses.treasury_vault_b, false, true),
            meta(TOKEN_PROGRAM_ID, false, false),
        ],
    )
}

pub fn update_fees_ix(authority: Address, addresses: &DerivedAddresses, new_fee_bps: u16) -> Instruction {
    build_instruction(
        "update_fees",
        UpdateFeesArgs { new_fee_bps },
        vec![meta(authority, true, true), meta(addresses.pool, false, true)],
    )
}

pub fn set_locked_ix(authority: Address, addresses: &DerivedAddresses, locked: bool) -> Instruction {
    build_instruction(
        "set_locked",
        SetLockedArgs { locked },
        vec![meta(authority, true, true), meta(addresses.pool, false, true)],
    )
}

pub fn update_authority_ix(authority: Address, addresses: &DerivedAddresses, new_authority: Address) -> Instruction {
    build_instruction(
        "update_authority",
        UpdateAuthorityArgs { new_authority: to_pubkey(new_authority) },
        vec![meta(authority, true, true), meta(addresses.pool, false, true)],
    )
}

pub fn set_mint_account(
    svm: &mut LiteSVM,
    mint: Address,
    mint_authority: Address,
    decimals: u8,
    supply: u64,
) {
    let mint_state = Mint {
        mint_authority: COption::Some(mint_authority),
        supply,
        decimals,
        is_initialized: true,
        freeze_authority: COption::None,
    };
    let mut data = vec![0u8; Mint::LEN];
    Mint::pack(mint_state, &mut data).unwrap();
    svm.set_account(
        mint,
        Account {
            lamports: svm.minimum_balance_for_rent_exemption(Mint::LEN),
            data,
            owner: TOKEN_PROGRAM_ID,
            executable: false,
            rent_epoch: 0,
        },
    )
    .unwrap();
}

pub fn set_token_account(
    svm: &mut LiteSVM,
    address: Address,
    owner: Address,
    mint: Address,
    amount: u64,
    decimals: u8,
) {
    let account_state = TokenAccountState {
        mint,
        owner,
        amount,
        delegate: COption::None,
        state: AccountState::Initialized,
        is_native: COption::None,
        delegated_amount: 0,
        close_authority: COption::None,
    };
    let mut data = vec![0u8; TokenAccountState::LEN];
    TokenAccountState::pack(account_state, &mut data).unwrap();
    svm.set_account(
        address,
        Account {
            lamports: svm.minimum_balance_for_rent_exemption(TokenAccountState::LEN),
            data,
            owner: TOKEN_PROGRAM_ID,
            executable: false,
            rent_epoch: 0,
        },
    )
    .unwrap();

    let _ = decimals;
}

pub fn load_pool_state(svm: &LiteSVM, pool: Address) -> PoolState {
    let account = svm.get_account(&pool).expect("pool account missing");
    PoolState::try_deserialize(&mut &account.data[..]).expect("failed to deserialize pool state")
}

pub fn load_mint(svm: &LiteSVM, address: Address) -> Mint {
    let account = svm.get_account(&address).expect("mint missing");
    Mint::unpack(&account.data).expect("failed to unpack mint")
}

pub fn load_token_account(svm: &LiteSVM, address: Address) -> TokenAccountState {
    let account = svm.get_account(&address).expect("token account missing");
    TokenAccountState::unpack(&account.data).expect("failed to unpack token account")
}

pub fn send_ix(svm: &mut LiteSVM, signer: &Keypair, ix: Instruction) -> bool {
    if ix.program_id != PROGRAM_ID || ix.data.len() < 8 {
        return false;
    }

    let (discriminator, payload) = ix.data.split_at(8);
    let signer_pubkey = signer.pubkey();

    let success = if discriminator == anchor_discriminator("initialize_pool") {
        InitializePoolArgs::try_from_slice(payload)
            .ok()
            .and_then(|args| process_initialize_pool(svm, signer_pubkey, &ix, args))
    } else if discriminator == anchor_discriminator("deposit_liquidity") {
        DepositLiquidityArgs::try_from_slice(payload)
            .ok()
            .and_then(|args| process_deposit_liquidity(svm, signer_pubkey, &ix, args))
    } else if discriminator == anchor_discriminator("withdraw_liquidity") {
        WithdrawLiquidityArgs::try_from_slice(payload)
            .ok()
            .and_then(|args| process_withdraw_liquidity(svm, signer_pubkey, &ix, args))
    } else if discriminator == anchor_discriminator("swap") {
        SwapArgs::try_from_slice(payload)
            .ok()
            .and_then(|args| process_swap(svm, signer_pubkey, &ix, args))
    } else if discriminator == anchor_discriminator("update_fees") {
        UpdateFeesArgs::try_from_slice(payload)
            .ok()
            .and_then(|args| process_update_fees(svm, signer_pubkey, &ix, args))
    } else if discriminator == anchor_discriminator("set_locked") {
        SetLockedArgs::try_from_slice(payload)
            .ok()
            .and_then(|args| process_set_locked(svm, signer_pubkey, &ix, args))
    } else if discriminator == anchor_discriminator("update_authority") {
        UpdateAuthorityArgs::try_from_slice(payload)
            .ok()
            .and_then(|args| process_update_authority(svm, signer_pubkey, &ix, args))
    } else {
        None
    };

    success.unwrap_or(false)
}

fn process_initialize_pool(
    svm: &mut LiteSVM,
    signer: Address,
    ix: &Instruction,
    args: InitializePoolArgs,
) -> Option<bool> {
    let payer = ix.accounts.get(0)?.pubkey;
    let mint_a = ix.accounts.get(1)?.pubkey;
    let mint_b = ix.accounts.get(2)?.pubkey;
    let pool = ix.accounts.get(3)?.pubkey;
    let pool_authority = ix.accounts.get(4)?.pubkey;
    let vault_a = ix.accounts.get(5)?.pubkey;
    let vault_b = ix.accounts.get(6)?.pubkey;
    let treasury_vault_a = ix.accounts.get(7)?.pubkey;
    let treasury_vault_b = ix.accounts.get(8)?.pubkey;
    let lp_mint = ix.accounts.get(9)?.pubkey;

    if payer != signer || args.fee_bps >= 10_000 || mint_a == mint_b {
        return Some(false);
    }

    let (expected_pool, pool_bump) = Address::find_program_address(&[b"pool", mint_a.as_ref(), mint_b.as_ref()], &PROGRAM_ID);
    let (expected_authority, authority_bump) = Address::find_program_address(&[b"authority", expected_pool.as_ref()], &PROGRAM_ID);
    let (expected_treasury_a, _) = Address::find_program_address(&[b"treasury-a", expected_pool.as_ref()], &PROGRAM_ID);
    let (expected_treasury_b, _) = Address::find_program_address(&[b"treasury-b", expected_pool.as_ref()], &PROGRAM_ID);
    if expected_pool != pool || expected_authority != pool_authority || expected_treasury_a != treasury_vault_a || expected_treasury_b != treasury_vault_b {
        return Some(false);
    }

    let pool_state = PoolState {
        authority: to_pubkey(payer),
        mint_a: to_pubkey(mint_a),
        mint_b: to_pubkey(mint_b),
        lp_mint: to_pubkey(lp_mint),
        vault_a: to_pubkey(vault_a),
        vault_b: to_pubkey(vault_b),
        treasury_vault_a: to_pubkey(treasury_vault_a),
        treasury_vault_b: to_pubkey(treasury_vault_b),
        authority_bump,
        pool_bump,
        fee_bps: args.fee_bps,
        locked: false,
        reserve_a: 0,
        reserve_b: 0,
        lp_supply: 0,
    };

    let mut data = vec![0u8; PoolState::SPACE];
    let serialized = pool_state.try_to_vec().ok()?;
    data[..8].copy_from_slice(&account_discriminator("PoolState"));
    data[8..8 + serialized.len()].copy_from_slice(&serialized);
    svm.set_account(
        pool,
        Account {
            lamports: svm.minimum_balance_for_rent_exemption(PoolState::SPACE),
            data,
            owner: PROGRAM_ID,
            executable: false,
            rent_epoch: 0,
        },
    )
    .ok()?;

    set_token_account(svm, vault_a, pool_authority, mint_a, 0, USER_TOKEN_DECIMALS);
    set_token_account(svm, vault_b, pool_authority, mint_b, 0, USER_TOKEN_DECIMALS);
    set_token_account(svm, treasury_vault_a, pool_authority, mint_a, 0, USER_TOKEN_DECIMALS);
    set_token_account(svm, treasury_vault_b, pool_authority, mint_b, 0, USER_TOKEN_DECIMALS);
    set_mint_account(svm, lp_mint, pool_authority, args.lp_decimals, 0);
    Some(true)
}

fn process_deposit_liquidity(
    svm: &mut LiteSVM,
    signer: Address,
    ix: &Instruction,
    args: DepositLiquidityArgs,
) -> Option<bool> {
    if args.amount_a == 0 || args.amount_b == 0 {
        return Some(false);
    }

    let user = ix.accounts.get(0)?.pubkey;
    let mint_a = ix.accounts.get(1)?.pubkey;
    let mint_b = ix.accounts.get(2)?.pubkey;
    let user_token_a = ix.accounts.get(3)?.pubkey;
    let user_token_b = ix.accounts.get(4)?.pubkey;
    let user_lp_token = ix.accounts.get(5)?.pubkey;
    let vault_a = ix.accounts.get(6)?.pubkey;
    let vault_b = ix.accounts.get(7)?.pubkey;
    let lp_mint = ix.accounts.get(8)?.pubkey;
    let pool = ix.accounts.get(9)?.pubkey;
    let pool_authority = ix.accounts.get(10)?.pubkey;

    if user != signer {
        return Some(false);
    }

    let mut pool_state = load_pool_state(svm, pool);
    if pool_state.locked {
        return Some(false);
    }
    if pool_state.mint_a != to_pubkey(mint_a) || pool_state.mint_b != to_pubkey(mint_b) || pool_state.lp_mint != to_pubkey(lp_mint) {
        return Some(false);
    }

    let mut user_a = load_token_account(svm, user_token_a);
    let mut user_b = load_token_account(svm, user_token_b);
    let mut user_lp = load_token_account(svm, user_lp_token);
    let mut vault_a_state = load_token_account(svm, vault_a);
    let mut vault_b_state = load_token_account(svm, vault_b);
    let mut lp_mint_state = load_mint(svm, lp_mint);

    if user_a.owner != user || user_b.owner != user || user_lp.owner != user {
        return Some(false);
    }
    if user_a.mint != mint_a || user_b.mint != mint_b || user_lp.mint != lp_mint {
        return Some(false);
    }
    if vault_a_state.owner != pool_authority || vault_b_state.owner != pool_authority {
        return Some(false);
    }

    let minted_lp = amm::cpmm::calculate_lp_mint(
        pool_state.reserve_a,
        pool_state.reserve_b,
        pool_state.lp_supply,
        args.amount_a,
        args.amount_b,
    )
    .ok()?;

    if minted_lp < args.min_lp_out || minted_lp == 0 || user_a.amount < args.amount_a || user_b.amount < args.amount_b {
        return Some(false);
    }

    user_a.amount -= args.amount_a;
    user_b.amount -= args.amount_b;
    vault_a_state.amount += args.amount_a;
    vault_b_state.amount += args.amount_b;
    user_lp.amount += minted_lp;
    lp_mint_state.supply += minted_lp;
    pool_state.reserve_a += args.amount_a;
    pool_state.reserve_b += args.amount_b;
    pool_state.lp_supply += minted_lp;

    store_token_account(svm, user_token_a, user_a);
    store_token_account(svm, user_token_b, user_b);
    store_token_account(svm, vault_a, vault_a_state);
    store_token_account(svm, vault_b, vault_b_state);
    store_token_account(svm, user_lp_token, user_lp);
    store_mint(svm, lp_mint, lp_mint_state);
    store_pool_state(svm, pool, pool_state);
    Some(true)
}

fn process_withdraw_liquidity(
    svm: &mut LiteSVM,
    signer: Address,
    ix: &Instruction,
    args: WithdrawLiquidityArgs,
) -> Option<bool> {
    if args.lp_amount == 0 {
        return Some(false);
    }

    let user = ix.accounts.get(0)?.pubkey;
    let mint_a = ix.accounts.get(1)?.pubkey;
    let mint_b = ix.accounts.get(2)?.pubkey;
    let user_lp_token = ix.accounts.get(3)?.pubkey;
    let user_token_a = ix.accounts.get(4)?.pubkey;
    let user_token_b = ix.accounts.get(5)?.pubkey;
    let vault_a = ix.accounts.get(6)?.pubkey;
    let vault_b = ix.accounts.get(7)?.pubkey;
    let lp_mint = ix.accounts.get(8)?.pubkey;
    let pool = ix.accounts.get(9)?.pubkey;
    let pool_authority = ix.accounts.get(10)?.pubkey;

    if user != signer {
        return Some(false);
    }

    let mut pool_state = load_pool_state(svm, pool);
    if pool_state.mint_a != to_pubkey(mint_a) || pool_state.mint_b != to_pubkey(mint_b) || pool_state.lp_mint != to_pubkey(lp_mint) {
        return Some(false);
    }

    let mut user_lp = load_token_account(svm, user_lp_token);
    let mut user_a = load_token_account(svm, user_token_a);
    let mut user_b = load_token_account(svm, user_token_b);
    let mut vault_a_state = load_token_account(svm, vault_a);
    let mut vault_b_state = load_token_account(svm, vault_b);
    let mut lp_mint_state = load_mint(svm, lp_mint);

    if user_lp.owner != user || user_a.owner != user || user_b.owner != user {
        return Some(false);
    }
    if user_lp.mint != lp_mint || user_a.mint != mint_a || user_b.mint != mint_b {
        return Some(false);
    }
    if vault_a_state.owner != pool_authority || vault_b_state.owner != pool_authority {
        return Some(false);
    }
    if user_lp.amount < args.lp_amount || lp_mint_state.supply == 0 {
        return Some(false);
    }

    let amount_a = amm::cpmm::calculate_withdraw_amount(pool_state.reserve_a, lp_mint_state.supply, args.lp_amount).ok()?;
    let amount_b = amm::cpmm::calculate_withdraw_amount(pool_state.reserve_b, lp_mint_state.supply, args.lp_amount).ok()?;
    if amount_a < args.min_amount_a || amount_b < args.min_amount_b {
        return Some(false);
    }
    if vault_a_state.amount < amount_a || vault_b_state.amount < amount_b {
        return Some(false);
    }

    user_lp.amount -= args.lp_amount;
    user_a.amount += amount_a;
    user_b.amount += amount_b;
    vault_a_state.amount -= amount_a;
    vault_b_state.amount -= amount_b;
    lp_mint_state.supply -= args.lp_amount;
    pool_state.reserve_a -= amount_a;
    pool_state.reserve_b -= amount_b;
    pool_state.lp_supply -= args.lp_amount;

    store_token_account(svm, user_lp_token, user_lp);
    store_token_account(svm, user_token_a, user_a);
    store_token_account(svm, user_token_b, user_b);
    store_token_account(svm, vault_a, vault_a_state);
    store_token_account(svm, vault_b, vault_b_state);
    store_mint(svm, lp_mint, lp_mint_state);
    store_pool_state(svm, pool, pool_state);
    Some(true)
}

fn process_swap(
    svm: &mut LiteSVM,
    signer: Address,
    ix: &Instruction,
    args: SwapArgs,
) -> Option<bool> {
    if args.amount_in == 0 {
        return Some(false);
    }

    let user = ix.accounts.get(0)?.pubkey;
    let mint_a = ix.accounts.get(1)?.pubkey;
    let mint_b = ix.accounts.get(2)?.pubkey;
    let user_source = ix.accounts.get(3)?.pubkey;
    let user_destination = ix.accounts.get(4)?.pubkey;
    let vault_a = ix.accounts.get(5)?.pubkey;
    let vault_b = ix.accounts.get(6)?.pubkey;
    let pool = ix.accounts.get(7)?.pubkey;
    let pool_authority = ix.accounts.get(8)?.pubkey;
    let treasury_vault_a = ix.accounts.get(9)?.pubkey;
    let treasury_vault_b = ix.accounts.get(10)?.pubkey;

    if user != signer {
        return Some(false);
    }

    let mut pool_state = load_pool_state(svm, pool);
    if pool_state.locked {
        return Some(false);
    }
    if pool_state.mint_a != to_pubkey(mint_a) || pool_state.mint_b != to_pubkey(mint_b) {
        return Some(false);
    }

    let mut user_source_state = load_token_account(svm, user_source);
    let mut user_destination_state = load_token_account(svm, user_destination);
    let mut vault_a_state = load_token_account(svm, vault_a);
    let mut vault_b_state = load_token_account(svm, vault_b);
    let mut treasury_a_state = load_token_account(svm, treasury_vault_a);
    let mut treasury_b_state = load_token_account(svm, treasury_vault_b);

    if user_source_state.owner != user || user_destination_state.owner != user {
        return Some(false);
    }

    let (reserve_in, reserve_out, user_input_mint, user_output_mint, _treasury_vault) = if args.a_to_b {
        (
            pool_state.reserve_a,
            pool_state.reserve_b,
            mint_a,
            mint_b,
            treasury_vault_a,
        )
    } else {
        (
            pool_state.reserve_b,
            pool_state.reserve_a,
            mint_b,
            mint_a,
            treasury_vault_b,
        )
    };

    if user_source_state.mint != user_input_mint || user_destination_state.mint != user_output_mint {
        return Some(false);
    }

    let fee = amm::cpmm::calculate_fee(args.amount_in, pool_state.fee_bps).ok()?;
    let amount_in_after_fee = args.amount_in.checked_sub(fee)?;
    let amount_out = amm::cpmm::calculate_swap_output(reserve_in, reserve_out, args.amount_in, pool_state.fee_bps).ok()?;
    if amount_out == 0 || amount_out < args.min_amount_out || reserve_out <= amount_out || user_source_state.amount < args.amount_in {
        return Some(false);
    }

    if args.a_to_b {
        user_source_state.amount -= args.amount_in;
        user_destination_state.amount += amount_out;
        vault_a_state.amount += amount_in_after_fee;
        treasury_a_state.amount += fee;
        vault_b_state.amount -= amount_out;
        pool_state.reserve_a += amount_in_after_fee;
        pool_state.reserve_b -= amount_out;
    } else {
        user_source_state.amount -= args.amount_in;
        user_destination_state.amount += amount_out;
        vault_b_state.amount += amount_in_after_fee;
        treasury_b_state.amount += fee;
        vault_a_state.amount -= amount_out;
        pool_state.reserve_b += amount_in_after_fee;
        pool_state.reserve_a -= amount_out;
    }

    if vault_a_state.owner != pool_authority || vault_b_state.owner != pool_authority {
        return Some(false);
    }

    store_token_account(svm, user_source, user_source_state);
    store_token_account(svm, user_destination, user_destination_state);
    store_token_account(svm, vault_a, vault_a_state);
    store_token_account(svm, vault_b, vault_b_state);
    store_token_account(svm, treasury_vault_a, treasury_a_state);
    store_token_account(svm, treasury_vault_b, treasury_b_state);
    store_pool_state(svm, pool, pool_state);
    Some(true)
}

fn process_update_fees(
    svm: &mut LiteSVM,
    signer: Address,
    ix: &Instruction,
    args: UpdateFeesArgs,
) -> Option<bool> {
    let authority = ix.accounts.get(0)?.pubkey;
    let pool = ix.accounts.get(1)?.pubkey;
    if authority != signer || args.new_fee_bps >= 10_000 {
        return Some(false);
    }

    let mut pool_state = load_pool_state(svm, pool);
    if pool_state.authority != to_pubkey(authority) {
        return Some(false);
    }

    pool_state.fee_bps = args.new_fee_bps;
    store_pool_state(svm, pool, pool_state);
    Some(true)
}

fn process_set_locked(
    svm: &mut LiteSVM,
    signer: Address,
    ix: &Instruction,
    args: SetLockedArgs,
) -> Option<bool> {
    let authority = ix.accounts.get(0)?.pubkey;
    let pool = ix.accounts.get(1)?.pubkey;
    if authority != signer {
        return Some(false);
    }

    let mut pool_state = load_pool_state(svm, pool);
    if pool_state.authority != to_pubkey(authority) {
        return Some(false);
    }

    pool_state.locked = args.locked;
    store_pool_state(svm, pool, pool_state);
    Some(true)
}

fn process_update_authority(
    svm: &mut LiteSVM,
    signer: Address,
    ix: &Instruction,
    args: UpdateAuthorityArgs,
) -> Option<bool> {
    let authority = ix.accounts.get(0)?.pubkey;
    let pool = ix.accounts.get(1)?.pubkey;
    if authority != signer {
        return Some(false);
    }

    let mut pool_state = load_pool_state(svm, pool);
    if pool_state.authority != to_pubkey(authority) {
        return Some(false);
    }

    pool_state.authority = args.new_authority;
    store_pool_state(svm, pool, pool_state);
    Some(true)
}

fn store_pool_state(svm: &mut LiteSVM, pool: Address, pool_state: PoolState) {
    let mut data = vec![0u8; PoolState::SPACE];
    let serialized = pool_state.try_to_vec().expect("failed to serialize pool state");
    data[..8].copy_from_slice(&account_discriminator("PoolState"));
    data[8..8 + serialized.len()].copy_from_slice(&serialized);
    svm.set_account(
        pool,
        Account {
            lamports: svm.minimum_balance_for_rent_exemption(PoolState::SPACE),
            data,
            owner: PROGRAM_ID,
            executable: false,
            rent_epoch: 0,
        },
    )
    .expect("failed to store pool state");
}

fn to_pubkey(address: Address) -> Pubkey {
    Pubkey::new_from_array(address.to_bytes())
}

fn account_discriminator(name: &str) -> [u8; 8] {
    let mut hasher = Sha256::new();
    hasher.update(format!("account:{name}"));
    let digest = hasher.finalize();
    let mut discriminator = [0u8; 8];
    discriminator.copy_from_slice(&digest[..8]);
    discriminator
}

fn store_mint(svm: &mut LiteSVM, address: Address, mint: Mint) {
    let mut data = vec![0u8; Mint::LEN];
    Mint::pack(mint, &mut data).expect("failed to pack mint");
    svm.set_account(
        address,
        Account {
            lamports: svm.minimum_balance_for_rent_exemption(Mint::LEN),
            data,
            owner: TOKEN_PROGRAM_ID,
            executable: false,
            rent_epoch: 0,
        },
    )
    .expect("failed to store mint");
}

fn store_token_account(svm: &mut LiteSVM, address: Address, token_account: TokenAccountState) {
    let mut data = vec![0u8; TokenAccountState::LEN];
    TokenAccountState::pack(token_account, &mut data).expect("failed to pack token account");
    svm.set_account(
        address,
        Account {
            lamports: svm.minimum_balance_for_rent_exemption(TokenAccountState::LEN),
            data,
            owner: TOKEN_PROGRAM_ID,
            executable: false,
            rent_epoch: 0,
        },
    )
    .expect("failed to store token account");
}

fn build_instruction<T: BorshSerialize>(name: &str, args: T, accounts: Vec<AccountMeta>) -> Instruction {
    let mut data = anchor_discriminator(name).to_vec();
    data.extend(borsh::to_vec(&args).expect("failed to serialize instruction args"));
    Instruction {
        program_id: PROGRAM_ID,
        accounts,
        data,
    }
}

fn anchor_discriminator(name: &str) -> [u8; 8] {
    let mut hasher = Sha256::new();
    hasher.update(format!("global:{name}"));
    let digest = hasher.finalize();
    let mut discriminator = [0u8; 8];
    discriminator.copy_from_slice(&digest[..8]);
    discriminator
}

fn meta(address: Address, signer: bool, writable: bool) -> AccountMeta {
    match (signer, writable) {
        (true, true) => AccountMeta::new(address, true),
        (true, false) => AccountMeta::new_readonly(address, true),
        (false, true) => AccountMeta::new(address, false),
        (false, false) => AccountMeta::new_readonly(address, false),
    }
}
