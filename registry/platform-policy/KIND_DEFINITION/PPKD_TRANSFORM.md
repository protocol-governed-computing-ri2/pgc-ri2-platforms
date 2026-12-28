# PPKD_TRANSFORM — Kind definition: transform

identity: `platform::PPKD_TRANSFORM`

This definition sets the full rules for every transform: a value the domain works out. It reads only its
inputs and changes nothing. The machine generates each one from a domain's ledger, and nobody edits it.
Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Capability Standard (`3d`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `realizes` | Yes | The component contract it realizes (C-2). A transform names its contract, never the reverse |
| `inputs` | Yes | Each input (C-2) |
| `outputs` | Yes | Each output (C-2) |
| `outcomes` | Yes | Its closed set of outcomes (C-2) |
| `budget` | Yes | The default steps, whether a request may set them, and the maximum (C-2) |
| `determinism` | Yes | Always `deterministic` |
| `uses` | Yes | Always `none`: a transform calls no door |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**A transform reads only its inputs and returns only its outputs.** It names no component: the domain realization binding (`DERB`) does.

**N1: a transform carries the name of the contract it realizes.** `DBCT_<NAME>` realizes `DBCC_<NAME>`. Construction refuses a name that does not mirror its reference.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_TRANSFORM
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: transform, namespace: domain, pattern: DBCT_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    realizes: {position: 1, required: true, holds: reference, to_kind: component_contract, reached_by: at_most_one}
    inputs: {position: 2, required: true, holds: field_definitions}
    outputs: {position: 3, required: true, holds: field_definitions}
    outcomes:
      position: 4
      required: true
      holds: list
      min_items: 1
      unique: outcome
      of: mapping
      fields:
        outcome: {position: 1, required: true, holds: word}
        failure: {position: 2, required: true, holds: yes_no}
        outputs: {position: 3, required: true, holds: field_definitions}
    budget:
      position: 5
      required: true
      holds: mapping
      fields:
        default_steps: {position: 1, required: true, holds: number}
        request_may_set: {position: 2, required: true, holds: yes_no}
        maximum_steps:
          position: 3
          required: true
          holds: either
          options:
            - {holds: number}
            - {holds: fixed, value: unlimited}
    determinism: {position: 6, required: true, holds: fixed, value: deterministic}
    uses: {position: 7, required: true, holds: fixed, value: none}
    provenance:
      position: 8
      required: true
      holds: mapping
      fields:
        ledger: {position: 1, required: true, holds: identity}
        answers:
          position: 2
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            question: {position: 1, required: true, holds: word}
            digest: {position: 2, required: true, holds: digest}
  closed: true
  trace_fields: [provenance]
  conditions:
    - condition: name_mirrors_its_reference
      over: block
      when: 'has(x.declaration.realizes)'
      check: 'identity_name(x.envelope.identity) == identity_name(x.declaration.realizes)'
      at: envelope.identity
      says: '"N1: " + x.envelope.identity + " realizes contract " + x.declaration.realizes + ", so its name ends in " + identity_name(x.declaration.realizes)'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
