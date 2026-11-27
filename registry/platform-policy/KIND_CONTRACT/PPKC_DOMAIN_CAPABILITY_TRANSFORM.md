# PPKC_DOMAIN_CAPABILITY_TRANSFORM — Kind contract: domain capability transform

identity: `platform::PPKC_DOMAIN_CAPABILITY_TRANSFORM`

This contract sets the full rules for every `domain_capability_transform` artifact: a value the domain works out. It reads only its inputs and changes nothing. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `domain_capability_transform`, code `DBCT`, lane domain behavior |
| **Restates** | Capability Standard (`3d`) |

## Identity

**Each artifact's identity takes the form `<domain>::DBCT_<NAME>`.** `<domain>` is the domain's own
namespace, such as `collatz_conjecture`. `<NAME>` comes from the ledger, in capitals.

## Governance

**Each artifact names what governs it:** the domain profile that judges it. It may never write `governed_by: genesis`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `realizes` | Yes | The capability contract it realizes (C-2). An operational artifact names the contract, never the reverse |
| `inputs` | Yes | Each input (C-2) |
| `outputs` | Yes | Each output (C-2) |
| `outcomes` | Yes | Its closed set of outcomes (C-2) |
| `budget` | Yes | The default steps, whether a request may set them, and the maximum (C-2) |
| `determinism` | Yes | Always `deterministic` |
| `imports` | Yes | Always `none`: a transform gets no host imports |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**A transform reads only its inputs and returns only its outputs.** It names no component: the domain execution runtime binding (`DERB`) does.

**N1: a transform carries the name of the contract it realizes.** `DBCT_<NAME>` realizes `DBCC_<NAME>`. Construction refuses a name that does not mirror its reference.

## References

**`provenance` is a trace field.** Construction records it without resolving it. Every other reference resolves to an admitted artifact of the kind its field names.

## Changes

**A change to any declaration field changes the artifact's meaning.** The artifact keeps its
identity, and the change arrives in a new snapshot. Rewording the prose changes no meaning.

## Projection

This kind has no projection of its own. Each artifact appears in the snapshot's kind index and
identity index.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_DOMAIN_CAPABILITY_TRANSFORM
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: domain_capability_transform
  identity_rules:
    namespace: domain
    pattern: DBCT_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    realizes: {required: true, holds: reference, to_kind: capability_contract}
    inputs: {required: true, holds: field_definitions}
    outputs: {required: true, holds: field_definitions}
    outcomes:
      required: true
      holds: list
      min_items: 1
      unique: outcome
      of: mapping
      fields:
        outcome: {required: true, holds: word}
        failure: {required: true, holds: yes_no}
        outputs: {required: true, holds: field_definitions}
    budget:
      required: true
      holds: mapping
      fields:
        default_steps: {required: true, holds: number}
        request_may_set: {required: true, holds: yes_no}
        maximum_steps:
          required: true
          holds: either
          options:
            - {holds: number}
            - {holds: fixed, value: unlimited}
    determinism: {required: true, holds: fixed, value: deterministic}
    imports: {required: true, holds: fixed, value: none}
    provenance:
      required: true
      holds: mapping
      fields:
        ledger: {required: true, holds: identity}
        answers:
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            question: {required: true, holds: word}
            digest: {required: true, holds: digest}
  closed: true
  trace_fields: [provenance]
  conditions:
    - condition: declaration_value_misfits_contract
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
