# PPKD_SUBDOMAIN — Kind definition: subdomain

identity: `platform::PPKD_SUBDOMAIN`

This definition sets the full rules for every subdomain. A subdomain is a bounded part of a
domain, and it owns record types. Each record type, relation type and workflow names its one subdomain,
so the subdomain lists no members. The generator writes each subdomain from a domain's rules, and
nobody edits it. Construction checks every such artifact against this definition, and refuses anything
it does not allow.

| | |
|---|---|
| **Restates** | Execution Model (`3a`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The
brackets say where each value comes from: a category of rule, the first lines of a change request, or its bindings.

| Field | Required | What it holds |
|---|---|---|
| `subdomain` | Yes | The subdomain's name, as a word (bindings) |
| `purpose` | Yes | One sentence: the business the subdomain covers (bindings) |
| `terms` | No | The subdomain's vocabulary: each term and what it means (Definition) |
| `provenance` | Yes | The rules it came from, each by its address and digest. A trace field |

## Rules within the declaration

**M6: a term has one meaning in its subdomain.** Construction refuses a subdomain that lists one
term twice.

**A subdomain is definitional.** Record types, relation types and workflows refer to it. It refers to
nothing, so it never depends on its members.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_SUBDOMAIN
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: subdomain, namespace: domain, pattern: DPSD_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    subdomain: {position: 1, required: true, holds: word}
    purpose: {position: 2, required: true, holds: text}
    terms:
      position: 3
      required: false
      holds: list
      unique: term
      min_items: 1
      of: mapping
      fields:
        term: {position: 1, required: true, holds: text}
        means: {position: 2, required: true, holds: text}
    provenance:
      position: 4
      required: true
      holds: mapping
      fields:
        rules: {position: 1, required: true, holds: identity}
        from:
          position: 2
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            rule: {position: 1, required: true, holds: word}
            digest: {position: 2, required: true, holds: digest}
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
