# PPKD_REALIZATION_BINDING — Kind definition: realization binding

identity: `platform::PPKD_REALIZATION_BINDING`

This definition sets the full rules for every realization binding, on the platform road and on the domain
road. A realization binding names what does the work behind a declaration, and why it is believed fit. It
adds no meaning. Construction checks every such artifact against this definition, and refuses anything it
does not allow.

| | |
|---|---|
| **Defines** | `platform_realization_binding`, code `PERB`, and `domain_realization_binding`, code `DERB` |
| **Restates** | Capability (`3d`) §6 |

## Identity

**A platform binding's identity takes the form `platform::PERB_<NAME>`, and a domain binding's
`<domain>::DERB_<NAME>`.** `<NAME>` is the name of what it binds.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. A field with a road
belongs to that road alone.

| Field | Required | Road | What it holds |
|---|---|---|---|
| `capability` | Yes | Both | What it binds: a door on the platform road, a transform or a side effect on the domain road |
| `component` | Yes | Both | What does the work: a component, by its `digest`. A door the runtime provides itself names that `machine` |
| `basis` | Yes | Both | Why it is believed fit, as below |
| `place` | Yes | Domain | Where it runs, and what it reaches there |
| `base`, `per_record`, `per_byte` | Yes | Domain | The fuel each run of the component earns (B1) |
| `provenance` | Yes | Both | Where it came from. A trace field |

## The basis of fitness

**Each binding states one basis, and construction refuses a binding without one.**

| Basis | Says |
|---|---|
| `check` | The record of a passing component check, by digest |
| `trust` | A trust decision: what it covers, what its maker looked at, and when to look again |

**The place a component runs is no basis.** Construction checks that the binding names a basis. It never
opens the record, because evidence decides nothing. The person who accepts the binding reads the record,
and so does anyone who runs the check again.

## Rules that span artifacts

**N1: a binding carries the name of what it binds.** `DERB_<NAME>` binds `DBCT_<NAME>` or `DBCS_<NAME>`,
and `PERB_<NAME>` binds `PBCS_<NAME>`.

**Each door, transform and side effect has exactly one binding.** Construction counts them once the
binding part arrives, and refuses any other number under `relation_count_wrong`.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_REALIZATION_BINDING
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: platform_realization_binding, namespace: platform, pattern: PERB_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
    - {kind: domain_realization_binding, namespace: domain, pattern: DERB_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    capability:
      position: 1
      required: true
      holds: either
      options:
        - {roads: [platform], holds: reference, to_kind: door, reached_by: exactly_one}
        - {roads: [domain], holds: reference, to_kind: [transform, side_effect], reached_by: exactly_one}
    component:
      position: 2
      required: true
      holds: either
      options:
        - holds: mapping
          fields:
            digest: {position: 1, required: true, holds: digest}
        - roads: [platform]
          holds: mapping
          fields:
            machine: {position: 1, required: true, holds: one_of, values: [runtime]}
    basis:
      position: 3
      required: true
      holds: either
      options:
        - holds: mapping
          fields:
            check: {position: 1, required: true, holds: digest}
        - holds: mapping
          fields:
            trust: {position: 1, required: true, holds: trust_decision}
    place: {position: 4, roads: [domain], required: true, holds: text}
    base: {position: 5, roads: [domain], required: true, holds: number}
    per_record: {position: 6, roads: [domain], required: true, holds: number}
    per_byte: {position: 7, roads: [domain], required: true, holds: number}
    provenance:
      position: 8
      required: true
      holds: either
      options:
        - roads: [platform]
          holds: mapping
          fields:
            seed: {position: 1, required: true, holds: identity}
            items: {position: 2, required: true, holds: list, min_items: 1, of: word}
        - roads: [domain]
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
  conditions:
    - condition: name_mirrors_its_reference
      over: block
      when: 'has(x.declaration.capability)'
      check: 'identity_name(x.envelope.identity) == identity_name(x.declaration.capability)'
      at: envelope.identity
      says: '"N1: " + x.envelope.identity + " binds " + x.declaration.capability + ", so its name ends in " + identity_name(x.declaration.capability)'
    - condition: stated_fitness
      over: block
      when: 'has(x.declaration.base)'
      check: 'x.declaration.base > 0 && x.declaration.per_record >= 0 && x.declaration.per_byte >= 0'
      at: declaration.base
      says: '"B1: " + x.envelope.identity + " gives its component a base of " + string(x.declaration.base) + " fuel and rates of " + string(x.declaration.per_record) + " and " + string(x.declaration.per_byte) + ", and a run needs a base of at least one and rates of at least zero"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
