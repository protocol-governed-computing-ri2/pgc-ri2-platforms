# PPKD_PLATFORM_PROFILE — Kind definition: platform profile

identity: `platform::PPKD_PLATFORM_PROFILE`

This definition sets the full rules for every platform profile: what a profile must decide,
and the answers each decision allows. The allowed answers match the answers in the platform
checklists. Construction checks every profile against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Normative Platform Profile (`6a`) |

## Identity

**Each profile's identity takes the form `platform::PPNP_<NAME>`.** `<NAME>` names the platform it
describes, such as `LOCAL_UNSIGNED`.

## Governance

**A profile constitutes the platform, so it may write `governed_by: genesis`.** A later profile
names the profile it derives from.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `derives_from` | Yes | `none`, or the profile this one derives from (A-17) |
| `facilities` | Yes | The facilities the platform uses (A-1) |
| `domains` | Yes | The domains it requires and the domains it rules out (A-18) |
| `outcomes` | Yes | The outcomes a component may declare (A-3) |
| `call_forms` | Yes | The forms a workflow's step may take (A-27). See below |
| `result_classes` | Yes | The result classes the interaction boundary returns: `accepted`, `refused` and `unavailable`. Empty only without a boundary (A-4) |
| `interaction_forms_governed` | Yes | `yes_governed`, or `not_applicable` without an interaction boundary (A-13) |
| `protocol_bindings_governed` | Yes | `yes_governed`, or `not_applicable` without an interaction boundary (A-14) |
| `projections` | Yes | The projections a snapshot carries (A-5) |
| `namespaces` | Yes | The form of every name, and which namespaces exist. The set is closed: `platform`, and one for each domain and each federation (A-6) |
| `evidence_retention` | Yes | `indefinite`: the platform deletes no evidence (A-8) |
| `sufficiency` | Yes | The conditions construction requires before it builds, all five (A-12). See below |
| `partial_application` | Yes | What the platform does when a change fails partway: it refuses the run, and never resumes it (A-21) |
| `trust_root` | Yes | What a checker trusts when it verifies the evidence: `none`, or `one_operator_key` (A-7) |
| `read_surface` | Yes | Who may read, that each read names its reader in a record, how a reader reaches the platform, and the readers that hold standing to read (A-9 to A-11, A-26) |
| `proposers` | Yes | Who may propose a platform change, a domain change and a federation change (A-25) |
| `claims` | Yes | The conformance claims the profile makes (A-16) |
| `genesis_discharge` | Yes | What proves the genesis claim, and what is still pending (A-15) |
| `refers_to` | Yes | The other platform policy artifacts that complete the profile |
| `standard_coverage` | Yes | The standard's revision, and each document of the standard that no constitution restates, with the reason. See below |
| `provenance` | Yes | The seed and checklist items the profile came from. A trace field |

## Call forms

**Each step of a workflow takes one form, and the profile lists the forms it admits.** The form says how
the step's name resolves to exactly one operation:

| Form | The step names | It resolves to |
|---|---|---|
| `state_operation` | One of the eight state operations | That operation, which the platform's genesis holds |
| `rule_check` | The platform's condition evaluator | That door, which runs the tests that the step's guard lists |
| `component_contract` | A transform or a side effect of its own domain | That one, through the interface its `CC` fragment holds |
| `service_request` | Another member's service contract | The one workflow of that member that answers it, through the federation's manifest |

Construction refuses a workflow with a step whose form the profile leaves out. The definition of the
atomic workflow states the rule.

## Standard coverage

**Every requirement of the standard belongs to exactly one place.** Either one constitution restates
its document, or the profile names the document under `standard_coverage.not_restated` with one
reason:

| Reason | Means |
|---|---|
| `specification_subject` | The document's requirements bind the standard's own documents |
| `conformance_subject` | They bind conformance claims and their demonstrations |
| `facility_not_selected` | They govern a facility this profile does not select |
| `domain_side` | They bind domain profiles, which the domain lanes restate |

`tools/lanes/check_census.py` checks the rule against the standard's document map at `revision`. Two
constitutions never share a document, and a document is never both restated and left out. So the
set of constitutions follows from the standard and the profile, and nobody chooses its size.

## Sufficiency

**Construction applies all five conditions to every platform,** so a profile names all five:

| Condition | What keeps it |
|---|---|
| `every_outcome_routed` | Each step routes every outcome its operation gives (S12) |
| `every_workflow_reaches_a_terminal_state` | Each route leads to a step or to an end, and no step leads back to itself (S6) |
| `every_reference_closed` | Each reference matches one admitted identity (`4c` ID-10) |
| `every_side_effect_names_its_state` | Each side effect declares its effect, and each state step names its record type (S2) |
| `every_effect_ordering_declared` | The routes of a workflow's steps give the order of their effects (S6) |

## Rules that span fields

**The profile's answers agree with each other.** The row `platform::PPCN_NORMATIVE_PLATFORM_PROFILE#NP-8` refuses a
profile with two answers that contradict each other:

- **The trust root and the genesis discharge.** A profile trusts one operator key exactly where every node verifies a
  signed manifest.
- **The openness and the readers.** `operator_only` lists the reader `operator` alone. `all_callers` lists
  `every_caller`, and no other openness does.
- **The boundary and its answers.** A profile with an interaction boundary returns all three result classes, and
  governs its interaction forms and its protocol bindings. A profile without one answers `not_applicable` to both.
- **The sufficiency.** The profile names all five conditions.

**A profile without an interaction boundary states how its read surface is reached.** The row
`platform::PPCN_GOVERNED_INSPECTION#IN-15` refuses a profile whose `facilities` leave out
`interaction_boundary` and whose `read_surface.reach` is `not_applicable` (IN-15).

## Standing

**The profile gives every principal its standing (SM-13, CA-13).** Two fields name stated sets:

- `read_surface.readers` names the readers that may read, each by its `actor` word. Each reader's
  identification says how the inspector knows it (`platform::PPKD_IDENTIFICATION`). The inspector
  answers only a reader it identifies as one the list names. The reader `every_caller` stands for
  everybody. The row
  `platform::PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY#CA-13` refuses a reader that no reader
  declares.
- `proposers` lists who may propose a platform change, a domain change and a federation change. The row
  `platform::PPCN_PGC_MODEL#SM-13` refuses a proposal whose `proposed_by` the list leaves out.

A domain declares no standing on the platform's surfaces. No domain kind has a field that could.

## References

**`derives_from` and `refers_to` are the reference fields.** Each must resolve exactly, to an
admitted artifact of the kind named in the definition. `provenance` is a trace field. Construction
records it without resolving it.

## Changes

**A change to any declaration field changes the profile's meaning**, and it needs two
acceptances: the owner's, and the proposer's (`platform::PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY#CA-14`). The profile keeps its identity, and the change arrives in a new
snapshot. Rewording the prose changes no meaning.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_PLATFORM_PROFILE
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [stakeholder]
declaration:
  defines:
    - {kind: platform_profile, namespace: platform, pattern: PPNP_<NAME>, governance_assertion: genesis_may_omit, after_genesis_governed_by: derives_from}
  fields:
    derives_from:
      position: 1
      required: true
      holds: either
      options:
        - {holds: fixed, value: none}
        - {holds: reference, to_kind: platform_profile, reached_by: any}
    facilities:
      position: 2
      required: true
      holds: list
      of: one_of
      values: [interaction_boundary, inspection_read_surface, transformation, federation]
    domains:
      position: 3
      required: true
      holds: mapping
      fields:
        required: {position: 1, required: true, holds: list, of: word}
        excluded: {position: 2, required: true, holds: list, of: word}
    outcomes:
      position: 4
      required: true
      holds: list
      min_items: 1
      of: one_of
      values: [succeeded, refused, not_applicable, failed]
    call_forms:
      position: 5
      required: true
      holds: list
      min_items: 1
      of: one_of
      values: [state_operation, rule_check, component_contract, service_request]
    result_classes:
      position: 6
      required: true
      holds: list
      of: one_of
      values: [accepted, refused, unavailable]
    interaction_forms_governed:
      position: 7
      required: true
      holds: one_of
      values: [yes_governed, not_applicable]
    protocol_bindings_governed:
      position: 8
      required: true
      holds: one_of
      values: [yes_governed, not_applicable]
    projections:
      position: 9
      required: true
      holds: list
      min_items: 1
      of: one_of
      values: [canonical_form, kind_index, identity_index, store_index, addresses, execution_plan, boundary_table, read_surface, closure_table]
    namespaces:
      position: 10
      required: true
      holds: mapping
      fields:
        form: {position: 1, required: true, holds: fixed, value: "<namespace>::<IDENTITY>"}
        closed: {position: 2, required: true, holds: fixed, value: true}
    evidence_retention:
      position: 11
      required: true
      holds: fixed
      value: indefinite
    sufficiency:
      position: 12
      required: true
      holds: list
      of: one_of
      values: [every_outcome_routed, every_workflow_reaches_a_terminal_state, every_reference_closed, every_side_effect_names_its_state, every_effect_ordering_declared]
    partial_application:
      position: 13
      required: true
      holds: one_of
      values: [never_resumed]
    trust_root:
      position: 14
      required: true
      holds: one_of
      values: [none, one_operator_key]
    read_surface:
      position: 15
      required: true
      holds: mapping
      fields:
        openness: {position: 1, required: true, holds: one_of, values: [operator_only, named_caller_classes, all_callers]}
        reads_attributed: {position: 2, required: true, holds: fixed, value: true}
        reach: {position: 3, required: true, holds: one_of, values: [not_applicable, declared_local_port, declared_inspection_binding, local_read_tool_on_same_host]}
        readers: {position: 4, required: true, holds: list, min_items: 1, of: word}
    proposers:
      position: 16
      required: true
      holds: mapping
      fields:
        platform: {position: 1, required: true, holds: list, min_items: 1, of: word}
        domain: {position: 2, required: true, holds: list, min_items: 1, of: word}
        federation: {position: 3, required: true, holds: list, min_items: 1, of: word}
    claims:
      position: 17
      required: true
      holds: list
      of: one_of
      values: [SNAPSHOT_IMMUTABILITY, DETERMINISTIC_EXECUTION, COMPILED_INVOCATION_RESOLUTION]
    genesis_discharge:
      position: 18
      required: true
      holds: mapping
      fields:
        discharged_by:
          position: 1
          required: true
          holds: list
          of: one_of
          values: [signed_manifest_verified_by_every_node, independent_rebuild_reproduces_identity, checker_rederives_closure, integrity_recomputed_from_constituent_bytes, composition_conformance_rules_pass]
        pending: {position: 2, required: true, holds: list, of: word}
    refers_to:
      position: 19
      required: true
      holds: mapping
      fields:
        environment_profile: {position: 1, required: true, holds: reference, to_kind: environment_profile, reached_by: one_or_more}
        kind_vocabulary: {position: 2, required: true, holds: reference, to_kind: kind_vocabulary, reached_by: one_or_more}
        evidence_content_rule: {position: 3, required: true, holds: reference, to_kind: evidence_content_rule, reached_by: one_or_more}
        admissibility_table: {position: 4, required: true, holds: reference, to_kind: admissibility_table, reached_by: one_or_more}
        constitutions: {position: 5, required: true, holds: fixed, value: derived_from_facilities}
    standard_coverage:
      position: 20
      required: true
      holds: mapping
      fields:
        revision: {position: 1, required: true, holds: word}
        not_restated:
          position: 2
          required: true
          holds: list
          unique: part
          of: mapping
          fields:
            part: {position: 1, required: true, holds: word}
            reason: {position: 2, required: true, holds: one_of, values: [specification_subject, conformance_subject, facility_not_selected, domain_side]}
    provenance:
      position: 21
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
