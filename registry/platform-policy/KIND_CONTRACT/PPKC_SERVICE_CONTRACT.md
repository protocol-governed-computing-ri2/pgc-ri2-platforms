# PPKC_SERVICE_CONTRACT — Kind contract: service contract

identity: `platform::PPKC_SERVICE_CONTRACT`

This contract sets the full rules for every `service_contract` artifact: one request a domain serves
for other members of a federation, and the replies it gives. The provider declares it. A caller's
workflow names it in `requests`, and the federation manifest names it in `requests`. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Execution Model (`3a`) §8 |

## The declaration

| Field | Required | What it holds |
|---|---|---|
| `service` | Yes | The request's name, as a word |
| `delivery` | Yes | The delivery class: `queued`, delivered at least once, retried and then parked, or `interactive`, which keeps its caller waiting until `reply_within` passes (decision 12) |
| `reply_within` | Yes | How many seconds a caller waits for a reply. A caller's deadline path settles a request that waits longer |
| `rule` | Yes | The row of the provider's constitution that states the delivery class's rule |
| `takes` | Yes | Each field the request takes, in the field language. A field named `reference` holds the caller's own reference for the record the request is about |
| `replies` | Yes | Each reply: its `outcome`, and the fields it `gives`, in the field language. A reply gives no other field |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**R1: a caller waits a positive time.** `reply_within` is a whole number of seconds above none.

**R2: the rule is a row of the provider's own constitution.** `rule` names a constitution of the
contract's own domain, and a row it holds.

**R3: each reply has its own outcome.** No two replies name one outcome.

## How each delivery class reaches its caller

- **A queued request** commits with the caller's run. The relay carries it to the provider, and the
  provider's reply comes back through the caller's reply path, in a run of its own.
- **An interactive request** is a step of the caller's run, which names the contract in `ask`. The
  platform runs the provider's service path at once, and hands the reply's fields to the steps
  after the ask. When no reply arrives within `reply_within`, the step ends in `no_reply`. The
  reply's fields stay in that run: no trail, relay envelope, request binding, event, log or
  evidence record keeps them. The provider's run keeps only its outcome.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_SERVICE_CONTRACT
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: service_contract
  identity_rules:
    namespace: domain
    pattern: DBSC_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    service: {position: 1, required: true, holds: word}
    delivery: {position: 2, required: true, holds: one_of, values: [queued, interactive]}
    reply_within: {position: 3, required: true, holds: number}
    rule:
      position: 4
      required: true
      holds: mapping
      fields:
        constitution: {position: 1, required: true, holds: reference, to_kind: domain_constitution}
        requirement: {position: 2, required: true, holds: standard_requirement_id}
    takes: {position: 5, required: true, holds: field_definitions}
    replies:
      position: 6
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        outcome: {position: 1, required: true, holds: word}
        gives: {position: 2, required: true, holds: field_definitions}
    provenance:
      position: 7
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
      check: 'get(x, "declaration.reply_within") > 0'
      at: declaration.reply_within
      says: '"R1: " + x.envelope.identity + " gives its caller no positive time to wait"'
    - condition: declaration_value_misfits_contract
      over: block
      when: 'get(x, "declaration.rule.constitution") in admitted'
      check: 'admitted[x.declaration.rule.constitution].envelope.governance.governed_by == x.envelope.governance.governed_by && as_list(get(admitted[x.declaration.rule.constitution], "declaration.enforcement")).exists(r, r.requirement == x.declaration.rule.requirement)'
      at: declaration.rule
      says: '"R2: " + x.envelope.identity + " names a rule that is no row of its own domain constitution"'
    - condition: declaration_value_misfits_contract
      over: block
      check: 'size(duplicates(as_list(get(x, "declaration.replies")).map(r, r.outcome))) == 0'
      at: declaration.replies
      says: '"R3: " + x.envelope.identity + " gives two replies one outcome"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
