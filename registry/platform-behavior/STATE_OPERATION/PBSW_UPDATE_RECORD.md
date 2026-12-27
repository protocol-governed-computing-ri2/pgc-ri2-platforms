# PBSW_UPDATE_RECORD

identity: `platform::PBSW_UPDATE_RECORD`

`UPDATE_RECORD` stages a declared transition of one record at the revision the run read, with its new values and the fields it erases. Only a run calls it. It is one of the platform's eight state operations
(`pgc-ri2-execution/ARCHITECTURE.md` §4), defined once and shared by every platform.

## Machine block

```yaml
envelope:
  identity: platform::PBSW_UPDATE_RECORD
  kind: state_operation
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  acts_on: record
  verb: update
  called_by: run
  inputs:
    record_type: {required: true, holds: text}
    id: {required: true, holds: text}
    expected_revision: {required: true, holds: whole_number}
    transition: {required: true, holds: text}
    values: {required: true, holds: mapping}
    erases: {required: false, holds: list, of: text}
  outcomes:
    - outcome: updated
      failure: false
      outputs:
        record: {required: true, holds: mapping}
        revision: {required: true, holds: whole_number}
    - outcome: not_found
      failure: false
      outputs: {}
    - outcome: out_of_state
      failure: false
      outputs: {}
    - outcome: duplicate
      failure: false
      outputs:
        field: {required: true, holds: text}
    - outcome: conflict
      failure: true
      outputs: {}
    - outcome: refused
      failure: true
      outputs: {}
  checks: [sealed_record_type, expected_revision, declared_transition, owned_transition, permitted_fields, uniqueness, erasure]
  store: domain_records
```
