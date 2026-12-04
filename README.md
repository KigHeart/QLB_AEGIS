# QLB AEGIS

**A Rust-native agentic engineering system for QALABASH cryptography and PQC crypto-agility.**

AEGIS runs specialist research, implementation and independent assurance agents through bounded workflows, scoped authority and verifiable evidence.

## Principles

- Built from scratch; model- and provider-independent.
- Specialist roles have explicit objectives, acceptance criteria and tool allowlists.
- Model output is untrusted; every operation crosses a controlled tool gateway.
- Runs have finite turn and tool budgets.
- Security-critical changes require independent evidence and human release approval.

## Status

Early foundation: domain types, authority interfaces, workflow replay, a bounded agent runtime and a durable hash-chained event and nonce journal (`aegis-journal`, single-node file storage). Not production-ready. Production permit verification, model adapters, isolated execution, journal replication and head-hash anchoring are not yet implemented.

## Build

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```
