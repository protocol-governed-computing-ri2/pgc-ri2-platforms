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
  versions:
    new_version_when: [any_declaration_field]
    same_version_when: [prose]
  projection: none
  conditions:
    - condition: declaration_value_misfits_contract
      over: block
      when: 'x.declaration.identity != "assigned"'
      each: 'as_list(x.declaration.identity)'
      check: 'x.declaration.fields.exists(f, f.name == it && f.role == "identity")'
      at: declaration.identity
      says: '"S1: identity names " + it + ", which is not a field with the role identity"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'x.declaration.lifecycle.initial + x.declaration.lifecycle.final'
      check: 'it in x.declaration.lifecycle.states'
      at: declaration.lifecycle
      says: '"S4: " + it + " is not a declared state"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'x.declaration.lifecycle.transitions'
      check: '(!has(it.from) || it.from in x.declaration.lifecycle.states) && it.to in x.declaration.lifecycle.states'
      at: declaration.lifecycle.transitions
      says: '"S4: transition by " + it.by + " names a state the lifecycle does not declare"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'x.declaration.lifecycle.transitions.filter(t, !has(t.from))'
      check: 'it.to in x.declaration.lifecycle.initial'
      at: declaration.lifecycle.transitions
      says: '"S4: " + it.by + " creates the object in " + it.to + ", which is not initial"'
    - condition: declaration_value_misfits_contract
      over: block
      let:
        - name: reached
          value: 'reachable(x.declaration.lifecycle.transitions.filter(t, has(t.from)).map(t, [t.from, t.to]), x.declaration.lifecycle.initial)'
      each: 'x.declaration.lifecycle.states'
      check: 'it in reached'
      at: declaration.lifecycle.states
      says: '"S4: state " + it + " cannot be reached from an initial state"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'x.declaration.lifecycle.states.filter(s, !(s in x.declaration.lifecycle.final))'
      check: 'x.declaration.lifecycle.transitions.exists(t, has(t.from) && t.from == it && t.to != it)'
      at: declaration.lifecycle.states
      says: '"S4: state " + it + " is not final, and no transition leaves it"'
    - condition: declaration_value_misfits_contract
      over: block
      when: 'has(x.declaration.object_owner)'
      check: 'x.declaration.fields.exists(f, f.name == x.declaration.object_owner)'
      at: declaration.object_owner
      says: '"G1: object_owner " + x.declaration.object_owner + " is not one of its fields"'
    - condition: declaration_value_misfits_contract
      over: block
      when: 'size(artifacts("intent")) > 0'
      each: 'x.declaration.lifecycle.transitions'
      check: 'artifacts("intent").exists(i, i.declaration.operation == it.by && as_list(get(i, "declaration.affects")).exists(a, a.target == x.envelope.identity && get(a, "from") == get(it, "from") && get(a, "to") == it.to))'
      at: declaration.lifecycle.transitions
      says: '"K2: transition by " + it.by + " to " + it.to + " belongs to the affects of no intent"'
```
