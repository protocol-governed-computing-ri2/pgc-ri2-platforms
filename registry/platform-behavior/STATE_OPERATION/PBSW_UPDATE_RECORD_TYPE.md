# PBSW_UPDATE_RECORD_TYPE

identity: `platform::PBSW_UPDATE_RECORD_TYPE`

`UPDATE_RECORD_TYPE` establishes the sealed successor of a record type, after its compatibility check and its approved migration. Only the release process calls it. It is one of the platform's eight state operations
(`pgc-ri2-execution/ARCHITECTURE.md` §4), defined once and shared by every platform.

## Machine block

```yaml
envelope:
  identity: platform::PBSW_UPDATE_RECORD_TYPE
  kind: state_operation
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  acts_on: record_type
  verb: update
  called_by: release
  inputs:
    record_type: {required: true, holds: text}
    expected_revision: {required: true, holds: whole_number}
    successor: {required: true, holds: mapping}
    migration: {required: true, holds: mapping}
  outcomes:
    - outcome: established
      failure: false
      outputs:
        revision: {required: true, holds: whole_number}
    - outcome: conflict
      failure: true
      outputs: {}
    - outcome: refused
      failure: true
      outputs: {}
  checks: [sealed_record_type, expected_revision, migration]
  store: domain_records
```
