# PPKC_FEDERATION_MANIFEST — Kind contract: federation manifest

identity: `platform::PPKC_FEDERATION_MANIFEST`

This contract sets the full rules for every `federation_manifest` artifact. A manifest names the
domain releases a federation composes. It points to each member's sealed binding, and copies
nothing from it. The machine generates each manifest from a federation's ledger and the store, and
nobody edits it. Construction checks every such artifact against this contract, and refuses
anything the contract does not allow.

| | |
|---|---|
| **Restates** | Domain Profiles (`2c`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `federation` | Yes | The federation's profile. A reference to a `federation_profile` (F-1) |
| `members` | Yes | Each member: its `domain`, its `release` name, and `binding`, the identity of the release's sealed binding (F-2) |
| `subscriptions` | No | Each event one member publishes and another takes: its `publisher`, its `event` word and its `subscriber` (F-3) |
| `requests` | No | Each service request one member may make of another: its `caller`, and the provider's service `contract`, by identity. The relay carries only these requests, and their replies |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**F1: each member is a sealed domain binding on the federation's platform.** Construction looks up
each member's `binding` in the store it seals into. The store must hold that identity under the
member's `release` name, as a `binding` seal of that domain, and the seal must pass acceptance. Its
release must sit on the platform release the manifest seals against. Construction refuses a manifest
with any other member, and names the member.

**F2: each domain appears once in a manifest version.** Construction refuses a manifest that lists
one domain twice.

**F3: each subscription joins a published event to a path that takes it.** Construction reads the
publisher's sealed binding, which must hold the event and mark it `published`. It reads the
subscriber's sealed binding, which must hold a member event path from the publisher that takes the
event. Each input that path takes from a carried record or field must be one the event carries.

**F4: each member event path is listed.** Construction refuses a manifest whose member holds a member
event path that no subscription lists. So the manifest names every interaction between members.

**F5: each manifest version replaces the one before it.** The federation's change `n` seals version
`n`. Version 0 seals on the genesis of its platform release. Version `n` seals on version `n-1` of
the same federation, so its baseline names the version it replaces. Construction refuses any other
baseline.

**F6: each member accepts the federation.** The profile of each member's sealed binding must name
the federation in `federations`. Construction refuses a manifest that lists a member whose authority
has not accepted it.

**A composition, or a federation.** Construction counts the authorities the members answer to: each
member's own domain authority, or the authority it is a concern of. Members under one authority make
a composition. Members under two or more, each of which accepts the manifest, make a federation.

**The platform relays each listed event.** The relay copies each new event a subscription lists from
the publisher's trail to the subscriber's trail. No member reads another member's store.

**A manifest points, and copies nothing.** It holds no member's artifacts. A member that leaves
takes its own artifacts with it, and the next version stops pointing to it.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_FEDERATION_MANIFEST
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: federation_manifest
  identity_rules:
    namespace: federation
    pattern: FPMF_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: federation_profile
  fields:
    federation: {position: 1, required: true, holds: reference, to_kind: federation_profile}
    members:
      position: 2
      required: true
      holds: list
      unique: domain
      min_items: 1
      of: mapping
      fields:
        domain: {position: 1, required: true, holds: word}
        release: {position: 2, required: true, holds: word}
        binding: {position: 3, required: true, holds: digest}
    subscriptions:
      position: 3
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        publisher: {position: 1, required: true, holds: word}
        event: {position: 2, required: true, holds: word}
        subscriber: {position: 3, required: true, holds: word}
    requests:
      position: 4
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        caller: {position: 1, required: true, holds: word}
        contract: {position: 2, required: true, holds: identity}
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
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
