# Architecture

AEGIS is an independent Rust runtime for specialist engineering agents. It is not an agent-framework fork.

## Runtime boundaries

- **Domain:** typed tasks, roles, permits, states and evidence.
- **Authority kernel:** deterministic permission checks; no model calls.
- **Agent runtime:** provider-neutral model interface, specialist contracts, bounded loops and tool allowlists.
- **Tool gateway:** validates arguments and authorises each operation against a task-scoped permit.
- **Orchestration:** event-based task lifecycle and deterministic replay.
- **Execution:** isolated workspaces and constrained command execution.
- **Evidence and assurance:** immutable artifacts, independent reviews and release gates.
- **Crypto agility:** inventory, suite policy, compatibility analysis and migration plans.

## Non-negotiable rules

1. Model output is untrusted input, including tool names and arguments.
2. A role prompt is not an authority boundary.
3. No worker receives ambient repository or host authority.
4. Every operation is checked by the gateway against identity, task, repository, branch, capability and expiry.
5. Tool schemas, path scopes, resource limits and audit records are enforced outside the model.
6. Research, implementation and assurance identities remain separate.
7. A passing build is not evidence of cryptographic security.
8. Security-critical release approval remains human-authorised.

## Implementation boundary

The current agent runtime is a bounded orchestration loop, not a sandbox or production autonomous system. The model provider and tool gateway are interfaces. Production deployment still requires durable nonce and event journals, real permit signatures, path-scoped capabilities, provider adapters, isolated execution, secret handling, and independent security review. In-memory test doubles are not production controls.
