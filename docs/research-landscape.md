# Engineering Landscape

Reviewed 4 December 2026. These projects inform design; AEGIS does not fork or embed them.

| Existing work | Useful lesson | AEGIS decision |
|---|---|---|
| [SWE-agent](https://github.com/SWE-agent/SWE-agent) | A purpose-built agent-computer interface improves repository navigation, editing and test feedback. | Build a narrow, typed engineering interface for cryptographic workspaces. |
| [OpenHands](https://github.com/All-Hands-AI/OpenHands) | Separate agent services, workspaces, automation and user interface; isolate code execution. | Keep worker execution, orchestration, sandboxing and any future UI as separate services. |
| [Temporal](https://docs.temporal.io/durable-execution) | Durable event history supports recovery, retries and replay of long-running workflows. | Design an append-only journal and deterministic workflow replay in Rust; verify recovery semantics before claiming durability. |
| [NIST CSWP 39upd1](https://csrc.nist.gov/pubs/cswp/39/upd1/final) | Crypto agility requires inventory, governance, risk prioritisation and coordinated migration across systems. | Make cryptographic inventory and migration policy first-class domain models, not configuration-file conventions. |

## What AEGIS builds itself

- Agent identity, typed task contracts and capability permits.
- Durable workflow state, replay and human-interrupt semantics.
- Isolated worker and tool execution.
- Evidence provenance and independent assurance gates.
- Cryptographic asset inventory, suite lifecycle and migration analysis.
- QALABASH-specific research and engineering workflows.

## What AEGIS will not do

- Fork an existing agent framework or copy its runtime.
- Treat a role prompt as a security boundary.
- Treat model consensus as cryptographic assurance.
- Automatically promote candidate algorithms or constructions.
- Grant workers ambient shell, repository or release authority.

External systems may later be integrated as optional adapters, but the core runtime and policy model remain independently implemented.
