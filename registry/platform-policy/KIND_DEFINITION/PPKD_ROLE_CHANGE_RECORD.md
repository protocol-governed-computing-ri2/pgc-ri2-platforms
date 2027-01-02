# PPKD_ROLE_CHANGE_RECORD — Kind definition: role change record

identity: `platform::PPKD_ROLE_CHANGE_RECORD`

A role change record says that the platform assigned a role to a principal, or revoked one. It also records each
appointment of the role that accepts for an authority, and its end.

| | |
|---|---|
| **Defines** | `role_change_record`, a kind of level 0. It has no code, because nobody authors one |
| **Produced by** | The platform |

## What one holds

The evidence content rule, `platform::PPEC`, lists every field a role change record holds.

**Construction refuses an authored `role_change_record`.** Only the platform produces one.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_ROLE_CHANGE_RECORD
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [stakeholder]
declaration:
  defines:
    - {kind: role_change_record}
  fields: {}
  closed: true
  trace_fields: []
  produced:
    by: [platform]
    fields_from: evidence_content_rule
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
