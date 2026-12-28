# PPKD_BUDGET — Kind definition: budget

identity: `platform::PPKD_BUDGET`

This definition sets the full rules for every budget: whether each capability carries a
deterministic budget. Each run earns its fuel from the data it is handed, as its domain binding
states (B1). Construction checks every such artifact
against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Runtime §12 and parking-lot item P13 |

## Identity

**Each artifact's identity takes the form `platform::PBBG_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `budgets` | Yes | `none`, or deterministic budgets with a routable `BUDGET_EXHAUSTED` outcome (C10-1) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Machine block

```yaml
envelope:
  identity: platform::PPKD_BUDGET
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: budget, namespace: platform, pattern: PBBG_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
  fields:
    budgets: {position: 1, required: true, holds: one_of, values: [none, deterministic_with_routable_exhaustion]}
    provenance:
      position: 2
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
