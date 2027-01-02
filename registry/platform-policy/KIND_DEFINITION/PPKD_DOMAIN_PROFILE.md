# PPKD_DOMAIN_PROFILE — Kind definition: domain profile

identity: `platform::PPKD_DOMAIN_PROFILE`

This definition sets the full rules for every domain profile: what the domain is, what it owns, whether
it claims authority, and which federations it accepts. The generator writes each one from a domain's
rules, and nobody edits it. Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Domain Profiles (`6c`) §5 |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The
brackets say where each value comes from: a category of rule, the first lines of a change request, or its bindings.

| Field | Required | What it holds |
|---|---|---|
| `domain` | Yes | The domain's name (first lines) |
| `change` | Yes | `new`, or `existing` (the number of the change request) |
| `subjects` | Yes | The functional problem it owns (first lines) |
| `authority_claim` | Yes | An authority with its basis, or a concern of a named authority (bindings) |
| `federations` | Yes | The federations that may compose the domain, each by its profile's identity. May be empty (first lines) |
| `kinds_proposed` | Yes | Domain kinds it proposes for the vocabulary. May be empty |
| `request_log` | No | The request log the domain asks the platform to keep: who reviews it, and who removes it (first lines, platform C13) |
| `provenance` | Yes | The rules it came from, each by its address and digest. A trace field |

## Rules within the declaration

**Every domain profile states whether the domain is an authority or a concern** (DP-4).

**G2: the role that accepts for a domain never proposes for the platform.** No role that accepts the
profile proposes a platform artifact.

**The domain's authority accepts each federation that composes it.** A federation's manifest may
list the domain only when the profile of the member's sealed binding names that federation (F6). The
federation's profile lives in the federation's own snapshot, so the domain seals before any manifest
that lists it.

**Nobody writes down which members a domain depends on.** Construction works it out from the domain's
calls, its event paths and its sign-ins, and the manifest permits each one.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_DOMAIN_PROFILE
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [stakeholder]
declaration:
  defines:
    - {kind: domain_profile, namespace: domain, pattern: DPNP_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
  fields:
    domain: {position: 1, required: true, holds: word}
    change: {position: 2, required: true, holds: one_of, values: [new, existing]}
    subjects: {position: 3, required: true, holds: text}
    authority_claim:
      position: 4
      required: true
      holds: either
      options:
        - holds: mapping
          fields:
            authority: {position: 1, required: true, holds: fixed, value: claimed}
            basis: {position: 2, required: true, holds: text}
        - holds: mapping
          fields:
            concern_of: {position: 1, required: true, holds: reference, to_kind: platform_authority, reached_by: any}
    federations: {position: 5, required: true, holds: list, of: reference, to_kind: federation_profile, reached_by: any, crosses: true}
    kinds_proposed: {position: 6, required: true, holds: list, of: word}
    request_log:
      position: 7
      required: false
      holds: mapping
      fields:
        reviewed_by: {position: 1, required: true, holds: word}
        removed_by: {position: 2, required: true, holds: text}
    provenance:
      position: 8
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
  conditions:
    - condition: authority_on_its_road
      over: block
      let:
        - name: platform_roles
          value: 'distinct(values(admitted).filter(a, starts_with(a.envelope.identity, "platform::")).map(a, a.envelope.governance.proposed_by))'
      each: x.envelope.governance.accepted_by
      check: '!(it in platform_roles)'
      at: envelope.governance.accepted_by
      says: '"G2: " + it + " accepts for the domain, and it also proposes for the platform"'
```
