# PPKD_DETERMINATION_RECORD — Kind definition: determination record

identity: `platform::PPKD_DETERMINATION_RECORD`

A determination record says what a checker decided about one proposal, one release or one component.

| | |
|---|---|
| **Defines** | `determination_record`, a kind of level 0. It has no code, because nobody authors one |
| **Produced by** | Construction, acceptance or a component check |

## What one holds

The evidence content rule, `platform::PPEC`, lists every field a determination record holds.

**Construction refuses an authored `determination_record`.** Only construction, acceptance or a component check produces one.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_DETERMINATION_RECORD
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: determination_record}
  fields: {}
  closed: true
  trace_fields: []
  produced:
    by: [construction, acceptance, component_check]
    fields_from: evidence_content_rule
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
