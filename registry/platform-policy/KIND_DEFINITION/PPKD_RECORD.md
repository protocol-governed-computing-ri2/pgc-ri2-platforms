# PPKD_RECORD — Kind definition: record

identity: `platform::PPKD_RECORD`

A record is one stored instance of a record type or of a relation type. It is business state, and a later run
may change it.

| | |
|---|---|
| **Defines** | `record`, a kind of level 0. It has no code, because nobody authors one |
| **Produced by** | A state operation |

## What one holds

A record takes its fields from its record type, together with its identity, its lifecycle state and its
revision.

**Construction refuses an authored `record`.** Only a state operation produces one.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_RECORD
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: record}
  fields: {}
  closed: true
  trace_fields: []
  produced:
    by: [state_operation]
    fields_from: record_type
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
