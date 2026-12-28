# PBSW_READ_RECORD

identity: `platform::PBSW_READ_RECORD`

`READ_RECORD` returns the permitted view of one record, or of a bounded selection of records, and records what the run read. Only a run calls it. It is one of the platform's eight state operations
(`pgc-ri2-execution/ARCHITECTURE.md` §4), defined once and shared by every platform.

## Machine block

```yaml
envelope:
  identity: platform::PBSW_READ_RECORD
  kind: state_operation
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  acts_on: record
  verb: read
  called_by: run
  inputs:
    record_type: {required: true, holds: text}
    id: {required: false, holds: text}
    selection: {required: false, holds: mapping}
    fields: {required: false, holds: list, of: text}
  outcomes:
    - outcome: found
      failure: false
      outputs:
        record: {required: true, holds: mapping}
        revision: {required: true, holds: whole_number}
    - outcome: listed
      failure: false
      outputs:
        records: {required: true, holds: list, of: mapping}
    - outcome: not_found
      failure: false
      outputs: {}
    - outcome: refused
      failure: true
      outputs: {}
  checks: [sealed_record_type, permitted_fields, bounded_selection]
  store: domain_records
```
