# PPKD_OPERATOR_RECORD — Kind definition: operator record

identity: `platform::PPKD_OPERATOR_RECORD`

An operator record says what the operator did to a parked delivery, and when.

| | |
|---|---|
| **Defines** | `operator_record`, a kind of level 0. It has no code, because nobody authors one |
| **Produced by** | The platform |

## What one holds

An operator record is a line of the delivery log. It names the event, the subscriber and the act.

**Construction refuses an authored `operator_record`.** Only the platform produces one.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_OPERATOR_RECORD
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: operator_record}
  fields: {}
  closed: true
  trace_fields: []
  produced:
    by: [platform]
    fields_from: delivery_log
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
