# PPKC_DOMAIN_EVENT — Kind contract: domain event

identity: `platform::PPKC_DOMAIN_EVENT`

This contract sets the full rules for every `domain_event` artifact: a governed fact a workflow announces. An event never triggers anything. The workflow names the
events it announces, because an event is definitional and may refer only to definitional artifacts. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Execution Model (`3a`) §8 |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `event` | Yes | The event's name (O-4) |
| `carries` | Yes | What it carries (O-4) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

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
