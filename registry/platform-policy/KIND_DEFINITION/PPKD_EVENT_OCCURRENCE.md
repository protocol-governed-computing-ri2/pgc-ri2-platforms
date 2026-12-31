# PPKD_EVENT_OCCURRENCE — Kind definition: event occurrence

identity: `platform::PPKD_EVENT_OCCURRENCE`

An event occurrence is one announcement of an event. A committed run writes it in the same transaction as
the change it announces.

| | |
|---|---|
| **Defines** | `event_occurrence`, a kind of level 0. It has no code, because nobody authors one |
| **Produced by** | A run |

## What one holds

An event occurrence takes its fields from the event its workflow announces, and from the event envelope.

**Construction refuses an authored `event_occurrence`.** Only a run produces one.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_EVENT_OCCURRENCE
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: event_occurrence}
  fields: {}
  closed: true
  trace_fields: []
  produced:
    by: [run]
    fields_from: atomic_workflow
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
