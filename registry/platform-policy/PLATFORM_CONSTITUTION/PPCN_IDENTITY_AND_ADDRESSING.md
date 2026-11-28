# PPCN_IDENTITY_AND_ADDRESSING — Constitution: identity

identity: `platform::PPCN_IDENTITY_AND_ADDRESSING`

This constitution sets how the platform knows what each thing is. Identity answers *what is this?*
Addressing answers *where is it?* The platform keeps the two apart. If a thing's location named it,
moving the thing would turn it into something else.

| | |
|---|---|
| **Kind** | `platform_constitution`, code `PPCN` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Restates** | Identity and Addressing (`4c`) |
| **Obligations** | ID-1 to ID-16, every requirement of `4c` with ID-16 from the `v2` draft |
| **Standard revision** | `06749db` |
| **Applies to** | Artifacts in all four lanes |

## What it holds

**Each artifact defines what it is.** The platform ignores file names and folder paths, reading only
the identity written inside the artifact itself.

**Each identity names exactly one thing.** When two artifacts carry the same identity, the platform
refuses both. It never picks one.

**An artifact keeps its identity when its meaning changes.** The change arrives in a new snapshot,
which names the snapshot it replaces. Within one snapshot, an identity names one meaning.

**Each reference finds exactly one thing, or the platform refuses it.** The platform looks the
identity up. It never searches, never takes the closest match, and never falls back to a default.

## Why the platform needs this

Every other rule depends on identity. A rule about `DBWF_CREATE_WALLET` means nothing if the
platform can mistake which artifact that is. Evidence that names an identity proves nothing if two
things can carry it. So construction checks identity first, before any other rule.

## How each requirement is enforced

**The machine block's `enforcement` holds one row for each requirement of part `4c`.** A row
names where the rule runs, and the condition the checker reports when it refuses. A row with no
condition names its gap instead: `pending` when a later activity or slice refuses it,
`by_construction` when construction's own code makes it hold, and `not_platform` when it binds
the standard. A refusal names the row by its constitution and requirement:
`platform::PPCN_IDENTITY_AND_ADDRESSING#ID-1`. Read each requirement
in part `4c` of the standard, at the revision this constitution names.

## Machine block

```yaml
envelope:
  identity: platform::PPCN_IDENTITY_AND_ADDRESSING
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 4c
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "06749db"
  enforcement:
    - {requirement: ID-1, title: "each artifact declares its own identity", checked: construction.admission, refuses_when: candidate_declares_no_identity, evidence: observational}
    - {requirement: ID-2, title: "each artifact declares its own identity", checked: construction.admission, refuses_when: candidate_declares_no_identity, evidence: observational}
    - {requirement: ID-3, title: "identity and digests follow meaning, not form", checked: construction.normalization, evidence: structural, gap: by_construction, proof: "format tests", reason: "The canonical form decides identity, not the file's bytes"}
    - {requirement: ID-4, title: "each identity belongs to one artifact", checked: construction.composition, refuses_when: two_candidates_declare_one_identity, evidence: observational}
    - {requirement: ID-5, title: "a change of meaning arrives in a new snapshot", checked: construction.admission, evidence: structural, gap: revised_in_v2, reason: "Proposed v2, Change 1. An artifact keeps its identity when its meaning changes. Construction seals the change in a new snapshot, whose root names the baseline it replaces"}
    - {requirement: ID-6, title: "identities carry no order", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "none needed", reason: "An identity carries no version and no order. A successor declares supersession, and construction never reads order from a name"}
    - {requirement: ID-7, title: "moving an artifact changes nothing about it", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: moved files", reason: "Construction ignores paths. Test: move a file and get the same identity"}
    - {requirement: ID-8, title: "moving an artifact changes nothing about it", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: moved files", reason: "Same as ID-7"}
    - {requirement: ID-9, title: "moving an artifact changes nothing about it", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: moved files", reason: "Same as ID-7"}
    - {requirement: ID-10, title: "each reference matches one identity exactly", checked: construction.resolution, refuses_when: reference_has_no_exact_match_in_index, evidence: observational}
    - {requirement: ID-11, title: "construction considers only what the proposal lists", checked: construction.admission, refuses_when: candidate_differs_from_proposal, evidence: observational}
    - {requirement: ID-12, title: "a namespace names, and grants nothing", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "none needed", reason: "Construction reads authority only from the governance field, never from the platform:: prefix"}
    - {requirement: ID-13, title: "each reference matches one identity exactly", checked: construction.resolution, refuses_when: reference_has_no_exact_match_in_index, evidence: observational}
    - {requirement: ID-14, title: "each reference matches one identity exactly", checked: construction.resolution, refuses_when: reference_has_no_exact_match_in_index, evidence: observational}
    - {requirement: ID-15, title: "a snapshot's identity comes from its content", checked: sealing, evidence: structural, gap: by_construction, proof: "acceptance: the sealed genesis", reason: "The snapshot's identity covers every leaf's identity"}
    - {requirement: ID-16, title: "a reference from outside a snapshot names the snapshot", checked: construction.throughout, evidence: structural, gap: added_in_v2, reason: "Proposed v2, Change 4. Each evidence record names the snapshot it judged or ran, and a release names its head, beside each artifact's identity"}
```
