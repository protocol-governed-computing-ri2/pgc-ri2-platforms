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
  versions:
    new_version_when: [any_declaration_field]
    same_version_when: [prose]
  projection: none
  conditions:
    - condition: declaration_value_misfits_contract
      over: block
      each: 'as_list(get(x, "declaration.affects")).filter(a, a.target in admitted && admitted[a.target].envelope.kind == "link_type")'
      check: '!has(it.from) && !has(it.to)'
      at: declaration.affects
      says: '"K2: " + it.target + " is a link, so it has no state"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'as_list(get(x, "declaration.affects")).filter(a, a.target in admitted && admitted[a.target].envelope.kind == "object_type" && (has(a.from) || has(a.to)))'
      check: 'admitted[it.target].declaration.lifecycle.transitions.exists(t, get(t, "from") == get(it, "from") && t.to == get(it, "to") && t.by == x.declaration.operation)'
      at: declaration.affects
      says: '"K2: " + it.target + " declares no transition from " + string(get(it, "from")) + " to " + string(get(it, "to")) + " by " + x.declaration.operation'
```
