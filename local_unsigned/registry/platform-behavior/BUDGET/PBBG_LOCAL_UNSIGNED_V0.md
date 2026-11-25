# PBBG_LOCAL_UNSIGNED_V0 — Budget: local unsigned

identity: `platform::PBBG_LOCAL_UNSIGNED_V0`

`tools/generator/platform_lanes.py` wrote this artifact from `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, by the rules of `catalogs/PLATFORM_LANE_MAP_V0.md`.
Nobody edits this file. A change of mind is a change to the platform ledger, and the seeds and this
artifact are generated again.

It declares whether each capability carries a deterministic budget, for the local unsigned platform.

## Machine block

```yaml
envelope:
  identity: platform::PBBG_LOCAL_UNSIGNED_V0
  version: 0
  kind: budget
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED_V0
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  budgets: none
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C10-1]
```
