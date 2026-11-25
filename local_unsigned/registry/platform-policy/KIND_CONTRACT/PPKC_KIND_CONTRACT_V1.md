# PPKC_KIND_CONTRACT_V1

identity: `platform::PPKC_KIND_CONTRACT_V1`

## Machine block

```yaml
envelope:
  identity: platform::PPKC_KIND_CONTRACT_V1
  version: 1
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
    supersedes: platform::PPKC_KIND_CONTRACT_V0
declaration:
  contract_for: kind_contract
  identity_rules:
    namespace: platform
    pattern: PPKC_<NAME>_V<version>
    name_characters: capitals_digits_underscores
    version_suffix_matches_envelope: true
  governance_assertion: genesis_may_omit
  after_genesis_governed_by: kind_vocabulary
  fields:
    contract_for:
      required: true
      holds: kind
    identity_rules:
      required: true
      holds: mapping
      fields:
        namespace: {required: true, holds: word}
        pattern: {required: true, holds: word}
        name_characters: {required: true, holds: one_of, values: [capitals_digits_underscores]}
        version_suffix_matches_envelope: {required: true, holds: yes_no}
    governance_assertion:
      required: true
      holds: one_of
      values: [genesis_may_omit, required]
    after_genesis_governed_by:
      required: false
      holds: word
    fields:
      required: true
      holds: field_definitions
    closed:
      required: true
      holds: fixed
      value: true
    trace_fields:
      required: true
      holds: list
      of: word
      listed_in: fields
    semantic_constraints:
      required: false
      holds: list
      of: word
    versions:
      required: true
      holds: mapping
      fields:
        new_version_when: {required: true, holds: list, of: word}
        same_version_when: {required: true, holds: list, of: word}
    projection:
      required: true
      holds: word
    conditions:
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        condition: {required: true, holds: word}
        over: {required: true, holds: one_of, values: [block]}
        let:
          required: false
          holds: list
          min_items: 1
          of: mapping
          fields:
            name: {required: true, holds: word}
            value: {required: true, holds: text}
        when: {required: false, holds: text}
        each: {required: false, holds: text}
        check: {required: true, holds: text}
        blame: {required: false, holds: text}
        at: {required: true, holds: word}
        says: {required: true, holds: text}
  closed: true
  trace_fields: []
  versions:
    new_version_when: [any_declaration_field]
    same_version_when: [prose]
  projection: none
```
