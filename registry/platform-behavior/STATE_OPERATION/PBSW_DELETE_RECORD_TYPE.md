# PBSW_DELETE_RECORD_TYPE

identity: `platform::PBSW_DELETE_RECORD_TYPE`

`DELETE_RECORD_TYPE` retires a record type once no dependency and no retention rule holds it. Only the release process calls it. It is one of the platform's eight state operations
(`pgc-ri2-execution/ARCHITECTURE.md` §4), defined once and shared by every platform.

## Machine block

```yaml
envelope:
  identity: platform::PBSW_DELETE_RECORD_TYPE
  kind: state_operation
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  acts_on: record_type
  verb: delete
  called_by: release
  inputs:
    record_type: {required: true, holds: text}
    expected_revision: {required: true, holds: whole_number}
    authority: {required: true, holds: text}
  outcomes:
    - outcome: retired
      failure: false
      outputs: {}
    - outcome: conflict
      failure: true
      outputs: {}
    - outcome: refused
      failure: true
      outputs: {}
  checks: [sealed_record_type, expected_revision, no_dependency, retention]
  store: domain_records
```
