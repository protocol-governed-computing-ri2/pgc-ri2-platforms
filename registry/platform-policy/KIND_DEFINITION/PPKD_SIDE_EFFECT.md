# PPKD_SIDE_EFFECT — Kind definition: side effect

identity: `platform::PPKD_SIDE_EFFECT`

This definition sets the full rules for every side effect: an action of the domain outside the run. One
artifact holds the interface a workflow calls and the behavior behind it. The generator writes each one from a
domain's rules, and nobody edits it. Construction checks every such artifact against this definition, and refuses
anything it does not allow.

| | |
|---|---|
| **Restates** | Component (`3d`) and Domain Profiles (`6c`) §6 |

## The fragments of a side effect

**A side effect holds the two fragments a transform holds,** and `platform::PPKD_TRANSFORM` says what each is for:

| Code | Fragment | What it holds | Address after the identity |
|---|---|---|---|
| `CC` | Component contract | The interface: what a workflow's step gives, and each outcome with its outputs | `#CC` |
| `BH` | Behavior | What the component may do behind that interface | `#BH` |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The
brackets say where each value comes from: a category of rule, the first lines of a change request, or its bindings.

| Field | Required | What it holds |
|---|---|---|
| `CC.inputs` | Yes | Each input, in the field language (Definition, Action) |
| `CC.outcomes` | Yes | Its closed set of outcomes, each with its outputs (Action) |
| `BH.effect` | Yes | The store it reads or writes (Definition); or the external effect: whether it observes or mutates, the outside system it `reaches`, and its `mode` or what it `asks`, a request that a door it uses declares (Action), and `unknown`, the outcome it gives when nobody can say whether the change happened; or `reads: domain_secret`, for a computation that hashes values with the domain's secret through the platform's keyed-hash door (Definition) |
| `BH.determinism` | Yes | `deterministic`, or what it captures: `clock`, `random`, or `outside` for what an outside system answers |
| `BH.idempotent` | Yes | Whether a repeated call changes nothing more (bindings) |
| `BH.uses` | Yes | The doors its component calls. May be empty |
| `BH.blocks` | Yes | The building blocks it runs, in order (Action) |
| `provenance` | Yes | The rules it came from, each by its address and digest. A trace field |

## Rules within the declaration

**A copied side effect inherits no authority.** It names no component: the domain realization binding (`DERB`)
does. So an implementation can change alone.

**A side effect serves one workflow (A1).** The step that calls it counts it.

**The target permits the effect.** An outside system says whether a domain may observe it, change it or
both. Construction refuses a side effect that does more, and one that uses no door reaching its target.

**An outside change can end uncertain (X1).** A side effect that changes an outside system, and is unsafe to
repeat, names one of its failing outcomes in `unknown`. The run then ends in an outcome that says so,
and nobody repeats the change blindly.

**A side effect that reads the domain's secret uses exactly the `keyed_hash` door, and is deterministic.**
It works out values with the domain's secret, which only the platform's keyed-hash door holds, so a
replay with the same secret gives the same values. A side effect that uses `keyed_hash` declares
that it reads the domain's secret.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_SIDE_EFFECT
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: side_effect, namespace: domain, pattern: DBCS_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    CC:
      position: 1
      required: true
      holds: mapping
      fields:
        inputs: {position: 1, required: true, holds: field_definitions}
        outcomes:
          position: 2
          required: true
          holds: list
          min_items: 1
          unique: outcome
          of: mapping
          fields:
            outcome: {position: 1, required: true, holds: word}
            failure: {position: 2, required: true, holds: yes_no}
            outputs: {position: 3, required: true, holds: field_definitions}
    BH:
      position: 2
      required: true
      holds: mapping
      fields:
        effect:
          position: 1
          required: true
          holds: either
          options:
            - holds: mapping
              fields:
                store: {position: 1, required: true, holds: word}
                access: {position: 2, required: true, holds: one_of, values: [read, write, read_and_write]}
            - holds: mapping
              fields:
                external: {position: 1, required: true, holds: one_of, values: [observing, mutating]}
                reaches: {position: 2, required: true, holds: reference, to_kind: outside_system, reached_by: any}
                mode: {position: 3, required: false, holds: one_of, values: [append_only, replace]}
                asks: {position: 4, required: false, holds: word}
                removed_by: {position: 5, required: false, holds: text}
                unknown: {position: 6, required: false, holds: word}
            - holds: mapping
              fields:
                reads: {position: 1, required: true, holds: one_of, values: [domain_secret]}
        determinism:
          position: 2
          required: true
          holds: either
          options:
            - {holds: fixed, value: deterministic}
            - holds: mapping
              fields:
                captures: {position: 1, required: true, holds: list, min_items: 1, of: one_of, values: [clock, random, outside]}
        idempotent: {position: 3, required: true, holds: yes_no}
        uses: {position: 4, required: true, holds: list, of: reference, to_kind: door, reached_by: any}
        blocks: {position: 5, required: true, holds: list, min_items: 1, of: one_of, values: [form, look_up, resolve, read, query, claim, release, write, change, remove, record]}
    provenance:
      position: 3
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
  fragments:
    - {fragment: CC, count: exactly_one}
    - {fragment: BH, count: exactly_one}
  conditions:
    - condition: declared_effects
      over: block
      each: 'get(x, "declaration.BH.effect.asks") == null ? [] : [get(x, "declaration.BH.effect.asks")]'
      check: 'as_list(get(x, "declaration.BH.uses")).exists(u, u in admitted && as_list(get(admitted[u], "declaration.asks")).exists(a, a.ask == it))'
      at: declaration.BH.effect.asks
      says: '"asks " + it + ", which no door the side effect uses answers"'
    - condition: declared_effects
      over: block
      when: 'get(x, "declaration.BH.effect.external") != null && get(x, "declaration.BH.effect.reaches") in admitted'
      check: 'get(admitted[x.declaration.BH.effect.reaches], "declaration.domains_may") in [x.declaration.BH.effect.external == "observing" ? "observe" : "change", "observe_and_change"]'
      at: declaration.BH.effect.reaches
      says: '"target_permits_it: " + x.envelope.identity + " is " + x.declaration.BH.effect.external + ", and a domain may only " + string(get(admitted[x.declaration.BH.effect.reaches], "declaration.domains_may")) + " " + x.declaration.BH.effect.reaches'
    - condition: declared_effects
      over: block
      when: 'get(x, "declaration.BH.effect.external") != null'
      check: 'as_list(get(x, "declaration.BH.uses")).exists(u, u in admitted && get(admitted[u], "declaration.form") == (x.declaration.BH.effect.external == "observing" ? "observes" : "changes") && get(x, "declaration.BH.effect.reaches") in as_list(get(admitted[u], "declaration.reaches")))'
      at: declaration.BH.uses
      says: '"a_door_reaches_it: " + x.envelope.identity + " is " + x.declaration.BH.effect.external + " " + string(get(x, "declaration.BH.effect.reaches")) + ", and uses no door that reaches it that way"'
    - condition: safe_outside_effect
      over: block
      when: 'get(x, "declaration.BH.effect.external") == "mutating" && (get(x, "declaration.BH.idempotent") == false || get(x, "declaration.BH.effect.unknown") != null)'
      check: 'as_list(get(x, "declaration.CC.outcomes")).exists(o, o.outcome == get(x, "declaration.BH.effect.unknown") && o.failure == true)'
      at: declaration.BH.effect.unknown
      says: '"X1: " + x.envelope.identity + " changes an outside system and is unsafe to repeat, and names no failing outcome for a change nobody can confirm"'
    - condition: declared_effects
      over: block
      when: 'get(x, "declaration.BH.effect.reads") != null'
      check: 'size(as_list(get(x, "declaration.BH.uses"))) == 1 && as_list(get(x, "declaration.BH.uses")).all(u, u in admitted && get(admitted[u], "declaration.serves") == "keyed_hash") && get(x, "declaration.BH.determinism") == "deterministic"'
      at: declaration.BH.effect.reads
      says: '"reads the domain secret, so it uses exactly the keyed_hash door and is deterministic"'
    - condition: declared_effects
      over: block
      when: 'as_list(get(x, "declaration.BH.uses")).exists(u, u in admitted && get(admitted[u], "declaration.serves") == "keyed_hash")'
      check: 'get(x, "declaration.BH.effect.reads") == "domain_secret"'
      at: declaration.BH.uses
      says: '"uses the keyed_hash door, so its effect reads domain_secret"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
