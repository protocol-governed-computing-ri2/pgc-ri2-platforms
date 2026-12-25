# PPKD_READ_RECORD — Kind definition: read record

identity: `platform::PPKD_READ_RECORD`

A read record says how the inspector answered one governed read, and who asked.

| | |
|---|---|
| **Defines** | `read_record`, a kind of level 0. It has no code, because nobody authors one |
| **Produced by** | The inspector |

## What one holds

The evidence content rule, `platform::PPEC`, lists every field a read record holds.

**Construction refuses an authored `read_record`.** Only the inspector produces one.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_READ_RECORD
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: read_record}
  fields: {}
  closed: true
  trace_fields: []
  produced:
    by: [inspector]
    fields_from: evidence_content_rule
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
