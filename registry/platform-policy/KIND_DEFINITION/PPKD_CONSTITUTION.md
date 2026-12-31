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
the standard it restates, such as `SNAPSHOT`, or `MODEL_RULES` for the rules that RI-2 adds to
the standard. **A domain constitution's takes the form `<domain>::DPCN_<NAME>`.**

A federation's constitution states duties, and shares no field with these two. It has its own
definition, `platform::PPKD_FEDERATION_CONSTITUTION`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. A field with a road
belongs to that road alone.

| Field | Required | Road | What it holds |
|---|---|---|---|
| `restates` | Yes | Both | Where the rules come from. On the platform road: the part of the standard, such as `3b`, or `model`. On the domain road: the domain's rules, with their digest |
| `applies_to` | Yes | Both | The roads and tracks its rules govern |
| `defines` | No | Platform | Shapes the platform's machines read, such as the machine block |
| `standard_revision` | Yes | Platform | The revision of the standard it restates |
| `enforcement` | Yes | Both | One row per rule, as below. A domain's holds the rules that its workflows share, each once. It is empty when they share none |
| `conditions` | No | Both | The rules that span artifacts, in the condition language. A platform condition judges a block, the closure or the candidates. A domain condition judges a `value` that a caller gives, in every workflow that takes one, or an event of one operation |
| `capabilities` | Yes | Domain | The business capabilities the domain's workflows serve, each by name: those it requires, and those it permits without requiring |
| `facts_needed` | No | Domain | Each set of facts that the platform must have proved about a caller, with the capabilities that need it (Grant, Trust) |
| `separations` | No | Domain | The acts the domain keeps apart, each under the row that states it (Ban) |
| `disclosures` | No | Domain | Who may learn each protected class, or an outcome that reveals one, each under the row that states it (Grant) |
| `provenance` | Yes | Domain | The rules it came from, each by its address and digest. A trace field |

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

## A separation

**A separation stops one person from deciding too much.** It takes one of two shapes:

| Shape | Entry | What it says |
|---|---|---|
| **By role** | `roles`, two or more | One principal never holds two of these roles together |
| **By own record** | `operations`, with `own_record` | Whether a role's holder may act on a record about themselves in these workflows: `allowed`, or `refused` with what the caller reads in `says` |

Each separation names the row that states it in `requirement`, and the row gives the owner's reason. A
refusal names that row.

**Construction asks for an answer.** A workflow that a role may start, and that changes a record about a
person, needs one separation that names it. `platform::PPKD_ATOMIC_WORKFLOW` checks it (law G7).

**A separation holds between principals.** One person with two addresses is two principals, as each
identification says.

## A disclosure

**A disclosure opens a protected value to one actor.** It takes one of two shapes:

| Shape | Entry | What it says |
|---|---|---|
| **By class** | `classes` | The actor may see each field a record type protects with one of these classes |
| **By outcome** | `operation` and `outcome` | The actor may read this outcome, which reveals that a protected value is already in use |

`to` names the actor. `about` says about whom the actor may learn it: `themselves`, or `anyone`. The row
gives the owner's reason.

**Without a disclosure, construction refuses the workflow.** `platform::PPCN_EVIDENCE_ATTESTATION_PROVENANCE#EV-22` compares each
disclosure with what the workflows show (laws P3, P4 and P5). It also holds each disclosure to one shape.

## Rules within the declaration


**G7: a separation has one shape,** and names a row of its own constitution. It names only capabilities the
constitution lists.

**K14: the engine can evaluate each condition of a domain.** A condition reads as an expression, calls only
functions the language has, and matches only patterns of its subset. One over a value names only
`value`, and one over an event names only `event`, and its operation. So no sealed rule stops a run.
`platform::PPCN_ENFORCEMENT_AND_REFUSAL` holds the rule.

**G5: the facts are set once for each capability,** and only for one the constitution lists.
`platform::PPCN_MODEL_RULES` holds the rule beside the two that join the facts to the commands and to the
identifications.

## Rules that span artifacts

`platform::PPCN_ENFORCEMENT_AND_REFUSAL` checks every row:

1. **A row names a condition or a gap,** never both and never neither.
2. **A pending row gives its reason, and a proved row its proof.**
3. **A row that runs ahead names its change,** and a row that names a change says that it runs ahead.
4. **Every condition a row names has one home:** construction itself, one constitution, or the kind
   definitions. Every condition has a row, so each refusal names the rule it rests on.

The conditions of `platform::PPCN_MODEL_RULES` compare the capabilities with the domain's workflows, and the separated
roles with its actors, once the behavior arrives.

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
            rules: {position: 1, required: true, holds: identity}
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
            - {roads: [domain], holds: one_of, values: [value, event]}
        kind: {position: 3, roads: [platform], required: false, holds: kind}
        operation: {position: 4, roads: [domain], required: false, holds: word}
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
    facts_needed:
      position: 8
      roads: [domain]
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        facts: {position: 1, required: true, holds: list, of: one_of, values: [controls_the_address, holds_the_key, one_principal_per_person]}
        operations: {position: 2, required: true, holds: list, min_items: 1, of: word}
    separations:
      position: 9
      roads: [domain]
      required: false
      holds: list
      min_items: 1
      unique: requirement
      of: mapping
      fields:
        requirement: {position: 1, required: true, holds: requirement_id}
        roles: {position: 2, required: false, holds: list, of: word, min_items: 2}
        operations: {position: 3, required: false, holds: list, of: word, min_items: 1}
        own_record: {position: 4, required: false, holds: one_of, values: [refused, allowed]}
        says: {position: 5, required: false, holds: text}
    disclosures:
      position: 10
      roads: [domain]
      required: false
      holds: list
      min_items: 1
      unique: requirement
      of: mapping
      fields:
        requirement: {position: 1, required: true, holds: requirement_id}
        classes: {position: 2, required: false, holds: list, of: word, min_items: 1}
        operation: {position: 3, required: false, holds: word}
        outcome: {position: 4, required: false, holds: word}
        to: {position: 5, required: true, holds: word}
        about: {position: 6, required: true, holds: one_of, values: [themselves, anyone]}
    provenance:
      position: 11
      roads: [domain]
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
  conditions:
    - condition: acts_kept_apart
      over: block
      each: 'as_list(get(x, "declaration.separations"))'
      check: '(get(it, "roles") != null) != (get(it, "operations") != null) && (get(it, "operations") != null) == (get(it, "own_record") != null) && (get(it, "own_record") == "refused") == (get(it, "says") != null) && x.declaration.enforcement.exists(r, r.requirement == it.requirement) && as_list(get(it, "operations")).all(o, o in x.declaration.capabilities.required + x.declaration.capabilities.permitted)'
      at: declaration.separations
      says: '"G7: the separation " + it.requirement + " of " + x.envelope.identity + " gives neither two roles to keep apart nor one answer for the workflows it names, or it names no row or no capability of its constitution"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
