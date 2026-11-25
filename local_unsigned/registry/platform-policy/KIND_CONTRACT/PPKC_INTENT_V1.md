# PPKC_INTENT_V1

identity: `platform::PPKC_INTENT_V1`

## Machine block

```yaml
envelope:
  identity: platform::PPKC_INTENT_V1
  version: 1
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
    supersedes: platform::PPKC_INTENT_V0
declaration:
  contract_for: intent
  identity_rules:
    namespace: domain
    pattern: DBIN_<NAME>_V<version>
    name_characters: capitals_digits_underscores
    version_suffix_matches_envelope: true
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    operation: {required: true, holds: word}
    inputs: {required: true, holds: field_definitions}
    affects:
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        target: {required: true, holds: reference, to_kind: [object_type, link_type]}
        change: {required: true, holds: text}
        from: {required: false, holds: word}
        to: {required: false, holds: word}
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
  laws: [K2]
  versions:
    new_version_when: [any_declaration_field]
    same_version_when: [prose]
  projection: none
```
