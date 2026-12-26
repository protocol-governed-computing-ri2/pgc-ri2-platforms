# PPKD_SIDE_EFFECT — Kind definition: side effect

identity: `platform::PPKD_SIDE_EFFECT`

This definition sets the full rules for every side effect: an action of the domain outside the run. The
machine generates each one from a domain's ledger, and nobody edits it. Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Capability Standard (`3d`) and Domain Profiles (`6c`) §6 |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `realizes` | Yes | The component contract it realizes (C-3). A side effect names its contract, never the reverse |
| `inputs` | Yes | Each input (C-1, C-3) |
| `outcomes` | Yes | Its closed set of outcomes (C-3) |
| `effect` | Yes | The store it reads or writes (C-1); or the external effect: whether it observes or mutates, the outside system it `reaches`, and its `mode` or what it `asks`, a request that a door it uses declares (C-3, C-6), and `unknown`, the outcome it gives when nobody can say whether the change happened; or `reads: domain_secret`, for a computation that hashes values with the domain's secret through the platform's keyed-hash door (C-2) |
| `determinism` | Yes | `deterministic`, or what it captures: `clock`, `random`, or `outside` for what an outside system answers |
| `idempotent` | Yes | Whether a repeated call changes nothing more (C-3) |
| `uses` | Yes | The doors its component calls. May be empty |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**A copied side effect inherits no authority.** It names no component: the domain realization binding (`DERB`) does.

**The target permits the effect.** An outside system says whether a domain may observe it, change it or
both. Construction refuses a side effect that does more, and one that uses no door reaching its target.

**An outside change can end uncertain.** A side effect that changes an outside system, and is unsafe to
repeat, names one of its failing outcomes in `unknown`. The run then ends in an outcome that says so,
and nobody repeats the change blindly.

**A side effect that reads the domain's secret uses exactly the `keyed_hash` door, and is deterministic.**
It works out values with the domain's secret, which only the platform's keyed-hash door holds, so a
replay with the same secret gives the same values. A side effect that uses `keyed_hash` declares
that it reads the domain's secret.

**N1: a side effect carries the name of the contract it realizes.** `DBCS_<NAME>` realizes `DBCC_<NAME>`. Construction refuses a name that does not mirror its reference.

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
    realizes: {position: 1, required: true, holds: reference, to_kind: component_contract, reached_by: at_most_one}
    inputs: {position: 2, required: true, holds: field_definitions}
    outcomes:
      position: 3
      required: true
      holds: list
      min_items: 1
      unique: outcome
      of: mapping
      fields:
        outcome: {position: 1, required: true, holds: word}
        failure: {position: 2, required: true, holds: yes_no}
        outputs: {position: 3, required: true, holds: field_definitions}
    effect:
      position: 4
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
      position: 5
      required: true
      holds: either
      options:
        - {holds: fixed, value: deterministic}
        - holds: mapping
          fields:
            captures: {position: 1, required: true, holds: list, min_items: 1, of: one_of, values: [clock, random, outside]}
    idempotent: {position: 6, required: true, holds: yes_no}
    uses: {position: 7, required: true, holds: list, of: reference, to_kind: door, reached_by: any}
    provenance:
      position: 8
      required: true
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
    - condition: declared_effects
      over: block
      each: 'get(x, "declaration.effect.asks") == null ? [] : [get(x, "declaration.effect.asks")]'
      check: 'as_list(get(x, "declaration.uses")).exists(u, u in admitted && as_list(get(admitted[u], "declaration.asks")).exists(a, a.ask == it))'
      at: declaration.effect.asks
      says: '"asks " + it + ", which no door the side effect uses answers"'
    - condition: declared_effects
      over: block
      when: 'get(x, "declaration.effect.external") != null && get(x, "declaration.effect.reaches") in admitted'
      check: 'get(admitted[x.declaration.effect.reaches], "declaration.domains_may") in [x.declaration.effect.external == "observing" ? "observe" : "change", "observe_and_change"]'
      at: declaration.effect.reaches
      says: '"target_permits_it: " + x.envelope.identity + " is " + x.declaration.effect.external + ", and a domain may only " + string(get(admitted[x.declaration.effect.reaches], "declaration.domains_may")) + " " + x.declaration.effect.reaches'
    - condition: declared_effects
      over: block
      when: 'get(x, "declaration.effect.external") != null'
      check: 'as_list(get(x, "declaration.uses")).exists(u, u in admitted && get(admitted[u], "declaration.form") == (x.declaration.effect.external == "observing" ? "observes" : "changes") && get(x, "declaration.effect.reaches") in as_list(get(admitted[u], "declaration.reaches")))'
      at: declaration.uses
      says: '"a_door_reaches_it: " + x.envelope.identity + " is " + x.declaration.effect.external + " " + string(get(x, "declaration.effect.reaches")) + ", and uses no door that reaches it that way"'
    - condition: safe_outside_effect
      over: block
      when: 'get(x, "declaration.effect.external") == "mutating" && (get(x, "declaration.idempotent") == false || get(x, "declaration.effect.unknown") != null)'
      check: 'x.declaration.outcomes.exists(o, o.outcome == get(x, "declaration.effect.unknown") && o.failure == true)'
      at: declaration.effect.unknown
      says: '"X1: " + x.envelope.identity + " changes an outside system and is unsafe to repeat, and names no failing outcome for a change nobody can confirm"'
    - condition: declared_effects
      over: block
      when: 'get(x, "declaration.effect.reads") != null'
      check: 'size(as_list(get(x, "declaration.uses"))) == 1 && as_list(get(x, "declaration.uses")).all(u, u in admitted && get(admitted[u], "declaration.serves") == "keyed_hash") && get(x, "declaration.determinism") == "deterministic"'
      at: declaration.effect.reads
      says: '"reads the domain secret, so it uses exactly the keyed_hash door and is deterministic"'
    - condition: declared_effects
      over: block
      when: 'as_list(get(x, "declaration.uses")).exists(u, u in admitted && get(admitted[u], "declaration.serves") == "keyed_hash")'
      check: 'get(x, "declaration.effect.reads") == "domain_secret"'
      at: declaration.uses
      says: '"uses the keyed_hash door, so its effect reads domain_secret"'
    - condition: name_mirrors_its_reference
      over: block
      when: 'has(x.declaration.realizes)'
      check: 'identity_name(x.envelope.identity) == identity_name(x.declaration.realizes)'
      at: envelope.identity
      says: '"N1: " + x.envelope.identity + " realizes contract " + x.declaration.realizes + ", so its name ends in " + identity_name(x.declaration.realizes)'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
