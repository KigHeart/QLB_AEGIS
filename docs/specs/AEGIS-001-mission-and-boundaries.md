# AEGIS-001: Mission and System Boundaries

Status: **approved by owner**, 4 December 2026. Approval authorises AEGIS-002 to proceed; it does not certify implementation conformance. Governed by `docs/aegis-charter.md`. Establishes exactly what AEGIS is and is not. Later specifications (AEGIS-002 to -009) must not contradict it; if one needs to, this document is amended first.

Terms: MUST, MUST NOT and MAY are used in their RFC 2119 sense.

## 1. Mission

AEGIS manages the lifecycle of QALABASH's cryptographic assets, constructions, protocols and implementations, from research through design, build, attack and assurance to migration, using specialist agents inside a durable, verifiable and authority-controlled engineering process.

Governing reading (charter section 1): AEGIS is an autonomous cryptographic engineering **organisation**, implemented on a **reusable runtime**. The runtime is domain-neutral machinery (execution, authority, state, evidence). The organisation (roles, programmes, domain model, workflows) is configuration and content on top. Adopted as a working decision on 4 December 2026 on the owner's delegation; revisable by amending this document.

## 2. Responsibilities

AEGIS has five responsibilities. Each is measurable only by evidence recorded in the evidence ledger.

| # | Responsibility | Output AEGIS must be able to show |
|---|---|---|
| R1 | Research | Which constructions are usable, which are broken, and the evidence for each |
| R2 | Design | Precise specifications, security properties and implementation requirements for approved constructions |
| R3 | Build | Implementations (Rust first) that trace to approved specifications |
| R4 | Attack | Reproducible attempts to break assumptions, designs and implementations, with results |
| R5 | Assure | Independent verification that an implementation satisfies its specification, and that every readiness claim is supported by evidence |

A sixth, cross-cutting duty: **R6 Evolve**. AEGIS plans and tests migrations of cryptographic components as controlled changes to the whole system (charter section 3.2).

## 3. What AEGIS is not

- **Not a general-purpose coding agent.** Its competence and tooling are specific to cryptographic engineering for QALABASH.
- **Not an authority on cryptographic truth.** Agent agreement is not peer review. AEGIS prepares arguments, experiments, counterexamples and artefacts so that human cryptographers can decide faster; it does not replace them for high-consequence decisions.
- **Not an autonomous releaser.** It never publishes, deploys to production, handles real customer funds, or promotes an experimental construction to production on its own.
- **Not a key custodian for QALABASH.** It holds no user spending keys and no production validator keys.
- **Not a model vendor product.** Model providers are replaceable workers behind an interface; no part of AEGIS's authority, state or policy lives inside a provider.
- **Not a substitute for external audit.** Its assurance is internal; independent external audit remains required before any production decision.
- **Not a general research assistant.** Work outside the QALABASH cryptographic mission is out of scope unless the owner adds it by amending this document.

## 4. System boundary

**Inside AEGIS** (AEGIS is responsible for correctness, integrity and security of these):
- execution kernel, authority kernel, evidence ledger, mission planning;
- the cryptographic domain model and knowledge base;
- specialist agent definitions and their workflows;
- the engineering environment (workspaces, sandboxes, tool gateway);
- the crypto-agility and migration engine.

**Outside AEGIS** (AEGIS interacts with these but does not control or vouch for them):

| External party | Interface | AEGIS stance |
|---|---|---|
| QALABASH repository and release pipeline | Reads source; writes only to scoped branches via the tool gateway; opens pull requests | Source of work and destination of proposals; merging and releasing are human acts |
| Model providers | A provider-neutral request/response interface | Untrusted; outputs are data |
| Literature, standards, public code and web | Read-only retrieval into the knowledge base | Untrusted content; trust tier assigned on entry; may contain prompt injection |
| Human authorities (owner, designated approvers) | Objectives, policy, approvals, risk acceptance, release | Sole source of authority for reserved decisions (section 6) |
| External cryptographers and auditors | Review packages produced by AEGIS | Their findings enter the ledger as evidence with their own provenance |
| Build, CI and package registries | Fetch dependencies, run isolated builds | Supply-chain risk; dependencies pinned and recorded |
| Host and cloud infrastructure | Compute, storage, network | Assumed to be a hostile-adjacent environment; see section 8 |

Crossing the boundary inward (a paper, a repo file, a tool output) never grants authority. Crossing outward (a branch, a report, a pull request) is always a recorded, scoped act.

At the system boundary, AEGIS MUST be able to maintain linked records for programmes, objectives, tasks, assignments, agent specifications, permits, cryptographic assets and constructions, suites, dependencies, assumptions, security claims, threats, vulnerabilities, design specifications, code changes, experiments, tests, formal results, reviews, evidence artifacts, decisions, runs, execution steps, effects, checkpoints and costs. Their authoritative schemas and lifecycle rules belong to AEGIS-002, -004, -005, -007 and -008.

## 5. Actors

- **Human authorities:** set objectives and policy, approve reserved decisions, accept residual risk, hold keys that authorise permits and releases.
- **Specialists:** model-backed agents in the research, engineering and assurance classes (detailed in AEGIS-003). Each has its own identity.
- **Deterministic services:** orchestration, authority, execution, ledger, gateways. Trusted code, no model calls inside the trust base.
- **External reviewers:** humans outside AEGIS whose reviews are ingested as evidence.

## 6. Decisions reserved to humans

AEGIS MUST NOT make or finalise these; it MAY prepare recommendations with evidence.

1. Opening or cancelling a programme; changing an objective's acceptance policy.
2. Promoting a cryptographic construction or suite from candidate to approved, or approved to active.
3. Changing a security-critical specification (commitment, proof statement, nullifier semantics, signature or KEM choice).
4. Accepting residual risk or overriding an assurance veto.
5. Merging to protected branches, releasing, or any deployment beyond a test network.
6. Granting or widening any agent's authority beyond the policy the owner has set.
7. Any action involving real funds or production keys.

### 6.1 Autonomy levels

Autonomy is a granted capability ceiling, not a measure of model intelligence. The runtime and authority policy determine the maximum level for each identity and task.

| Level | Permitted activity | Boundary |
|---|---|---|
| A0 — Observe | Read approved context and report | Read scope only |
| A1 — Analyse | Research, reason, run non-mutating analysis | Approved objective and resource budget |
| A2 — Propose | Produce specifications, task plans, patches and recommendations | Outputs remain proposals until validated |
| A3 — Modify | Change assigned isolated workspaces and run approved tests | Scoped branch, paths, tools and permits |
| A4 — Assure | Attack, test and independently verify work | Separate identity, evidence and review context |
| A5 — Approve or release | Accept residual risk, promote a suite or release production artifacts | Human authority only |

An agent MUST NOT infer a higher level from task urgency, previous success, prompt wording or model capability. AEGIS MAY autonomously schedule work within an approved objective, but programme creation, acceptance-policy changes, suite promotion, residual-risk acceptance and release remain human-reserved decisions.

## 7. Invariants

These hold for the whole system. Each must be enforceable and testable by a later specification; the owning specification is in brackets.

- **INV-1 No self-approval.** No identity approves work it produced or materially contributed to. [003, 005, 008]
- **INV-2 Separation of institutions.** Research, engineering and assurance use distinct identities, authority policies and evidence requirements. [003, 005]
- **INV-3 Authority is not in prompts.** Every operation is authorised by a signed, scoped, expiring permit checked outside the model. [005]
- **INV-4 Untrusted output.** All model output and all ingested content is data. It cannot expand scope, create permits or change policy. [005, 006]
- **INV-5 No ambient authority.** A worker has no repository, shell, network, filesystem or credential access except through the gateway under a permit. [005, 006]
- **INV-6 Evidence before acceptance.** An outcome is accepted only when its acceptance policy is satisfied by recorded, integrity-protected evidence. [008]
- **INV-7 A build is not a proof.** Compilation and passing tests never count as cryptographic assurance; each claim names the property and the evidence that supports exactly it. [008]
- **INV-8 Durable action record.** Every AEGIS-controlled state transition, permit, review, decision, tool intent and observed tool result MUST be durably recorded. Non-pure external effects require a durable intent before execution and a recorded result or explicit unknown-outcome state. Recovery is from durable records, not agent memory. [004, 008]
- **INV-9 Replay and reconstruction.** AEGIS MUST reconstruct committed state and frontier from durable records and reuse recorded model responses and tool results. It MUST NOT claim bit-for-bit deterministic re-execution of an unrecorded model call or an unknown external effect. [004]
- **INV-10 Bounded execution.** Every run has finite budgets for turns, tool calls, time and cost; exhaustion ends the run with a recorded reason. [004, 006]
- **INV-11 Blocking findings block.** An open blocking finding (for example TR-006) prevents acceptance of any claim that depends on the affected construction. [008, 009]
- **INV-12 Agility preserves meaning.** A change to a cryptographic component is accepted only if it preserves the system-level security properties that depended on it. [007]
- **INV-13 No self-promotion.** Agents may add candidates and hypotheses; they cannot promote them, nor raise the trust tier of their own knowledge entries. [002, 007, 008]
- **INV-14 Honest status.** AEGIS reports what is proven, tested, assumed and unknown, separately and never inflated. [008]
- **INV-15 Human reservation.** The decisions in section 6 are never made by AEGIS. [005]

## 8. Threats to AEGIS itself

AEGIS is a high-value target: it can write cryptographic code that others will trust. Assumed adversaries and the boundary-level answer (detailed in AEGIS-005, -006, -008):

| Threat | Boundary-level response |
|---|---|
| Malicious or hallucinated model output | INV-3 to INV-5: untrusted, gated, schema-validated |
| Prompt injection through papers, repo files or tool output | Ingested content carries no authority; trust tiers; permits minted outside the agent plane |
| A compromised or colluding agent | INV-1, INV-2: independent identities and, where possible, different models and providers for assurance |
| Subtle backdoor in generated cryptographic code | INV-6, INV-7: independent review, adversarial testing, reproducible builds, human cryptographer review for high-consequence code |
| Tampering with the ledger or evidence | Hash-chained, integrity-protected records with externally anchored heads |
| Stolen or abused signing keys | Keys outside the agent plane, short-lived scoped permits, journaled issuance |
| Supply-chain compromise of dependencies or toolchain | Pinned, recorded, reproducible builds; isolated execution |
| Insider or operator error | Reserved human decisions, separation of duties, veto that operators cannot silently clear |

Out of scope for AEGIS's guarantees: a fully compromised host, a lying disk, and a malicious majority of the human authorities.

## 9. Success criteria for AEGIS itself

AEGIS is successful when, for a given QALABASH objective, it can show end to end and from the ledger alone: the objective, the plan, every specialist's contribution and permit, the evidence produced, the independent review, the gate decision and the human approvals; and an independent party can reproduce the key results. It is **not** successful merely because agents produced code that compiles.

### 9.1 Objective lifecycle

An engineering objective proceeds through the applicable stages below. The programme policy determines which stages and evidence obligations apply; an agent MUST NOT skip a required stage because it reports confidence.

1. Programme definition and human approval.
2. Discovery: source, literature, cryptographic inventory and dependency analysis.
3. Problem definition: requirements, threat model, security properties and acceptance criteria.
4. Research: construction analysis, assumption review, attacks and candidate evaluation.
5. Design: specification, interfaces, invariants and proof obligations.
6. Independent design review and any required human review.
7. Implementation in an isolated, assigned workspace.
8. Verification: reproducible tests, attacks, formal results and independent review.
9. Evidence-gate decision and human decision where reserved.
10. Integration candidate, release dossier and human release decision.
11. Maintenance, vulnerability response, deprecation and migration.

### 9.2 System quality objectives

The detailed requirements belong to later specifications, but the system MUST be designed to provide:

- **Correctness:** operational success is distinct from cryptographic correctness; acceptance criteria identify the exact property being evaluated.
- **Durability:** committed work survives process termination and redeployment; committed state is not applied twice.
- **Inspectability:** authorised reviewers can inspect, diff, edit and fork relevant work and evidence.
- **Reproducibility:** model identity, model version, request context, tool versions, parameters, results and execution lineage are recorded to the extent required to reproduce or re-derive a result.
- **Provider independence:** replacing a model provider does not destroy AEGIS state, policy or authority.
- **Containment:** workers have no ambient host, repository, network or credential authority.
- **Resource governance:** every run and programme has explicit time, compute, tool and monetary budgets; exhaustion is durable and inspectable.
- **Honest uncertainty:** the system distinguishes proven, tested, assumed, refuted and unknown claims.

Cost optimisation MUST NOT silently lower the security or evidence standard.

### 9.3 Initial operating profile

The first operating profile is a controlled research and engineering environment using non-production repositories, test fixtures, reproducible experiments and isolated workspaces. AEGIS MUST NOT require live wallet credentials, production keys or production transaction authority.

The first operational milestone SHOULD be the reproduction and independent confirmation of the TR-006 commitment-recovery finding. This demonstrates objective management, bounded research execution, artifact capture, independent reproduction and blocking-finding propagation. It does not demonstrate a secure replacement commitment.

## 10. Assumptions and dependencies

- A1 Models are fallible reasoning tools whose capability varies by role; no single model is trusted for assurance.
- A2 Human cryptographers are available for high-consequence review.
- A3 The QALABASH repository remains the source of truth for the protocol; AEGIS proposes, humans merge.
- A4 The initial development environment can provide process isolation, resource limits and durable storage. Multi-host availability, replication, external head anchoring and production hardening are separate engineering requirements, not assumed capabilities.
- A5 AEGIS operates a permissioned, test-asset development setting until an external audit and a human production decision say otherwise.

## 11. Acceptance criteria for AEGIS-001

This specification is ready for approval when:

1. The organisation-on-a-reusable-runtime interpretation is accepted.
2. The system boundary, external parties and accountable human authorities are explicit.
3. Permitted autonomy and human-reserved decisions are unambiguous.
4. Research, engineering and assurance separation is enforceable by later specifications.
5. The mission lifecycle is sufficient to derive the specialist and QALABASH workflows.
6. The invariants are assigned to later specifications and can be given verification methods.
7. The non-goals prevent drift into a generic coding agent, autonomous releaser or production custodian.
8. Open questions are answered or explicitly assigned to a later specification.

Approval of AEGIS-001 does not certify that the implementation conforms. Conformance requires the later specifications, implementation and verification evidence.

## 12. Traceability to later specifications

| Topic | Elaborated in |
|---|---|
| Knowledge objects, constructions, assumptions, dependency graph | AEGIS-002 |
| Roles, inputs, outputs, authority, collaboration, conflict resolution | AEGIS-003 |
| Super-steps, channels, reducers, checkpoints, recovery | AEGIS-004 |
| Identity, permits, scopes, governance, vetoes | AEGIS-005 |
| Tools, workspaces, sandboxes | AEGIS-006 |
| Suites, impact analysis, migration | AEGIS-007 |
| Evidence integrity, acceptance gates, reproducibility | AEGIS-008 |
| QALABASH missions and the first milestone | AEGIS-009 |

## 13. Open questions

- **Q-001-1:** Is the owner the only human authority at present, or are others designated? This fixes who may approve section 6 items and shapes AEGIS-005.
- **Q-001-2:** Does AEGIS also serve other Tilil cryptographic or agentic projects later (the charter hints at a reusable platform)? If yes, the runtime/organisation split must be explicit in AEGIS-004.
- **Q-001-3:** Is an external auditor already identified, or is that a later step?
