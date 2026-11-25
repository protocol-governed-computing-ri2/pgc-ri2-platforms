# PPKC_OBJECT_TYPE_V0

identity: `platform::PPKC_OBJECT_TYPE_V0`

## Machine block

```yaml
envelope:
  identity: platform::PPKC_OBJECT_TYPE_V0
  version: 0
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: object_type
  code: DPOT
  lane: domain_policy
  category: definitional
  identity_rules:
    namespace: domain
    pattern: DPOT_<NAME>_V<version>
    name_characters: capitals_digits_underscores
    version_suffix_matches_envelope: true
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    object: {required: true, holds: word}
    identity:
      required: true
      holds: either
      options:
        - {holds: fixed, value: assigned}
        - {holds: list, of: word, min_items: 1}
    fields:
      required: true
      holds: list
      unique: name
      of: mapping
      fields:
        name: {required: true, holds: word}
        type: {required: true, holds: one_of, values: [text, identifier, whole_number, yes_no]}
        role: {required: true, holds: one_of, values: [identity, attribute, lifecycle]}
        required: {required: true, holds: yes_no}
        unique_within: {required: false, holds: one_of, values: [service, owner]}
        refuses_with: {required: false, holds: text}
    object_owner: {required: false, holds: word}
    store_owner: {required: true, holds: identity}
    lifecycle:
      required: true
      holds: mapping
      fields:
        states: {required: true, holds: list, of: word, min_items: 1}
        initial: {required: true, holds: list, of: word, min_items: 1}
        final: {required: true, holds: list, of: word}
        transitions:
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            from: {required: false, holds: word}
            to: {required: true, holds: word}
            by: {required: true, holds: word}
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
  laws: [S1, S2, S4, G1]
  versions:
    new_version_when: [any_declaration_field]
    same_version_when: [prose]
  projection: none
```
