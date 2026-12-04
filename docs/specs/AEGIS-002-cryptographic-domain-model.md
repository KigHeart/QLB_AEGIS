# AEGIS-002: Cryptographic Domain Model

Status: **draft for owner review**, 4 December 2026. Governed by AEGIS-001 and `docs/aegis-charter.md`. This specification defines the domain concepts, identity, relationships, lifecycle and invariants used by AEGIS to reason about QALABASH cryptography. It does not prescribe Rust structs, database tables or a storage engine; those are implementation decisions derived from this contract.

Terms: MUST, MUST NOT and MAY are used in their RFC 2119 sense.

## 1. Purpose and scope

AEGIS MUST maintain a machine-actionable, provenance-aware model of the cryptographic system it researches, designs, implements, attacks, assures and evolves.

The model is not a flat algorithm inventory, a document collection or a graph of untyped labels. It is a typed knowledge graph whose nodes have stable identities and explicit versions, whose edges have defined semantics, and whose claims can be traced to evidence, assumptions, threats, implementations and affected system behaviours.

The model MUST support these questions:

1. What cryptographic properties does QALABASH require, and where do those requirements originate?
2. Which constructions and primitives are used to provide those properties?
3. What assumptions, parameter choices and composition rules does each construction rely on?
4. Where is each construction instantiated in protocols, circuits, code, configuration, keys or operational procedures?
5. Which assets, properties and workflows depend on a given component?
6. What evidence supports, weakens, refutes or leaves unresolved each security claim?
7. What changes when a component, parameter, assumption or implementation changes?
8. Which facts are established, proposed, disputed, deprecated or unknown?

AEGIS-002 defines the domain ontology and semantic constraints. AEGIS-007 owns suite management and migration decisions; AEGIS-008 owns evidence integrity and acceptance gates; AEGIS-009 owns QALABASH mission workflows.

## 2. Model principles

- **Typed, not textual:** relationships have defined source and target types. A string mention is not a dependency.
- **Stable identity, explicit version:** changing an object in a security-relevant way creates a new immutable revision; identity does not silently change meaning.
- **Composition first:** security belongs to a construction in context, not to an algorithm name in isolation.
- **Claims are explicit:** security statements are scoped propositions with assumptions, threat models and evidence.
- **Evidence is not truth by assertion:** a paper, benchmark, test or model-generated explanation is a source or artifact; its relevance and limitations must be assessed.
- **Provenance follows every assertion:** the model records who or what introduced a fact, when, from which source and under what review state.
- **Unknown is a valid state:** missing information MUST NOT be silently converted into a safe default.
- **History is retained:** superseded, refuted and deprecated knowledge remains addressable so old decisions can be reconstructed.
- **No self-promotion:** agents may propose objects and status changes but cannot promote their own entries or raise their own trust tier (AEGIS-001 INV-13).
- **Domain/runtime separation:** cryptographic concepts live in this model; execution mechanics, permits and checkpoints belong to AEGIS-004 and AEGIS-005.

## 3. Core ontology

The following are conceptual entity classes. Implementations MAY use tagged unions, relational tables or graph storage, provided the externally observable semantics are preserved.

### 3.1 Requirements and system context

- **System:** a bounded system under study, initially QALABASH, with named versions and environments.
- **Subsystem:** a protocol, service, wallet, ledger, consensus component, proof subsystem or other bounded part of a system.
- **Requirement:** a normative or derived statement the system must satisfy. It has an identifier, source, rationale, scope, priority, owner, acceptance method and lifecycle state.
- **Security property:** a precisely stated property to be achieved or preserved, such as hiding a committed value, binding a commitment, preventing double spending, authenticity, key indistinguishability or integrity.
- **Operational property:** a non-cryptographic but security-relevant constraint, such as availability, upgrade compatibility, key rotation, bounded verification cost or safe failure.
- **Threat model:** an explicit adversary model, including capabilities, knowledge, resources, corruption powers, network assumptions and excluded capabilities.
- **Security objective:** a requirement/property evaluated under a particular threat model and system context.

Requirements MUST distinguish normative protocol requirements from implementation choices, assumptions and desired properties. A requirement without a source or an explicitly declared origin MUST be marked unresolved.

### 3.2 Cryptographic building blocks

- **Primitive:** a foundational algorithm or mathematical object with a defined interface and intended security notion (for example a hash function, PRF, signature scheme, KEM, encryption scheme, commitment primitive, MAC, random oracle model or group operation).
- **Construction:** a defined composition of one or more primitives and protocol steps intended to achieve stated properties (for example a commitment construction, transcript binding, nullifier derivation, key schedule or authenticated channel).
- **Protocol:** an ordered or stateful interaction among roles, messages and transitions. A protocol can invoke constructions and primitives.
- **Protocol role:** a participant position with defined inputs, outputs, state and adversarial exposure (for example prover, verifier, sender, receiver, wallet, validator).
- **Proof system:** a construction with a statement language, relation, setup model, prover/verifier algorithms, completeness and soundness notions, zero-knowledge notion where applicable, and implementation/circuit representation.
- **Circuit or relation:** a formal constraint system or relation used by a proof system. It has an explicit statement, witness semantics, public/private input partition, field/group context and version.
- **Randomness mechanism:** a source, derivation or sampling procedure with explicit entropy, independence, domain-separation and failure assumptions.
- **Key material descriptor:** a non-secret description of key type, algorithm, size/parameter set, lifecycle and use. Secret key bytes and production credentials are out of scope for this domain model.
- **Encoding/serialization:** a canonical or specified mapping between abstract values and byte-level representations, including domain separation, versioning and rejection rules.

A primitive MUST NOT be represented as if it were a complete protocol construction. A construction MUST identify its constituent primitives and composition steps. An implementation name MUST NOT stand in for a formal construction definition.

### 3.3 Parameters and instantiations

- **Parameter set:** a named, versioned collection of public parameters and constraints required to instantiate a primitive or construction.
- **Instantiation:** a particular use of a construction with selected parameters, encodings, roles, domains, keys and environmental assumptions.
- **Deployment instance:** an instantiation mapped to a concrete subsystem, release, network or environment.
- **Algorithm identifier:** a stable, unambiguous identifier for an algorithm family and version; display names are aliases only.

Parameters MUST include units and encoding where relevant. Security-critical parameters MUST record their origin, derivation, validation method and whether they are fixed, configurable or generated. The model MUST distinguish an algorithm family from a parameter set and a deployment instance.

### 3.4 Composition and dependency objects

- **Composition:** an explicit arrangement of primitives/constructions/protocols, including data flow, invocation order, domain separation, shared state, trust boundaries and error handling.
- **Dependency edge:** a typed relationship with direction, rationale, scope, version range and impact semantics.
- **Interface contract:** the abstract inputs, outputs, preconditions, postconditions and failure behaviour expected at a boundary.
- **Compatibility relation:** a versioned statement about whether two components or encodings interoperate under specified conditions.

The graph MUST be able to represent direct and transitive dependencies without treating every relationship as interchangeable. At minimum, distinguish:
- `uses`: a protocol or construction invokes another object;
- `instantiates`: an instantiation selects a construction and parameters;
- `composes`: a construction combines components;
- `implements`: code or hardware realizes a specification;
- `constrains`: a requirement or property constrains an object;
- `depends_on`: correctness or security relies on another object or assumption;
- `serializes_as`: an abstract value has a defined encoding;
- `deployed_in`: an instantiation is present in a subsystem/environment;
- `supersedes`: a revision or object replaces an earlier one;
- `derived_from`: an object or claim is derived from another with recorded transformation.

Edges MUST carry enough context to avoid false global conclusions. For example, a library may implement an algorithm family but not the particular parameter set or protocol use being evaluated.

## 4. Assumptions, claims and threats

### 4.1 Assumption

An assumption is a proposition accepted provisionally for a specified analysis or construction. Examples include hardness assumptions, random-oracle modelling, trusted setup assumptions, entropy assumptions, side-channel exclusions, honest-majority assumptions and network synchrony assumptions.

Each assumption MUST have:
- stable identifier and immutable revision;
- precise statement and formal or informal basis;
- scope: which construction, claim, protocol, parameter set and environment it applies to;
- source and provenance;
- status: proposed, active-for-analysis, challenged, weakened, refuted, withdrawn or superseded;
- known limitations and dependencies;
- owner/reviewer and review history.

An assumption MUST NOT be described as a proven fact merely because a construction's paper adopts it. Assumptions may be conditional and may differ across threat models.

### 4.2 Security claim

A security claim is a falsifiable proposition about an identified object in an identified context. It MUST include:
- claim identifier and revision;
- exact property and adversary model;
- target object and version/instantiation;
- assumptions and parameter conditions;
- security game, reduction, theorem or operational test where applicable;
- scope and explicit exclusions;
- supporting, contradicting and unresolved evidence;
- status and decision provenance.

Claim statuses are: `proposed`, `under_review`, `supported`, `contested`, `refuted`, `withdrawn`, `superseded`. `Supported` is not synonymous with universally secure or production-approved. Acceptance policy and promotion are owned by AEGIS-008 and human authority.

Claims MUST be decomposed when a single sentence conflates distinct properties. For example, hiding and binding are separate commitment claims; completeness and soundness are separate proof-system claims; algorithmic security and implementation side-channel resistance are separate claims.

### 4.3 Threat and attack

A **threat** describes a potential adverse event or adversary capability in a threat model. An **attack** is a concrete method or experiment attempting to violate a stated property. An **attack result** records the target revision, method, preconditions, resources, artifacts, outcome and limitations.

An attack result MUST distinguish:
- demonstrated break/counterexample;
- reproduced known attack;
- attempted but unsuccessful attack;
- inconclusive execution;
- attack not run.

Failure to find an attack is not evidence that no attack exists. Attack outcomes are evidence inputs; their acceptance and weight are handled by AEGIS-008.

### 4.4 Vulnerability and finding

A **vulnerability** is a weakness in a specified object, implementation or composition that can violate one or more claims under stated conditions. A **finding** is a reviewed record that communicates the vulnerability, severity rationale, affected scope, evidence and remediation state.

A finding MUST link to affected claims, objects, versions, deployments, attack artifacts and requirements. Severity MUST be justified by impact, exploitability, prerequisites and scope; a numeric score alone is insufficient. Finding states include `suspected`, `reproduced`, `confirmed`, `disputed`, `mitigated`, `resolved`, `accepted_risk` and `closed`. Closing a finding does not erase it or its history.

**TR-006 is a required seed record:** the current QALABASH commitment construction permits recovery of the committed amount. It MUST be represented as a blocking finding linked to the affected commitment construction/instantiation, the amount-hiding claim it contradicts, the attack/recovery evidence, and every dependent QALABASH workflow. The domain model MUST NOT invent missing technical details; unknown fields remain explicitly unknown until evidence supplies them.

## 5. Implementation and artifact mapping

The domain model MUST connect abstract cryptographic objects to real engineering artifacts without conflating them.

- **Specification:** normative definition of a primitive, construction, protocol, interface or parameter set.
- **Implementation:** source code, library, circuit, hardware design or service that claims to realize a specification.
- **Implementation mapping:** a reviewed relation from implementation symbols/files/build artifacts to the exact specification revision and object revision implemented.
- **Test/experiment:** a procedure with inputs, environment, tool versions, parameters, expected observations and recorded outputs.
- **Formal artifact:** proof, model-checking result, theorem, verified circuit property or machine-checkable derivation.
- **Build artifact:** reproducible or traceable output of a build process, with source revision, dependency lock state, toolchain and build configuration.
- **Operational configuration:** non-secret settings that affect cryptographic behaviour, with environment and version.
- **Research source:** paper, standard, RFC, repository, issue, benchmark, dataset or other external material.

A source file mentioning an algorithm is not by itself proof that the deployed system uses it. An implementation mapping MUST identify the relevant version, code location or artifact digest, configuration, call path where known, and review status. Unverified mappings MUST be labelled as such.

Secret key material, private witnesses, live wallet credentials and production secrets MUST NOT be stored in the domain knowledge graph. References to protected secret-management systems MAY be stored if they reveal no secret and are governed by AEGIS-005/006.

## 6. Provenance, trust and knowledge state

Every domain record MUST include provenance metadata sufficient to answer who/what created it, when, from what input, by what process and under which review.

At minimum:
- stable record ID and revision ID;
- record type and schema version;
- creation and last-transition timestamps;
- authoring identity (human, agent, deterministic service or external source);
- origin reference(s), including immutable URL/revision/digest where available;
- derivation method or transformation, if derived;
- review/verification history;
- links to evidence and affected records.

External sources MUST be ingested as untrusted data. AEGIS MAY assign source-quality classifications (for example primary research, standards body, peer-reviewed analysis, implementation documentation, issue report, informal discussion), but source class alone MUST NOT determine whether a claim is true.

Trust is multidimensional, not one universal score. The model MUST keep separate:
1. source provenance and integrity;
2. technical relevance to the target object and context;
3. methodological quality;
4. independent reproduction status;
5. review/approval state.

Do not collapse these into a single model-confidence score. A model-generated summary is a derived artifact, not a primary source. It MUST link to the source material and preserve uncertainty and disagreements.

Knowledge state MUST distinguish at least:
- `unknown`: not yet established;
- `proposed`: entered but not validated;
- `supported`: supported by identified evidence within a declared scope;
- `contested`: material disagreement or counterevidence exists;
- `refuted`: evidence contradicts the proposition;
- `deprecated`: retained for history but no longer recommended for new use;
- `superseded`: replaced by a later revision or object.

A status transition MUST record the actor, reason, evidence and authority. Agents MUST NOT change their own entries to a higher trust or acceptance state without an independent reviewer and required policy checks.

## 7. Identity, versioning and change semantics

1. Every domain object has a stable identity independent of its revisions.
2. Every security-relevant change creates a new immutable revision; old revisions remain addressable.
3. A revision records the exact change set and rationale.
4. A change to an assumption, parameter, encoding, composition step, threat model, source mapping or implementation can invalidate dependent claims and review decisions.
5. Derived records MUST identify the exact parent revisions from which they were derived.
6. Aliases and display names MUST NOT be used as identity keys.
7. Deleted or withdrawn objects remain as tombstones or equivalent historical records; references MUST NOT silently dangle.
8. Schema migration MUST preserve old meaning or provide an explicit, reviewable transformation. It MUST NOT silently reinterpret historical records.

A domain change MUST produce an impact set: directly changed records, transitive dependents, claims requiring reassessment, affected deployments and evidence whose applicability may have expired. The algorithm and migration workflow are specified further in AEGIS-007.

## 8. Minimum graph invariants

The domain model MUST enforce or validate the following:

- **DM-1 Type safety:** every relationship connects permitted entity types; invalid edges are rejected.
- **DM-2 Referential integrity:** every edge resolves to an existing object revision or an explicit external reference.
- **DM-3 Revision immutability:** an accepted revision is never edited in place; changes create a new revision.
- **DM-4 Contextual claims:** every security claim identifies target revision, property, threat model and assumptions, or explicitly records which are unknown.
- **DM-5 Evidence traceability:** every supported, contested or refuted claim links to at least one evidence record; an evidence record identifies the exact claim/object scope it bears on.
- **DM-6 Contradiction preservation:** contradictory claims and evidence coexist; later status changes do not erase earlier records.
- **DM-7 No algorithm-to-system leap:** a primitive's security claim does not automatically establish the security of a construction, protocol, implementation or deployment.
- **DM-8 Composition completeness:** a construction marked sufficiently specified for implementation identifies constituent components, interfaces, parameters, encodings and relevant assumptions; omissions are explicit.
- **DM-9 No implicit safety default:** absent parameters, unknown assumptions or unverified mappings remain unknown and block any decision whose policy requires them.
- **DM-10 Provenance:** every record has an origin and authoring identity; derived records link to their inputs and transformation.
- **DM-11 Finding propagation:** a confirmed blocking finding marks dependent claims and workflows as affected pending review; it cannot be hidden by a new candidate or unrelated passing test.
- **DM-12 Secret exclusion:** domain records contain no production secrets, private witnesses or user spending keys.
- **DM-13 Status authority:** status promotion is governed by role and policy; authors cannot self-promote.
- **DM-14 Historical reproducibility:** prior decisions can resolve the exact object, claim, assumption and evidence revisions available at decision time.

## 9. Required QALABASH coverage

The initial domain graph MUST be capable of representing at least the following areas, whether or not all details are known at first ingestion:

- private transaction and note model;
- commitments, including commitment message/value semantics and hiding/binding claims;
- nullifier derivation and uniqueness/spend semantics;
- member/ring selection and membership statements;
- zero-knowledge proof systems, statements, relations, circuits and public inputs;
- hash functions, domain separation and transcript construction;
- randomness generation and entropy assumptions;
- keys, signatures and consensus authentication;
- ledger state transitions, conservation and double-spend prevention;
- serialization, network messages and version compatibility;
- post-quantum cryptographic candidates, parameter sets and migration dependencies.

This list defines representational coverage, not an assertion that each component currently exists or is correctly implemented. Initial ingestion MUST label discovered facts, inferred facts and unknowns separately.

## 10. Boundary with other specifications

| Concern | AEGIS-002 owns | Other specification owns |
|---|---|---|
| Entity types, identifiers, revisions, semantic edges | Domain meaning and invariants | Storage layout and runtime state: AEGIS-004 |
| Assumptions, claims, threats, vulnerabilities | Definitions, scope and relationships | Evidence acceptance and assurance policy: AEGIS-008 |
| Source/code/specification mappings | Domain relationship and provenance requirements | Repository tools and isolation: AEGIS-006 |
| Suites and cryptographic composition | Objects and composition semantics | Suite lifecycle, compatibility and migration execution: AEGIS-007 |
| Findings and affected-object links | Domain representation and propagation requirement | Blocking gates and review workflow: AEGIS-008 |
| Agent-authored knowledge changes | Record provenance and no-self-promotion invariant | Identity, permits and authorization: AEGIS-005 |
| Research programmes and task execution | Links to domain objectives and artifacts | Specialist roles and workflow: AEGIS-003; execution: AEGIS-004 |

## 11. Acceptance criteria

AEGIS-002 is ready for approval when:

1. The ontology distinguishes requirements, properties, primitives, constructions, protocols, parameters, instantiations and deployments.
2. Composition and typed dependency relationships can express the cryptographic system as a contextual graph.
3. Assumptions, claims, threat models, attacks, vulnerabilities and findings have distinct meanings and lifecycle states.
4. Claims are scoped to exact object revisions, properties, threat models and assumptions.
5. Provenance and trust are recorded without collapsing evidence quality into model confidence.
6. Implementation mappings connect abstract specifications to actual source, circuits, builds and deployments without overstating what has been verified.
7. Versioning and impact semantics preserve history and identify claims and deployments requiring reassessment.
8. The graph invariants are testable and the TR-006 finding can be represented without inventing unknown facts.
9. Boundaries with AEGIS-004 through -008 are explicit enough to avoid duplicate ownership.

Approval of this specification does not establish that the current repository's domain model conforms. Conformance requires implementation and verification evidence.

## 12. Open questions

- **Q-002-1:** Which QALABASH protocol and cryptographic specifications are the authoritative initial sources for domain ingestion? The repository and existing design documents must be inventoried before the initial graph is populated.
- **Q-002-2:** Which formal representation formats are already used or required (for example circuit formats, proof-system descriptions, security games or machine-checked theorem artifacts)? AEGIS-006 and -009 must identify the initial toolchain and workflows.
- **Q-002-3:** What immutable artifact identity mechanism will be used for source revisions, build outputs and external research snapshots? AEGIS-004/-008 must specify durable storage and evidence digests.
- **Q-002-4:** Which domain objects require human cryptographer review before their status can become supported or approved? AEGIS-008 must define the policy; AEGIS-003/-005 define eligible identities and authority.
