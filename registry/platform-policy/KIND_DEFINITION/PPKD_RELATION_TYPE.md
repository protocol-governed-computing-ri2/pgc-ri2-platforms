# PPKD_RELATION_TYPE — Kind definition: relation type

identity: `platform::PPKD_RELATION_TYPE`

This definition sets the full rules for every relation type: a connection between two record types that has
a life of its own, such as a patient's enrollment in a network. A connection with no life of its own
stays a reference field of its record type. The machine generates each one from a domain's ledger, and
nobody edits it. Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Defines** | `relation_type`, code `DPRL` |
| **Restates** | PGC Model (`1b`) and Execution Model (`3a`), governed state |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field.

| Field | Required | What it holds |
|---|---|---|
| `link` | Yes | The word people use for one link |
| `subdomain` | Yes | The subdomain that owns the relation type |
| `from`, `to` | Yes | The record type at each end |
| `cardinality` | Yes | How many records each end may join: one to one, one to many, or many to many |
| `when_from_goes`, `when_to_goes` | Yes | What happens when the record at that end goes: the link ends, the other record goes too, or the platform refuses |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**M1: a relation type names a subdomain of its own domain.**

**M3: a relation type joins record types of its own subdomain.** A connection across subdomains is a
reference field.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_RELATION_TYPE
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: relation_type, namespace: domain, pattern: DPRL_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    link: {position: 1, required: true, holds: word}
    subdomain: {position: 2, required: true, holds: reference, to_kind: subdomain, reached_by: any}
    from: {position: 3, required: true, holds: reference, to_kind: record_type, reached_by: any}
    to: {position: 4, required: true, holds: reference, to_kind: record_type, reached_by: any}
    cardinality: {position: 5, required: true, holds: one_of, values: [one_to_one, one_to_many, many_to_many]}
    when_from_goes: {position: 6, required: true, holds: one_of, values: [ends_the_link, removes_the_other, refuses]}
    when_to_goes: {position: 7, required: true, holds: one_of, values: [ends_the_link, removes_the_other, refuses]}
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
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
  conditions:
    - condition: one_subdomain
      over: block
      when: 'get(x, "declaration.subdomain") in admitted'
      check: 'admitted[x.declaration.subdomain].envelope.governance.governed_by == x.envelope.governance.governed_by'
      at: declaration.subdomain
      says: '"M1: " + x.envelope.identity + " names the subdomain " + x.declaration.subdomain + ", which is not of its own domain"'
    - condition: changes_stay_home
      over: block
      each: '[x.declaration.from, x.declaration.to].filter(e, e in admitted)'
      check: 'get(admitted[it], "declaration.subdomain") == x.declaration.subdomain'
      at: declaration.subdomain
      says: '"M3: " + x.envelope.identity + " joins " + it + ", which sits in another subdomain; a relation across subdomains is a reference field"'
```
