# PBSW_DELETE_RECORD

identity: `platform::PBSW_DELETE_RECORD`

`DELETE_RECORD` stages the removal of one record from active use, under its lifecycle, at the revision the run read. Only a run calls it. It is one of the platform's eight state operations
(`pgc-ri2-execution/ARCHITECTURE.md` §4), defined once and shared by every platform.

## Machine block

```yaml
envelope:
  identity: platform::PBSW_DELETE_RECORD
  kind: state_operation
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  acts_on: record
  verb: delete
  called_by: run
  inputs:
    record_type: {required: true, holds: text}
    id: {required: true, holds: text}
    expected_revision: {required: true, holds: whole_number}
    transition: {required: true, holds: text}
  outcomes:
    - outcome: deleted
      failure: false
      outputs: {}
    - outcome: not_found
      failure: false
      outputs: {}
    - outcome: out_of_state
      failure: false
      outputs: {}
    - outcome: conflict
      failure: true
      outputs: {}
    - outcome: refused
      failure: true
      outputs: {}
  checks: [sealed_record_type, expected_revision, declared_transition, owned_transition, retention]
  store: domain_records
```
