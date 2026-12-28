# PPKD_ACTOR — Kind definition: actor

identity: `platform::PPKD_ACTOR`

This definition sets the full rules for every actor: one kind of caller of the domain's workflows. An
actor says who may call. Its identification says how the platform knows them, and the constitution says
which roles stay apart. The machine generates each one from a domain's ledger, and nobody edits it.
Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Domain Profiles (`6c`) §5, its boundary exposure |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `actor` | Yes | The actor's name, as a word (B-4) |
| `declared_as` | Yes | The name people use for it: a role's name, or a member's own name (B-4) |
| `kind` | Yes | `person`, any signed-in principal acting as themselves; `role`, which a principal acts in only while they hold it; or `member`, another member of the federation (B-4) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Machine block

```yaml
envelope:
  identity: platform::PPKD_ACTOR
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: actor, namespace: domain, pattern: DBAC_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    actor: {position: 1, required: true, holds: word}
    declared_as: {position: 2, required: true, holds: text}
    kind: {position: 3, required: true, holds: one_of, values: [person, role, member]}
    provenance:
      position: 4
      required: true
      holds: mapping
      fields:
        ledger: {position: 1, required: true, holds: identity}
        answers:
          position: 2
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            question: {position: 1, required: true, holds: word}
            digest: {position: 2, required: true, holds: digest}
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
