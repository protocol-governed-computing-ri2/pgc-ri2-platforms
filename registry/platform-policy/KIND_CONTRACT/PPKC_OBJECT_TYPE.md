# PPKC_OBJECT_TYPE

identity: `platform::PPKC_OBJECT_TYPE`

## Machine block

```yaml
envelope:
  identity: platform::PPKC_OBJECT_TYPE
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: object_type
  identity_rules:
    namespace: domain
    pattern: DPOT_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    object: {required: true, holds: word}
    subdomain: {required: true, holds: reference, to_kind: subdomain}
    identified_by:
      required: true
      holds: either
      options:
        - {holds: fixed, value: assigned}
        - {holds: fixed, value: keyed_address}
        - {holds: list, of: word, min_items: 1}
    same_when: {required: false, holds: one_of, values: [exactly, ignoring_case_and_repeated_spaces]}
    fields:
      required: true
      holds: list
      unique: name
      of: mapping
      fields:
        name: {required: true, holds: word}
        type: {required: true, holds: one_of, values: [text, identifier, whole_number, yes_no, reference]}
        of: {required: false, holds: reference, to_kind: object_type}
        role: {required: true, holds: one_of, values: [identity, attribute, lifecycle]}
        required: {required: true, holds: yes_no}
        unique_within: {required: false, holds: one_of, values: [service, owner]}
        refuses_with: {required: false, holds: text}
        numbered_within: {required: false, holds: list, of: word, min_items: 1}
    object_owner: {required: false, holds: word}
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
      each: 'x.declaration.fields'
      check: '(it.type == "reference") == has(it.of)'
      at: declaration.fields
      says: '"S8: field " + it.name + (it.type == "reference" ? " is a reference, and names no object type in of" : " names an object type in of, and only a reference does")'
    - condition: declaration_value_misfits_contract
      over: block
      when: 'x.declaration.identified_by != "assigned" && x.declaration.identified_by != "keyed_address"'
      each: 'as_list(x.declaration.identified_by)'
      check: 'x.declaration.fields.exists(f, f.name == it && f.role == "identity")'
      at: declaration.identified_by
      says: '"S1: identified_by names " + it + ", which is not a field with the role identity"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'x.declaration.fields.filter(f, has(f.numbered_within))'
      check: 'it.type == "whole_number" && it.numbered_within.all(n, n != it.name && x.declaration.fields.exists(f, f.name == n))'
      at: declaration.fields
      says: '"S7: " + it.name + " is numbered within " + join(it.numbered_within, ", ") + "; a numbered field is a whole number, within other fields of its type"'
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
```
