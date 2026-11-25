# PPEP_LOCAL_UNSIGNED_V0 — Environment profile: local unsigned

identity: `platform::PPEP_LOCAL_UNSIGNED_V0`

`tools/generator/platform_lanes.py` wrote this artifact from `platform::SEED_POLICY_LOCAL_UNSIGNED_V0`, by the rules of `catalogs/PLATFORM_LANE_MAP_V0.md`.
Nobody edits this file. A change of mind is a change to the platform ledger, and the seeds and this
artifact are generated again.

It declares where the platform runs and what it may rely on there, for the local unsigned platform.

## Machine block

```yaml
envelope:
  identity: platform::PPEP_LOCAL_UNSIGNED_V0
  version: 0
  kind: environment_profile
  governance:
    authority: platform::PPAU_OWNER_V0
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect, domain_side_party]
    externality: pending_second_acceptor
declaration:
  serves: platform::PPNP_LOCAL_UNSIGNED_V0
  environment: single_node
  availability:
    reachable_before_execution: [snapshot, evidence_store]
    on_worker_lost: refuse_the_run
  placement: []
  allows_roles: [worker, evidence_store]
  resource: none
  timing: none
  isolation: []
  failure_model: crash_stop
  distribution: []
  excludes: []
  claims: [relocation_changes_no_determination]
  provenance:
    seed: platform::SEED_POLICY_LOCAL_UNSIGNED_V0
    items: [B-1, B-2, B-3, B-4, B-5, B-6, B-7, B-8, B-9, B-11, B-12, B-13]
```
