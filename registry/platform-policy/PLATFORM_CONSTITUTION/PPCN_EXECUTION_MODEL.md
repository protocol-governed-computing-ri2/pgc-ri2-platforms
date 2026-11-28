# PPCN_EXECUTION_MODEL — Constitution: execution

identity: `platform::PPCN_EXECUTION_MODEL`

This constitution sets how a run behaves. Execution carries out what the sealed snapshot already
decided. It moves only on declared outcomes, by routing the snapshot holds, and refuses wherever the
declarations give no answer. It decides nothing of its own.

| | |
|---|---|
| **Kind** | `platform_constitution`, code `PPCN` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Restates** | Execution Model (`3a`) |
| **Obligations** | EX-1 to EX-21, every requirement of `3a` with EX-19 to EX-21 from the `v2` draft |
| **Standard revision** | `06749db` |
| **Applies to** | Artifacts in all four lanes |

## What it holds

**Execution originates nothing.** Every step carries out behavior the snapshot already holds.

**Routing comes from the snapshot alone**, and only a declared outcome moves a run forward.

**An undeclared or unrouted outcome stops the run**, at every level of a composition. So does a
result that does not fit its contract.

**Where the declarations are silent, the run refuses.** Nothing retries, falls back or picks a
default on its own.

**Only a store's owner writes it**, every effect leaves through a declared surface, an event never
starts a run, and how a request arrived changes nothing.

**Every run leaves evidence of its path**, so a stranger can check it against the snapshot.

## How each requirement is enforced

**The machine block's `enforcement` holds one row for each requirement of part `3a`.** A row
names where the rule runs, and the condition the checker reports when it refuses. A row with no
condition names its gap instead: `pending` when a later activity or slice refuses it,
`by_construction` when construction's own code makes it hold, and `not_platform` when it binds
the standard. A refusal names the row by its constitution and requirement:
`platform::PPCN_EXECUTION_MODEL#EX-1`. Read each requirement
in part `3a` of the standard, at the revision this constitution names.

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
  standard_revision: "06749db"
  enforcement:
    - {requirement: EX-1, title: "execution uses only what the snapshot holds", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: EX-2, title: "routing comes from the snapshot alone", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: EX-3, title: "routing comes from the snapshot alone", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: EX-4, title: "routing comes from the snapshot alone", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: EX-5, title: "an undeclared or unrouted outcome stops the run", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: the plan check tests; regression: an outcome its step does not route stops the run", reason: "The runtime routes only an outcome its step declares. Any other outcome stops the run as a closure failure, and nothing is committed"}
    - {requirement: EX-6, title: "where the declarations are silent, the run refuses", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: EX-7, title: "a step's inputs come from declared references", checked: construction.structure, refuses_when: step_input_unresolved, evidence: observational, reason: "Each workflow step names where each input comes from. Construction refuses a reference that resolves to nothing, a missing required input, or a value that holds something else, so execution never searches"}
    - {requirement: EX-8, title: "every change is a governed transition", checked: construction.throughout, evidence: structural, gap: pending, reason: "Transitions happen at execution"}
    - {requirement: EX-9, title: "only a store's owner writes it", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: EX-10, title: "effects leave only through declared surfaces", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: EX-11, title: "an event never starts a run", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: EX-12, title: "a step's result fits its contract", checked: execution, evidence: structural, gap: pending, reason: "Execution does not exist yet. It claimed `step_result_misfits_contract`, which nothing evaluates"}
    - {requirement: EX-13, title: "how a request arrived changes nothing", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: EX-14, title: "where the declarations are silent, the run refuses", checked: execution, evidence: structural, gap: by_construction, proof: "regression: a module the store lacks stops the run; an entry the operation does not declare is refused", reason: "The runtime reads every step, module and entry from the sealed snapshot. Where the snapshot gives no answer, it refuses or stops, and never defaults"}
    - {requirement: EX-15, title: "the record classification meets the evidence floor", checked: construction.composition, refuses_when: classification_misses_the_evidence_floor, evidence: observational}
    - {requirement: EX-16, title: "a refusal shows what refused what, and why", checked: construction.throughout, evidence: structural, gap: pending, reason: "Outcomes exist at execution"}
    - {requirement: EX-17, title: "routing comes from the snapshot alone", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: EX-18, title: "an undeclared or unrouted outcome stops the run", checked: execution, evidence: structural, gap: by_construction, proof: "regression: an outcome its step does not route stops the run", reason: "Same as EX-5. Every step of the plan routes by its own declared outcomes, so an outcome with no continuation stops the run at any level"}
    - {requirement: EX-19, title: "a store declares its entities, and an entity keeps its identity", checked: construction.declaration, evidence: structural, gap: added_in_v2, reason: "Proposed v2, Change 7. Each object type declares typed fields and the fields that identify it, and no mutable field can alter that identity (law S1)"}
    - {requirement: EX-20, title: "a relation names its two ends and its cardinality", checked: construction.declaration, evidence: structural, gap: added_in_v2, reason: "Proposed v2, Change 7. Each link type joins two declared object types and states its cardinality (law S3)"}
    - {requirement: EX-21, title: "every state is reachable, and every non-final state has a way out", checked: construction.declaration, evidence: structural, gap: added_in_v2, reason: "Proposed v2, Change 8. The ledger checker and the object type contract refuse an unreachable state and a trapping one (law S4)"}
  conditions:
    - condition: step_input_unresolved
      over: candidates
      kind: workflow
      let:
        - name: steps
          value: 'as_list(get(x, "declaration.steps"))'
        - name: asked
          value: 'get(x, "declaration.intent") in admitted ? get(admitted[x.declaration.intent], "declaration.inputs") : null'
      each: 'steps.filter(s, get(s, "contract") in admitted && get(admitted[s.contract], "declaration.inputs") != null)'
      check: 'keys(admitted[it.contract].declaration.inputs).filter(k, admitted[it.contract].declaration.inputs[k].required == true).all(k, k in as_list(get(it, "inputs")).map(i, i.input)) && as_list(get(it, "inputs")).all(i, i.input in keys(admitted[it.contract].declaration.inputs) && (i.from == "request" ? asked != null && i.field in keys(asked) && get(asked[i.field], "holds") == get(admitted[it.contract].declaration.inputs[i.input], "holds") && get(asked[i.field], "of") == get(admitted[it.contract].declaration.inputs[i.input], "of") : i.from in admitted && steps.exists(s, get(s, "contract") == i.from && as_list(get(s, "on")).exists(o, get(o, "next") == it.contract)) && steps.filter(s, get(s, "contract") == i.from).all(s, as_list(get(s, "on")).filter(o, get(o, "next") == it.contract).all(o, lookup(as_list(get(admitted[i.from], "declaration.outcomes")), "outcome", o.outcome, "outputs") != null && i.field in keys(lookup(as_list(get(admitted[i.from], "declaration.outcomes")), "outcome", o.outcome, "outputs")) && get(lookup(as_list(get(admitted[i.from], "declaration.outcomes")), "outcome", o.outcome, "outputs")[i.field], "holds") == get(admitted[it.contract].declaration.inputs[i.input], "holds") && get(lookup(as_list(get(admitted[i.from], "declaration.outcomes")), "outcome", o.outcome, "outputs")[i.field], "of") == get(admitted[it.contract].declaration.inputs[i.input], "of")))))'
      at: declaration.steps
      says: 'it.contract + " takes inputs that resolve to nothing, hold something else, or leave a required input out: " + join(as_list(get(it, "inputs")).map(i, i.input + " from " + string(i.from) + "." + i.field), ", ")'
```
