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
  standard_revision: "v2"
  enforcement:
    - {requirement: NP-1, title: "a profile narrows the family and never widens it", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a value outside its closed list", reason: "The definition of the platform profile lists the answers a profile may give, and none of them permits what the standard forbids"}
    - {requirement: NP-2, title: "a profile narrows the family and never widens it", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "none needed", reason: "Every constitution judges every platform, whatever its profile answers"}
    - {requirement: NP-3, title: "a profile adds no meaning and no facility", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: undeclared declaration field", reason: "The definition of the platform profile holds no field that could give a term another meaning"}
    - {requirement: NP-4, title: "a profile narrows the family and never widens it", checked: construction.declaration, evidence: structural, gap: not_platform, reason: "the text binds the standard"}
    - {requirement: NP-5, title: "a profile adds no meaning and no facility", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a value outside its closed list", reason: "A profile selects its facilities from a closed list"}
    - {requirement: NP-6, title: "a profile's own obligations are enforced", checked: construction.composition, refuses_when: placement_role_outside_environment, evidence: observational}
    - {requirement: NP-7, title: "a proposal never carries the policy that judges it", checked: construction.admission, refuses_when: proposal_carries_policy_artifact, evidence: observational}
    - {requirement: NP-8, title: "a profile decides every item its claims need", checked: construction.composition, refuses_when: profile_answers_disagree, evidence: observational, reason: "The definition of the platform profile requires an answer to every question its claims rest on. Two answers that contradict each other decide nothing, so construction refuses them"}
    - {requirement: NP-9, title: "a claim names the profile and its snapshot", checked: construction.admission, evidence: structural, gap: by_construction, proof: "parity: record checks", reason: "Every record names the snapshot that holds the profile it judges under"}
    - {requirement: NP-10, title: "a derived profile names its base and narrows it", checked: construction.declaration, evidence: structural, gap: pending, reason: "No profile derives from another yet. The first one needs a check that it only narrows its base"}
    - {requirement: NP-11, title: "a profile narrows the family and never widens it", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a value outside its closed list", reason: "Same as NP-1"}
    - {requirement: NP-12, title: "a profile decides every item its claims need", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: a value outside its closed list", reason: "No answer a profile may give hands the question to the system that claims it"}
  conditions:
    - condition: profile_answers_disagree
      over: closure
      kind: platform_profile
      check: '(x.declaration.trust_root == "one_operator_key") == ("signed_manifest_verified_by_every_node" in x.declaration.genesis_discharge.discharged_by)'
      at: declaration.trust_root
      says: '"trust_root is " + x.declaration.trust_root + ", and a profile trusts one operator key exactly where every node verifies a signed manifest"'
    - condition: profile_answers_disagree
      over: closure
      kind: platform_profile
      check: '(x.declaration.read_surface.openness == "operator_only") == (x.declaration.read_surface.readers == ["operator"]) && (x.declaration.read_surface.openness == "all_callers") == ("every_caller" in x.declaration.read_surface.readers)'
      at: declaration.read_surface.openness
      says: '"openness is " + x.declaration.read_surface.openness + ", and the readers are " + join(x.declaration.read_surface.readers, ", ")'
    - condition: profile_answers_disagree
      over: closure
      kind: platform_profile
      check: '!("interaction_boundary" in x.declaration.facilities) || ["accepted", "refused", "unavailable"].all(c, c in x.declaration.result_classes)'
      at: declaration.result_classes
      says: '"the interaction boundary returns accepted, refused and unavailable, and the profile names " + join(x.declaration.result_classes, ", ")'
    - condition: profile_answers_disagree
      over: closure
      kind: platform_profile
      check: '[x.declaration.interaction_forms_governed, x.declaration.protocol_bindings_governed].all(v, v == ("interaction_boundary" in x.declaration.facilities ? "yes_governed" : "not_applicable"))'
      at: declaration.interaction_forms_governed
      says: '"a platform governs its interaction forms and protocol bindings exactly where it has an interaction boundary"'
    - condition: profile_answers_disagree
      over: closure
      kind: platform_profile
      check: '["every_outcome_routed", "every_workflow_reaches_a_terminal_state", "every_reference_closed", "every_side_effect_names_its_state", "every_effect_ordering_declared"].all(s, s in x.declaration.sufficiency)'
      at: declaration.sufficiency
      says: '"construction applies all five conditions of sufficiency, and the profile names " + join(x.declaration.sufficiency, ", ")'
```
