# PBSW_CREATE_RECORD

identity: `platform::PBSW_CREATE_RECORD`

`CREATE_RECORD` stages a new record of a sealed record type, and returns its identity. The record commits with the run, or not at all. Only a run calls it. It is one of the platform's eight state operations
(`pgc-ri2-execution/ARCHITECTURE.md` §4), defined once and shared by every platform.

## Machine block

```yaml
envelope:
  identity: platform::PBSW_CREATE_RECORD
  kind: state_operation
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  acts_on: record
  verb: create
  called_by: run
  inputs:
    record_type: {required: true, holds: text}
    transition: {required: true, holds: text}
    values: {required: true, holds: mapping}
  outcomes:
    - outcome: created
      failure: false
      outputs:
        id: {required: true, holds: text}
        revision: {required: true, holds: whole_number}
    - outcome: duplicate
      failure: false
      outputs:
        field: {required: true, holds: text}
    - outcome: refused
      failure: true
      outputs: {}
  checks: [sealed_record_type, declared_transition, owned_transition, permitted_fields, uniqueness]
  store: domain_records
```
