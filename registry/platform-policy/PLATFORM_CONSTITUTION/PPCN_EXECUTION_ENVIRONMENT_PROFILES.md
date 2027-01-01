# PPCN_EXECUTION_ENVIRONMENT_PROFILES — Constitution: execution environment profiles

identity: `platform::PPCN_EXECUTION_ENVIRONMENT_PROFILES`

This constitution sets what an environment profile may do. An environment decides whether, when,
where and how fast execution happens. It never decides what execution means. The same snapshot,
inputs and starting state give the same governed consequences in every conforming environment.

| | |
|---|---|
| **Restates** | Execution Environment Profiles (`6b`) |
| **Obligations** | EE-1 to EE-8, every requirement of `6b` |

## What it holds

**Governed consequences never vary with the environment.** Two conforming environments give the same
consequences from the same snapshot, inputs and starting state.

**An environment constrains execution and governs nothing.** It adds no kind, category, authority or
determination point, and exempts nothing.

**An undeclared environment fact changes no consequence.** Only the system declares a governed
input.

**Where an environment leaves state or closure unknown, the answer is refuse**, whatever the cause.

## Conditions it defines

**This constitution states each rule below as a condition, in the condition language.**
The checker evaluates the condition, and refuses where it finds a violation.

| Condition | Refuses |
|---|---|
| `placement_role_outside_environment` | A placement uses a role its environment profile does not allow |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_EXECUTION_ENVIRONMENT_PROFILES
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 6b
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "v2"
  enforcement:
    - {requirement: EE-1, title: "a snapshot means the same on every agent", checked: execution, evidence: comparative, gap: pending, reason: "Only one platform seals domain releases, so no second environment runs one. The test on a second platform waits until RI-2 is public (R36)"}
    - {requirement: EE-2, title: "an environment constrains execution and governs nothing", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: undeclared declaration field", reason: "The definition of the environment profile holds no field for a kind, an authority or a determination point"}
    - {requirement: EE-3, title: "an environment constrains execution and governs nothing", checked: construction.declaration, evidence: structural, gap: not_platform, reason: "the text binds the standard"}
    - {requirement: EE-4, title: "an undeclared environment fact changes no consequence", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a module with an unknown import is refused", reason: "A component gets no clock, no random source and no address. The runtime records each value it captures, and a declaration names it"}
    - {requirement: EE-5, title: "an undeclared environment fact changes no consequence", checked: execution, evidence: structural, gap: by_construction, proof: "parity: undeclared declaration field", reason: "The definition of the environment profile holds no field that could turn a fact about the environment into an input of a run"}
    - {requirement: EE-6, title: "a snapshot means the same on every agent", checked: execution, evidence: comparative, gap: pending, reason: "Same as EE-1"}
    - {requirement: EE-7, title: "a closure is complete before anything is judged", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: a closure failure and a rule refusal", reason: "Same as CA-12"}
    - {requirement: EE-8, title: "an environment constrains execution and governs nothing", checked: construction.declaration, evidence: structural, gap: pending, reason: "One node has run every release so far. The signed_federated platform describes several, and its test waits until RI-2 is public (R36)"}
  conditions:
    - condition: placement_role_outside_environment
      over: candidates
      kind: operating_model
      each: 'as_list(x.envelope.governance.governed_by).filter(g, g in admitted && admitted[g].envelope.kind == "environment_profile")'
      check: 'x.declaration.placement.roles.all(r, r in admitted[it].declaration.allows_roles)'
      at: declaration.placement.roles
      says: 'it + " does not allow " + join(x.declaration.placement.roles.filter(r, !(r in admitted[it].declaration.allows_roles)), ", ")'
```
