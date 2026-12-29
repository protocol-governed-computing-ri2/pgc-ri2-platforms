# PPKD_MANIFEST — Kind definition: manifest

identity: `platform::PPKD_MANIFEST`

This definition sets the full rules for every manifest. A manifest names the
domain releases a federation composes, and the service requests it lets one member make of another.
It points to each member's executable seal, and copies nothing from it. The machine generates each manifest from a federation's ledger and the store, and
nobody edits it. Construction checks every such artifact against this definition, and refuses
anything it does not allow.

| | |
|---|---|
| **Restates** | Domain Profiles (`6c`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `federation` | Yes | The federation's profile. A reference to a `federation_profile` (F-1) |
| `members` | Yes | Each member: its `domain`, its `release` name, and `seal`, the identity of the release's executable seal: its binding, or its behavior when the release binds no component (F-2) |
| `subscriptions` | No | Each event one member publishes and another takes: its `publisher`, the `event` by address, and its `subscriber` (F-3) |
| `requests` | No | Each service request one member may make of another: its `caller`, and the provider's service `contract`, by identity (F-4). The relay carries only these requests and their replies, and a caller asks only these interactive services |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**F1: each member is a sealed domain release on the federation's platform.** Construction looks up
each member's `seal` in the store it seals into. The store must hold that identity under the
member's `release` name, as the release's `binding` seal, or as its `behavior` seal when the release
holds no binding seal. The seal must pass acceptance. Its
release must sit on the platform release the manifest seals against. Construction refuses a manifest
with any other member, and names the member.

**F2: each domain appears once in a manifest version.** Construction refuses a manifest that lists
one domain twice.

**F3: each subscription joins a published event to a path that takes it.** Construction reads the
publisher's seal, which must hold the event and mark it `published`. It reads the
subscriber's seal, which must hold an event path that takes the event. Each input that path takes from a carried record or field must be one the event carries.

**F4: each path that takes another member's event is listed.** Construction refuses a manifest whose
member holds such a path and no subscription for it. So the manifest names every interaction between members.

**F5: each manifest version replaces the one before it.** The federation's change `n` seals version
`n`. Version 0 seals on the genesis of its platform release. Version `n` seals on version `n-1` of
the same federation, so its baseline names the version it replaces. Construction refuses any other
baseline.

**F6: each member accepts the federation.** The profile in each member's seal must name
the federation in `federations`. Construction refuses a manifest that lists a member whose authority
has not accepted it.

**F7: each permitted request joins a caller that makes it to a provider that serves it.** Each
request's `caller` and the namespace of its `contract` must be two members. The caller's seal must
hold a workflow that requests the contract or asks it, or an actor the platform signs in through it
(D138). The provider's seal must hold the contract,
as a `service_contract`, and a workflow with a `service` start path that takes it.

**F8: each request a member makes is listed.** Construction refuses a manifest whose member holds a
workflow that requests or asks a contract the manifest does not permit that member. So the manifest
names every request between members, as F4 names every event.

**A composition, or a federation.** Construction counts the authorities the members answer to: each
member's own domain authority, or the authority it is a concern of. Members under one authority make
a composition. Members under two or more, each of which accepts the manifest, make a federation.

**The platform relays each listed event and request.** The relay copies each new event a
subscription lists from the publisher's trail to the subscriber's trail. It copies each queued
request the manifest permits into the provider's trail, and each reply back. An interactive request
reaches its provider only through the asker the manifest feeds. No member reads another member's
store.

**A manifest points, and copies nothing.** It holds no member's artifacts. A member that leaves
takes its own artifacts with it, and the next version stops pointing to it.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_MANIFEST
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: manifest, namespace: federation, pattern: FPMF_<NAME>, governance_assertion: required, after_genesis_governed_by: federation_profile}
  fields:
    federation: {position: 1, required: true, holds: reference, to_kind: federation_profile, reached_by: one_or_more}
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
        seal: {position: 3, required: true, holds: digest}
    subscriptions:
      position: 3
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        publisher: {position: 1, required: true, holds: word}
        event: {position: 2, required: true, holds: fragment, to_kind: atomic_workflow, fragment: event, crosses: true}
        subscriber: {position: 3, required: true, holds: word}
    requests:
      position: 4
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        caller: {position: 1, required: true, holds: word}
        contract: {position: 2, required: true, holds: reference, to_kind: service_contract, reached_by: any, crosses: true}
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
