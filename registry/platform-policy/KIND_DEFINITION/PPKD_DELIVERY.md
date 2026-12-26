# PPKD_DELIVERY — Kind definition: delivery

identity: `platform::PPKD_DELIVERY`

This definition sets the full rules for every delivery: how
the platform delivers a domain's events and queued requests to the workflows they start. Construction
checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Event delivery (`3a` §8): RI-2's guarantees E2 to E4 |

## Identity

**Each artifact's identity takes the form `platform::PBDY_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `partitions` | Yes | The number of partitions the platform divides each domain's events into, by the subject of each event. It keeps one cursor per listening workflow and partition (C15-1) |
| `attempts` | Yes | How many times the platform attempts a delivery that stops, before it parks it. The limit covers events, queued requests and their replies (C15-2) |
| `released_by` | Yes | Who releases a parked delivery, and with it the deliveries about the same record that wait behind it (C15-3) |
| `identity_lasts` | Yes | How many seconds a request identity stays good after the platform first binds it. Within them a repeat gets the first outcome. After them the platform refuses it (C15-4) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules within the declaration

**A declared outcome completes a delivery.** A refusal is a declared outcome, so the platform moves
on. Only a run that stops, such as a closure failure or a spent budget, counts as a failed attempt.

**An expired identity never runs again.** The platform keeps every identity it binds, so a very late repeat
is refused and never runs as a new request.

**A parked delivery holds only its own record.** The deliveries with the same partition key wait behind
it on that cursor, and the others flow on.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_DELIVERY
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: delivery, namespace: platform, pattern: PBDY_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
  fields:
    partitions: {position: 1, required: true, holds: number}
    attempts: {position: 2, required: true, holds: number}
    released_by: {position: 3, required: true, holds: one_of, values: [operator]}
    identity_lasts: {position: 4, required: true, holds: number}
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
