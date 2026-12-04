# Architecture

AEGIS is an independent Rust runtime for specialised engineering agents. It is not an agent-framework fork.

## Runtime boundaries

- **Domain:** typed tasks, roles, permits, states and evidence.
- **Authority kernel:** deterministic permission checks; no model calls.
- **Orchestration:** durable workflows and scheduling.
- **Workers:** specialist reasoning and tool execution in isolated workspaces.
- **Evidence:** immutable, content-addressed research, test and review artifacts.
- **Assurance:** independent verification and release-gate decisions.
- **Crypto agility:** inventory, suite policy, compatibility analysis and migration plans.

## Non-negotiable rules

1. Model output is untrusted input.
2. No worker receives ambient repository or host authority.
3. A permit is scoped to a task, repository, branch, capability and expiry.
4. Permit signatures and nonce consumption must be verified by production implementations.
5. Research, implementation and assurance identities remain separate.
6. A passing build is not evidence of cryptographic security.
7. Security-critical release approval remains human-authorised.

## Initial implementation boundary

The first milestone implements shared domain types and a deterministic permit-policy interface. Durable storage, signature algorithms, model adapters, sandboxes and workflow replay are separate milestones; they must not be simulated with in-memory placeholders and described as production-ready.
