# PPPJ_EXECUTION_PLAN — Projection contract: execution plan

identity: `platform::PPPJ_EXECUTION_PLAN`

The execution plan is everything execution needs to run a request, written in the integer
addresses of the addresses projection. Execution plans, generates and extends no structure
(`3a` §3.1). It reads this plan and dispatches by address (EX-2, D6, D21).

## What it governs

| | |
|---|---|
| **Use** | Running a request: which workflow serves an operation, and each step's inputs, handler and routing |
| **Source** | The admitted ingresses, egresses, workflows, contracts, components, runtime and security bindings, domain constitutions and platform side effects |

## How it is derived

1. For each ingress, an operation: its public name, its ingress, its egress, the workflow that
   names the ingress, the workflow's security binding (`0` before its binding), and the actors its
   namespace declares. Execution starts a run only through a grant of that binding.
2. For each workflow, the inputs its intent declares, its first step, each egress result class,
   and each step:
   - the step's identity, a word, which is its address;
   - the contract or state workflow, and each input with the step it comes from (`0` for the
     request);
   - each outcome with its next step, by its identity, or its end;
   - its handler. A contract that blocks a check runs the domain constitution's rules for the
     operation. Any other contract runs the component that realizes it, with the component its
     runtime binding names, and the credit that binding gives each run: `base`, `per_record` and `per_byte` (`0` before its binding). A
     side effect also names the one platform side effect that `serves`
     the host function it imports, that capability's component, and the bound place.
3. The debug log in force, and the number of lines it keeps, or `0` when none is in force.
4. Write every name as its address. Component digests stay as written. `0` stands for none.

The derivation reads only its source. It reads no clock, no environment and no earlier projection.

## When the derivation refuses

Two components that realize one contract, two workflows that name one ingress, a side effect
import that no platform side effect serves or that several serve, or two debug logs in force. The
plan would have to choose, or would have nothing to name. A component with no runtime binding gets no component, and execution refuses to dispatch
it (`3d` §6).

## Machine block

```yaml
envelope:
  identity: platform::PPPJ_EXECUTION_PLAN
  kind: projection_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  projection: execution_plan
  use: dispatch_by_integer_address
  source: admitted_ingress_egress_workflow_contract_component_runtime_and_security_binding_and_constitution
  carries: [debug_log, operations, workflows]
  omits: [prose, provenance]
  derivation:
    - one_operation_per_ingress_with_the_actors_its_namespace_declares
    - name_each_operation_security_binding
    - one_entry_per_workflow_with_its_steps_inputs_routing_and_handlers
    - link_each_side_effect_import_to_the_platform_capability_that_serves_it
    - name_the_debug_log_and_the_lines_it_keeps
    - write_each_name_as_its_address
  refuses_when: [two_components_realize_one_contract, two_workflows_name_one_ingress, an_import_served_by_no_platform_capability_or_by_several, two_debug_logs_in_force]
  provenance:
    seed: platform::SEED_POLICY_LOCAL_UNSIGNED
    items: [A-5]
```
