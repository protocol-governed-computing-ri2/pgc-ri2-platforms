# PBSW_READ_RECORD_TYPE

identity: `platform::PBSW_READ_RECORD_TYPE`

`READ_RECORD_TYPE` returns a record type as the store holds it, at a revision. Only the release process calls it. It is one of the platform's eight state operations
(`pgc-ri2-execution/ARCHITECTURE.md` §4), defined once and shared by every platform.

## Machine block

```yaml
envelope:
  identity: platform::PBSW_READ_RECORD_TYPE
  kind: state_operation
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  acts_on: record_type
  verb: read
  called_by: release
  inputs:
    record_type: {required: true, holds: text}
    revision: {required: false, holds: whole_number}
  outcomes:
    - outcome: found
      failure: false
      outputs:
        definition: {required: true, holds: mapping}
        revision: {required: true, holds: whole_number}
    - outcome: not_found
      failure: false
      outputs: {}
  checks: [sealed_record_type]
  store: domain_records
```
