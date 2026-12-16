# PPKC_DOMAIN_PROFILE — Kind contract: domain profile

identity: `platform::PPKC_DOMAIN_PROFILE`

This contract sets the full rules for every `domain_profile` artifact: what the domain is, what it owns, whether it claims authority, and what it depends on. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Domain Profiles (`6c`) §5 |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `domain` | Yes | The domain's name (P-1) |
| `change` | Yes | `new`, or `existing` (P-1) |
| `subjects` | Yes | The functional problem it owns (P-2) |
| `authority_claim` | Yes | An authority with its basis, or a concern of a named authority (B-2) |
| `depends_on` | Yes | The domains it reads, each through a declared surface. May be empty (B-3) |
| `federations` | Yes | The federations that may compose the domain, each by name. May be empty (B-8) |
| `kinds_proposed` | Yes | Domain kinds it proposes for the vocabulary. May be empty |
| `request_log` | No | The request log the domain asks the platform to keep: who reviews it, and who removes it (C-5, platform C13) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**Every domain profile states whether the domain is an authority or a concern** (DP-4).

**G2: the domain owner holds a domain role, never a platform role.** No role that accepts the
profile proposes a platform artifact.

**The domain's authority accepts each federation that composes it.** A federation's manifest may
list the domain only when the profile of the member's sealed binding names that federation (F6). The
domain names a federation by its word, so the domain seals before any manifest that lists it.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_DOMAIN_PROFILE
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: domain_profile
  identity_rules:
    namespace: domain
    pattern: DPNP_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile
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
            concern_of: {position: 1, required: true, holds: reference, to_kind: authority}
    depends_on:
      position: 5
      required: true
      holds: list
      of: mapping
      fields:
        domain: {position: 1, required: true, holds: word}
        surface: {position: 2, required: true, holds: identity}
    federations: {position: 6, required: true, holds: list, of: word}
    kinds_proposed: {position: 7, required: true, holds: list, of: word}
    request_log:
      position: 8
      required: false
      holds: mapping
      fields:
        reviewed_by: {position: 1, required: true, holds: word}
        removed_by: {position: 2, required: true, holds: text}
    provenance:
      position: 9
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
  conditions:
    - condition: declaration_value_misfits_contract
      over: block
      let:
        - name: platform_roles
          value: 'distinct(values(admitted).filter(a, starts_with(a.envelope.identity, "platform::")).map(a, a.envelope.governance.proposed_by))'
      each: x.envelope.governance.accepted_by
      check: '!(it in platform_roles)'
      at: envelope.governance.accepted_by
      says: '"G2: the domain owner " + it + " holds a platform role"'
```
