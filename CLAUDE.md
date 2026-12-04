# CLAUDE.md — QLB AEGIS

Working rules for Claude in this repository. Owner: Kiprop arap Yego (Tilil Engineering Group). Read `README.md`, `docs/architecture.md` and `docs/agentic-architecture.md` (the agent-system specification and open decisions) first; the non-negotiable rules in `docs/architecture.md` override anything here.

## What this repo is

AEGIS is an **agentic AI system**: specialist agents that actually run, reason through a model, call tools and produce evidence. Infrastructure crates exist to bound and record those agents, not to replace them; keep the queue weighted toward getting real agents running end to end. It is a Rust-native agentic engineering runtime for QALABASH cryptography and PQC crypto-agility: bounded specialist agents, scoped authority, durable evidence, independent assurance. It is built from scratch and provider-independent. It is **not** production-ready, and nothing here may claim otherwise.

## How to work here

1. **One crate at a time.** Finish a crate completely (builds, tested, documented, runnable on its own) before starting the next. A crate may only consider the crates it calls.
2. **Inspect before writing.** Read the existing crates and the traits you must implement. Another agent also works in this repo: `git fetch` and re-check `git log origin/main` and the crate list before starting, and never edit a crate you do not own for the current task. If a trait in another crate must change, stop and tell the owner.
3. **No placeholders.** Every file is properly named and has a reason to exist. Functions are specific. No `todo!()`, no stub modules, no fake implementations presented as real ones. Test doubles live under `#[cfg(test)]` and are labelled as such.
4. **One verified step at a time.** Do not run many agents in parallel. Use context sparingly.
5. **Push only when really necessary** — when a crate is complete and verified, or the owner asks. Do not push half-finished work. Commit messages are plain and specific.
6. **Honest claims.** A passing build is not cryptographic assurance. State exactly what a component does and does not guarantee, in the crate docs and in the final report.

## Build and verify

The repo pins Rust `1.100.1` in `rust-toolchain.toml`. If that toolchain cannot be downloaded (restricted sandbox), override it for the shell only and do not edit the pin:

```sh
export RUSTUP_TOOLCHAIN=stable
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

All three must pass before a crate is called done. CI runs the same commands. Adding a dependency means committing the updated `Cargo.lock` (CI uses `--locked`).

## Code standards

- `#![forbid(unsafe_code)]` in every crate; workspace lints warn on missing docs and clippy::all, and CI denies warnings.
- Every public item is documented. Error types are explicit enums; no `unwrap`/`expect` outside tests.
- Dependencies are few, well-known and justified in the crate's docs (e.g. `sha2` for hashing). Never hand-roll cryptographic primitives.
- Model output is untrusted. Authority is enforced outside the model; role prompts are not security boundaries.

## Work queue (update when a crate lands)

Status as of 4 December 2026. Existing: `aegis-types`, `aegis-kernel`, `aegis-workflow`, `aegis-agent`, `aegis-crypto-inventory`, `aegis-journal`. Next crate to start is the first `not started` row below, unless the owner says otherwise.

| Order | Crate | Purpose | Status |
|---|---|---|---|
| 1 | `aegis-journal` | Durable, hash-chained, crash-recoverable `EventStore` and `NonceStore` | done: single-node file journal, 38 tests; no replication, compaction or head anchoring |
| 2 | `aegis-gateway` | Tool gateway implementing `aegis_agent::ToolGateway`: schema-validated tool calls, each authorised by `AuthorityKernel` and journaled | not started |
| 3 | `aegis-provider` | Model adapters implementing `ModelProvider` (provider-neutral, untrusted output, retries, budgets) | not started |
| 4 | `aegis-specialists` | Concrete specialist agent contracts (role prompts, objectives, tool allowlists, acceptance criteria) for the twelve roles, v0.1 starting with seven | not started |
| 5 | `aegis-orchestrator` | Director that decomposes objectives into tasks, assigns specialists, runs them via `run_agent`, records evidence through the workflow | not started |
| 6 | `aegis-permits` | Real signed, scoped, expiring permits implementing `PermitVerifier` | not started |
| 7 | `aegis-evidence` | Evidence gates and independent-review acceptance policy | not started |
| 8 | `aegis-sandbox` | Isolated workspace and constrained command execution | not started |
| 9 | `aegis-crypto-agility` | Candidate/approved/active suite registry, downgrade resistance, migration lifecycle | not started |

## Domain reminders

- TR-006: the current QALABASH commitment construction lets the committed amount be recovered. It is a blocking finding; AEGIS must never let higher-level privacy claims conceal it.
- No agent approves its own cryptographic work. Research, implementation and assurance identities stay separate. Release approval stays human.
