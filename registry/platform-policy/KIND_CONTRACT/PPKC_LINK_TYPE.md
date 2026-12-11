# PPKC_LINK_TYPE

identity: `platform::PPKC_LINK_TYPE`

## Machine block

```yaml
envelope:
  identity: platform::PPKC_LINK_TYPE
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: link_type
  identity_rules:
    namespace: domain
    pattern: DPLT_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    link: {position: 1, required: true, holds: word}
    subdomain: {position: 2, required: true, holds: reference, to_kind: subdomain}
    from: {position: 3, required: true, holds: reference, to_kind: object_type}
    to: {position: 4, required: true, holds: reference, to_kind: object_type}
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
    - condition: declaration_value_misfits_contract
      over: block
      when: 'get(x, "declaration.subdomain") in admitted'
      check: 'admitted[x.declaration.subdomain].envelope.governance.governed_by == x.envelope.governance.governed_by'
      at: declaration.subdomain
      says: '"M1: " + x.envelope.identity + " names the subdomain " + x.declaration.subdomain + ", which is not of its own domain"'
    - condition: declaration_value_misfits_contract
      over: block
      each: '[x.declaration.from, x.declaration.to].filter(e, e in admitted)'
      check: 'get(admitted[it], "declaration.subdomain") == x.declaration.subdomain'
      at: declaration.subdomain
      says: '"M3: " + x.envelope.identity + " joins " + it + ", which sits in another subdomain; a relation across subdomains is a reference field"'
```
