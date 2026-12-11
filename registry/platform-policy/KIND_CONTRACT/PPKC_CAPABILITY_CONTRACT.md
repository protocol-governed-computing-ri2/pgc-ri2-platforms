# PPKC_CAPABILITY_CONTRACT — Kind contract: capability contract

identity: `platform::PPKC_CAPABILITY_CONTRACT`

This contract sets the full rules for every `capability_contract` artifact: one step of an operation: its inputs, the blocks it runs, the capability that realizes it, and its outcomes. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Capability Standard (`3d`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `inputs` | Yes | Each input, in the field language (O-1) |
| `blocks` | Yes | The blocks it runs, in order (O-1) |
| `outcomes` | Yes | Its closed set of outcomes, each with its outputs (O-1, C-2) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Machine block

```yaml
envelope:
  identity: platform::PPKC_CAPABILITY_CONTRACT
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: capability_contract
  identity_rules:
    namespace: domain
    pattern: DBCC_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    inputs: {position: 1, required: true, holds: field_definitions}
    blocks: {position: 2, required: true, holds: list, min_items: 1, of: one_of, values: [check, form, look_up, resolve, read, query, claim, release, write, change, remove, record]}
    outcomes:
      position: 3
      required: true
      holds: list
      min_items: 1
      unique: outcome
      of: mapping
      fields:
        outcome: {position: 1, required: true, holds: word}
        failure: {position: 2, required: true, holds: yes_no}
        outputs: {position: 3, required: true, holds: field_definitions}
    provenance:
      position: 4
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
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
