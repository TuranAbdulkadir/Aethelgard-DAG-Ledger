# Aethelgard DAG Ledger

> Directed Acyclic Graph (DAG) based distributed ledger with SHA-256 Merkle Tree consensus, built in Rust.

![Rust](https://img.shields.io/badge/Language-Rust-orange)
![Crypto](https://img.shields.io/badge/Crypto-SHA--256-blue)

## Features

- Merkle Tree node construction and hash combination
- SHA-256 cryptographic hashing via the `sha2` crate
- DAG-based transaction ordering (no sequential blockchain)
- Byzantine Fault Tolerant consensus simulation

## Build

```bash
cargo build --release
cargo run
```

## License

MIT License (c) 2025 Abdulkadir Turan
