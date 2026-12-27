# PPCN_SUPERSESSION — Constitution: supersession

identity: `platform::PPCN_SUPERSESSION`

This constitution sets how one artifact retires another. A successor declares the artifact it
supersedes. From then on, nothing may name the predecessor, execution no longer reaches it, and the
record still keeps it.

| | |
|---|---|
| **Restates** | Supersession (`4e`) |
| **Obligations** | SU-1 to SU-14, every requirement of `4e` |

## What it holds

**The successor declares the supersession once**, in the `supersedes` field of its envelope's
governance.

**Supersession never moves a reference.** A reference keeps naming its exact identity.

**Nothing names a superseded artifact** except the successor's declaration. Retiring an artifact is
complete only when every referrer names the successor.

**A superseded artifact leaves execution and stays in the record.** No mechanism deletes it. Only a
person deletes it, through a governed transformation, when nothing still depends on it.

**An amendment changes meaning only in a new snapshot.** The artifact keeps its identity, and the
snapshot that holds it fixes its meaning.

Supersession is optional. Most changes amend in place. A designer chooses supersession when the old
identity must stay distinct: when something claimed it, ran under it, or must name it later.

## Machine block

```yaml
envelope:
  identity: platform::PPCN_SUPERSESSION
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 4e
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior, federation_policy]
  standard_revision: "v2"
  enforcement:
    - {requirement: SU-1, title: "supersession never moves a reference", checked: construction.throughout, refuses_when: reference_to_superseded_identity, evidence: observational, reason: "Baseline case: a candidate that still names the superseded artifact"}
    - {requirement: SU-2, title: "supersession never moves a reference", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "none needed", reason: "Construction has no deletion or renaming. Only a declared supersession supersedes"}
    - {requirement: SU-3, title: "only the successor records a supersession", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "baseline: a successor that changes something", reason: "The successor names its predecessor in one field, and construction works out the other side"}
    - {requirement: SU-4, title: "only the successor records a supersession", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: an envelope field the machine block does not list", reason: "The envelope holds no field that says an artifact is superseded, so nothing can record it without naming the successor"}
    - {requirement: SU-5, title: "nothing refers to a superseded artifact", checked: construction.composition, refuses_when: reference_to_superseded_identity, evidence: observational}
    - {requirement: SU-6, title: "nothing refers to a superseded artifact", checked: construction.composition, refuses_when: reference_to_superseded_identity, evidence: observational}
    - {requirement: SU-7, title: "a superseded artifact leaves execution and stays in the record", checked: construction.projection, evidence: structural, gap: by_construction, proof: "baseline: a successor that changes something", reason: "Sealing leaves a superseded artifact out of the execution plan and the indexes, and keeps its leaf for inspection"}
    - {requirement: SU-8, title: "only a recorded human decision deletes", checked: transformation, evidence: structural, gap: by_construction, proof: "none needed", reason: "No tool deletes a snapshot. A change that removes an artifact leaves every earlier release as it was"}
    - {requirement: SU-9, title: "a supersession lists everything it invalidates", checked: construction.composition, refuses_when: reference_to_superseded_identity, evidence: observational, reason: "Construction names each artifact of the baseline that still refers to the predecessor. Across members, the manifest pins the release each one uses"}
    - {requirement: SU-10, title: "a superseded profile leaves past claims as they were", checked: acceptance, evidence: structural, gap: by_construction, proof: "baseline: an amendment that changes meaning keeps its identity", reason: "Each release keeps the profile and the rules that admitted it, and nothing rewrites a sealed release"}
    - {requirement: SU-11, title: "an amendment changes meaning only in a new snapshot", checked: construction.admission, evidence: structural, gap: by_construction, proof: "baseline: an amendment that changes meaning keeps its identity", reason: "Construction admits an amendment only through a proposal against a sealed baseline, and seals it in a new snapshot"}
    - {requirement: SU-12, title: "only a recorded human decision deletes", checked: transformation, evidence: structural, gap: pending, reason: "RI-2 has no way to delete a superseded release, so no deletion has to be governed yet"}
    - {requirement: SU-13, title: "each snapshot names the snapshot it replaces", checked: sealing, evidence: structural, gap: by_construction, proof: "release: a snapshot of the chain removed", reason: "Each sealed root names its baseline, and a release works out its changed artifacts from its head and its predecessor's head (RP14)"}
    - {requirement: SU-14, title: "a change keeps everything its dependents use", checked: construction.composition, refuses_when: compatible_change, evidence: observational, reason: "Construction compares each record type with the release before it, and refuses a change that a stored record does not meet. It judges everything else in the release again as a whole, and holds each member of a manifest to the contracts it uses"}
```
