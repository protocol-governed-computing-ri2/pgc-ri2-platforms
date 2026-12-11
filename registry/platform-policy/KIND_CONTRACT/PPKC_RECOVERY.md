# PPKC_RECOVERY — Kind contract: recovery

identity: `platform::PPKC_RECOVERY`

This contract sets the full rules for every `recovery` artifact: whether the platform records each
execution as a durable attempt, and what it does with an open attempt when it restarts. Construction
checks every such artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Semantic Model §7, partial application (SM-7a) |

## Identity

**Each artifact's identity takes the form `platform::PBRC_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `attempts` | Yes | `not_recorded`, or the durable attempts with what the platform does with an open one on restart (C4-1, C4-2) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules within the declaration

**A restart rule exists only where attempts are recorded.** `attempts` is either `not_recorded`, or
a
mapping that holds `on_restart`. The field definition keeps the two answers together, so a platform
cannot declare a restart rule for attempts it never records.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_RECOVERY
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: recovery
  identity_rules:
    namespace: platform
    pattern: PBRC_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile_and_environment_profile
  fields:
    attempts:
      position: 1
      required: true
      holds: either
      options:
        - {holds: fixed, value: not_recorded}
        - holds: mapping
          fields:
            on_restart: {position: 1, required: true, holds: one_of, values: [resume, discard]}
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
