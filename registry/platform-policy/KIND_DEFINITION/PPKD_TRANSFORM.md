# PPKD_TRANSFORM — Kind definition: transform

identity: `platform::PPKD_TRANSFORM`

This definition sets the full rules for every transform: a value the domain works out. It reads only its
inputs and changes nothing. One artifact holds the interface a workflow calls and the behavior behind it. The
generator writes each one from a domain's rules, and nobody edits it. Construction checks every such artifact
against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Component (`3d`) |

## The fragments of a transform

**Two reserved codes lay out every transform and every side effect.** Each stands exactly once, so its code alone is
its address:

| Code | Fragment | What it holds | Address after the identity |
|---|---|---|---|
| `CC` | Component contract | The interface: what a workflow's step gives, and each outcome with its outputs | `#CC` |
| `BH` | Behavior | What the component may do behind that interface | `#BH` |

**A workflow's step rests on `CC` alone.** It names the transform, gives the inputs `CC` lists and routes the
outcomes `CC` lists. So a new budget in `BH` leaves the workflow as it was.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The
brackets say where each value comes from: a category of rule, the first lines of a change request, or its bindings.

| Field | Required | What it holds |
|---|---|---|
| `CC.inputs` | Yes | Each input, in the field language (Definition) |
| `CC.outcomes` | Yes | Its closed set of outcomes, each with its outputs (Definition) |
| `BH.determinism` | Yes | Always `deterministic` |
| `BH.budget` | Yes | The default steps, whether a request may set them, and the maximum (Definition) |
| `BH.uses` | Yes | Always `none`: a transform calls no door |
| `BH.blocks` | Yes | The building blocks it runs, in order (Definition) |
| `provenance` | Yes | The rules it came from, each by its address and digest. A trace field |

## Rules within the declaration

**A transform reads only its inputs and returns only its outputs.** It names no component: the domain realization
binding (`DERB`) does. So an implementation can change alone.

**A transform serves one workflow (A1).** The step that calls it counts it.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_TRANSFORM
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: transform, namespace: domain, pattern: DBCT_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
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
        determinism: {position: 1, required: true, holds: fixed, value: deterministic}
        budget:
          position: 2
          required: true
          holds: mapping
          fields:
            default_steps: {position: 1, required: true, holds: number}
            request_may_set: {position: 2, required: true, holds: yes_no}
            maximum_steps:
              position: 3
              required: true
              holds: either
              options:
                - {holds: number}
                - {holds: fixed, value: unlimited}
        uses: {position: 3, required: true, holds: fixed, value: none}
        blocks: {position: 4, required: true, holds: list, min_items: 1, of: one_of, values: [form, look_up, resolve, read, query, claim, release, write, change, remove, record]}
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
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
