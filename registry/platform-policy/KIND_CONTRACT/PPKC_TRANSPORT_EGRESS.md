# PPKC_TRANSPORT_EGRESS — Kind contract: transport egress

identity: `platform::PPKC_TRANSPORT_EGRESS`

This contract sets the full rules for every `transport_egress` artifact: how a result leaves the domain through the interaction boundary: the result class of each outcome, and what each outcome carries. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `transport_egress`, code `DBTE`, lane domain behavior |
| **Restates** | Governed Interaction Boundary (`5a`) §7 and §9 |

## Identity

**Each artifact's identity takes the form `<domain>::DBTE_<NAME>`.** `<domain>` is the domain's own
namespace, such as `collatz_conjecture`. `<NAME>` comes from the ledger, in capitals.

## Governance

**Each artifact names what governs it:** the domain profile that judges it. It may never write `governed_by: genesis`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `operation_identity` | Yes | The public name it answers for (B-6) |
| `intent` | Yes | The intent whose outcomes it carries (O-1) |
| `result_classes` | Yes | Each outcome, its result class, and for an outcome that carries one, the sentence a person sees (`says`) (B-6) |
| `normalization` | Yes | How each output becomes what the caller receives (P-3) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**N1: an egress carries its intent's name.** `DBTE_<NAME>` answers for `DBIN_<NAME>`. Construction refuses a name that does not mirror its reference.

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
  identity: platform::PPKC_TRANSPORT_EGRESS
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: transport_egress
  identity_rules:
    namespace: domain
    pattern: DBTE_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    operation_identity: {required: true, holds: word}
    intent: {required: true, holds: reference, to_kind: intent}
    result_classes:
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        outcome: {required: true, holds: word}
        result_class: {required: true, holds: one_of, values: [accepted, refused, invalid, unavailable]}
        says: {required: false, holds: text}
    normalization:
      required: true
      holds: list
      of: mapping
      fields:
        output: {required: true, holds: word}
        to: {required: true, holds: text}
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
      when: 'has(x.declaration.intent)'
      check: 'identity_name(x.envelope.identity) == identity_name(x.declaration.intent)'
      at: envelope.identity
      says: '"N1: " + x.envelope.identity + " names intent " + x.declaration.intent + ", so its name ends in " + identity_name(x.declaration.intent)'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
