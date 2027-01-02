# PPCN_PGC_MODEL — Constitution: the PGC model

identity: `platform::PPCN_PGC_MODEL`

This constitution sets what a governed change is. A proposal meets a governed state. A
determination, made under the closure, decides it. The change follows only from that decision, and
leaves evidence. Every activity on the platform has this shape: `determine(S, π, C)`.

| | |
|---|---|
| **Restates** | PGC Model (`1b`) |
| **Obligations** | SM-1 to SM-21, with SM-5a, SM-7a and SM-7b, every requirement of `1b` |

## What it holds

**Every change is a governed transition**, the declarations included.

**The decision comes before the change**, over the complete rule set its closure supplies. Evaluating
a rule changes nothing.

**Consequences compose by dominance.** Refuse beats constrain, and constrain beats admit. Where no
closure can be established, the answer is refuse.

**A refusal is total, and an admitted change never rests half applied.**

**The same state, proposal and closure always give the same determination**, and every
determination leaves evidence a stranger can check.

**Genesis meets its own rules and the profile it claims.** It is exempt from nothing.

**Every proposal names its principal, and construction admits it only with standing.** The
proposal's `proposed_by` names its principal. The claimed profile's `proposers` gives standing,
one list for platform proposals and one for domain proposals.

Most of these rules already have a row in another constitution. The table names where each
one lives.

## Conditions it defines

**This constitution states each rule below as a condition, in the condition language.**
The checker evaluates the condition, and refuses where it finds a violation.

| Condition | Refuses |
|---|---|
| `proposer_without_standing` | Every candidate of a proposal whose `proposed_by` the claimed profile's `proposers` leaves out |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_PGC_MODEL
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [stakeholder]
declaration:
  restates: 1b
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "v2"
  enforcement:
    - {requirement: SM-1, title: "every change is a governed transition", checked: construction.throughout, refuses_when: proposal_carries_policy_artifact, evidence: observational, reason: "Same as GS-7"}
    - {requirement: SM-2, title: "the decision comes before the change", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "Same as AI-4"}
    - {requirement: SM-3, title: "every supplied rule runs, before its effect", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "Same as EN-6"}
    - {requirement: SM-4, title: "a closure is complete before anything is judged", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: a closure failure and a rule refusal", reason: "Same as CA-12"}
    - {requirement: SM-5, title: "rules compose by dominance, in any order", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "Any finding refuses. No rule admits anything"}
    - {requirement: SM-5a, title: "rules compose by dominance, in any order", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "Same as SM-5"}
    - {requirement: SM-6, title: "evaluating a rule changes nothing", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "none needed", reason: "The condition language has no way to change anything"}
    - {requirement: SM-7, title: "a refusal is total, final and never a warning", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "Same as GC-6"}
    - {requirement: SM-7a, title: "an admitted change never rests half applied", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a commit is whole; runtime: a commit to two places is whole wherever its process stops", reason: "A run commits everything or nothing. The effect note tells the platform how an outside change ended"}
    - {requirement: SM-7b, title: "the decision comes before the change", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "Construction builds the closure against the baseline it changes"}
    - {requirement: SM-8, title: "the record classification meets the evidence floor", checked: construction.composition, refuses_when: classification_misses_the_evidence_floor, evidence: observational}
    - {requirement: SM-9, title: "every change is a governed transition", checked: construction.throughout, refuses_when: proposal_carries_policy_artifact, evidence: observational, reason: "Same as GS-7"}
    - {requirement: SM-10, title: "only determinative content must repeat, and only it decides", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: the same proposal twice", reason: "Same as GC-9"}
    - {requirement: SM-11, title: "genesis meets its own rules and its profile", checked: construction.composition, evidence: structural, gap: by_construction, proof: "parity: clean genesis", reason: "Construction judges genesis against its own closure and its claimed profile"}
    - {requirement: SM-12, title: "a stranger can check every record", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "regression: every decision this regression recorded follows again from its record and the sealed snapshot", reason: "A record names its snapshot, each element that governed, the rules in force and each finding. A tool works out the route, the ending and the consequence again. A record holds an input's digest and never its value, so only a holder of the input can evaluate a condition again. For a closure failure the tool checks the recorded basis instead"}
    - {requirement: SM-13, title: "a proposal names its principal, and admission needs standing", checked: construction.admission, refuses_when: proposer_without_standing, evidence: observational}
    - {requirement: SM-14, title: "a later rule never permits what an earlier one rules out", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case; construction: shuffled candidates", reason: "Construction runs every rule of the platform beside every rule of the domain, and any finding refuses"}
    - {requirement: SM-15, title: "a domain or a federation leaves every platform declaration as it was", checked: construction.composition, refuses_when: platform_left_unchanged, evidence: observational, reason: "A child narrows its parent and never edits it. The platform changes only through a proposal of its own"}
    - {requirement: SM-16, title: "every check of a specification ends, on fixed inputs alone", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "regression: the checker evaluates the shared condition cases as construction does", reason: "The condition language reads only the blocks and fixed inputs it is given, and stops at a declared number of steps"}
    - {requirement: SM-17, title: "each rule about runs says how the system enforces it", checked: construction.structure, refuses_when: row_form_and_evidence_disagree, evidence: observational, reason: "Each row of a constitution names its stage, and its condition, its proof or its gap"}
    - {requirement: SM-18, title: "each binding says what it ties, and why anyone should believe it", checked: construction.declaration, refuses_when: stated_fitness, evidence: observational, reason: "A realization states its cost and basis, an identification names what the domain trusts, and a grant rests on a condition of the constitution"}
    - {requirement: SM-19, title: "each business capability belongs to one atomic workflow", checked: construction.composition, refuses_when: one_workflow_per_capability, evidence: observational, reason: "Construction refuses two workflows that serve one capability (K13)"}
    - {requirement: SM-20, title: "a domain specifies every capability its constitution requires, and no other", checked: construction.composition, refuses_when: behavior_within_policy, evidence: observational, reason: "The constitution lists the business capabilities by name, and construction compares the list with the workflows (K12)"}
    - {requirement: SM-21, title: "each workflow and each record type belongs to one subdomain", checked: construction.declaration, refuses_when: one_subdomain, evidence: observational, reason: "Construction refuses a subdomain of another domain (M1)"}
  conditions:
    - condition: proposer_without_standing
      over: block
      let:
        - name: id
          value: 'get(x, "envelope.identity")'
        - name: by
          value: 'string(get(x, "envelope.governance.proposed_by"))'
      when: 'proposer != null && proposed.exists(p, get(p, "envelope.identity") == id)'
      check: 'by == proposer'
      at: envelope.governance.proposed_by
      says: 'string(id) + " names " + by + " as its proposer, and the proposal names " + proposer'
    - condition: proposer_without_standing
      over: candidates
      let:
        - name: side
          value: 'proposed.all(b, starts_with(get(b, "envelope.identity"), "platform::")) ? "platform" : (proposed.all(b, get(b, "envelope.kind") in ["federation_profile", "manifest", "federation_constitution"]) ? "federation" : "domain")'
        - name: may
          value: 'as_list(get(admitted, profile_id + ".declaration.proposers." + side))'
      when: 'proposer != null'
      check: 'proposer in may'
      at: envelope.identity
      says: '"the proposal names proposed_by " + proposer + ", and " + profile_id + " gives it no standing to propose a " + side + " change"'
```
