# PPKC_DOMAIN_EVENT — Kind contract: domain event

identity: `platform::PPKC_DOMAIN_EVENT`

This contract sets the full rules for every `domain_event` artifact: a governed fact a workflow announces. An event never triggers anything. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `domain_event`, code `DBEV`, lane domain behavior |
| **Restates** | Execution Model (`3a`) §8 |

## Identity

**Each artifact's identity takes the form `<domain>::DBEV_<NAME>`.** `<domain>` is the domain's own
namespace, such as `collatz_conjecture`. `<NAME>` comes from the ledger, in capitals.

## Governance

**Each artifact names what governs it:** the domain profile that judges it. It may never write `governed_by: genesis`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `event` | Yes | The event's name (O-4) |
| `carries` | Yes | What it carries (O-4) |
| `announced_by` | Yes | The workflow that announces it (O-4) |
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
  identity: platform::PPKC_DOMAIN_EVENT
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: domain_event
  identity_rules:
    namespace: domain
    pattern: DBEV_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    event: {required: true, holds: word}
    carries: {required: true, holds: field_definitions}
    announced_by: {required: true, holds: reference, to_kind: workflow}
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
