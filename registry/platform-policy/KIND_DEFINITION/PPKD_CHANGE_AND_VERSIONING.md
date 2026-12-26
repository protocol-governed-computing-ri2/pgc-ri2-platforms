# PPKD_CHANGE_AND_VERSIONING — Kind definition: change and versioning

identity: `platform::PPKD_CHANGE_AND_VERSIONING`

This definition sets the full rules for every change and versioning: how the platform moves
to a new snapshot, and what happens to stored state when a store's schema changes. Construction
checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Snapshot §7, acceptance (`3b`) |

## Identity

**Each artifact's identity takes the form `platform::PBCV_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `switch` | Yes | How the platform moves to a new snapshot (C11-1) |
| `schema_change` | Yes | What happens to stored state when a store's schema changes (C11-2) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Safe changes

**With `safe_changes_only`, the platform makes each change that every stored record already meets,** and
construction refuses any other (law S14):

| A new release may | It may not |
|---|---|
| Add an optional field that holds text, or yes or no. Each stored record takes the empty value | Add a required field, or one with no empty value |
| Make a required field optional, or end a unique rule | Make a field required, give it a unique rule, or change its type, role, form or reference |
| Add a state | Drop a field, or a state in which a record can rest |
| Retire a record type once none of its records remains | Change what identifies a record, who owns it or which subdomain keeps it |

## Machine block

```yaml
envelope:
  identity: platform::PPKD_CHANGE_AND_VERSIONING
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: change_and_versioning, namespace: platform, pattern: PBCV_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
  fields:
    switch: {position: 1, required: true, holds: one_of, values: [stop_and_switch, each_node_accepts_and_switches]}
    schema_change: {position: 2, required: true, holds: one_of, values: [not_allowed, safe_changes_only, migration_declared_by_transformation]}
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
