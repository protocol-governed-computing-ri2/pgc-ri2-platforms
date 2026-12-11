# PPKC_PLACEMENT — Kind contract: placement

identity: `platform::PPKC_PLACEMENT`

This contract sets the full rules for every `placement` artifact: which roles a platform runs, where
nodes accept a snapshot, which worker runs each execution, and how executions stay apart. Placement
is platform behavior, but its contract is platform policy: policy decides what a behavior artifact
may say. Construction checks every placement against this contract, and refuses anything the
contract does not allow.

| | |
|---|---|
| **Restates** | Execution Environment Profiles §3, placement (`6b`) |

## Identity

**Each placement's identity takes the form `platform::PBPL_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `roles` | Yes | The node roles the platform runs, at least one (C1-1) |
| `acceptance_location` | Yes | Which nodes accept a snapshot (C1-2) |
| `assignment` | Yes | Which worker runs each execution (C1-3) |
| `isolation` | Yes | What keeps one execution apart from another (C1-4) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules that span artifacts

**The environment profile allows every role.** The row
`platform::PPCN_NORMATIVE_PLATFORM_PROFILE#NP-6` refuses a placement that uses a role its governing
environment profile leaves out of `allows_roles`.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_PLACEMENT
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: placement
  identity_rules:
    namespace: platform
    pattern: PBPL_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile_and_environment_profile
  fields:
    roles:
      position: 1
      required: true
      holds: list
      min_items: 1
      of: one_of
      values: [boundary, coordinator, worker, evidence_store, signer]
    acceptance_location:
      position: 2
      required: true
      holds: one_of
      values: [every_node, the_coordinator]
    assignment:
      position: 3
      required: true
      holds: one_of
      values: [any_worker, pinned_by_domain, pinned_by_conflict_unit]
    isolation:
      position: 4
      required: true
      holds: one_of
      values: [process, container, wasm_instance_per_execution]
    provenance:
      position: 5
      required: true
      holds: mapping
      fields:
        seed: {position: 1, required: true, holds: identity}
        items: {position: 2, required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
