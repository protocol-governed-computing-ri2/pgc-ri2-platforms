# PPKC_BUDGET — Kind contract: budget

identity: `platform::PPKC_BUDGET`

This contract sets the full rules for every `budget` artifact: whether each capability carries a
deterministic budget, and the margin each budget holds. Construction checks every such artifact
against this contract, and refuses anything the contract does not allow.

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
| `margin` | No | The number the machine multiplies by the most fuel a component's checks use, to set the budget in its domain binding. Deterministic budgets state it (C10-2) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Machine block

```yaml
envelope:
  identity: platform::PPKC_BUDGET
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: budget
  identity_rules:
    namespace: platform
    pattern: PBBG_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile
  fields:
    budgets: {position: 1, required: true, holds: one_of, values: [none, deterministic_with_routable_exhaustion]}
    margin: {position: 2, required: false, holds: number}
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
