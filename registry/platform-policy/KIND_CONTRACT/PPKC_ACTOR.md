# PPKC_ACTOR — Kind contract: actor

identity: `platform::PPKC_ACTOR`

This contract sets the full rules for every `actor` artifact: who may call one of the domain's operations, and how the platform knows them. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `actor`, code `DBAC`, lane domain behavior |
| **Restates** | Domain Profiles (`6c`) §5, its boundary exposure |

## Identity

**Each artifact's identity takes the form `<domain>::DBAC_<NAME>`.** `<domain>` is the domain's own
namespace, such as `collatz_conjecture`. `<NAME>` comes from the ledger, in capitals.

## Governance

**Each artifact names what governs it:** the domain profile that judges it. It may never write `governed_by: genesis`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `actor` | Yes | The actor's name, as a word (B-4) |
| `identified_by` | Yes | `declared_name` or `verified_credential` (B-4) |
| `declared_as` | No | The exact name a caller declares, for `declared_name` (B-4) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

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
  identity: platform::PPKC_ACTOR
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: actor
  identity_rules:
    namespace: domain
    pattern: DBAC_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    actor: {required: true, holds: word}
    identified_by: {required: true, holds: one_of, values: [declared_name, verified_credential]}
    declared_as: {required: false, holds: text}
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
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
