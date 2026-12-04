# QLB AEGIS

**A Rust-native agentic engineering system for QALABASH cryptography and PQC crypto-agility.**

AEGIS coordinates specialised research, implementation and independent assurance agents through durable workflows, scoped authority and verifiable evidence.

## Principles

- Built from scratch; model- and provider-independent.
- Research, implementation and assurance are separate roles.
- Every action is scoped, expiring and audited.
- No cryptographic change is accepted without independent evidence.
- Humans retain approval authority over security-critical releases.

## Status

Early foundation. Not production-ready. No agent has authority to deploy or approve cryptographic changes.

## Build

```sh
cargo fmt --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
