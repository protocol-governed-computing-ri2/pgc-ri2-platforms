# PPKD_STORAGE — Kind definition: storage

identity: `platform::PPKD_STORAGE`

This definition sets the full rules for every storage: the platform's own stores,
and the format of each domain's store. Construction checks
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
| `stores` | Yes | The platform's own stores. Each has a name and a class: `mutable_record` or `append_only_log` (C3-1). A store may name, in `commits_with`, the store whose transaction its writes join (C13-2). May be empty |
| `format` | Yes | The format the platform keeps each domain's store in: `json`, one indented JSON file for each subdomain, or `sqlite`, one SQLite database for each (C3-4). A person reads the first in any editor. Both keep the same records, digests and promises |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules within the declaration

**Each store name appears once.** The field definition keeps this rule, with `unique` on `stores`.

**The model fixes how stores commit, so no field repeats it.** One execution commits all its changes together
(`3f` RC-4), and the committed runs of a domain give the result of some order, one after another (`3f` RC-5).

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
    stores:
      position: 1
      required: true
      holds: list
      unique: store
      of: mapping
      fields:
        store: {position: 1, required: true, holds: word}
        class: {position: 2, required: true, holds: one_of, values: [mutable_record, append_only_log]}
        commits_with: {position: 3, required: false, holds: word}
    format:
      position: 2
      required: true
      holds: one_of
      values: [json, sqlite]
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
