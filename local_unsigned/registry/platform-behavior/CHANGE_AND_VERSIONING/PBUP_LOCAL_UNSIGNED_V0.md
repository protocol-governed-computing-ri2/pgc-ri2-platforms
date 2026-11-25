# PBUP_LOCAL_UNSIGNED_V0 — Change and versioning: local unsigned

identity: `platform::PBUP_LOCAL_UNSIGNED_V0`

`tools/generator/platform_lanes.py` wrote this artifact from `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, by the rules of `catalogs/PLATFORM_LANE_MAP_V0.md`.
Nobody edits this file. A change of mind is a change to the platform ledger, and the seeds and this
artifact are generated again.

It declares how the platform moves to a new snapshot, and what a schema change may do, for the local unsigned platform.

## Machine block

```yaml
envelope:
  identity: platform::PBUP_LOCAL_UNSIGNED_V0
  version: 0
  kind: change_and_versioning
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED_V0
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  switch: stop_and_switch
  schema_change: not_allowed
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C11-1, C11-2]
```
