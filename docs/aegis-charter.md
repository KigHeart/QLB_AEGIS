# AEGIS Charter

Status: **authoritative direction, 4 December 2026**, set by the owner (Kiprop arap Yego). This charter fixes what AEGIS is. The detailed specifications AEGIS-001 to AEGIS-009 (section 7) elaborate it. Existing code is an implementation to audit against this charter, not the authority on it. Where `docs/architecture.md` or `docs/agentic-architecture.md` disagree with this charter, the charter wins.

## 1. What AEGIS is

**QLB_AEGIS is an autonomous cryptographic research and engineering system that manages the complete lifecycle of cryptographic assets, constructions, protocols and implementations, using specialist agents operating within a durable, verifiable and authority-controlled engineering process.**

It is deeply specialised in post-quantum cryptography and crypto-agility engineering for QALABASH. It mirrors a serious cryptographic engineering team: research, design, build, attack, assure. It is **not** a general-purpose coding agent.

It has three identities, which are distinct responsibilities with different permissions and different standards of evidence, not three personas:

1. **Cryptographic research laboratory:** investigates algorithms, constructions, security assumptions, vulnerabilities and alternatives.
2. **Engineering organisation:** turns validated research into specifications, implementations, integrations and migration plans.
3. **Independent assurance organisation:** attacks, tests, verifies and evaluates work before it can be accepted.

**Interpretation (A, implemented on a reusable runtime):** AEGIS is an autonomous cryptographic engineering *organisation* with specialist departments, central coordination and authority, research programmes, engineering projects, assurance functions and persistent institutional memory, able to run long programmes and not only single tasks. It is built on a reusable agent runtime; the QALABASH organisation is configured on top of that runtime. Adopted as the working decision on 4 December 2026, on the owner's delegation; revisable via AEGIS-001.

## 2. Intended system

```
QALABASH engineering mission
  security requirements, architecture, cryptographic assets,
  unresolved problems, engineering objectives
                      │
AEGIS coordination and authority kernel
  Mission planning     objectives, dependencies, decomposition, scheduling
  Authority control    identity, capabilities, permits, resource scopes, policy
  Execution kernel     super-steps, state, reducers, checkpoints, recovery
  Evidence ledger      provenance, test results, proofs, reviews, decisions
                      │
  Research             Engineering            Assurance
  cryptanalysis, PQC,  architecture, Rust,    adversarial analysis, formal
  ZK, mathematics,     proofs, integration,   verification, independent review,
  literature, protocol ledger, consensus      release gates
                      │
Verified engineering outcomes
  accepted specifications, implementations, cryptographic evidence,
  migration decisions, release candidates
```

## 3. Foundational decisions

### 3.1 AEGIS needs a real execution kernel

Not a prompt, tool-call, repeat loop. The kernel direction follows the accepted AJENTIR v0.2 design, defined for AEGIS's own domain rather than copied:

- a single **super-step** execution kernel;
- **graph** and **loop** execution front ends (the current `run_agent` loop becomes one front end);
- **typed channels** and **deterministic reducers**;
- **task write records**;
- **checkpoints**;
- **fenced execution**;
- **durable interrupts and recovery**;
- **fork-with-edit** execution.

A specialist reads a defined state, proposes state changes, executes permitted operations, produces typed outputs, submits them for reduction and validation, checkpoints, resumes after interruption, and can reproduce its own history.

### 3.2 Crypto-agility is a first-class discipline

AEGIS models the complete cryptographic composition of QALABASH: hash functions, commitments, nullifiers, signatures, key encapsulation, key derivation, zero-knowledge proof systems, randomness generation, consensus authentication. These form a **dependency network**, not an inventory list. Changing one component can change proof constraints, serialisation, verification keys, protocol compatibility, transaction sizes, wallet operations, validator behaviour, historical data and security assumptions.

AEGIS must know: (1) what assets exist; (2) where they are used; (3) which protocols and components depend on them; (4) what assumptions each construction needs; (5) what alternatives exist; (6) what evidence supports each alternative; (7) what a migration changes; (8) how a migration is tested; (9) whether old and new can coexist; (10) whether a migration preserves system-level security properties.

**Crypto-agility is controlled evolution of an entire cryptographic system, not algorithm substitution.**

### 3.3 Research, engineering and assurance are institutionally separated

A researcher can propose a construction but cannot approve it. An implementer builds an approved specification but cannot redefine it. An assurance agent can reject work, block acceptance and demand new evidence. **No agent approves its own cryptographic work.** The separation lives in distinct identities, authority policies, evidence requirements and lifecycle rules, never in system prompts.

### 3.4 Two kinds of intelligence

- **Domain intelligence:** understanding the cryptographic engineering problem (constructions, assumptions, composition, PQC, proof systems, distributed systems, implementation consequences). Lives in the domain model and the specialists' knowledge and workflows.
- **Operational intelligence:** executing engineering work safely and reliably (coordination, authority, state, dependencies, interruption handling, output verification). Lives in the runtime.

A model supplies part of the reasoning. It does not supply the system. The runtime owns operational integrity; the domain model makes the work meaningful.

### 3.5 Standing rules carried over

Model output is untrusted. A prompt is not an authority boundary. A passing build is not cryptographic assurance. Release approval stays human. Experimental constructions are never promoted because they benchmark well. AI agreement is not peer review: high-consequence cryptographic decisions bring in human cryptographers. TR-006 (the current commitment construction allows recovery of the committed amount) is a blocking finding.

## 4. Nine subsystems

They are interdependent and must not be designed as nine unrelated crates.

1. **Domain and knowledge model:** assets, constructions, suites, assumptions, vulnerabilities, protocols, dependencies, requirements, evidence.
2. **Specialist agent organisation:** research, architecture, implementation, cryptanalysis, formal verification, testing, assurance responsibilities.
3. **Execution kernel:** super-steps, graph and loop execution, typed channels, reducers, task writes, checkpoints, replay.
4. **Authority and governance kernel:** identity, capability grants, signed permits, scoped resources, approval rules, vetoes, human authority.
5. **Engineering workspace and tool system:** repository navigation, source analysis, Rust development, test execution, formal tools, cryptanalysis tools, isolated workspaces.
6. **Research and design environment:** literature analysis, mathematical reasoning, assumption analysis, construction design, threat modelling, research provenance.
7. **Crypto-agility and migration engine:** inventory, suite management, algorithm evaluation, dependency impact analysis, migration planning, compatibility validation.
8. **Evidence and assurance system:** test artifacts, proofs, attack reports, reproducibility, independent review, evidence integrity, acceptance gates.
9. **QALABASH mission workflows:** private transactions, commitments, nullifiers, proof systems, consensus, wallet security, ledger integrity, PQC migration.

## 5. Audit of the current repository (provisional)

Findings from inspection. Final dispositions are decided in the mapping step after the specifications exist.

| Component | Does today | Missing against the charter | Provisional disposition |
|---|---|---|---|
| `aegis-types` | Identifiers, roles, capabilities, task states | Cryptographic domain model, research objects, typed agent outputs, engineering contracts | Survives as a base; substantially expanded or reshaped by AEGIS-002 |
| `aegis-kernel` | Basic permit checks; test verifier accepts every signature | Authenticated identity, resource and path scopes, policy evaluation, production signing, vetoes | Redesign under AEGIS-005 |
| `aegis-crypto-inventory` | In-memory list of assets | Dependency graph, suite registry, migration engine, assumptions, compatibility analysis | Redesign under AEGIS-002 and AEGIS-007 |
| `aegis-workflow` | Task events and replay | Super-steps, reducers, checkpoints, interrupts, recovery, fencing, multi-agent coordination | Superseded by the execution kernel (AEGIS-004); event ideas may carry over |
| `aegis-agent` | Bounded model/tool loop | Specialist cognitive workflows, structured reasoning artifacts, domain tools, multi-agent execution | Becomes one loop front end inside the kernel |
| `aegis-journal` (branch `claude/aegis-journal`) | Durable hash-chained, crash-recoverable file journal | It implements the existing `EventStore` and `NonceStore` traits, which are themselves under audit | Candidate storage substrate for task writes, checkpoints and the evidence ledger; kept or adapted only after AEGIS-004 and AEGIS-008 define what must be stored |

Specific problems named in the audit: the agent loop is a basic bounded tool-calling loop and not a research, design, proof or assurance process; the workflow engine cannot represent a super-step in which several specialists produce independent proposals that reducers reconcile before policy checks and a checkpoint commit; the inventory has no notion of suites, composition or migration consequences; permits lack path scopes, operation scopes, tool schemas, resource budgets and execution environments; and there is no model of how specialists collaborate, hand over work, resolve conflicting findings, produce accepted artifacts or block one another. The last is the most important missing piece.

## 6. Working method

1. **No new crates until the specifications are settled.** Specification first, then mapping existing crates against it, then implementation. Some existing crates will survive, some will be redesigned, some removed.
2. Specifications are written and reviewed one at a time.
3. Each implementation crate, once started, follows `CLAUDE.md`: one crate, fully complete, inspected-first, no placeholders.
4. `docs/agentic-architecture.md` (earlier draft) is kept as input to AEGIS-003, -005 and -006 but is no longer the architecture.

## 7. Specification programme

| ID | Title | Must establish |
|---|---|---|
| AEGIS-001 | Mission and system boundaries | Exactly what AEGIS is and is not |
| AEGIS-002 | Cryptographic domain model | The knowledge and objects AEGIS operates on |
| AEGIS-003 | Specialist organisation | Every agent's responsibilities, inputs, outputs and authority |
| AEGIS-004 | Execution kernel | Super-steps, channels, reducers, checkpoints, recovery |
| AEGIS-005 | Authority kernel | Permits, capabilities, identity, governance, vetoes |
| AEGIS-006 | Engineering environment | Tools, workspaces, sandboxes, execution interfaces |
| AEGIS-007 | Crypto-agility engine | Inventory, suite registries, analysis, migration |
| AEGIS-008 | Evidence and assurance | Verification, provenance, acceptance rules |
| AEGIS-009 | QALABASH workflows | The actual specialist engineering missions |

After AEGIS-001 to -009: map every existing crate against them, then decide keep, redesign or remove.

## 8. Open questions

- **Q1 — Resolved, 4 December 2026:** The owner confirms interpretation A: AEGIS is an autonomous cryptographic engineering organisation implemented on a reusable runtime.
- **Q2 — Resolved:** AEGIS-001 is the first specification. Drafted at docs/specs/AEGIS-001-mission-and-boundaries.md and awaiting owner review.
- **Q3 — Open:** Which AJENTIR v0.2 elements are normative for AEGIS and which are inspiration only? AEGIS-004 must explicitly adopt, adapt or reject each relevant mechanism.
