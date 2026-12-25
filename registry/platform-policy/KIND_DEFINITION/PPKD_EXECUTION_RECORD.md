# PPKD_EXECUTION_RECORD — Kind definition: execution record

identity: `platform::PPKD_EXECUTION_RECORD`

An execution record says what one run did: its trigger, its path, the grant it ran under, its outcome and
the state it left. A refused start leaves one too.

| | |
|---|---|
| **Defines** | `execution_record`, a kind of level 0. It has no code, because nobody authors one |
| **Produced by** | A run |

## What one holds

The evidence content rule, `platform::PPEC`, lists every field an execution record holds.

**Construction refuses an authored `execution_record`.** Only a run produces one.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_EXECUTION_RECORD
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: execution_record}
  fields: {}
  closed: true
  trace_fields: []
  produced:
    by: [run]
    fields_from: evidence_content_rule
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
