# PPKC_LISTENER — Kind contract: listener

identity: `platform::PPKC_LISTENER`

This contract sets the full rules for every `listener` artifact: how the platform delivers a
domain's events to the operations they start. Construction checks every such artifact against this
contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Event delivery (`3a` §8): RI-2's guarantees E2 to E4 |

## Identity

**Each artifact's identity takes the form `platform::PBLS_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `partitions` | Yes | The number of partitions the listener divides each domain's events into, by the subject of each event. The listener keeps one cursor per listening operation and partition (C15-1) |
| `attempts` | Yes | How many times the listener attempts a delivery that stops, before it parks the event (C15-2) |
| `released_by` | Yes | Who releases a parked event, and with it the events about the same record that wait behind it (C15-3) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules within the declaration

**A declared outcome completes a delivery.** A refusal is a declared outcome, so the listener moves
on. Only a run that stops, such as a closure failure or a spent budget, counts as a failed attempt.

**A parked event holds only its own record.** The events with the same partition key wait behind it
on that cursor, and the others flow on.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_LISTENER
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: listener
  identity_rules:
    namespace: platform
    pattern: PBLS_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile
  fields:
    partitions: {position: 1, required: true, holds: number}
    attempts: {position: 2, required: true, holds: number}
    released_by: {position: 3, required: true, holds: one_of, values: [operator]}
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
