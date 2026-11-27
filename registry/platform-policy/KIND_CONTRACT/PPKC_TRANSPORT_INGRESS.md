# PPKC_TRANSPORT_INGRESS — Kind contract: transport ingress

identity: `platform::PPKC_TRANSPORT_INGRESS`

This contract sets the full rules for every `transport_ingress` artifact: how a request enters the domain through the interaction boundary: the operation identity, who it admits, and how it normalizes what the caller sent. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `transport_ingress`, code `DBTI`, lane domain behavior |
| **Restates** | Governed Interaction Boundary (`5a`) §6 and §8 |

## Identity

**Each artifact's identity takes the form `<domain>::DBTI_<NAME>`.** `<domain>` is the domain's own
namespace, such as `collatz_conjecture`. `<NAME>` comes from the ledger, in capitals.

## Governance

**Each artifact names what governs it:** the domain profile that judges it. It may never write `governed_by: genesis`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `operation_identity` | Yes | The public name the boundary resolves (B-6) |
| `intent` | Yes | The intent it admits a request into (O-1) |
| `authorization` | Yes | The CEL condition over the actor and the request, the refusal note, and when it is checked. The condition names the actors it admits: a contract never refers to a participant (B-5). Its `account` names the object type and field that find the caller's account by the caller's identity, and `if_none` says whether a caller with no account is refused or admitted. Only an operation that creates the account admits one. When it names `on_record`, it also names the `account`. Each record the request names must belong to that account (B-5) |
| `normalization` | Yes | How each entry the caller sent becomes an input of the intent (P-3, O-1). An operation that takes no entries gives an empty list |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**N1: an ingress carries its intent's name.** `DBTI_<NAME>` admits requests for `DBIN_<NAME>`. Construction refuses a name that does not mirror its reference.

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
  identity: platform::PPKC_TRANSPORT_INGRESS
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: transport_ingress
  identity_rules:
    namespace: domain
    pattern: DBTI_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    operation_identity: {required: true, holds: word}
    intent: {required: true, holds: reference, to_kind: intent}
    authorization:
      required: true
      holds: mapping
      fields:
        when: {required: true, holds: text}
        refuses_with: {required: true, holds: text}
        checked: {required: true, holds: fixed, value: before_the_entries}
        account:
          required: false
          holds: mapping
          fields:
            object_type: {required: true, holds: reference, to_kind: object_type}
            field: {required: true, holds: word}
            if_none: {required: true, holds: one_of, values: [refuse, admit]}
        on_record:
          required: false
          holds: list
          min_items: 1
          of: mapping
          fields:
            input: {required: true, holds: word}
            object_type: {required: true, holds: reference, to_kind: object_type}
    normalization:
      required: true
      holds: list
      of: mapping
      fields:
        input: {required: true, holds: word}
        from: {required: true, holds: text}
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
