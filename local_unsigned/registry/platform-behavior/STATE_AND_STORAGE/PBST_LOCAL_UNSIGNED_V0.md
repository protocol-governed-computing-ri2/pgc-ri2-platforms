# PBST_LOCAL_UNSIGNED_V0 — State and storage: local unsigned

identity: `platform::PBST_LOCAL_UNSIGNED_V0`

`tools/generator/platform_lanes.py` wrote this artifact from `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, by the rules of `catalogs/PLATFORM_LANE_MAP_V0.md`.
Nobody edits this file. A change of mind is a change to the platform ledger, and the seeds and this
artifact are generated again.

It declares which stores the platform keeps, and how a run commits to them, for the local unsigned platform.

## Machine block

```yaml
envelope:
  identity: platform::PBST_LOCAL_UNSIGNED_V0
  version: 0
  kind: state_and_storage
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED_V0
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  store_classes: [mutable_record, append_only_log, registry]
  stores:
    - {store: intents_and_receipts, class: append_only_log}
    - {store: domain_records, class: mutable_record}
    - {store: request_log, class: append_only_log, commits_with: domain_records}
  writers: one_writer
  commit: one_transaction_per_execution
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C3-1, C3-2, C3-3, C13-1, C13-2]
```
