# PPKD_SCHEDULING — Kind definition: scheduling

identity: `platform::PPKD_SCHEDULING`

This definition sets the full rules for every scheduling: how the platform schedules
executions, and whether one execution runs independent steps at the same time. Construction checks every such artifact against this definition, and refuses anything
it does not allow.

| | |
|---|---|
| **Restates** | Execution Model §13, ordering (`3a`) |

## Identity

**Each artifact's identity takes the form `platform::PBSH_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `schedule` | Yes | How the platform schedules executions (C2-1) |
| `independent_steps` | Yes | Whether one execution runs independent steps at the same time (C2-3) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Machine block

```yaml
envelope:
  identity: platform::PPKD_SCHEDULING
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: scheduling, namespace: platform, pattern: PBSH_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile_and_environment_profile}
  fields:
    schedule: {position: 1, required: true, holds: one_of, values: [serial_one_worker, serial_in_each_domain, parallel_several_workers]}
    independent_steps: {position: 2, required: true, holds: one_of, values: [never, where_the_workflow_declares_independence]}
    provenance:
      position: 3
      required: true
      holds: mapping
      fields:
        seed: {position: 1, required: true, holds: identity}
        items: {position: 2, required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
