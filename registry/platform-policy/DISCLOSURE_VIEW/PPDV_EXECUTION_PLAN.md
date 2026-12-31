# PPDV_EXECUTION_PLAN — Disclosure view: execution plan

identity: `platform::PPDV_EXECUTION_PLAN`

The execution plan is everything execution needs to run a request, written in the integer
addresses of the addresses projection. Execution plans, generates and extends no structure
(`3a` §3.1). It reads this plan and dispatches by address (EX-2, D6, D21).

## What it governs

| | |
|---|---|
| **Use** | Running a request: which workflow serves an operation, and each step's inputs, handler and routing |
| **Source** | The admitted workflows, transforms, side effects, realization bindings and identifications, domain constitutions and platform doors |

## How it is derived

1. For each workflow, an operation: its public name, the workflow, the actors its namespace
   declares, and `security`: the workflow whose start paths admit a run, or `0` until the domain's
   binding identifies every one of those actors. Execution starts no run while it is `0`.
2. For each workflow, the inputs its intent declares, its first step, the result class of each
   outcome, and each step:
   - the step's identity, a word, which is its address;
   - the transform, side effect, evaluator or state operation it calls, and each input with the step it comes from (`0` for
     the request). A check step takes every input of the intent;
   - each outcome, one by one, with its next step, by its identity, or its end;
   - its handler. A check runs the tests that its guard lists, in their order: each by its name, with the
     constitution that states it and the entries it tests, or `0` and none for one of the workflow's own. A transform or a side effect runs the component its realization binding names, with the
     credit that binding gives each run: `base`, `per_record` and `per_byte` (`0` before its binding). A
     side effect also names the one platform side effect that `serves`
     the host function it imports, that capability's component, and the bound place.
3. The debug log in force, and the number of lines it keeps, or `0` when none is in force.
4. Write every name as its address. Component digests stay as written. `0` stands for none.

The derivation reads only its source. It reads no clock, no environment and no earlier projection.

## When the derivation refuses

A side effect import that no platform side effect serves or that several serve, or two debug logs in force. The
plan would have to choose, or would have nothing to name. A component with no realization binding gets no component, and execution refuses to dispatch
it (`3d` §6).

## Machine block

```yaml
envelope:
  identity: platform::PPDV_EXECUTION_PLAN
  kind: disclosure_view
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  projection: execution_plan
  use: dispatch_by_integer_address
  source: admitted_workflow_component_realization_binding_identification_and_constitution
  carries: [debug_log, operations, workflows]
  omits: [prose, provenance]
  derivation:
    - one_operation_per_workflow_with_the_actors_its_namespace_declares
    - name_the_workflow_that_admits_a_run_once_every_actor_is_identified
    - one_entry_per_workflow_with_its_steps_inputs_routing_and_handlers
    - link_each_side_effect_import_to_the_platform_capability_that_serves_it
    - name_the_debug_log_and_the_lines_it_keeps
    - write_each_name_as_its_address
  refuses_when: [an_import_served_by_no_platform_capability_or_by_several, two_debug_logs_in_force]
  provenance:
    seed: platform::SEED_POLICY_LOCAL_UNSIGNED
    items: [A-5]
```
