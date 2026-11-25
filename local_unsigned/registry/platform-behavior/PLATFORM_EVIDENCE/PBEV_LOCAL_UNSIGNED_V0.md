# PBEV_LOCAL_UNSIGNED_V0 — Platform evidence: local unsigned

identity: `platform::PBEV_LOCAL_UNSIGNED_V0`

`tools/generator/platform_lanes.py` wrote this artifact from `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, by the rules of `catalogs/PLATFORM_LANE_MAP_V0.md`.
Nobody edits this file. A change of mind is a change to the platform ledger, and the seeds and this
artifact are generated again.

It declares where the platform keeps its evidence, and what protects it, for the local unsigned platform.

## Machine block

```yaml
envelope:
  identity: platform::PBEV_LOCAL_UNSIGNED_V0
  version: 0
  kind: platform_evidence
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED_V0
      - platform::PPEP_LOCAL_UNSIGNED_V0
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  location: per_node
  protection: hash_chain
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C9-1, C9-2]
```
