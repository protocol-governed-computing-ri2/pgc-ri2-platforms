# PPKC_CHANGE_AND_VERSIONING — Kind contract: change and versioning

identity: `platform::PPKC_CHANGE_AND_VERSIONING`

This contract sets the full rules for every `change_and_versioning` artifact: how the platform moves
to a new snapshot, and what happens to stored state when a store's schema changes. Construction
checks every such artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Snapshot §7, acceptance (`3b`) |

## Identity

**Each artifact's identity takes the form `platform::PBUP_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `switch` | Yes | How the platform moves to a new snapshot (C11-1) |
| `schema_change` | Yes | What happens to stored state when a store's schema changes (C11-2) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Machine block

```yaml
envelope:
  identity: platform::PPKC_CHANGE_AND_VERSIONING
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: change_and_versioning
  identity_rules:
    namespace: platform
    pattern: PBUP_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile
  fields:
    switch: {position: 1, required: true, holds: one_of, values: [stop_and_switch, each_node_accepts_and_switches]}
    schema_change: {position: 2, required: true, holds: one_of, values: [not_allowed, migration_declared_by_transformation]}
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
