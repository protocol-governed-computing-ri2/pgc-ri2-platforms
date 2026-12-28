# PPCN_RUNTIME — Constitution: the runtime

identity: `platform::PPCN_RUNTIME`

This constitution sets what the runtime is: the part of the platform that carries out runs. It is
defined by what it may not do. It checks the snapshot, runs what the snapshot determines, records
what happened, and refuses wherever the declarations run out. It decides nothing that could change a
governed consequence.

| | |
|---|---|
| **Restates** | Runtime (`3c`) |
| **Obligations** | RT-1 to RT-16, every requirement of `3c` |

## What it holds

**The runtime consumes only an accepted snapshot, an interaction and declared governed state.** It
checks the snapshot whole before it runs anything, and never changes it.

**The runtime holds no domain meaning**, offers no extension point, and never works out what governs.

**The runtime decides only what cannot change a consequence**, so any conforming runtime gives the
same consequences.

**Where the declarations run out, the runtime refuses.** It never defaults, retries or interprets.

**The runtime carries nothing between runs**, and evidences every determination it makes.

## Machine block

```yaml
envelope:
  identity: platform::PPCN_RUNTIME
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 3c
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "v2"
  enforcement:
    - {requirement: RT-1, title: "the runtime holds no domain meaning", checked: execution, evidence: structural, gap: by_construction, proof: "regression: one server runs the four members", reason: "The runtime holds no domain's name and no business rule. Every step comes from the sealed plan"}
    - {requirement: RT-2, title: "execution uses only what the snapshot holds", checked: execution, evidence: structural, gap: by_construction, proof: "regression: release 1 refuses the store until activation migrates it", reason: "The runtime opens a snapshot only after acceptance, and a store only when its record types match"}
    - {requirement: RT-3, title: "acceptance checks the whole snapshot before anything runs", checked: acceptance, evidence: structural, gap: by_construction, proof: "inspector: a changed leaf is refused; acceptance: a projection the profile selects is gone", reason: "Acceptance refuses the whole snapshot on any failure"}
    - {requirement: RT-4, title: "a sealed snapshot never changes", checked: sealing, evidence: structural, gap: by_construction, proof: "none needed", reason: "Acceptance only reads the snapshot"}
    - {requirement: RT-5, title: "a snapshot means the same on every agent", checked: execution, evidence: comparative, gap: by_construction, proof: "regression: the federation's story leaves the same records when members deliver in another order, twice or late, and a deadline is noticed days later; runtime: a workflow with two paths takes every event in trail order", reason: "The runtime chooses when it delivers, how often it relays and when it notices a deadline. None of these choices changes a record. Every subdomain's trail fixes the order"}
    - {requirement: RT-6, title: "where the declarations are silent, the run refuses", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: an unknown word is refused; runtime: an outcome its step does not route stops the run", reason: "The runtime refuses or stops where the plan gives no answer"}
    - {requirement: RT-7, title: "effects leave only through declared surfaces", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a run makes only the changes its operation declares", reason: "A run commits the changes its workflow claims, and nothing else"}
    - {requirement: RT-8, title: "evidence is written as the decision is made", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "runtime: every run leaves its record, a refused one included", reason: "Each run writes one record, a refused start included"}
    - {requirement: RT-9, title: "where the declarations are silent, the run refuses", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a component the snapshot lacks stops the run; runtime: an operation the snapshot does not declare is refused", reason: "Same as EX-14"}
    - {requirement: RT-10, title: "the runtime carries nothing between runs", checked: execution, evidence: structural, gap: by_construction, proof: "regression: the game's failed append, second request and request identity cases pass on the sealed binding", reason: "Each call of a component gets a fresh instance. What outlives a run sits in the governed store, and no run opens an earlier record to decide"}
    - {requirement: RT-11, title: "the runtime holds no domain meaning", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a module with an unknown import is refused", reason: "The runtime loads a component only by the digest its binding names, and offers no other way in"}
    - {requirement: RT-12, title: "a snapshot means the same on every agent", checked: execution, evidence: comparative, gap: pending, reason: "RI-2 has one runtime, so nothing compares two"}
    - {requirement: RT-13, title: "the runtime never works out what governs", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a whole plan holds", reason: "Construction settles which rules, grants and routes apply, and the runtime reads them from the plan"}
    - {requirement: RT-14, title: "the runtime serves nothing until everything it rests on is ready", checked: execution, evidence: structural, gap: by_construction, proof: "regression: release 1 refuses the store until activation migrates it; runtime: a handler with a bad module is refused", reason: "At each start the runtime checks the snapshot, its components, its stores and what the platform promises, before it takes a request"}
    - {requirement: RT-15, title: "an operator can stop a workflow at once, and a stop starts nothing", checked: execution, evidence: structural, gap: pending, reason: "The operator has no stop yet. It waits until RI-2 is public (R8)"}
    - {requirement: RT-16, title: "the runtime tells a caller only what a restart cannot take back", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a commit interrupted before the rename leaves the store as it was", reason: "The runtime answers after the commit, never before it"}
```
