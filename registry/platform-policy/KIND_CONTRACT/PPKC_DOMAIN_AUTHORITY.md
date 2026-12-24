# PPKC_DOMAIN_AUTHORITY — Kind contract: domain authority

identity: `platform::PPKC_DOMAIN_AUTHORITY`

This contract sets the full rules for every `domain_authority` artifact: a domain's own authority, for a domain that claims one and passes the authority test (DP-3). The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Domain Profiles (`6c`) §4 and Governance Closure and Authority (`2e`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `who` | Yes | Who holds the authority |
| `constituted_by` | Yes | The authority that constituted it |
| `jurisdiction` | Yes | The subjects and decisions it holds |
| `owner` | No | The principal who owns the domain: they hold the role `domain owner` without a holding record, and assign every other role (B-2) |
| `provenance` | Yes | The ledger and the confirmed answer it came from, B-2, by digest. A trace field |

## Machine block

```yaml
envelope:
  identity: platform::PPKC_DOMAIN_AUTHORITY
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: domain_authority
  identity_rules:
    namespace: domain
    pattern: DPAU_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: constituted_by
  fields:
    who: {position: 1, required: true, holds: word}
    constituted_by: {position: 2, required: true, holds: reference, to_kind: authority}
    jurisdiction:
      position: 3
      required: true
      holds: mapping
      fields:
        subjects: {position: 1, required: true, holds: list, min_items: 1, of: kind}
        decisions: {position: 2, required: true, holds: list, min_items: 1, of: word}
    owner: {position: 4, required: false, holds: text}
    provenance:
      position: 5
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
