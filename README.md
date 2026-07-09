# YieldLens — Contract

**Soroban smart contracts that provide on-chain data helpers for the YieldLens ecosystem.**

## The Problem

Yield tracking on Stellar requires reading data across Soroban WASM contracts and classic ledger entries. Without on-chain helper contracts, the backend must parse raw event emissions and perform complex computations off-chain — introducing latency, gas inefficiency, and potential desync. These contracts move critical data aggregation closer to the source.

## What This Project Does

- Provides on-chain utility methods for querying pool state
- Aggregates yield and reward data from supported protocols (Soroswap, Phoenix Hub, Aquarius)
- Emits standardized events that the YieldLens backend indexes

## Related Projects

| Project | Description |
|---------|-------------|
| [YieldLens-backend](../YieldLens-backend) | REST API & indexer |
| [YieldLens-frontend](../YieldLens-frontend) | React + TypeScript dashboard |

## Stack

- **Language:** Rust (Soroban SDK)
- **Blockchain:** Stellar / Soroban

## Development

### Prerequisites

- Rust (install via [rustup](https://rustup.rs/))
- `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`
- Soroban CLI (optional, for contract deployment)

### Build

```bash
make build
# or
cargo build --workspace
```

### Test

```bash
make test
# or
cargo test --workspace
```

### Build WASM

```bash
make build-wasm
# or
cargo build --workspace --release --target wasm32-unknown-unknown
```

### Project Structure

```
YieldLens-contract/
+-- Cargo.toml
+-- Makefile
+-- .github/workflows/ci.yml
+-- contracts/
    +-- pool_state/
    +-- apy_aggregator/
    +-- position_tracker/
```

## License

MIT

