# PPKD_AUTHORITY — Kind definition: authority

identity: `platform::PPKD_AUTHORITY`

This definition sets the full rules for every authority, on the platform road and on the domain road.
An authority says who holds it, which authority created it, which role accepts for it, and what it alone may decide. Construction
checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Defines** | `platform_authority`, code `PPAU`, and `domain_authority`, code `DPAU` |
| **Restates** | Governance Closure & Authority (`2e`) |

## Identity

**A platform authority's identity takes the form `platform::PPAU_<NAME>`.** `<NAME>` names who holds
it, such as `OWNER`. **A domain authority's takes the form `<domain>::DPAU_<NAME>`,** where `<NAME>` is
the domain's name in capitals.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. A field with a road
belongs to that road alone.

| Field | Required | Road | What it holds |
|---|---|---|---|
| `who` | Yes | Both | Who holds the authority |
| `constituted_by` | Yes | Both | The authority that created it. The platform's root writes `genesis` |
| `accepts_by` | Yes | Both | The role that accepts each artifact naming this authority, as a word. Which person holds the role is state |
| `jurisdiction` | Yes | Both | The kinds it governs, in `subjects`, and what it alone may decide, in `decisions` |
| `relations` | Yes | Platform | The authorities above it and beside it |
| `delegates` | No | Both | Each decision it hands to another authority, and that authority. The delegating authority stays answerable, and a later change takes the decision back |
| `provenance` | Yes | Domain | The rules it came from, each by its address and digest. A trace field |

## Rules that span artifacts

**Only a platform authority may be the root.** Exactly one authority writes `genesis` in
`constituted_by`, and no authority creates itself. `platform::PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY#CA-4`
refuses any other set.

**No two platform authorities claim one decision.** The same constitution refuses the second claim.

**An authority delegates only a decision it holds.** `platform::PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY#CA-5`
refuses a delegation that goes further than its source.

**An authority's role accepts, and another role proposes.** `platform::PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY#CA-14`
refuses an artifact with any other acceptor.

**Whoever accepts for the authority above appoints.** `constituted_by` names that authority, so an appointment needs
no declaration of its own. The platform keeps who holds each role as state, outside every seal.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_AUTHORITY
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [stakeholder]
declaration:
  defines:
    - {kind: platform_authority, namespace: platform, pattern: PPAU_<NAME>, governance_assertion: genesis_may_omit, after_genesis_governed_by: constituted_by}
    - {kind: domain_authority, namespace: domain, pattern: DPAU_<NAME>, governance_assertion: required, after_genesis_governed_by: constituted_by}
  fields:
    who: {position: 1, required: true, holds: word}
    constituted_by:
      position: 2
      required: true
      holds: either
      options:
        - {roads: [platform], holds: fixed, value: genesis}
        - {holds: reference, to_kind: platform_authority, reached_by: any}
    accepts_by: {position: 3, required: true, holds: word}
    jurisdiction:
      position: 4
      required: true
      holds: mapping
      fields:
        subjects: {position: 1, required: true, holds: list, min_items: 1, of: kind}
        decisions: {position: 2, required: true, holds: list, min_items: 1, of: word}
    relations:
      position: 5
      roads: [platform]
      required: true
      holds: mapping
      fields:
        above: {position: 1, required: true, holds: list, of: reference, to_kind: platform_authority, reached_by: any}
        beside: {position: 2, required: true, holds: list, of: reference, to_kind: platform_authority, reached_by: any}
    delegates:
      position: 6
      required: false
      holds: list
      min_items: 1
      unique: decision
      of: mapping
      fields:
        decision: {position: 1, required: true, holds: word}
        to: {position: 2, required: true, holds: reference, to_kind: [platform_authority, domain_authority], reached_by: any}
    provenance:
      position: 7
      roads: [domain]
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
