# PPKD_CONSTITUTION — Kind definition: constitution

identity: `platform::PPKD_CONSTITUTION`

This definition sets the full rules for every constitution, on the platform road and on the domain
road. A constitution holds rules, one row per rule. Each row says how anyone knows the rule holds: the
condition that refuses a violation, a proof, or a reason why nothing refuses it yet. Construction checks
every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Defines** | `platform_constitution`, code `PPCN`, and `domain_constitution`, code `DPCN` |
| **Restates** | Governance Standard (`2a`) and Enforcement & Refusal (`2f`) |

## Identity

**A platform constitution's identity takes the form `platform::PPCN_<NAME>`.** `<NAME>` names the part of
the standard it restates, such as `SNAPSHOT`, or `MODEL_RULES` for the rules of the model that the
standard does not state yet. **A domain constitution's takes the form `<domain>::DPCN_<NAME>`.**

A federation's constitution states duties, and shares no field with these two. It has its own
definition, `platform::PPKD_FEDERATION_CONSTITUTION`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. A field with a road
belongs to that road alone.

| Field | Required | Road | What it holds |
|---|---|---|---|
| `restates` | Yes | Both | Where the rules come from. On the platform road: the part of the standard, such as `3b`, or `model`. On the domain road: the ledger, with its digest |
| `applies_to` | Yes | Both | The roads and tracks its rules govern |
| `defines` | No | Platform | Shapes the platform's machines read, such as the machine block |
| `standard_revision` | Yes | Platform | The revision of the standard it restates |
| `enforcement` | Yes | Both | One row per rule, as below |
| `conditions` | No | Both | The rules that span artifacts, in the condition language. A platform condition judges a block, the closure or the candidates. A domain condition judges a request or an event of one operation |
| `capabilities` | Yes | Domain | The business capabilities the domain's workflows serve, each by name: those it requires, and those it permits without requiring |
| `provenance` | Yes | Domain | The ledger and the confirmed answers it came from. A trace field |

## A row

| Entry | Required | Road | What it holds |
|---|---|---|---|
| `requirement` | Yes | Both | The rule's permanent name: a requirement of the standard, or a rule of the model. A refusal names the row as `<constitution>#<requirement>` |
| `checked` | Yes | Both | The stage that checks it |
| `refuses_when` | No | Both | The condition whose violation the row refuses |
| `evidence` | Yes | Both | How anyone knows: `observational` for a refusal, or `structural`, `comparative` or `derivational` for a property |
| `gap` | No | Both | Why nothing refuses a property: `by_construction`, with its proof, `pending`, with a reason that holds today, or on the platform road `not_platform` |
| `title` | No | Both | The rule in a few words |
| `proof` | No | Platform | The test that proves a `by_construction` row |
| `ahead` | No | Platform | `added_in_v2` or `revised_in_v2`: RI-2 keeps a rule that the standard's published revision does not state, or states otherwise |
| `change` | No | Platform | The number of the change, in the proposed revision, that `ahead` rests on |
| `reason` | No | Both | Why the row says what it says |

## Rules that span artifacts

`platform::PPCN_ENFORCEMENT_AND_REFUSAL` checks every row:

1. **A row names a condition or a gap,** never both and never neither.
2. **A pending row gives its reason, and a proved row its proof.**
3. **A row that runs ahead names its change,** and a row that names a change says that it runs ahead.
4. **Every condition a row names has one home:** construction itself, one constitution, or the kind
   definitions. Every condition has a row, so each refusal names the rule it rests on.

`platform::PPCN_MODEL_RULES` compares the capabilities with the domain's workflows, once the behavior
arrives.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_CONSTITUTION
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: platform_constitution, namespace: platform, pattern: PPCN_<NAME>, governance_assertion: genesis_may_omit, after_genesis_governed_by: platform_profile}
    - {kind: domain_constitution, namespace: domain, pattern: DPCN_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    restates:
      position: 1
      required: true
      holds: either
      options:
        - {roads: [platform], holds: word}
        - roads: [domain]
          holds: mapping
          fields:
            ledger: {position: 1, required: true, holds: identity}
            digest: {position: 2, required: true, holds: digest}
    applies_to:
      position: 2
      required: true
      holds: either
      options:
        - {roads: [platform], holds: list, min_items: 1, of: one_of, values: [platform_policy, platform_behavior, platform_binding, domain_policy, domain_behavior, domain_binding, federation_policy]}
        - {roads: [domain], holds: list, min_items: 1, of: one_of, values: [domain_policy, domain_behavior]}
    defines: {position: 3, roads: [platform], required: false, holds: field_definitions}
    standard_revision: {position: 4, roads: [platform], required: true, holds: word}
    enforcement:
      position: 5
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        requirement: {position: 1, required: true, holds: requirement_id}
        checked:
          position: 2
          required: true
          holds: one_of
          values:
            - construction.reading
            - construction.admission
            - construction.classification
            - construction.declaration
            - construction.normalization
            - construction.resolution
            - construction.composition
            - construction.determination
            - construction.structure
            - construction.projection
            - construction.materialization
            - construction.verification
            - construction.attestation
            - construction.throughout
            - sealing
            - acceptance
            - execution
            - transformation
            - inspection
        refuses_when: {position: 3, required: false, holds: word}
        evidence: {position: 4, required: true, holds: one_of, values: [observational, structural, comparative, derivational]}
        gap:
          position: 5
          required: false
          holds: either
          options:
            - {roads: [platform], holds: one_of, values: [pending, by_construction, not_platform]}
            - {roads: [domain], holds: one_of, values: [pending, by_construction]}
        title: {position: 6, required: false, holds: text}
        proof: {position: 7, roads: [platform], required: false, holds: text}
        ahead: {position: 8, roads: [platform], required: false, holds: one_of, values: [added_in_v2, revised_in_v2]}
        change: {position: 9, roads: [platform], required: false, holds: number}
        reason: {position: 10, required: false, holds: text}
    conditions:
      position: 6
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        condition: {position: 1, required: true, holds: word}
        over:
          position: 2
          required: true
          holds: either
          options:
            - {roads: [platform], holds: one_of, values: [block, closure, candidates]}
            - {roads: [domain], holds: one_of, values: [request, event]}
        kind: {position: 3, roads: [platform], required: false, holds: kind}
        operation: {position: 4, roads: [domain], required: true, holds: word}
        let:
          position: 5
          roads: [platform]
          required: false
          holds: list
          min_items: 1
          of: mapping
          fields:
            name: {position: 1, required: true, holds: word}
            value: {position: 2, required: true, holds: text}
        when: {position: 6, roads: [platform], required: false, holds: text}
        each: {position: 7, roads: [platform], required: false, holds: text}
        check: {position: 8, required: true, holds: text}
        blame: {position: 9, roads: [platform], required: false, holds: text}
        at: {position: 10, roads: [platform], required: true, holds: word}
        says: {position: 11, required: true, holds: text}
    capabilities:
      position: 7
      roads: [domain]
      required: true
      holds: mapping
      fields:
        required: {position: 1, required: true, holds: list, of: word}
        permitted: {position: 2, required: true, holds: list, of: word}
    provenance:
      position: 8
      roads: [domain]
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
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
