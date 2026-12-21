# PPKC_STATE_WORKFLOW — Kind contract: state workflow

identity: `platform::PPKC_STATE_WORKFLOW`

This contract sets the full rules for every `state_workflow` artifact. The platform defines exactly
eight state workflows, and they alone read and change records and record types (design 3b, D104).
Four act on records during a run: create, read, update and delete. Four act on record types during
a release, under explicit administrative authority. Every platform admits the same eight, from the
shared registry. A domain calls them as steps of its atomic workflows, and holds no storage code of
its own.

| | |
|---|---|
| **Restates** | State and storage (`3d`) |

## Identity

**Each artifact's identity takes the form `platform::PBSW_<NAME>`.** `<NAME>` is the verb and what
it acts on, such as `UPDATE_RECORD` or `DELETE_RECORD_TYPE`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field.

| Field | Required | What it holds |
|---|---|---|
| `acts_on` | Yes | `record` or `record_type` |
| `verb` | Yes | `create`, `read`, `update` or `delete` |
| `called_by` | Yes | `run` for a state workflow that acts on records, and `release` for one that acts on record types |
| `inputs` | Yes | Each input it takes, defined in the field language |
| `outcomes` | Yes | Its closed set of outcomes, at least one. Each names whether it is a failure and the outputs it carries |
| `checks` | Yes | What it enforces before it stages a change, at least one, from a closed list |
| `store` | Yes | The store it reaches: `domain_records` |

## Rules that span artifacts

**A state workflow that acts on records is called by a run, and one that acts on record types is
called by a release.** The contract's condition states the rule, and construction applies it to
every state workflow.

**Each outcome appears once**, because `outcomes` is `unique` by outcome.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_STATE_WORKFLOW
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: state_workflow
  identity_rules:
    namespace: platform
    pattern: PBSW_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: genesis_may_omit
  after_genesis_governed_by: platform_profile
  fields:
    acts_on:
      position: 1
      required: true
      holds: one_of
      values: [record, record_type]
    verb:
      position: 2
      required: true
      holds: one_of
      values: [create, read, update, delete]
    called_by:
      position: 3
      required: true
      holds: one_of
      values: [run, release]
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
    checks:
      position: 6
      required: true
      holds: list
      min_items: 1
      of: one_of
      values: [sealed_record_type, declared_transition, owned_transition, expected_revision, permitted_fields, uniqueness, erasure, bounded_selection, retention, migration, no_dependency]
    store:
      position: 7
      required: true
      holds: one_of
      values: [domain_records]
  closed: true
  trace_fields: []
  semantic_constraints:
    - caller_matches_what_it_acts_on
  conditions:
    - condition: declaration_value_misfits_contract
      over: block
      check: '(get(x, "declaration.acts_on") == "record") == (get(x, "declaration.called_by") == "run")'
      at: declaration.called_by
      says: '"caller_matches_what_it_acts_on: a state workflow on " + string(get(x, "declaration.acts_on")) + " is called by " + string(get(x, "declaration.called_by"))'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
