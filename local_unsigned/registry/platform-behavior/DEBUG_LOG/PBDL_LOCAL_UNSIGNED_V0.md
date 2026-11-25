# PBDL_LOCAL_UNSIGNED_V0 — Debug log: local unsigned

identity: `platform::PBDL_LOCAL_UNSIGNED_V0`

`tools/generator/platform_lanes.py` wrote this artifact from `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, by the rules of `catalogs/PLATFORM_LANE_MAP_V0.md`.
Nobody edits this file. A change of mind is a change to the platform ledger, and the seeds and this
artifact are generated again.

It declares what the platform's debug log keeps, for how long, and who reads it, for the local unsigned platform.

## Machine block

```yaml
envelope:
  identity: platform::PBDL_LOCAL_UNSIGNED_V0
  version: 0
  kind: debug_log
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED_V0
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  kept:
    lines_at: [run_start, run_end]
    line_holds: [time, public_operation, outcome, result_class, error]
    keeps_lines: 10000
    time: utc_iso8601_milliseconds
    readers: operator_only
    evidence: never
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C12-1, C12-2, C12-3, C12-4]
```
