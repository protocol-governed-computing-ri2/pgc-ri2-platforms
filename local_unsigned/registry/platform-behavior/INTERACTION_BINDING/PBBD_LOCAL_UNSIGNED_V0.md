# PBBD_LOCAL_UNSIGNED_V0 — Interaction binding: local unsigned

identity: `platform::PBBD_LOCAL_UNSIGNED_V0`

`tools/generator/platform_lanes.py` wrote this artifact from `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, by the rules of `catalogs/PLATFORM_LANE_MAP_V0.md`.
Nobody edits this file. A change of mind is a change to the platform ledger, and the seeds and this
artifact are generated again.

It declares which protocols reach the boundary, who can reach it, and how it knows the actor, for the local unsigned platform.

## Machine block

```yaml
envelope:
  identity: platform::PBBD_LOCAL_UNSIGNED_V0
  version: 0
  kind: interaction_binding
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED_V0
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  protocols: [http]
  actor_identity: declared_by_caller
  reach: this_host_only
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C7-1, C7-2, C7-3]
```
