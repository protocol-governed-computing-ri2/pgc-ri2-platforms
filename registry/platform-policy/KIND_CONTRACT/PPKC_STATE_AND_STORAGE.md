# PPKC_STATE_AND_STORAGE — Kind contract: state and storage

identity: `platform::PPKC_STATE_AND_STORAGE`

This contract sets the full rules for every `state_and_storage` artifact: which store classes the
platform offers, the platform's own stores, how many writers a store may have, and how one execution
commits its writes. Construction checks every such artifact against this contract, and refuses
anything the contract does not allow.

| | |
|---|---|
| **Restates** | Execution Model, governed state (`3a`) |

## Identity

**Each artifact's identity takes the form `platform::PBST_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers a field, where one does, is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `store_classes` | Yes | The store classes the platform offers, at least one (C3-1) |
| `stores` | Yes | The platform's own stores. Each has a name and a class from `store_classes`. A store may name, in `commits_with`, the store whose transaction its writes join (C13-2). May be empty |
| `writers` | Yes | How many writers a store may have (C3-2) |
| `commit` | Yes | How one execution commits its writes (C3-3) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules within the declaration

**Each store name appears once**, and each store's class is one the platform offers. The field
definitions keep both rules, with `unique` on `stores` and `listed_in` on each store's class.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_STATE_AND_STORAGE
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: state_and_storage
  identity_rules:
    namespace: platform
    pattern: PBST_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile
  fields:
    store_classes:
      position: 1
      required: true
      holds: list
      min_items: 1
      of: one_of
      values: [mutable_record, append_only_log, registry]
    stores:
      position: 2
      required: true
      holds: list
      unique: store
      of: mapping
      fields:
        store: {position: 1, required: true, holds: word}
        class: {position: 2, required: true, holds: one_of, values: [mutable_record, append_only_log, registry], listed_in: store_classes}
        commits_with: {position: 3, required: false, holds: word}
    writers:
      position: 3
      required: true
      holds: one_of
      values: [one_writer, one_writer_per_partition, one_writer_per_conflict_unit]
    commit:
      position: 4
      required: true
      holds: one_of
      values: [step_by_step, one_transaction_per_execution]
    provenance:
      position: 5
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
