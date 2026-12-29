# PPCN_COMPONENT — Constitution: capabilities

identity: `platform::PPCN_COMPONENT`

This constitution sets what a capability is: a unit of behavior reached only through its declared
contract. The contract closes the capability's inputs, outputs and outcomes, and says whether it has
effects and whether it is deterministic. A binding names the component that realizes it, by digest.
On the platform side, a door (`PBCS`) is a capability. A pure door computes, and the others observe or
change an outside system.

| | |
|---|---|
| **Restates** | Component (`3d`) |
| **Obligations** | CP-1 to CP-15, every requirement of `3d` |

## What it holds

**A capability is reached only through its contract**, and the contract closes everything it
exposes.

**A transform never reaches an effect**, directly or through other capabilities. Every effect
passes through a declared side effect.

**A binding is declared by digest, resolves before dispatch, and changes nothing the contract
says.** Any realization of a contract gives the same consequences.

**A result that is not a declared outcome is never routed on**, and a composed step answers for its
contract's whole outcome set.

**A capability grants no authority**, and being reachable is not permission.

## Conditions it defines

**This constitution states each rule below as a condition, in the condition language.**
The checker evaluates the condition, and refuses where it finds a violation.

| Condition | Refuses |
|---|---|
| `transform_reaches_an_effecting_capability` | A pure door calls a door that observes or changes an outside system |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_COMPONENT
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 3d
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "v2"
  enforcement:
    - {requirement: CP-1, title: "a capability is reached only through its contract", checked: execution, evidence: structural, gap: by_construction, proof: "parity: undeclared declaration field", reason: "A step names a transform or a side effect, and calls the interface its CC fragment holds. The binding alone names the component"}
    - {requirement: CP-2, title: "a component contract closes its inputs, outputs and outcomes", checked: construction.structure, refuses_when: closed_contract, evidence: observational, reason: "Each transform and side effect holds its interface once, in its CC fragment: its inputs, and each outcome with its outputs. Construction holds each step to the operation it calls"}
    - {requirement: CP-3, title: "a capability is reached only through its contract", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: an outcome its step does not route stops the run", reason: "The runtime takes a component's outcome and its declared outputs, and nothing else"}
    - {requirement: CP-4, title: "an undeclared or unrouted outcome stops the run", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: an outcome its step does not route stops the run", reason: "The runtime routes only an outcome the step declares. Any other outcome stops the run, and nothing is committed"}
    - {requirement: CP-5, title: "execution uses only what the snapshot holds", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a module with an unknown import is refused; component check: interface", reason: "A component gets all its inputs in one call, and the host links no other source of input"}
    - {requirement: CP-6, title: "a capability is reached only through its contract", checked: execution, evidence: structural, gap: by_construction, proof: "component check: interface; runtime: an outcome its step does not route stops the run", reason: "A component answers with one outcome and its outputs. The host gives each call a fresh instance, so nothing else passes"}
    - {requirement: CP-7, title: "a transform never reaches an effect", checked: construction.declaration, refuses_when: transform_reaches_an_effecting_capability, evidence: observational}
    - {requirement: CP-8, title: "effects leave only through declared surfaces", checked: construction.composition, refuses_when: declared_effects, evidence: observational, proof: "runtime: a module that reaches a record is refused; component check: imports", reason: "An effect leaves only through a door. A side effect names each door it uses, and a door each system it reaches"}
    - {requirement: CP-9, title: "a binding is declared and changes nothing", checked: construction.resolution, evidence: structural, gap: by_construction, proof: "regression: B1: a binding gives its component no base fuel; parity: undeclared declaration field", reason: "Each door, transform and side effect has one realization binding. The binding says how its component is realized, and holds no field that could change what the contract says"}
    - {requirement: CP-10, title: "any realization of a contract gives the same consequences", checked: execution, evidence: comparative, gap: pending, reason: "Each transform and side effect has one component today, so no replacement exists to compare. The component check judges each component against the same declared cases"}
    - {requirement: CP-11, title: "only normative elements govern", checked: construction.composition, refuses_when: governed_by_names_an_element_without_authority, evidence: observational}
    - {requirement: CP-12, title: "a component contract closes its inputs, outputs and outcomes", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a required field left out", reason: "The definitions of the door and the side effect require determinism, which says what the operation captures. The runtime records each captured input by digest"}
    - {requirement: CP-13, title: "every reachable outcome has an answer", checked: construction.structure, refuses_when: routed_outcome, evidence: observational, reason: "Construction compares the routes of each step with the outcomes its operation gives"}
    - {requirement: CP-14, title: "each call has exactly one component in effect", checked: construction.composition, refuses_when: one_effective_realization, evidence: observational, reason: "A step names one transform or side effect, and one binding names its component. Construction refuses a door that both serves a host function and realizes a form of step, or does neither"}
    - {requirement: CP-15, title: "each realization binding states its cost and why it is believed fit", checked: construction.declaration, refuses_when: stated_fitness, evidence: observational, reason: "Each realization binding states a basis: a passing check, or a trust decision. Construction refuses one that states no cost (B1)"}
  conditions:
    - condition: transform_reaches_an_effecting_capability
      over: block
      kind: door
      when: 'get(x, "declaration.form") == "pure"'
      each: 'as_list(get(x, "declaration.calls")).filter(c, c in admitted)'
      check: 'get(admitted[it], "declaration.form") == "pure"'
      at: declaration.calls
      says: 'x.envelope.identity + " is pure and calls " + it + ", which " + string(get(admitted[it], "declaration.form")) + " an outside system"'
```
