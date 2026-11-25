# PPNP_LOCAL_UNSIGNED_V0 — Platform profile: local unsigned

identity: `platform::PPNP_LOCAL_UNSIGNED_V0`

`tools/generator/platform_lanes.py` wrote this artifact from `platform::SEED_POLICY_LOCAL_UNSIGNED_V0`, by the rules of `catalogs/PLATFORM_LANE_MAP_V0.md`.
Nobody edits this file. A change of mind is a change to the platform ledger, and the seeds and this
artifact are generated again.

It declares what the platform is, and what it claims, as its policy answers declare, for the local unsigned platform.

## Machine block

```yaml
envelope:
  identity: platform::PPNP_LOCAL_UNSIGNED_V0
  version: 0
  kind: platform_profile
  governance:
    authority: platform::PPAU_OWNER_V0
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect, domain_side_party]
    externality: pending_second_acceptor
declaration:
  derives_from: none
  facilities: [interaction_boundary, inspection_read_surface, transformation]
  domains:
    required: [platform, inspection]
    excluded: []
  outcomes: [succeeded, refused, not_applicable, failed]
  result_classes: [accepted, refused, unavailable]
  interaction_forms_governed: yes_governed
  protocol_bindings_governed: yes_governed
  projections: [canonical_form, kind_index, identity_index, store_index, addresses, execution_plan]
  namespaces:
    form: "<namespace>::<IDENTITY>"
    closed: true
  evidence_retention: indefinite
  sufficiency: [every_outcome_routed, every_workflow_reaches_a_terminal_state, every_reference_closed, every_side_effect_names_its_state, every_effect_ordering_declared]
  partial_application: never_resumed
  trust_root: none
  read_surface:
    openness: operator_only
    reads_attributed: false
    reach: local_read_tool_on_same_host
  claims: [SNAPSHOT_IMMUTABILITY, DETERMINISTIC_EXECUTION, COMPILED_INVOCATION_RESOLUTION]
  genesis_discharge:
    discharged_by: [integrity_recomputed_from_constituent_bytes, composition_conformance_rules_pass]
    pending: [externality]
  refers_to:
    environment_profile: platform::PPEP_LOCAL_UNSIGNED_V0
    kind_vocabulary: platform::PPKV_V0
    record_field_classification: platform::PPEC_V0
    admissibility_table: platform::PPAD_V0
    constitutions: derived_from_facilities
  standard_coverage:
    revision: "06749db"
    not_restated:
      - {part: "1a", reason: specification_subject}
      - {part: "7a", reason: conformance_subject}
      - {part: "7b", reason: conformance_subject}
  provenance:
    seed: platform::SEED_POLICY_LOCAL_UNSIGNED_V0
    items: [A-1, A-3, A-4, A-5, A-6, A-7, A-8, A-9, A-10, A-11, A-12, A-13, A-14, A-15, A-16, A-17, A-18, A-21]
```
