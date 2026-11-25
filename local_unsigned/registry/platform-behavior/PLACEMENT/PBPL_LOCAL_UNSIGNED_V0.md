# PBPL_LOCAL_UNSIGNED_V0 — Placement: local unsigned

identity: `platform::PBPL_LOCAL_UNSIGNED_V0`

`tools/generator/platform_lanes.py` wrote this artifact from `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, by the rules of `catalogs/PLATFORM_LANE_MAP_V0.md`.
Nobody edits this file. A change of mind is a change to the platform ledger, and the seeds and this
artifact are generated again.

It declares which nodes exist, which accept a snapshot, and what runs each execution, for the local unsigned platform.

## Machine block

```yaml
envelope:
  identity: platform::PBPL_LOCAL_UNSIGNED_V0
  version: 0
  kind: placement
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED_V0
      - platform::PPEP_LOCAL_UNSIGNED_V0
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  roles: [worker, evidence_store]
  acceptance_location: every_node
  assignment: any_worker
  isolation: wasm_instance_per_execution
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C1-1, C1-2, C1-3, C1-4]
```
