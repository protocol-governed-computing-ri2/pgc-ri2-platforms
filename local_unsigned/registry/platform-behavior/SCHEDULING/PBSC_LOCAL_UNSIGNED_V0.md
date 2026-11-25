# PBSC_LOCAL_UNSIGNED_V0 — Scheduling: local unsigned

identity: `platform::PBSC_LOCAL_UNSIGNED_V0`

`tools/generator/platform_lanes.py` wrote this artifact from `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, by the rules of `catalogs/PLATFORM_LANE_MAP_V0.md`.
Nobody edits this file. A change of mind is a change to the platform ledger, and the seeds and this
artifact are generated again.

It declares how the platform orders executions and their writes, for the local unsigned platform.

## Machine block

```yaml
envelope:
  identity: platform::PBSC_LOCAL_UNSIGNED_V0
  version: 0
  kind: scheduling
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED_V0
      - platform::PPEP_LOCAL_UNSIGNED_V0
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  schedule: serial_one_worker
  write_order_unit: whole_store
  independent_steps: never
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C2-1, C2-2, C2-3]
```
