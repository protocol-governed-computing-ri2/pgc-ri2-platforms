# PPCN_EXECUTION_MODEL — Constitution: execution

identity: `platform::PPCN_EXECUTION_MODEL`

This constitution sets how a run behaves. Execution carries out what the sealed snapshot already
decided. It moves only on declared outcomes, by routing the snapshot holds, and refuses wherever the
declarations give no answer. It decides nothing of its own.

| | |
|---|---|
| **Restates** | Execution Model (`3a`) |
| **Obligations** | EX-1 to EX-24, every requirement of `3a` |

## What it holds

**Execution originates nothing.** Every step carries out behavior the snapshot already holds.

**Routing comes from the snapshot alone**, and only a declared outcome moves a run forward.

**An undeclared or unrouted outcome stops the run**, at every level of a composition. So does a
result that does not fit its contract.

**Where the declarations are silent, the run refuses.** Nothing retries, falls back or picks a
default on its own.

**Only a store's owner writes it**, every effect leaves through a declared surface, and how a request
arrived changes nothing.

**An event by itself starts nothing.** A run starts on an event only along a path its receiver declares,
under a grant its receiver's policy states.

**Every run leaves evidence of its path**, so a stranger can check it against the snapshot.

## Conditions it defines

**This constitution states each rule below as a condition, in the condition language.**
The checker evaluates the condition, and refuses where it finds a violation.

| Condition | Refuses |
|---|---|
| `step_input_unresolved` | A step takes an input that resolves to nothing or holds something else, or leaves out one its contract requires |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_EXECUTION_MODEL
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 3a
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "v2"
  enforcement:
    - {requirement: EX-1, title: "execution uses only what the snapshot holds", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a whole plan holds", reason: "Same as AI-1"}
    - {requirement: EX-2, title: "routing comes from the snapshot alone", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a route to no step is refused; runtime: an outcome its step does not route stops the run", reason: "The runtime finds each next step by the outcome's address in the sealed plan"}
    - {requirement: EX-3, title: "routing comes from the snapshot alone", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a whole plan holds", reason: "The runtime routes on the outcome alone. A step's route has no field for a payload, a caller or an environment"}
    - {requirement: EX-4, title: "routing comes from the snapshot alone", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a step no route reaches is refused", reason: "The runtime reads the plan and never writes it"}
    - {requirement: EX-5, title: "an undeclared or unrouted outcome stops the run", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: an outcome its step does not route stops the run", reason: "The runtime routes only an outcome its step declares. Any other outcome stops the run as a closure failure, and nothing is committed"}
    - {requirement: EX-6, title: "where the declarations are silent, the run refuses", checked: construction.structure, refuses_when: routed_outcome, evidence: observational, reason: "A failure is an outcome like any other, so each step routes it. The platform adds one path of its own, a parked delivery, and the delivery artifact declares it"}
    - {requirement: EX-7, title: "a step's inputs come from declared references", checked: construction.structure, refuses_when: step_input_unresolved, evidence: observational, reason: "Each workflow step names where each input comes from. Construction refuses a reference that resolves to nothing, a missing required input, or a value that holds something else, so execution never searches"}
    - {requirement: EX-8, title: "every change is a governed transition", checked: construction.structure, refuses_when: declared_transition, evidence: observational, reason: "Each change a workflow claims is a move its record type lists. At a run, the state operation takes only that move, from the state it names"}
    - {requirement: EX-9, title: "only a store's owner writes it", checked: construction.composition, refuses_when: changes_stay_home, evidence: observational, proof: "runtime: a run writes only its subdomain's database", reason: "A workflow changes only record types of its own subdomain. At a run, only the platform's state operations write, and only into that subdomain's store"}
    - {requirement: EX-10, title: "effects leave only through declared surfaces", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a module with an unknown import is refused", reason: "Same as CP-8"}
    - {requirement: EX-11, title: "an event by itself starts nothing", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: an operation with no grant set starts no run; regression: construction refuses a request or event path with no grant", reason: "An event by itself starts nothing. A run may start on an event along a path its receiver declares, under a grant of the receiver"}
    - {requirement: EX-12, title: "a step's result fits its contract", checked: execution, evidence: structural, gap: by_construction, proof: "component check: interface; runtime: an outcome its step does not route stops the run", reason: "The component check runs each component against its contract's cases, and the runtime takes no undeclared outcome"}
    - {requirement: EX-13, title: "how a request arrived changes nothing", checked: execution, evidence: structural, gap: by_construction, proof: "none needed", reason: "A step takes its inputs from the workflow's intent and from earlier steps, so no step can ask how the request arrived"}
    - {requirement: EX-14, title: "where the declarations are silent, the run refuses", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a component the snapshot lacks stops the run; runtime: an operation the snapshot does not declare is refused", reason: "The runtime reads every step, module and entry from the sealed snapshot. Where the snapshot gives no answer, it refuses or stops, and never defaults"}
    - {requirement: EX-15, title: "the record classification meets the evidence floor", checked: construction.composition, refuses_when: classification_misses_the_evidence_floor, evidence: observational}
    - {requirement: EX-16, title: "a refusal shows what refused what, and why", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: a closure failure and a rule refusal leave different consequences", reason: "The record keeps a rule's refusal apart from a workflow's outcome, and a workflow may name an outcome refused"}
    - {requirement: EX-17, title: "routing comes from the snapshot alone", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: an answer that breaks its contract stops the run", reason: "The runtime holds a component's answer to its contract, the outcome and every output, before it routes. The steps in the snapshot say where each outcome leads"}
    - {requirement: EX-18, title: "an undeclared or unrouted outcome stops the run", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: an outcome its step does not route stops the run", reason: "Same as EX-5. Every step of the plan routes by its own declared outcomes, so an outcome with no continuation stops the run at any level"}
    - {requirement: EX-19, title: "a store declares its entities, and an entity keeps its identity", checked: construction.declaration, refuses_when: stable_identity, evidence: observational, reason: "Each record type declares typed fields and the fields that identify it, and no mutable field can alter that identity (law S1)"}
    - {requirement: EX-20, title: "a relation names its two ends and its cardinality", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "regression: S3: a link joins a record type the domain does not declare; regression: S3: a link states no cardinality", reason: "Each relation type joins two declared record types and states its cardinality (law S3)"}
    - {requirement: EX-21, title: "every state is reachable, and every non-final state has a way out", checked: construction.declaration, refuses_when: live_lifecycle, evidence: observational, reason: "The ledger checker and the record type contract refuse an unreachable state and a trapping one (law S4)"}
    - {requirement: EX-22, title: "each step resolves to one operation, in a call form the profile admits", checked: construction.declaration, refuses_when: resolved_step, evidence: observational, reason: "Construction refuses a step of no form or of two, and a form the platform profile leaves out (S1)"}
    - {requirement: EX-23, title: "a workflow takes only the inputs its decision uses", checked: construction.declaration, refuses_when: inputs_serve_decision, evidence: observational, reason: "Construction refuses an input that no change, record or computation uses (K1), and an optional input without its value when empty (K4)"}
    - {requirement: EX-24, title: "a workflow that changes an existing record names it in its key", checked: construction.declaration, refuses_when: named_key, evidence: observational, reason: "Construction refuses a change of an existing record without its key (K10)"}
  conditions:
    - condition: step_input_unresolved
      over: candidates
      kind: atomic_workflow
      let:
        - name: steps
          value: 'as_list(get(x, "declaration.steps"))'
        - name: asked
          value: 'get(x, "declaration.intent.inputs")'
      each: 'steps.filter(s, get(s, "contract") in admitted && get(admitted[s.contract], "declaration.inputs") != null)'
      check: 'keys(admitted[it.contract].declaration.inputs).filter(k, admitted[it.contract].declaration.inputs[k].required == true).all(k, k in as_list(get(it, "inputs")).map(i, i.input)) && as_list(get(it, "inputs")).all(i, i.input in keys(admitted[it.contract].declaration.inputs) && (i.from == "request" ? asked != null && i.field in keys(asked) && get(asked[i.field], "holds") == get(admitted[it.contract].declaration.inputs[i.input], "holds") && get(asked[i.field], "of") == get(admitted[it.contract].declaration.inputs[i.input], "of") : steps.exists(s, get(s, "step") == i.from && (get(s, "ask") != null || (get(s, "contract") != null ? s.contract : get(s, "state")) in admitted) && as_list(get(s, "on")).exists(o, get(o, "next") == it.step)) && steps.filter(s, get(s, "step") == i.from).all(s, get(s, "ask") != null ? (i.field in keys(get(s, "gives")) && get(s.gives[i.field], "holds") == get(admitted[it.contract].declaration.inputs[i.input], "holds")) : as_list(get(s, "on")).filter(o, get(o, "next") == it.step).all(o, lookup(as_list(get(admitted[get(s, "contract") != null ? s.contract : s.state], "declaration.outcomes")), "outcome", o.outcome, "outputs") != null && i.field in keys(lookup(as_list(get(admitted[get(s, "contract") != null ? s.contract : s.state], "declaration.outcomes")), "outcome", o.outcome, "outputs")) && get(lookup(as_list(get(admitted[get(s, "contract") != null ? s.contract : s.state], "declaration.outcomes")), "outcome", o.outcome, "outputs")[i.field], "holds") == get(admitted[it.contract].declaration.inputs[i.input], "holds") && get(lookup(as_list(get(admitted[get(s, "contract") != null ? s.contract : s.state], "declaration.outcomes")), "outcome", o.outcome, "outputs")[i.field], "of") == get(admitted[it.contract].declaration.inputs[i.input], "of")))))'
      at: declaration.steps
      says: 'it.step + " takes inputs that resolve to nothing, hold something else, or leave a required input out: " + join(as_list(get(it, "inputs")).map(i, i.input + " from " + string(i.from) + "." + i.field), ", ")'
```
