# CLAUDE.md — QLB AEGIS

Working rules for Claude in this repository. Owner: Kiprop arap Yego (Tilil Engineering Group). Read `docs/aegis-charter.md` first: it is the authoritative statement of what AEGIS is and overrides every other document. Then `README.md` and `docs/architecture.md`; the non-negotiable rules in `docs/architecture.md` override anything here.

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

## Work plan (spec first)

**Do not add crates until the specifications are settled.** The owner has set the architecture in `docs/aegis-charter.md`. The plan is: write AEGIS-001 to AEGIS-009 one at a time (table in the charter, section 7), then map every existing crate against them (keep, redesign or remove), then implement, one crate at a time under the rules above.

Existing code is an implementation to audit, not the authority. `aegis-journal` (branch `claude/aegis-journal`) is complete and tested but its fit is provisional until AEGIS-004 and AEGIS-008 define what must be stored. The earlier crate queue (gateway, provider, specialists, orchestrator, permits, evidence, sandbox, crypto-agility) is withdrawn; those crates return only as the specifications require.

Specification status: AEGIS-001 drafted (`docs/specs/`). Next: AEGIS-002. Reading A (organisation on a reusable runtime) is adopted as the working decision.

## Domain reminders

- TR-006: the current QALABASH commitment construction lets the committed amount be recovered. It is a blocking finding; AEGIS must never let higher-level privacy claims conceal it.
- No agent approves its own cryptographic work. Research, implementation and assurance identities stay separate. Release approval stays human.
