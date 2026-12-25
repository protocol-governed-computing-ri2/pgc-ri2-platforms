# PPCN_NORMATIVE_PLATFORM_PROFILE — Constitution: the normative platform profile

identity: `platform::PPCN_NORMATIVE_PLATFORM_PROFILE`

This constitution sets what a platform profile may do. A profile selects facilities, narrows them,
fills in the values the family leaves open, and names the claims it supports. It is written outside
the system that claims it. It narrows the family and never widens it.

| | |
|---|---|
| **Restates** | Normative Platform Profile (`6a`) |
| **Obligations** | NP-1 to NP-12, every requirement of `6a` |

## What it holds

**A profile narrows the family and never widens it.** It adds no meaning and no facility.

**A profile decides every item its claims need**, and decides each one itself.

**A profile's own obligations are enforced**, each by a row that can refuse.

**A profile is written outside the system that claims it.** A change to its obligations arrives in
a new snapshot, and a derived profile names its base.

## Machine block

```yaml
envelope:
  identity: platform::PPCN_NORMATIVE_PLATFORM_PROFILE
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 6a
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "06749db"
  enforcement:
    - {requirement: NP-1, title: "a profile narrows the family and never widens it", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a value outside its closed list", reason: "The definition of the platform profile lists the answers a profile may give, and none of them permits what the standard forbids"}
    - {requirement: NP-2, title: "a profile narrows the family and never widens it", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "none needed", reason: "Every constitution judges every platform, whatever its profile answers"}
    - {requirement: NP-3, title: "a profile adds no meaning and no facility", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: undeclared declaration field", reason: "The definition of the platform profile holds no field that could give a term another meaning"}
    - {requirement: NP-4, title: "a profile narrows the family and never widens it", checked: construction.declaration, evidence: structural, gap: not_platform, reason: "the text binds the standard"}
    - {requirement: NP-5, title: "a profile adds no meaning and no facility", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a value outside its closed list", reason: "A profile selects its facilities from a closed list"}
    - {requirement: NP-6, title: "a profile's own obligations are enforced", checked: construction.composition, refuses_when: placement_role_outside_environment, evidence: observational}
    - {requirement: NP-7, title: "a proposal never carries the policy that judges it", checked: construction.admission, refuses_when: proposal_carries_policy_artifact, evidence: observational}
    - {requirement: NP-8, title: "a profile decides every item its claims need", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a required field left out", reason: "The definition of the platform profile requires an answer to every question its claims rest on"}
    - {requirement: NP-9, title: "a claim names the profile and its snapshot", checked: construction.admission, evidence: structural, gap: by_construction, proof: "parity: record checks", ahead: revised_in_v2, change: 4, reason: "Every record names the snapshot that holds the profile it judges under"}
    - {requirement: NP-10, title: "a derived profile names its base and narrows it", checked: construction.declaration, evidence: structural, gap: pending, reason: "No profile derives from another yet. The first one needs a check that it only narrows its base"}
    - {requirement: NP-11, title: "a profile narrows the family and never widens it", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a value outside its closed list", reason: "Same as NP-1"}
    - {requirement: NP-12, title: "a profile decides every item its claims need", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a value outside its closed list", reason: "No answer a profile may give hands the question to the system that claims it"}
```
