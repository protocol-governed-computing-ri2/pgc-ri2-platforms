# PPCN_GOVERNED_INTERACTION_BOUNDARY — Constitution: governed interaction boundary

identity: `platform::PPCN_GOVERNED_INTERACTION_BOUNDARY`

This constitution sets how requests enter and results leave the platform. The interaction boundary
is a set of contracts at the edge, not a stage of execution. Construction settles which operation a
request names, and what it must carry, before any request arrives. A protocol adapter translates
mechanics only, and decides nothing about what a request means.

| | |
|---|---|
| **Restates** | Governed Interaction Boundary (`5a`) |
| **Obligations** | IB-1 to IB-18, every requirement of `5a` |

## What it holds

**The boundary is contracts at the edge.** A workflow declares its own ingress, in `starts`, and its own
egress, in `outcomes` and `returns`. Neither is an execution stage, and neither depends on a protocol.

**Construction settles the boundary before any request arrives.** Each operation identity resolves
to exactly one governed invocation contract, and execution enforces what construction built.

**Every request and every result passes through the canonical form.** Each start path and each output
declares how it is normalized, and nothing passes through raw.

**An adapter translates mechanics and decides nothing.** It may reject a malformed message. It
never decides what a well-formed message means. The mapping from a result class to a protocol's
response belongs to the adapter alone.

**Domain meaning enters only through governed execution artifacts.** A request that no workflow declares
a start path for is refused. Evidence leaving the boundary is declared. No system builds itself through
its own boundary.

## Machine block

```yaml
envelope:
  identity: platform::PPCN_GOVERNED_INTERACTION_BOUNDARY
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 5a
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "v2"
  enforcement:
    - {requirement: IB-1, title: "no boundary contract depends on a protocol", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: undeclared declaration field", reason: "The definition of the workflow holds no field for a protocol. The boundary artifact alone names one"}
    - {requirement: IB-2, title: "an operation identity resolves, and names no executable target", checked: construction.composition, refuses_when: one_operation_name, evidence: observational, reason: "Each workflow names its operation by a word of its own, and never by an artifact's identity"}
    - {requirement: IB-3, title: "the boundary binds a target whatever its kind", checked: construction.resolution, evidence: structural, gap: by_construction, proof: "none needed", reason: "A start path names no target. It belongs to the workflow it starts, so the boundary asks nothing of the target's kind"}
    - {requirement: IB-4, title: "ingress and egress are edge contracts, never stages", checked: construction.composition, evidence: structural, gap: by_construction, proof: "regression: S1: a step names both a component contract and a state operation; parity: undeclared declaration field", reason: "A step takes one of four forms, and none of them names a start path or an output"}
    - {requirement: IB-5, title: "construction settles the boundary before any request", checked: construction.resolution, evidence: structural, gap: by_construction, proof: "runtime: a whole plan holds", reason: "Construction joins each operation to its workflow in the sealed plan. The runtime only looks it up"}
    - {requirement: IB-6, title: "ingress and egress declare their normalization", checked: construction.structure, refuses_when: path_fills_inputs, evidence: observational, reason: "The definition of the workflow says how each start path fills its inputs, and what each outcome carries. Construction holds each path to the workflow's intent"}
    - {requirement: IB-7, title: "an adapter decides no meaning", checked: execution, evidence: structural, gap: by_construction, proof: "regression: the page decides nothing the runtime does not", reason: "The web interface draws each page from the declarations, and sends each request to the runtime. A request leaves the same decision through a page as it leaves without one, even a request the page hides"}
    - {requirement: IB-8, title: "a result class carries no protocol meaning", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a value outside its closed list", reason: "A result class is one of the four words the platform profile lists"}
    - {requirement: IB-9, title: "the adapter alone maps a result class to a response", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: undeclared declaration field", reason: "The definition of the workflow holds no field for a response code. The web interface maps each class to one"}
    - {requirement: IB-10, title: "domain meaning enters only through execution artifacts", checked: construction.composition, evidence: structural, gap: by_construction, proof: "parity: undeclared declaration field", reason: "A start path and an outcome hold no field that could change a record. A workflow's intent alone does"}
    - {requirement: IB-11, title: "boundary contracts apply within one governance scope", checked: construction.composition, evidence: structural, gap: by_construction, proof: "parity: unresolved reference", reason: "A workflow holds its own start paths and outcomes, and names only artifacts of its own snapshot, which holds no other domain"}
    - {requirement: IB-12, title: "an operation identity resolves to exactly one contract", checked: construction.composition, refuses_when: one_operation_name, evidence: observational, reason: "No two workflows of a domain share an operation name"}
    - {requirement: IB-13, title: "a request with no ingress contract is refused", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: an operation the snapshot does not declare is refused", reason: "The runtime serves only an operation the sealed plan holds"}
    - {requirement: IB-14, title: "evidence leaving the boundary is declared", checked: construction.composition, refuses_when: listed_evidence_fields, evidence: observational, reason: "The evidence content rule lists each field a record may hold, and each kind of evidence once. An execution record can still hold restored, which no rule lists. Group 5.5 settles it (R15)"}
    - {requirement: IB-15, title: "no system builds itself through its own boundary", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: construction's code opens no network connection", reason: "Construction admits a proposal from a file it is given, and opens no port"}
    - {requirement: IB-16, title: "authority reaches the record an interaction names", checked: construction.declaration, refuses_when: owner_checked, evidence: observational, proof: "regression: the runtime refuses a caller who names another person's record", reason: "The runtime checks that the caller owns the record an operation names before the operation proceeds (law G3)"}
    - {requirement: IB-17, title: "each identification is one the platform's boundary supports", checked: construction.declaration, refuses_when: identification_within_boundary, evidence: observational, reason: "The boundary lists each method it supports and the facts it proves, and construction holds every identification to it (G4)"}
    - {requirement: IB-18, title: "every outcome maps to one result class, and every caller gets an answer", checked: construction.structure, refuses_when: routed_outcome, evidence: observational, proof: "runtime: an outcome its step does not route stops the run", reason: "Each outcome a step can reach leads to a declared result, and a run that stops still answers its caller"}
```
