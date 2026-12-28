# PPCN_DOMAIN_PROFILES — Constitution: domain profiles

identity: `platform::PPCN_DOMAIN_PROFILES`

This constitution sets what every domain on the platform accepts. A domain is bounded, owns its
subjects, and states whether it is an authority or a concern of one. It never weakens the
governance that reaches it, has no private way in, and changes only through governed
transformation.

| | |
|---|---|
| **Restates** | Domain Profiles (`6c`) |
| **Obligations** | DP-1 to DP-15, every requirement of `6c` |

## What it holds

**A domain never weakens the governance that reaches it.** Its own rules compose with the
platform's by dominance, and none contradicts one that already applies.

**Every domain profile says whether the domain is an authority or a concern.** A domain becomes an
authority only by passing the authority test, never by being named, bounded or separately owned.

**A domain has no private way in.** Construction admits its artifacts as it admits any others, and
the domain changes only through governed transformation against a baseline.

**A domain reaches another only through what the other declares.** A write across the boundary
needs the governance of the store it writes, never mere reach.

**A domain has no private vocabulary, and never claims genesis.**

## Machine block

```yaml
envelope:
  identity: platform::PPCN_DOMAIN_PROFILES
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 6c
  applies_to: [domain_policy, domain_behavior]
  standard_revision: "v2"
  enforcement:
    - {requirement: DP-1, title: "a domain never weakens the governance that reaches it", checked: construction.admission, refuses_when: proposal_carries_policy_artifact, evidence: observational, reason: "A domain's change never carries platform policy, and every platform rule judges the domain beside its own"}
    - {requirement: DP-2, title: "a domain's rules compose by dominance", checked: construction.composition, evidence: structural, gap: by_construction, proof: "parity: every refusal case; construction: shuffled candidates", reason: "Any finding refuses, whichever constitution states the rule, so a domain's rules only add refusals"}
    - {requirement: DP-3, title: "a domain becomes an authority only by the authority test", checked: construction.composition, evidence: structural, gap: by_construction, proof: "regression: under four authorities, so it is a federation", reason: "A domain either claims authority with its basis or names the authority it is a concern of. Construction counts authorities from that field alone"}
    - {requirement: DP-4, title: "every domain profile says authority or concern", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a required field left out", reason: "The definition of the domain profile requires the claim: an authority with its basis, or the authority the domain is a concern of"}
    - {requirement: DP-5, title: "a domain has no private way in", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: no input but a proposal and its declared flags", reason: "Construction admits a domain's artifacts through the same proposal as any other"}
    - {requirement: DP-6, title: "a domain changes only through governed transformation", checked: transformation, evidence: structural, gap: by_construction, proof: "regression: release 1 builds on release 0; regression: the build refuses a change the owner has not approved", reason: "A domain changes only through a proposal against its sealed baseline"}
    - {requirement: DP-7, title: "a write across a domain boundary needs the store's governance", checked: construction.composition, evidence: structural, gap: by_construction, proof: "runtime: a run writes only its subdomain's database", reason: "No domain writes another's store. Each run writes the store of its own subdomain, and another member hears of it through an event or a request"}
    - {requirement: DP-8, title: "a domain depends only on what another declares", checked: construction.composition, refuses_when: permitted_crossing, evidence: observational, reason: "A domain names another's published event or service contract, and nothing else of it. The manifest permits each crossing, and construction checks it against both seals"}
    - {requirement: DP-9, title: "a domain has no private vocabulary", checked: construction.classification, refuses_when: kind_absent_or_unregistered, evidence: observational, reason: "Construction admits only kinds the platform's vocabulary lists"}
    - {requirement: DP-10, title: "governance as subject matter grants no power over the platform", checked: construction.composition, refuses_when: authority_on_its_road, evidence: observational, reason: "A domain answers to its own authority, whatever it is about. Its owner holds a role of the domain, and none of the platform's"}
    - {requirement: DP-11, title: "a domain never claims genesis", checked: construction.classification, refuses_when: governance_assertion_missing_where_kind_requires, evidence: observational, reason: "Every domain kind requires a governance assertion, so a domain artifact that writes genesis is refused"}
    - {requirement: DP-12, title: "a domain states the capabilities it requires and permits", checked: construction.composition, refuses_when: behavior_within_policy, evidence: observational, reason: "The definition of the domain constitution requires its capabilities, and construction holds the workflows to them (K12)"}
    - {requirement: DP-13, title: "each workflow and record type names a declared subdomain", checked: construction.declaration, refuses_when: one_subdomain, evidence: observational, reason: "Same as SM-21"}
    - {requirement: DP-14, title: "a relation joins record types of one subdomain", checked: construction.declaration, refuses_when: changes_stay_home, evidence: observational, reason: "Construction refuses a relation type that reaches another subdomain (M3). A record names one there by reference"}
    - {requirement: DP-15, title: "no snapshot claims a domain profile in place of a platform profile", checked: construction.admission, evidence: structural, gap: by_construction, proof: "baseline: a proposal that claims another profile", reason: "Construction seals only what claims an admitted platform profile"}
```
