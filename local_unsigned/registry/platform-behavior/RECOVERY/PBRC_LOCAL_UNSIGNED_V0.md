# PBRC_LOCAL_UNSIGNED_V0 — Recovery: local unsigned

identity: `platform::PBRC_LOCAL_UNSIGNED_V0`

`tools/generator/platform_lanes.py` wrote this artifact from `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, by the rules of `catalogs/PLATFORM_LANE_MAP_V0.md`.
Nobody edits this file. A change of mind is a change to the platform ledger, and the seeds and this
artifact are generated again.

It declares whether the platform records each execution as an attempt, and what a restart does with it, for the local unsigned platform.

## Machine block

```yaml
envelope:
  identity: platform::PBRC_LOCAL_UNSIGNED_V0
  version: 0
  kind: recovery
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED_V0
      - platform::PPEP_LOCAL_UNSIGNED_V0
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  attempts: not_recorded
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C4-1, C4-2]
```
