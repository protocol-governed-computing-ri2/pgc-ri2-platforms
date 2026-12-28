# PPKD_SUBDOMAIN — Kind definition: subdomain

identity: `platform::PPKD_SUBDOMAIN`

This definition sets the full rules for every subdomain. A subdomain is a bounded part of a
domain, and it owns record types. Each record type, relation type and workflow names its one subdomain,
so the subdomain lists no members. The machine generates each subdomain from a domain's ledger, and
nobody edits it. Construction checks every such artifact against this definition, and refuses anything
it does not allow.

| | |
|---|---|
| **Restates** | Execution Model (`3a`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `subdomain` | Yes | The subdomain's name, as a word (P-1) |
| `purpose` | Yes | One sentence: the business the subdomain covers (P-2) |
| `terms` | No | The subdomain's vocabulary: each term and what it means (T-1) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**M6: a term has one meaning in its subdomain.** Construction refuses a subdomain that lists one
term twice.

**A subdomain is definitional.** Record types, relation types and workflows refer to it. It refers to
nothing, so it never depends on its members.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_SUBDOMAIN
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: subdomain, namespace: domain, pattern: DPSD_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    subdomain: {position: 1, required: true, holds: word}
    purpose: {position: 2, required: true, holds: text}
    terms:
      position: 3
      required: false
      holds: list
      unique: term
      min_items: 1
      of: mapping
      fields:
        term: {position: 1, required: true, holds: text}
        means: {position: 2, required: true, holds: text}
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
