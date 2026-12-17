# PPKC_DOMAIN_CONSTITUTION — Kind contract: domain constitution

identity: `platform::PPKC_DOMAIN_CONSTITUTION`

This contract sets the full rules for every `domain_constitution` artifact: the domain's rules: one row per rule of its ledger, each with the condition that refuses a violation. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Domain Profiles (`6c`) §5, its governance |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `restates` | Yes | The ledger it restates, by identity and digest (O-2) |
| `applies_to` | Yes | `domain_policy` and `domain_behavior` |
| `enforcement` | Yes | One row per rule, as in a platform constitution (O-2). A standing policy's row also holds `authorizes`: the `operation` it authorizes, and exactly one of: the event it authorizes it on, `on_event`; the deadline, `on_deadline`, the record type and the state a record waits in; a service request under the domain's own contract, `on_request`, with the member that asks in `from`; or a reply under another member's contract, `on_reply`, with the reply's `outcome`. Each is named as the domain names it (O-6, O-7) |
| `conditions` | No | Its rules in the condition language, each over a `request` or an `event` (O-2, O-6) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**The machine generates the whole constitution from the ledger.** Nobody writes one by hand.

**A standing policy is a row that authorizes.** An event grants no authority. A row with
`authorizes` lets one operation act on one event, and an event path names that row in
`authorized_by` (T3). A row may instead authorize one operation on one deadline, the time a record
of one type may wait in one state, which a deadline path names. The row names the operation, the
event, the record type and the state by their names in the domain, because policy seals before the
behavior it governs. A row authorizes on exactly one event or one deadline.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_DOMAIN_CONSTITUTION
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: domain_constitution
  identity_rules:
    namespace: domain
    pattern: DPCN_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    restates:
      position: 1
      required: true
      holds: mapping
      fields:
        ledger: {position: 1, required: true, holds: identity}
        digest: {position: 2, required: true, holds: digest}
    applies_to: {position: 2, required: true, holds: list, min_items: 1, of: one_of, values: [domain_policy, domain_behavior]}
    enforcement:
      position: 3
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        requirement: {position: 1, required: true, holds: standard_requirement_id}
        checked:
          position: 2
          required: true
          holds: one_of
          values:
            - construction.reading
            - construction.admission
            - construction.classification
            - construction.declaration
            - construction.normalization
            - construction.resolution
            - construction.composition
            - construction.determination
            - construction.structure
            - construction.projection
            - construction.materialization
            - construction.verification
            - construction.attestation
            - construction.throughout
            - sealing
            - acceptance
            - execution
            - transformation
            - inspection
        refuses_when: {position: 3, required: false, holds: word}
        evidence: {position: 4, required: true, holds: one_of, values: [observational, structural, comparative, derivational]}
        gap: {position: 5, required: false, holds: one_of, values: [pending, by_construction]}
        title: {position: 6, required: false, holds: text}
        reason: {position: 7, required: false, holds: text}
        authorizes:
          position: 8
          required: false
          holds: mapping
          fields:
            operation: {position: 1, required: true, holds: word}
            on_event: {position: 2, required: false, holds: word}
            on_deadline:
              position: 3
              required: false
              holds: mapping
              fields:
                record: {position: 1, required: true, holds: word}
                state: {position: 2, required: true, holds: word}
            from: {position: 4, required: false, holds: word}
            on_request: {position: 5, required: false, holds: reference, to_kind: service_contract}
            on_reply: {position: 6, required: false, holds: identity}
            outcome: {position: 7, required: false, holds: word}
    conditions:
      position: 4
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        condition: {position: 1, required: true, holds: word}
        over: {position: 2, required: true, holds: one_of, values: [request, event]}
        operation: {position: 3, required: true, holds: word}
        check: {position: 4, required: true, holds: text}
        says: {position: 5, required: true, holds: text}
    provenance:
      position: 5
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
  conditions:
    - condition: declaration_value_misfits_contract
      over: block
      each: 'x.declaration.enforcement.filter(r, get(r, "authorizes") != null)'
      check: 'size(["on_event", "on_deadline", "on_request", "on_reply"].filter(k, get(it.authorizes, k) != null)) == 1 && (get(it, "authorizes.on_reply") != null) == (get(it, "authorizes.outcome") != null) && (get(it, "authorizes.on_request") == null || get(it, "authorizes.from") != null)'
      at: declaration.enforcement
      says: '"T3: " + x.envelope.identity + "#" + it.requirement + " authorizes on other than exactly one event, deadline, request with its asker, or reply with its outcome"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
