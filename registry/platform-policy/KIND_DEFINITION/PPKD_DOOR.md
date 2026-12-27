# PPKD_DOOR — Kind definition: door

identity: `platform::PPKD_DOOR`

This definition sets the full rules for every door: one operation the platform offers to components. A
door is pure, or it observes something outside the run, or it changes it. The definition closes the door's
inputs, outcomes and outputs, says whether the door is deterministic, and names what it reaches. A
platform realization binding (`PERB`) names what does the work. Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Capability (`3d`) |

## Identity

**Each artifact's identity takes the form `platform::PBCS_<NAME>`.** `<NAME>` names the door,
such as `KEYED_HASH`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers a field, where one does, is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `form` | Yes | `pure`, `observes` or `changes`. A pure door works out a value from its inputs. The other two reach an outside system, or a store of the platform's own |
| `serves` | No | The host function a component calls to reach it, such as `mutate_external` |
| `realizes` | No | For the condition evaluator: the form of component contract it realizes, `check`, with the definition that states the form |
| `inputs` | Yes | Each input it takes, defined in the field language. May be empty |
| `outcomes` | Yes | Its closed set of outcomes, at least one. Each names whether it is a failure and the outputs it carries |
| `determinism` | Yes | `deterministic`, or the list of what it captures: `clock`, `random`, `region`, `tier` (B-10), or `outside` for what an outside system answers |
| `reaches` | Yes | Each outside system it reaches. Empty for a pure door |
| `touches` | Yes | The platform's own state it reaches: the storage artifact, the store, and whether it reads, writes or both. Empty for a door that touches none |
| `calls` | Yes | The doors it calls. May be empty |
| `asks` | No | Each request a door to an outside system answers: the request's name, the `blocks` it falls under, whether it `repeats_safely`, and its `request` and `outputs` in the field language |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules that span artifacts

**A door touches only declared stores.** Each `touches` entry names a store that the storage artifact it
points at declares. Construction applies the rule to every door, including those in a baseline that an
amendment changes.

**A door's form says what it reaches.** A pure door reaches no outside system and touches no store. A
door that observes or changes names at least one outside system it reaches, or one store it touches.

**A pure door calls only pure doors,** so nothing a pure door does can reach an effect.
`platform::PPCN_COMPONENT#CP-7` refuses any other call.

**A component reaches a door through its host function, and the evaluator has none.** Each door serves a
host function or realizes a form of component contract, and never both. `platform::PPCN_COMPONENT#CP-14`
states the rule, under `one_effective_realization`. The evaluator realizes every check contract of every
domain. It names the form, because the platform seals before any domain exists.

**Each outcome appears once**, because `outcomes` is `unique` by outcome.

## References

**`realizes`, `reaches`, `touches` and `calls` hold the references.** Each must resolve exactly, to an admitted
artifact of a kind its definition names. `provenance` is a trace field. Construction records it
without resolving it.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_DOOR
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: door, namespace: platform, pattern: PBCS_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
  fields:
    form:
      position: 1
      required: true
      holds: one_of
      values: [pure, observes, changes]
    serves:
      position: 2
      required: false
      holds: word
    realizes:
      position: 3
      required: false
      holds: mapping
      fields:
        definition: {position: 1, required: true, holds: reference, to_kind: kind_definition, reached_by: at_most_one}
        form: {position: 2, required: true, holds: one_of, values: [check]}
    inputs:
      position: 4
      required: true
      holds: field_definitions
    outcomes:
      position: 5
      required: true
      holds: list
      min_items: 1
      unique: outcome
      of: mapping
      fields:
        outcome: {position: 1, required: true, holds: word}
        failure: {position: 2, required: true, holds: yes_no}
        outputs: {position: 3, required: true, holds: field_definitions}
    determinism:
      position: 6
      required: true
      holds: either
      options:
        - {holds: fixed, value: deterministic}
        - holds: mapping
          fields:
            captures: {position: 1, required: true, holds: list, min_items: 1, of: one_of, values: [clock, random, region, tier, outside]}
    reaches:
      position: 7
      required: true
      holds: list
      of: reference
      to_kind: outside_system
      reached_by: any
    touches:
      position: 8
      required: true
      holds: list
      of: mapping
      fields:
        state: {position: 1, required: true, holds: reference, to_kind: storage, reached_by: any}
        store: {position: 2, required: true, holds: word}
        access: {position: 3, required: true, holds: one_of, values: [read, write, read_and_write]}
    calls:
      position: 9
      required: true
      holds: list
      of: reference
      to_kind: door
      reached_by: any
    asks:
      position: 10
      required: false
      holds: list
      min_items: 1
      unique: ask
      of: mapping
      fields:
        ask: {position: 1, required: true, holds: word}
        blocks: {position: 2, required: true, holds: one_of, values: [read, change, write]}
        repeats_safely: {position: 3, required: true, holds: yes_no}
        request: {position: 4, required: true, holds: field_definitions}
        outputs: {position: 5, required: true, holds: field_definitions}
    provenance:
      position: 11
      required: true
      holds: mapping
      fields:
        seed: {position: 1, required: true, holds: identity}
        items: {position: 2, required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  semantic_constraints:
    - touched_store_is_declared
  conditions:
    - condition: declared_effects
      over: block
      each: 'as_list(get(x, "declaration.touches"))'
      check: 'it.state in admitted && as_list(get(admitted[it.state], "declaration.stores")).exists(s, s.store == it.store)'
      at: declaration.touches
      says: '"touched_store_is_declared: " + it.store + " is not a store that " + it.state + " declares"'
    - condition: declared_effects
      over: block
      check: '(get(x, "declaration.form") == "pure") == (size(as_list(get(x, "declaration.reaches"))) + size(as_list(get(x, "declaration.touches"))) == 0)'
      at: declaration.form
      says: '"form_says_what_it_reaches: " + x.envelope.identity + " is " + string(get(x, "declaration.form")) + ", and a pure door reaches no outside system and touches no store, while any other door does one or the other"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
