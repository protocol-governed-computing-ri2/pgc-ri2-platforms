# PPPJ_EXECUTION_PLAN_V0 — Projection contract: execution plan

identity: `platform::PPPJ_EXECUTION_PLAN_V0`

The execution plan is everything execution needs to run a request, written in the integer
addresses of the addresses projection. Execution plans, generates and extends no structure
(`3a` §3.1). It reads this plan and dispatches by address (EX-2, D6, D21).

| | |
|---|---|
| **Kind** | `projection_contract`, code `PPPJ` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Projection** | `execution_plan` |
| **Seeded from** | Checklist item A-5 |

## What it governs

| | |
|---|---|
| **Use** | Running a request: which workflow serves an operation, and each step's inputs, handler and routing |
| **Source** | The admitted ingresses, egresses, intents, workflows, contracts, components, runtime bindings, domain constitutions and platform side effects |
| **Carries** | `debug_log`, `operations`, `workflows` |
| **Leaves out** | `prose`, `provenance` |

## How it is derived

1. For each ingress, an operation: its public name, its ingress, its egress, the workflow that
   serves its intent, the ingress again when it declares an authorization, and the actors its
   namespace declares.
2. For each workflow, its intent, the intent's inputs, its first step, each egress result class,
   and each step:
   - the contract, and each input with where it comes from (`0` for the request);
   - each outcome with its next step or its end;
   - its handler. A contract that blocks a check runs the domain constitution's rules for the
     operation. Any other contract runs the component that realizes it, with the module its
     runtime binding names. A side effect also names the one platform side effect that `serves`
     the host function it imports, that capability's module, and the bound place.
3. The debug log in force, and the number of lines it keeps, or `0` when none is in force.
4. Write every name as its address. Module digests stay as written. `0` stands for none.

The derivation reads only its source. It reads no clock, no environment and no earlier projection.

## When the derivation refuses

Two components that realize one contract, two workflows that serve one intent, a side effect
import that no platform side effect serves or that several serve, or two debug logs in force. The
plan would have to choose, or would have nothing to name. A component with no runtime binding gets no module, and execution refuses to dispatch
it (`3d` §6).

## Machine block

```yaml
envelope:
  identity: platform::PPPJ_EXECUTION_PLAN_V0
  version: 0
  kind: projection_contract
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  projection: execution_plan
  use: dispatch_by_integer_address
  source: admitted_ingress_egress_intent_workflow_contract_component_binding_and_constitution
  carries: [debug_log, operations, workflows]
  omits: [prose, provenance]
  derivation:
    - one_operation_per_ingress_with_the_actors_its_namespace_declares
    - one_entry_per_workflow_with_its_steps_inputs_routing_and_handlers
    - link_each_side_effect_import_to_the_platform_capability_that_serves_it
    - name_the_debug_log_and_the_lines_it_keeps
    - write_each_name_as_its_address
  refuses_when: [two_components_realize_one_contract, two_workflows_serve_one_intent, an_import_served_by_no_platform_capability_or_by_several, two_debug_logs_in_force]
  provenance:
    seed: platform::SEED_POLICY_LOCAL_UNSIGNED_V0
    items: [A-5]
```
