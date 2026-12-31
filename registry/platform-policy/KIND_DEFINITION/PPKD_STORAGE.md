# PPKD_STORAGE — Kind definition: storage

identity: `platform::PPKD_STORAGE`

This definition sets the full rules for every storage: which store classes the platform offers,
the platform's own stores, how many writers a store may have, the unit in which it orders writes,
how one execution commits its writes, and the format of each domain's store. Construction checks
every such artifact against this definition, and refuses anything it does not allow.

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
| `write_order_unit` | Yes | The unit in which the platform orders writes to governed state (C2-2) |
| `commit` | Yes | How one execution commits its writes (C3-3) |
| `format` | Yes | The format the platform keeps each domain's store in: `json`, one indented JSON file for each subdomain, or `sqlite`, one SQLite database for each (C3-4). A person reads the first in any editor. Both keep the same records, digests and promises |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules within the declaration

**Each store name appears once**, and each store's class is one the platform offers. The field
definitions keep both rules, with `unique` on `stores` and `listed_in` on each store's class.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_STORAGE
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: storage, namespace: platform, pattern: PBST_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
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
    write_order_unit:
      position: 4
      required: true
      holds: one_of
      values: [whole_store, conflict_unit]
    commit:
      position: 5
      required: true
      holds: one_of
      values: [step_by_step, one_transaction_per_execution]
    format:
      position: 6
      required: true
      holds: one_of
      values: [json, sqlite]
    provenance:
      position: 7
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
