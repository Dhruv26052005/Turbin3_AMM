# Turbin3 AMM

Compact, production-oriented README for the Turbin3 automated market maker.

## Overview

Turbin3 AMM is a modular Rust + Anchor implementation of a constant-product AMM for Solana. It supports pool lifecycle operations, swaps with fee routing to a treasury, admin controls, and a focused CPMM math library. Tests run against an in-process LiteSVM simulator.

## Key Features

- Pool initialization, deposit, withdraw, and token swap flows.
- Configurable fee updates and treasury fee collection.
- Admin controls: pool locking and authority updates.
- CPMM math library with defensive arithmetic and edge-case handling.
- Rust unit and integration tests exercising normal and edge-case scenarios.

## Architecture (modular)

- `programs/amm`: Anchor program, instruction handlers, account types.
- `programs/amm/src/cpmm.rs`: isolated CPMM math and rounding logic.
- `programs/amm/src/instructions`: per-instruction modules (init, deposit, swap, withdraw, admin).
- `tests/`: host-side integration/unit tests against LiteSVM.

This separation keeps math, state, and instruction logic small and testable.

## Project Tree

```
programs/amm/
  src/
    cpmm.rs
    lib.rs
    state.rs
    ix_accounts.rs
    utils.rs
    instructions/
      initialize_pool.rs
      deposit_liquidity.rs
      swap.rs
      withdraw_liquidity.rs
      update_fees.rs
      set_locked.rs
      update_authority.rs
tests/
  init_tests.rs
  deposit_tests.rs
  swap_tests.rs
  withdraw_tests.rs
  admin_tests.rs
``` 

## Setup (quick)

Install prerequisites and fetch deps:

```bash
# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"

# Anchor CLI (example)
cargo install --git https://github.com/coral-xyz/anchor --tag v0.24.2 anchor-cli --locked

git clone https://github.com/Dhruv26052005/Turbin3_AMM.git
cd Turbin3_AMM
cargo fetch
```

Notes: tests use LiteSVM; building BPF is not required to run them.

## Run Tests

```bash
# Full test suite (prints logs)
cargo test -- --nocapture --test-threads=1

# Run a single test file
cargo test --test swap_tests -- --nocapture
```

## Test Coverage

All tests are passing locally and provide broad coverage across unit, instruction-level, integration, admin, and edge-case scenarios. Tests emphasize invariant preservation, admin/security controls, and robust failure-path validation.

- CPMM unit validation: arithmetic, rounding, underflow/overflow protections.
- Instruction & access checks: authority validation, account constraints, and error paths.
- Integration lifecycle: end-to-end flows ensuring state transitions preserve CPMM invariants.
- Admin & treasury: fee updates, unauthorized-rejection cases, locking behavior, and treasury routing.
- Edge cases: zero/insufficient balances, slippage rejection, and near-zero reserve handling.

Passing tests (high level):

- Admin Tests: `invalid_authority_update_rejected`, `locked_pool_blocks_deposit_and_swap_but_allows_withdrawal`, `successful_authority_update`, `successful_fee_update`, `unauthorized_fee_update_rejected`.
- Deposit Tests: `insufficient_balance_deposit_rejected`, `successful_liquidity_deposit`, `zero_amount_deposit_rejected`.
- Initialization Tests: `successful_pool_initialization`.
- Integration Tests: `lifecycle_preserves_invariants`.
- Swap Tests: `slippage_swap_rejected`, `successful_swap`.
- Withdraw Tests: `invalid_authority_withdraw_rejected`, `slippage_withdrawal_rejected`, `successful_withdrawal`.

How to reproduce:

```bash
cargo test -- --nocapture --test-threads=1
```

See the `tests/` directory for individual test implementations and precise assertions on token balances, LP accounting, reserves, and treasury accrual.

## Security & Admin Controls

- Authority-guarded admin instructions for fee & authority management.
- Treasury vault for protocol fee accrual and accounting.
- Pool `locked` flag to disable user flows during maintenance/emergencies.
- Anchor validations and test-driven checks for arithmetic and state transitions.

## Screenshots

This is a program/test harness project (no GUI). Inspect behavior by running tests with `--nocapture`.

## Future Improvements

- CLI helpers and IDL publishing for frontend integration.
- Extended fee strategies and dynamic adjustments.
- Fuzzing/verification for CPMM invariants.

## Author

Dhruv Patel — https://github.com/Dhruv26052005

---

Updated: concise README covering features, architecture, setup, testing, and security.
