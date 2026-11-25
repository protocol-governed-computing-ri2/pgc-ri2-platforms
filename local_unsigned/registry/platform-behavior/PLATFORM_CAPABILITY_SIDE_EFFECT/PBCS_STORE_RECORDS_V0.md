# PBCS_STORE_RECORDS_V0

identity: `platform::PBCS_STORE_RECORDS_V0`

## Machine block

```yaml
envelope:
  identity: platform::PBCS_STORE_RECORDS_V0
  version: 0
  kind: platform_capability_side_effect
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED_V0
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  serves: store_records
  inputs:
    command: {required: true, holds: mapping}
  outcomes:
    - outcome: created
      failure: false
      outputs:
        id: {required: true, holds: text}
    - outcome: exists
      failure: false
      outputs:
        id: {required: true, holds: text}
    - outcome: found
      failure: false
      outputs:
        record: {required: true, holds: mapping}
    - outcome: not_found
      failure: false
      outputs: {}
    - outcome: updated
      failure: false
      outputs:
        record: {required: true, holds: mapping}
    - outcome: removed
      failure: false
      outputs: {}
    - outcome: listed
      failure: false
      outputs:
        records: {required: true, holds: list, of: mapping}
  determinism: deterministic
  touches:
    - {state: platform::PBST_LOCAL_UNSIGNED_V0, store: domain_records, access: read_and_write}
  calls: []
  binding:
    component: 8210c24f928d869abfde0fd8fd67b54cebc9099b5975c7fc5034f2074595b285
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C3-1, C3-3]
```
