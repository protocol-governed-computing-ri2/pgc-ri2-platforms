# PBSW_CREATE_RECORD_TYPE

identity: `platform::PBSW_CREATE_RECORD_TYPE`

`CREATE_RECORD_TYPE` establishes a record type that a sealed snapshot declares, at its first revision, before the first request. Only the release process calls it. It is one of the platform's eight state operations
(`pgc-ri2-execution/ARCHITECTURE.md` §4), defined once and shared by every platform.

## Machine block

```yaml
envelope:
  identity: platform::PBSW_CREATE_RECORD_TYPE
  kind: state_operation
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  acts_on: record_type
  verb: create
  called_by: release
  inputs:
    record_type: {required: true, holds: text}
    definition: {required: true, holds: mapping}
  outcomes:
    - outcome: established
      failure: false
      outputs:
        revision: {required: true, holds: whole_number}
    - outcome: refused
      failure: true
      outputs: {}
  checks: [sealed_record_type]
  store: domain_records
```
