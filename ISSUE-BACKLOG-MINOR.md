# YieldLens-contract — Minor Issues Backlog (9 Issues)

Sized strictly as **100 pts (Trivial / Good First Issue)** in Drips Wave criteria.

---

## #1: Add docstrings explaining fixed-point APY calculation precision math in apy_aggregator

- **Labels**: `complexity:trivial, contract, documentation, good first issue`

- **Complexity**: `100 pts` (Trivial)


### Summary
Add comprehensive docstrings explaining basis point scaling (`BPS_FACTOR = 10_000`) and precision rounding in `apy_aggregator/src/lib.rs`.

### Requirements
- Document formulas used for daily compounding and annualized yields.
- Explain precision guardrails against integer underflow and overflow.
- Verify `cargo doc --no-deps` generates clean documentation without warnings.

---

## #2: Add build status, Soroban SDK version, and Rust edition badges to README.md

- **Labels**: `complexity:trivial, contract, documentation`

- **Complexity**: `100 pts` (Trivial)


### Summary
Enhance the contract repository README with status badges for Soroban SDK version, build status, and licensing.

### Requirements
- Add Shields.io badges for Rust edition 2021, Soroban SDK v22, and MIT license.
- Ensure all badge links point to valid GitHub Actions runs and repository resources.
- Verify markdown formatting renders cleanly on GitHub.

---

## #3: Add unit test validating zero-reserve pool APY calculation returns zero without panic

- **Labels**: `complexity:trivial, contract, testing, good first issue`

- **Complexity**: `100 pts` (Trivial)


### Summary
Validate that pools with zero active reserves or zero swap volume return an APY of 0 without raising division by zero panics.

### Requirements
- Add test case in `tests/apy_tests.rs` invoking `calculate_average_apy` with `(0, 0)` reserves.
- Assert function gracefully returns `0` bps.
- Verify full test suite passes with `cargo test`.

---

## #4: Add unit test verifying rejection of position queries for non-existent pool addresses

- **Labels**: `complexity:trivial, contract, testing`

- **Complexity**: `100 pts` (Trivial)


### Summary
Ensure `position_tracker` gracefully handles lookups for unregistered pool addresses.

### Requirements
- Add unit test invoking `get_position` with an unregistered pool Address.
- Assert contract returns `None` or expected `Error::PoolNotFound`.
- Verify test determinism in CI environment.

---

## #5: Extract pool state storage keys into dedicated enum with docstrings in types.rs

- **Labels**: `complexity:trivial, contract, code-hygiene`

- **Complexity**: `100 pts` (Trivial)


### Summary
Extract storage key symbols across `pool_state` into a well-documented enum to avoid string typo bugs.

### Requirements
- Define `pub enum DataKey { PoolInfo(Address), Snapshot(Address, u64), Config }` in `types.rs`.
- Replace inline Symbol keys with strongly-typed `DataKey` enum instances.
- Ensure all unit tests pass cleanly.

---

## #6: Document custom contract error codes with remediation hints in errors.rs

- **Labels**: `complexity:trivial, contract, documentation, good first issue`

- **Complexity**: `100 pts` (Trivial)


### Summary
Improve Soroban client debugging by annotating error enum variants with human-readable error descriptions.

### Requirements
- Document `InvalidFeeTier`, `PoolNotFound`, `StorageLimitExceeded`, and `Unauthorized`.
- Include recommended remediation steps in docstrings for SDK integrators.
- Verify error codes match protocol documentation.

---

## #7: Add cargo fmt --check and cargo clippy automated validation script

- **Labels**: `complexity:trivial, contract, ci, tooling`

- **Complexity**: `100 pts` (Trivial)


### Summary
Provide a one-command linting script that runs `cargo fmt --check` and `cargo clippy` across all workspace crates.

### Requirements
- Create `scripts/check_lint.sh` executable.
- Add target to root `Makefile`.
- Confirm script exits with code 0 on current codebase.

---

## #8: Add gas benchmark comparison markdown table for single vs batch reserve queries

- **Labels**: `complexity:trivial, contract, documentation`

- **Complexity**: `100 pts` (Trivial)


### Summary
Record CPU instructions and memory footprints comparing individual RPC queries vs batch reserve queries.

### Requirements
- Run budget measurements for 1, 5, and 10 pool queries in `BENCHMARKS.md`.
- Present savings percentage in clean tabular format.
- Include instructions on how to rerun benchmarks using Soroban test budget.

---

## #9: Add contract deployment parameter checklist and network addresses table to README

- **Labels**: `complexity:trivial, contract, documentation`

- **Complexity**: `100 pts` (Trivial)


### Summary
Provide clear deployment documentation for Testnet and Mainnet contracts in `README.md`.

### Requirements
- Add table for contract IDs: `pool_state`, `apy_aggregator`, `position_tracker`.
- Document required initialization arguments (`admin`, `base_asset`).
- Include `stellar contract deploy` CLI command examples.

---
