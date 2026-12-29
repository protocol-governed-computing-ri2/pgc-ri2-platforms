# PPCN_COMPOSITION_AND_FEDERATION — Constitution: composition and federation

identity: `platform::PPCN_COMPOSITION_AND_FEDERATION`

This constitution sets how domains join. Each domain keeps its own policy, records and owner. A manifest
pins one sealed release of each member, and says what may cross between them. A federation is such a
composition under two or more authorities.

| | |
|---|---|
| **Restates** | Composition & Federation (`2g`) |
| **Obligations** | CO-1 to CO-15, every requirement of `2g` |

## What it holds

**Domains join only through a manifest.** Construction admits it and seals it. Each version pins one
sealed release of each member, and names the version it replaces.

**Each member accepts the composition** in its own sealed profile. The manifest changes nothing inside a
member.

**One member reaches another only as the manifest lists**: by a published event, a service request or its
reply. The receiver's own grant still decides whether a run starts.

**A duty names who owes what, and by when.** Each bound member reports what it did. A duty without that
report stays open, and a named party answers for it.

**A row that waits says what it waits for.** Local copies and a member's exit wait until a domain needs them.

## Machine block

```yaml
envelope:
  identity: platform::PPCN_COMPOSITION_AND_FEDERATION
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 2g
  applies_to: [domain_policy, domain_behavior, domain_binding, federation_policy]
  standard_revision: "v2"
  enforcement:
    - {requirement: CO-1, title: "domains join only through a sealed manifest", checked: construction.composition, refuses_when: permitted_crossing, evidence: observational, proof: "regression: run refuses a release the manifest does not pin", reason: "A crossing needs a sealed manifest that permits it"}
    - {requirement: CO-2, title: "each manifest pins one sealed release of each member", checked: construction.composition, refuses_when: pinned_members, evidence: observational, reason: "Construction looks each member up in the store it seals into, and holds each version to the one before it (F1, F2 and F5)"}
    - {requirement: CO-3, title: "each manifest version names the one it replaces", checked: construction.composition, refuses_when: pinned_members, evidence: observational, reason: "Same as CO-2. The first version names the genesis"}
    - {requirement: CO-4, title: "each member accepts the composition in its own profile", checked: construction.composition, refuses_when: accepted_membership, evidence: observational, reason: "Construction reads the acceptance from the member's own sealed profile (F6)"}
    - {requirement: CO-5, title: "a federation joins members of two or more authorities", checked: construction.composition, evidence: structural, gap: by_construction, proof: "regression: under four authorities, so it is a federation", reason: "The web federation joins members of four authorities, and each one accepts it (CO-4)"}
    - {requirement: CO-6, title: "a manifest changes nothing inside a member", checked: construction.structure, evidence: structural, gap: by_construction, proof: "parity: undeclared declaration field", reason: "The definition of the manifest holds no field for a declaration of a member"}
    - {requirement: CO-7, title: "one member reaches another only by a service request, a reply or a published event", checked: construction.declaration, refuses_when: declared_interaction, evidence: observational, reason: "Construction refuses a command grant that admits a member (U2). The manifest judges every crossing"}
    - {requirement: CO-8, title: "the receiver authorizes whatever a crossing starts", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: an operation with no grant in force starts no run; regression: construction refuses a start path with no trigger", reason: "The receiving workflow declares its own start path, whatever the manifest permits"}
    - {requirement: CO-9, title: "a receiver depends only on published events and their values", checked: construction.composition, refuses_when: permitted_crossing, evidence: observational, reason: "Construction compares each event a member takes with the event its source seals"}
    - {requirement: CO-10, title: "no event carries an erasable value, and nobody keeps one from a reply", checked: construction.declaration, refuses_when: lasting_event_fields, evidence: observational, proof: "runtime: an interactive request answers the asking run and leaves no trace", reason: "Construction refuses an event that carries an erasable field. The trail of an asking run keeps no trace of the reply. No condition refuses a workflow that stores such a value yet"}
    - {requirement: CO-11, title: "a decision uses a local copy only within its stated limit", checked: execution, evidence: structural, gap: pending, reason: "No domain keeps a local copy of another domain's facts"}
    - {requirement: CO-12, title: "a duty states who owes what, to whom, and by when", checked: construction.structure, evidence: structural, gap: by_construction, proof: "parity: a required field left out", reason: "The definition of the federation constitution requires each entry of a duty"}
    - {requirement: CO-13, title: "the duties of a composition can all hold at once", checked: construction.composition, refuses_when: duties_hold_together, evidence: observational, reason: "Construction refuses two opposed duties of one federation (F10). It compares no member release with the duties it accepted, and records no decision by a person, yet"}
    - {requirement: CO-14, title: "each bound member reports what it owes in time, or the duty stays open with a named party", checked: execution, refuses_when: duty_discharged, evidence: observational, proof: "regression: SF-22: a wallet holder is forgotten; regression: SF-26: no member answers a forget request within a day", reason: "Construction refuses a duty that a member has no way to discharge (F9). At a run, the starting domain keeps one request for each bound member until that member answers"}
    - {requirement: CO-15, title: "a member leaves only when the manifest answers for everything it held", checked: construction.composition, evidence: structural, gap: pending, reason: "No member has left the federation. The freeze keeps this out until RI-2 is public"}
```
