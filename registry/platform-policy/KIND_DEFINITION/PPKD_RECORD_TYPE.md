# PPKD_RECORD_TYPE — Kind definition: record type

identity: `platform::PPKD_RECORD_TYPE`

This definition sets the full rules for every record type: one thing the domain remembers, such as an
order. A record type says which fields a record holds, what makes it the same record, which values it
shares with no other, and which states it passes through. The generator writes each one from a
domain's rules, and nobody edits it. Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Defines** | `record_type`, code `DPRT` |
| **Restates** | PGC Model (`1b`) and Execution Model (`3a`), governed state |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The
brackets say where each value comes from: a category of rule, the first lines of a change request, or its bindings.

| Field | Required | What it holds |
|---|---|---|
| `object` | Yes | The word people use for one record, such as `order` (Definition) |
| `subdomain` | Yes | The subdomain that owns the type (bindings) |
| `identified_by` | Yes | What makes a record the same record: `assigned`, an identity the platform gives; `keyed_address`, one it works out from a name; or the fields that hold it (bindings) |
| `same_when` | No | How two values of an identity field count as equal (Constraint) |
| `key` | No | The field by which people find a record. It is unique in every state (Definition) |
| `reserves` | No | Fields that share their unique values: a value one record holds in any of them is taken in all of them (Constraint) |
| `fields` | Yes | Each field: its name, its type, its role, and whether a record needs it (Definition) |
| `fields[].of` | No | For a reference, the record type it points at |
| `fields[].unique_within` | No | Where no two records hold the same value: the whole service, or the records of one owner |
| `fields[].held_in` | No | The states in which a record holds its unique value. Without it, a record holds the value in every state |
| `fields[].refuses_with` | No | What a caller reads when the value is taken |
| `fields[].numbered_within` | No | The fields within which the platform numbers this one |
| `fields[].normalize` | No | How the platform writes a value before it compares or stores it |
| `fields[].names_principal` | No | `true` when the field holds the name or the reference the domain knows a person by (Definition) |
| `fields[].protected` | No | The classes that protect the field, in the domain's own words, such as `contact_details` (Definition) |
| `fields[].awaits_proof` | No | `true` when the field holds a name that a person asked for and has not proved yet (Constraint) |
| `object_owner` | No | The field that holds the record's owner (Definition) |
| `lifecycle` | Yes | The states a record passes through: all of them, those it may start in, those it ends in, and each move between them (Definition) |
| `provenance` | Yes | The rules it came from, each by its address and digest. A trace field |

## Moves and transitions

**A move is a change of state, such as from ordered to cancelled.** The record type lists each move
once.

**A transition is a move together with the workflow that decides it.** Each workflow claims its own
transitions, in its intent. A customer's cancellation and an expired hour both cancel an order: one
move, and two transitions. The record type names no workflow, so a new decision never changes it.

**A workflow claims each erasure too.** The inspector works out from the workflows who may take each
move and who may erase each field.

## Records about a person

**A record is about a person when one of its fields names them, or when its owner's record does.** A
wallet names its user, and the user's record holds the reference to the person. So the wallet is about
that person too. Construction finds each workflow that lets a role change such a record, and asks what the
constitution says about a holder's own record (law G7).

**An account finds a caller only by a field that names a person. A guard compares them with such a
field, or with a name that awaits its proof** (law S13). So a type that people reach by name always says
which field that is.

**A name that awaits its proof decides nothing else.** A person who asks for a new address has not
proved it yet, and a field with `awaits_proof` keeps it until they do. Whoever signs in with that
address passes a guard on the field, and learns nothing but the address itself. The name makes no
record their own, finds no account, and keeps nobody else from it.

## Protected fields

**A field with `protected` reaches a person or a member only by a stated disclosure.** The record type
marks the field with one or more classes. The domain's constitution says who may learn each class, about
whom, and why. `platform::PPCN_EVIDENCE_ATTESTATION_PROVENANCE#EV-22` holds every workflow to those statements (laws P2 to P5).

## Rules within the declaration

- **S1: each identity field has the role identity.** No later change may alter such a field.
- **S4: a record can reach each state, and leave each state that is not final.** A move without `from`
  creates a record, in one of the initial states. The type lists each move once.
- **S7: a numbered field is a whole number,** within other fields of its type.
- **S8: a reference names its record type,** and only a reference names one.
- **S9: a key is unique within the service in every state.**
- **S10: fields share a reservation only when each is unique within the service in every state.**
- **S13: a field that names a person, or that awaits a person's proof, holds text.** It carries one of
  the two marks, never both. A name that awaits its proof is unique within nothing.
- **S11: a live record holds its unique value.** The value is held from the first state on, in each
  state that is not final. No move leads from a state that freed the value to one that holds it.
- **G1: the owner field is one of the type's own fields.**
- **M1: a record type names a subdomain of its own domain.**

## Machine block

```yaml
envelope:
  identity: platform::PPKD_RECORD_TYPE
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: record_type, namespace: domain, pattern: DPRT_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    object: {position: 1, required: true, holds: word}
    subdomain: {position: 2, required: true, holds: reference, to_kind: subdomain, reached_by: any}
    identified_by:
      position: 3
      required: true
      holds: either
      options:
        - {holds: fixed, value: assigned}
        - {holds: fixed, value: keyed_address}
        - {holds: list, of: word, min_items: 1}
    same_when: {position: 4, required: false, holds: one_of, values: [exactly, ignoring_case_and_repeated_spaces]}
    key: {position: 5, required: false, holds: word}
    reserves: {position: 6, required: false, holds: list, min_items: 2, of: word}
    fields:
      position: 7
      required: true
      holds: list
      unique: name
      of: mapping
      fields:
        name: {position: 1, required: true, holds: word}
        type: {position: 2, required: true, holds: one_of, values: [text, identifier, whole_number, yes_no, reference]}
        of: {position: 3, required: false, holds: reference, to_kind: record_type, reached_by: any}
        role: {position: 4, required: true, holds: one_of, values: [identity, attribute, lifecycle]}
        required: {position: 5, required: true, holds: yes_no}
        unique_within: {position: 6, required: false, holds: one_of, values: [service, owner]}
        refuses_with: {position: 7, required: false, holds: text}
        numbered_within: {position: 8, required: false, holds: list, of: word, min_items: 1}
        normalize: {position: 9, required: false, holds: one_of, values: [lower_case_trimmed]}
        held_in: {position: 10, required: false, holds: list, of: word, min_items: 1}
        names_principal: {position: 11, required: false, holds: yes_no}
        protected: {position: 12, required: false, holds: list, of: word, min_items: 1}
        awaits_proof: {position: 13, required: false, holds: yes_no}
    object_owner: {position: 8, required: false, holds: word}
    lifecycle:
      position: 9
      required: true
      holds: mapping
      fields:
        states: {position: 1, required: true, holds: list, of: word, min_items: 1}
        initial: {position: 2, required: true, holds: list, of: word, min_items: 1}
        final: {position: 3, required: true, holds: list, of: word}
        moves:
          position: 4
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            from: {position: 1, required: false, holds: word}
            to: {position: 2, required: true, holds: word}
    provenance:
      position: 10
      required: true
      holds: mapping
      fields:
        rules: {position: 1, required: true, holds: identity}
        from:
          position: 2
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            rule: {position: 1, required: true, holds: word}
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
    - condition: declaration_value_misfits_contract
      over: block
      each: 'x.declaration.fields'
      check: '(it.type == "reference") == has(it.of)'
      at: declaration.fields
      says: '"S8: field " + it.name + (it.type == "reference" ? " is a reference, and names no record type in of" : " names a record type in of, and only a reference does")'
    - condition: owner_checked
      over: block
      each: 'x.declaration.fields.filter(f, get(f, "names_principal") == true)'
      check: 'it.type == "text"'
      at: declaration.fields
      says: '"S13: field " + it.name + " names a person, so it holds text, and it holds " + it.type'
    - condition: owner_checked
      over: block
      each: 'x.declaration.fields.filter(f, get(f, "awaits_proof") == true)'
      check: 'it.type == "text" && get(it, "names_principal") != true && get(it, "unique_within") == null'
      at: declaration.fields
      says: '"S13: field " + it.name + " awaits its proof, so it holds text, names nobody yet and is unique within nothing"'
    - condition: stable_identity
      over: block
      when: 'x.declaration.identified_by != "assigned" && x.declaration.identified_by != "keyed_address"'
      each: 'as_list(x.declaration.identified_by)'
      check: 'x.declaration.fields.exists(f, f.name == it && f.role == "identity")'
      at: declaration.identified_by
      says: '"S1: identified_by names " + it + ", which is not a field with the role identity"'
    - condition: stable_identity
      over: block
      when: 'has(x.declaration.key)'
      check: 'x.declaration.fields.exists(f, f.name == x.declaration.key && has(f.unique_within) && f.unique_within == "service" && !has(f.held_in))'
      at: declaration.key
      says: '"S9: key names " + x.declaration.key + ", which is not a field unique within the service in every state"'
    - condition: invariants_hold
      over: block
      when: 'has(x.declaration.reserves)'
      check: 'x.declaration.reserves.all(r, x.declaration.fields.exists(f, f.name == r && has(f.unique_within) && f.unique_within == "service"))'
      at: declaration.reserves
      says: '"S10: reserves names a field that is not unique within the service"'
    - condition: invariants_hold
      over: block
      each: 'x.declaration.fields.filter(f, has(f.held_in))'
      check: 'has(it.unique_within) && it.held_in.all(s, s in x.declaration.lifecycle.states)'
      at: declaration.fields
      says: '"S11: " + it.name + " names in held_in a state the lifecycle does not declare, or is unique within nothing"'
    - condition: invariants_hold
      over: block
      each: 'x.declaration.fields.filter(f, has(f.held_in))'
      check: 'x.declaration.lifecycle.initial.all(s, s in it.held_in)'
      at: declaration.fields
      says: '"S11: a new record starts in a state that does not hold its " + it.name'
    - condition: invariants_hold
      over: block
      each: 'x.declaration.fields.filter(f, has(f.held_in))'
      check: 'x.declaration.lifecycle.states.all(s, s in x.declaration.lifecycle.final || s in it.held_in)'
      at: declaration.fields
      says: '"S11: a live record, in a state that is not final, does not hold its " + it.name'
    - condition: invariants_hold
      over: block
      each: 'x.declaration.fields.filter(f, has(f.held_in))'
      check: 'x.declaration.lifecycle.moves.all(t, !has(t.from) || !(t.to in it.held_in) || t.from in it.held_in)'
      at: declaration.fields
      says: '"S11: a move leads from a state that freed " + it.name + " to one that holds it"'
    - condition: invariants_hold
      over: block
      each: 'as_list(get(x, "declaration.reserves"))'
      check: 'x.declaration.fields.all(f, f.name != it || !has(f.held_in))'
      at: declaration.reserves
      says: '"S10: " + it + " shares a reservation, so a record holds it in every state"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'x.declaration.fields.filter(f, has(f.numbered_within))'
      check: 'it.type == "whole_number" && it.numbered_within.all(n, n != it.name && x.declaration.fields.exists(f, f.name == n))'
      at: declaration.fields
      says: '"S7: " + it.name + " is numbered within " + join(it.numbered_within, ", ") + "; a numbered field is a whole number, within other fields of its type"'
    - condition: live_lifecycle
      over: block
      each: 'x.declaration.lifecycle.initial + x.declaration.lifecycle.final'
      check: 'it in x.declaration.lifecycle.states'
      at: declaration.lifecycle
      says: '"S4: " + it + " is not a declared state"'
    - condition: live_lifecycle
      over: block
      each: 'x.declaration.lifecycle.moves'
      check: '(!has(it.from) || it.from in x.declaration.lifecycle.states) && it.to in x.declaration.lifecycle.states'
      at: declaration.lifecycle.moves
      says: '"S4: the move to " + it.to + " names a state the lifecycle does not declare"'
    - condition: live_lifecycle
      over: block
      each: 'x.declaration.lifecycle.moves.filter(t, !has(t.from))'
      check: 'it.to in x.declaration.lifecycle.initial'
      at: declaration.lifecycle.moves
      says: '"S4: a new record starts in " + it.to + ", which is not initial"'
    - condition: live_lifecycle
      over: block
      let:
        - name: reached
          value: 'reachable(x.declaration.lifecycle.moves.filter(t, has(t.from)).map(t, [t.from, t.to]), x.declaration.lifecycle.initial)'
      each: 'x.declaration.lifecycle.states'
      check: 'it in reached'
      at: declaration.lifecycle.states
      says: '"S4: state " + it + " cannot be reached from an initial state"'
    - condition: live_lifecycle
      over: block
      each: 'x.declaration.lifecycle.states.filter(s, !(s in x.declaration.lifecycle.final))'
      check: 'x.declaration.lifecycle.moves.exists(t, has(t.from) && t.from == it && t.to != it)'
      at: declaration.lifecycle.states
      says: '"S4: state " + it + " is not final, and no move leaves it"'
    - condition: owner_checked
      over: block
      when: 'has(x.declaration.object_owner)'
      check: 'x.declaration.fields.exists(f, f.name == x.declaration.object_owner)'
      at: declaration.object_owner
      says: '"G1: object_owner " + x.declaration.object_owner + " is not one of its fields"'
    - condition: live_lifecycle
      over: block
      check: 'size(duplicates(x.declaration.lifecycle.moves.map(m, string(get(m, "from")) + " to " + m.to))) == 0'
      at: declaration.lifecycle.moves
      says: '"S4: " + x.envelope.identity + " lists one move twice"'
```
