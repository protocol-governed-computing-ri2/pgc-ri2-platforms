# PPKD_COMPONENT_CONTRACT — Kind definition: component contract

identity: `platform::PPKD_COMPONENT_CONTRACT`

This definition sets the full rules for every component contract: one step of an atomic workflow. The
contract says what the step takes, what it does and how it may end. It names no component, because the
one that realizes it names the contract. The machine generates each one from a domain's ledger, and
nobody edits it. Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Capability Standard (`3d`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `form` | Yes | `check`, `transform` or `side_effect`. The form says what kind of thing realizes the contract |
| `inputs` | Yes | Each input, in the field language (O-1) |
| `blocks` | Yes | The blocks it runs, in order (O-1) |
| `outcomes` | Yes | Its closed set of outcomes, each with its outputs (O-1, C-2) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules that span artifacts

**Exactly one thing realizes each contract, and the form says which kind.**

| Form | What realizes it |
|---|---|
| `check` | The platform's condition evaluator, which runs the request rules of the domain's constitution |
| `transform` | One transform of the same domain |
| `side_effect` | One side effect of the same domain |

Construction refuses a contract that nothing realizes, one that several things realize, and a check
that a transform or a side effect claims to realize. `platform::PPCN_COMPONENT#CP-14` states the rule, under
`one_effective_realization`.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_COMPONENT_CONTRACT
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: component_contract, namespace: domain, pattern: DBCC_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    form: {position: 1, required: true, holds: one_of, values: [check, transform, side_effect]}
    inputs: {position: 2, required: true, holds: field_definitions}
    blocks: {position: 3, required: true, holds: list, min_items: 1, of: one_of, values: [check, form, look_up, resolve, read, query, claim, release, write, change, remove, record]}
    outcomes:
      position: 4
      required: true
      holds: list
      min_items: 1
      unique: outcome
      of: mapping
      fields:
        outcome: {position: 1, required: true, holds: word}
        failure: {position: 2, required: true, holds: yes_no}
        outputs: {position: 3, required: true, holds: field_definitions}
    provenance:
      position: 5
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
    - condition: closed_contract
      over: block
      check: '(get(x, "declaration.form") == "check") == ("check" in as_list(get(x, "declaration.blocks")))'
      at: declaration.blocks
      says: '"form_fits_blocks: " + x.envelope.identity + " has the form check and runs a check block, or it has another form and runs none"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
