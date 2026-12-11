# PPKC_SCHEDULING — Kind contract: scheduling

identity: `platform::PPKC_SCHEDULING`

This contract sets the full rules for every `scheduling` artifact: how the platform schedules
executions, the unit in which it orders writes, and whether one execution runs independent steps at
the same time. Construction checks every such artifact against this contract, and refuses anything
the contract does not allow.

| | |
|---|---|
| **Restates** | Execution Model §13, ordering (`3a`) |

## Identity

**Each artifact's identity takes the form `platform::PBSC_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `schedule` | Yes | How the platform schedules executions (C2-1) |
| `write_order_unit` | Yes | The unit in which it orders writes to governed state (C2-2) |
| `independent_steps` | Yes | Whether one execution runs independent steps at the same time (C2-3) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Machine block

```yaml
envelope:
  identity: platform::PPKC_SCHEDULING
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: scheduling
  identity_rules:
    namespace: platform
    pattern: PBSC_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile_and_environment_profile
  fields:
    schedule: {position: 1, required: true, holds: one_of, values: [serial_one_worker, parallel_several_workers]}
    write_order_unit: {position: 2, required: true, holds: one_of, values: [whole_store, conflict_unit]}
    independent_steps: {position: 3, required: true, holds: one_of, values: [never, where_the_workflow_declares_independence]}
    provenance:
      position: 4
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
