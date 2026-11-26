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
    link: {required: true, holds: word}
    from: {required: true, holds: reference, to_kind: object_type}
    to: {required: true, holds: reference, to_kind: object_type}
    cardinality: {required: true, holds: one_of, values: [one_to_one, one_to_many, many_to_many]}
    when_from_goes: {required: true, holds: one_of, values: [ends_the_link, removes_the_other, refuses]}
    when_to_goes: {required: true, holds: one_of, values: [ends_the_link, removes_the_other, refuses]}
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
