# Agentic Architecture

> **Superseded in framing by `docs/aegis-charter.md`.** This draft is runtime-centric. It is kept as input to AEGIS-003 (specialists), AEGIS-005 (authority) and AEGIS-006 (tools); its control-plane/agent-plane split, gateway rules and trust boundaries may carry over, but its crate map and build order are void. It lacks the domain model, execution kernel and crypto-dependency graph the charter requires.

Status: **draft v0.1, superseded in part**, 4 December 2026. This document specifies how AEGIS agents are organised and how they run. It extends `docs/architecture.md`; the non-negotiable rules there still govern. "Exists" means implemented in this repo today; everything else is specified, not built.

## 1. What AEGIS is

AEGIS is an agentic AI system for QALABASH research and engineering. Specialist agents, each backed by a language model, pursue **engineering objectives** through bounded runs: they read, reason, call tools and produce **evidence**. Everything that is not model reasoning is deterministic Rust that bounds, records and checks the agents.

Two halves, kept strictly apart:

| Half | Contains | Trusted? |
|---|---|---|
| **Control plane** | Orchestrator, permit authority, authority kernel, tool gateway, workflow engine, journal, evidence gates | Deterministic code; the trust base |
| **Agent plane** | Specialist agents and their model providers | Untrusted: every output is data, never authority |

Design rule: *an agent can propose; only the control plane can act.*

## 2. Layered view

```
                  Human authority (objectives, policy, release approval)
                                      │
 ┌────────────────────────────────────▼───────────────────────────────────┐
 │ CONTROL PLANE                                                          │
 │  Orchestrator ─► Permit Authority ─► Authority Kernel ─► Tool Gateway  │
 │       │                                   │                   │        │
 │       └────────► Workflow Engine ◄────────┴──── Journal ◄─────┘        │
 │                       │                                                │
 │                Evidence & Assurance Gates ─► Crypto Agility Registry   │
 └───────────────────────┬────────────────────────────────────────────────┘
        contract + permit │  ▲ tool calls (untrusted), final output
 ┌───────────────────────▼──┴─────────────────────────────────────────────┐
 │ AGENT PLANE:  run_agent(provider, gateway, contract, limits)           │
 │  Research agents │ Engineering agents │ Assurance agents               │
 └───────────────────────┬────────────────────────────────────────────────┘
                         │ only via gateway
 ┌───────────────────────▼────────────────────────────────────────────────┐
 │ EXECUTION PLANE:  sandboxed workspaces, repo branches, analysis tools  │
 └────────────────────────────────────────────────────────────────────────┘
```

## 3. Components

### 3.1 Objectives (the unit of purpose)

An **engineering objective** is a durable record: required properties, prohibited regressions, dependencies, permitted crates/paths, evidence requirements and an acceptance policy. Agents never mark an objective complete; the gate does when the policy is satisfied. Objectives are authored or approved by a human; an agent may *propose* new ones.

Not built. Needs a type in a new `aegis-objective` module (see §9) and workflow events `ObjectiveOpened`, `ObjectiveSatisfied`.

### 3.2 Orchestrator

**Decision (recommended): the orchestrator is deterministic Rust, not an agent.** It owns scheduling, dependency order, assignment, retries and budgets. Planning (decomposing an objective into tasks) is done by a **planner agent** whose output is a *proposal*: a typed task graph the orchestrator validates against the objective's permitted scope before creating any task. A model never creates tasks, issues permits or changes state directly.

Why: the orchestrator is the most privileged non-human component. Making it a model would put the trust base in the untrusted half.

Open question O1: confirm this, or choose a model-driven director with a deterministic validator in front.

Gap found: `AgentRole` has no director or planner role. Add `Planner` (proposal-only, no write capabilities) when `aegis-specialists` lands.

### 3.3 Specialist agents

An agent is exactly: an `AgentContract` + a `ModelProvider` + `RunLimits` + a permit. **Exists** (`aegis-agent`). Roles (`AgentRole`, exists): twelve. Classes and authority:

| Class | Roles | May do | May never do |
|---|---|---|---|
| Research | CryptographyResearch, PqcCryptanalysis, ZeroKnowledge, ProtocolArchitecture, FormalVerification, CryptoAgility | Read, run analysis, submit evidence, propose constructions | Change production code or any registry |
| Engineering | RustEngineering, LedgerEngineering, ConsensusEngineering, WalletSecurity | Write assigned branch and paths, run tests, submit evidence | Approve gates, edit the suite registry, review own work |
| Assurance | AdversarialVerification, Assurance | Read, attack in isolation, reject, block gates | Write feature code |

v0.1 activates seven: Planner, CryptographyResearch, PqcCryptanalysis, ZeroKnowledge, RustEngineering, AdversarialVerification, Assurance. The other roles stay defined but inactive until their programme starts.

Each role is a versioned **specialist spec** (not just a prompt): objective template, system framing, allowed tools, capabilities it may be granted, required evidence kinds, acceptance-criteria template, default limits and preferred model class. Prompt text is configuration inside the spec and carries no authority.

### 3.4 Model providers

`ModelProvider` (exists) is the only model boundary. Adapters own credentials, network, retries and rate limits, and must never put secrets in `ProviderError`. Requirements:

- Provider-neutral; no vendor agent framework in the core.
- Every run records provider, model identifier and version for provenance.
- Model class is chosen per role (maths reasoning, Rust, adversarial). Assurance must use a **different model and identity** from the work it reviews where more than one is configured.
- A deterministic scripted provider exists for tests and for replaying recorded runs.

### 3.5 Tool gateway

`ToolGateway` (trait exists, implementation does not). The gateway is the only path from an agent to the world. For every call it:

1. Authenticates the agent identity (supplied by the worker host, not the model).
2. Checks the tool is in the contract's allowlist.
3. Looks up the tool's required `Capability` and path/repo/branch scope.
4. Obtains the task-scoped permit and calls `AuthorityKernel::authorize` (signature, expiry, agent, task, repo, branch, capability, nonce).
5. Validates arguments against the tool's schema.
6. Journals the *intent* before executing, and the *result* after.
7. Executes inside the sandbox with resource limits and returns output as untrusted data.

Gap found: `ToolGateway::execute(agent_id, task_id, call)` carries no permit. Either the gateway holds a permit store keyed by (agent, task), or the trait takes a permit reference. Recommendation: gateway holds permits issued for the run; the trait stays unchanged. Open question O2.

Gap found: any `ToolError` currently aborts the whole run. Specify: *authorisation* failures abort (they signal a misbehaving agent and are journaled as findings); *tool-execution* failures are returned to the model as tool results so it can recover, still counted against the budget.

Tool catalogue (initial), mapped to existing `Capability` values:

| Tool | Capability | Notes |
|---|---|---|
| `repo.read` | ReadRepository | Path-scoped |
| `repo.search` | ReadRepository | Read-only |
| `repo.write_file` | WriteBranch | Assigned branch and paths only |
| `repo.diff` | ReadRepository | |
| `test.run` | ExecuteTests | Approved commands only, in sandbox |
| `analysis.run` | RunAnalysis | Sage, SMT, fuzz, lattice estimators; sandbox only |
| `kb.query` / `kb.propose` | ReadRepository / SubmitEvidence | Research knowledge base |
| `evidence.submit` | SubmitEvidence | Produces an `EvidenceRecord` |
| `review.submit` | SubmitEvidence | Assurance only; reviewer ≠ producer enforced |
| `gate.approve` | ApproveGate | Assurance role only |
| `release.publish` | ReleaseArtifact | **Never granted to an agent**; human-executed |

### 3.6 Permit authority

A separate component holds the signing key and mints permits: short-lived, scoped to one task, one repository and branch, an explicit capability set, with a unique nonce. It issues only what the objective's permitted scope and the role's allowed capabilities both allow. Neither the orchestrator model nor any agent can widen a permit. Permit issuance and every denial are journaled. The kernel (exists) verifies; the authority (not built, `aegis-permits`) signs.

### 3.7 Workflow engine and journal

**Exists:** `WorkflowEngine`, event replay, task states, and (on branch `claude/aegis-journal`) a durable hash-chained `DurableEventStore` and `DurableNonceStore`. The journal is the system's memory: tasks, assignments, state changes, evidence and, once the gateway lands, tool intents and results. Anything not in the journal did not happen.

Specified additions: events for objectives, permit issuance/denial, tool intent/result, run start/finish (with model identity), review verdicts and gate decisions.

### 3.8 Evidence and assurance gates

Evidence kinds exist (`EvidenceKind`). Gate rules to implement in `aegis-evidence`:

1. A task reaches `Accepted` only when its objective's acceptance policy is satisfied by recorded evidence.
2. At least one `IndependentReview` whose producer differs from the work's producer and from the implementing role.
3. A passing build is never sufficient for cryptographic claims; required evidence kinds are per property (e.g. an `AttackReport` and a `FormalResult` for a hiding claim).
4. Disagreement between specialists is not resolved by votes. It is reduced to a counterexample, proof obligation or documented residual risk, and Assurance blocks until resolved or a human accepts the risk.
5. Security-critical objectives and any release require human approval recorded in the journal.

Blocking findings (for example TR-006) are first-class: while open, they prevent dependent privacy or release claims from being accepted.

### 3.9 Research knowledge base

Typed records, not a document vector store: claim, construction, assumption, parameters, attack model, source and version, reproducibility status, implementation references, confidence. Every record carries a **trust tier**: standardised, peer-reviewed, preprint, experimental, agent-hypothesis, reproduced-attack, unverified. Agent-written records enter as `agent-hypothesis` and cannot self-promote. Not built.

### 3.10 Crypto-agility registry

Candidate → Approved → Active suite registry with downgrade resistance and migration lifecycle, fed by `aegis-crypto-inventory` (exists). Promotion requires gate approval and human sign-off; agents may only add candidates. Not built (`aegis-crypto-agility`).

## 4. Agent run lifecycle

1. **Open:** human or approved plan opens an objective; orchestrator validates the task graph and appends `TaskCreated`, then `Ready` when dependencies are satisfied.
2. **Assign:** orchestrator picks a specialist spec and provider, builds the `AgentContract` and `RunLimits`, records `AgentAssigned`.
3. **Authorise:** permit authority mints a scoped permit; `Running` is recorded.
4. **Run:** `run_agent` loops model ↔ gateway within turn and tool budgets. All tool traffic is journaled.
5. **Capture:** the transcript and outputs are stored as artifacts; digests become `EvidenceRecord`s via `evidence.submit`. Unreviewed model prose is a note, not proof.
6. **Review:** task moves to `AwaitingReview`; the orchestrator assigns an Assurance or Adversarial agent with a different identity (and model where possible) and a fresh, narrower permit.
7. **Gate:** deterministic evidence gate evaluates the acceptance policy: `Accepted`, `Rejected` (back to `Ready` with findings), or `Blocked`.
8. **Human gate:** required for security-critical objectives; the release path is human-only.

Failure handling: budget exhaustion, provider failure and authorisation denial each end the run with a journaled reason; the orchestrator decides retry (bounded) or `Blocked`. Crash recovery is replay from the journal, never from agent memory. Runs are idempotent at the task level: a run in flight at crash time is marked abandoned and rescheduled, and its partial sandbox is discarded.

## 5. Trust boundaries

| Boundary | Crossing rule |
|---|---|
| Model → gateway | Tool name, arguments and call IDs are untrusted; allowlist, schema and permit checks |
| Tool output → model | Output is data; never interpreted as instructions or permissions |
| Agent → agent | No direct channel. Communication only through journaled evidence and task state |
| Agent → repository | Only via gateway on a scoped branch; no ambient shell or credentials |
| Agent → human | Findings and proposals; humans hold policy, risk acceptance and release |
| Control plane keys | Held by the permit authority and release process; never present in agent-plane processes |

Prompt-injection stance: content read by an agent (repo files, papers, tool output) cannot grant it authority because authority lives only in permits, and permits are minted outside the agent plane.

## 6. Observability and cost control

- Every run records turns, tool calls, token and wall-clock budgets, provider, model, and outcome.
- Global and per-objective spend ceilings enforced by the orchestrator; exceeding one blocks scheduling, not just a single run.
- A read-only operator view over the journal (task board, open blocking findings, evidence per objective, pending human approvals). Not a control surface.

## 7. Crate map and dependency rules

Existing: `aegis-types`, `aegis-kernel`, `aegis-workflow`, `aegis-agent`, `aegis-crypto-inventory`; branch `claude/aegis-journal`: `aegis-journal`.

Planned, in build order:

| Crate | Role | May depend on |
|---|---|---|
| `aegis-gateway` | Tool gateway implementation, tool schemas, journaling of tool traffic | types, kernel, workflow, agent |
| `aegis-provider` | Model adapters and scripted test provider | agent |
| `aegis-specialists` | Versioned specialist specs for the roles; builds `AgentContract`s | types, agent |
| `aegis-orchestrator` | Scheduling, plan validation, assignment, run supervision, retries | types, workflow, agent, specialists, gateway |
| `aegis-permits` | Permit minting and `PermitVerifier` | types, kernel |
| `aegis-evidence` | Acceptance policies, independence rules, blocking findings | types, workflow |
| `aegis-sandbox` | Isolated workspaces, constrained execution | types |
| `aegis-crypto-agility` | Suite registry and migration lifecycle | types, crypto-inventory, evidence |

Rules: `aegis-types` depends on nothing in the workspace; the agent plane crates (`aegis-agent`, `aegis-provider`, `aegis-specialists`) never depend on key-holding crates (`aegis-permits` signing side); no crate except `aegis-orchestrator` composes the others into a running system; a binary crate (`aegis-node`, later) wires configuration, journal paths and providers.

## 8. First end-to-end slice

Prove the architecture with the smallest real loop before widening it: **TR-006 reproduction.**

1. A human opens the objective "reproduce and document the TR-006 commitment recovery".
2. A PqcCryptanalysis agent, read-only plus `analysis.run`, produces an `AttackReport` with a reproducible script digest.
3. An independent AdversarialVerification agent re-runs it from the recorded artifact and submits an `IndependentReview`.
4. The evidence gate marks the finding confirmed; a blocking finding is opened against the current commitment.

Needs: gateway, a real provider adapter, the PqcCryptanalysis and AdversarialVerification specs, a minimal orchestrator and the evidence gate. Everything else can stay stubbed behind the traits that already exist.

## 9. Build order

1. `aegis-gateway` (agents can act, safely and recorded)
2. `aegis-provider` (agents can think; scripted provider first, then one real adapter)
3. `aegis-specialists` (the real roles, starting with the two used in §8)
4. `aegis-orchestrator` (supervised runs, plan validation)
5. `aegis-evidence` (gates, independence, blocking findings)
6. `aegis-permits`, `aegis-sandbox` (replace test doubles with production controls)
7. `aegis-crypto-agility`, knowledge base, remaining specialists

Until step 6, permits and sandboxing are test doubles and the system must be described as a development harness, not a controlled environment.

## 10. Open decisions for the owner

- **O1:** Orchestrator is deterministic code with a proposal-only planner agent (recommended), or model-driven with a validator?
- **O2:** Gateway holds permits per (agent, task) (recommended) or the trait takes a permit?
- **O3:** Which model provider(s) first, and may Assurance and the work it reviews be forced onto different providers?
- **O4:** Where do permit-signing and journal-anchoring keys live (HSM, separate host, human-held)?
- **O5:** Is §8 the right first slice, or is another QALABASH objective more urgent?
- **O6:** Which human approvals are mandatory beyond release (e.g. any registry promotion, any change to commitment or proof statements)?
