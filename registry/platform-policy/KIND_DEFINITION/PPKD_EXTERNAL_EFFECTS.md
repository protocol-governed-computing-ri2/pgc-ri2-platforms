# PPKD_EXTERNAL_EFFECTS — Kind definition: external effects

identity: `platform::PPKD_EXTERNAL_EFFECTS`

This definition sets the full rules for every external effects: which effects beyond
governed state the platform allows, and how it governs an effect that changes the outside world.
Construction checks every such artifact against this definition, and refuses anything it
does not allow.

| | |
|---|---|
| **Restates** | Capability §5.2 and Architectural Invariants AI-13 |

## Identity

**Each artifact's identity takes the form `platform::PBEF_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `effects` | Yes | `none`, observing only, or observing and changing the outside world with intent, receipt and reconcile (C6-1, C6-2) |
| `credentials` | Yes | Where the platform keeps the credentials an outside system asks for (C6-4) |
| `answers_in_evidence` | Yes | How much of an outside answer the evidence keeps (C6-5) |
| `run_cases_reach` | Yes | What a run case reaches in place of an outside system (C6-6) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules within the declaration

**An effect reaches only an outside system the platform declares.** Each one is an artifact of its own,
of the kind `outside_system`. A domain's side effect names the system it reaches (C6-3).

**Credentials stay out of every governed artifact.** `credentials` says where the platform keeps
them: nowhere, or in a local secrets file beside the domain's state (C6-4).

**Evidence holds identifiers and outcomes of an outside answer, never its content**, when
`answers_in_evidence` is `identifiers_and_outcomes` (C6-5).

**Run cases reach a stand-in in place of a live system** when `run_cases_reach` is `local_stand_in`
(C6-6).

**An effect that changes the outside world always runs under intent, receipt and reconcile.**
`effects` is `none`, a mapping with `observing` alone, or a mapping that also holds `mutating`. The
only allowed value of `mutating` is `intent_receipt_and_reconcile`.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_EXTERNAL_EFFECTS
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: external_effects, namespace: platform, pattern: PBEF_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
  fields:
    effects:
      position: 1
      required: true
      holds: either
      options:
        - {holds: fixed, value: none}
        - holds: mapping
          fields:
            observing: {position: 1, required: true, holds: fixed, value: true}
        - holds: mapping
          fields:
            observing: {position: 1, required: true, holds: yes_no}
            mutating: {position: 2, required: true, holds: fixed, value: intent_receipt_and_reconcile}
    credentials: {position: 2, required: true, holds: one_of, values: [none, local_secrets_file]}
    answers_in_evidence: {position: 3, required: true, holds: one_of, values: [whole_answer, identifiers_and_outcomes]}
    run_cases_reach: {position: 4, required: true, holds: one_of, values: [live_system, local_stand_in, not_applicable]}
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
