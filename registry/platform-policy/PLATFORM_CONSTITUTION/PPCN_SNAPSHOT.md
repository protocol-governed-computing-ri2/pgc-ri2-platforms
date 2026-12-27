# PPCN_SNAPSHOT — Constitution: the snapshot

identity: `platform::PPCN_SNAPSHOT`

This constitution sets what a snapshot is: the sealed, self-describing whole that execution runs
against. Construction decides what may run. Sealing fixes it. Acceptance checks it before anything
runs, and execution uses nothing else.

| | |
|---|---|
| **Restates** | Snapshot (`3b`) |
| **Obligations** | SN-1 to SN-16, every requirement of `3b` |

## What it holds

**A sealed snapshot never changes.** A change builds a successor with a new identity.

**A snapshot's identity comes from its content**, over every part, the self-description included.

**A snapshot says what it holds and what it claims**: its parts, their integrity, its provenance and
its profile.

**The snapshot does not write the profile it claims.** The profile and every policy artifact reach
construction in the closure, never among the candidates.

**Acceptance checks the whole snapshot before anything runs**, and refuses it whole if any check
fails.

**Execution uses only what the snapshot holds**, and means the same on every agent.

**The first snapshot meets every one of these rules.**

## Machine block

```yaml
envelope:
  identity: platform::PPCN_SNAPSHOT
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 3b
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "v2"
  enforcement:
    - {requirement: SN-1, title: "a sealed snapshot never changes", checked: sealing, evidence: structural, gap: by_construction, proof: "baseline: a tampered baseline", reason: "Snapshots are named by their digest, so any change gives a different one"}
    - {requirement: SN-2, title: "a snapshot's identity comes from its content", checked: sealing, evidence: structural, gap: by_construction, proof: "acceptance: the sealed genesis", reason: "Acceptance computes the identity from every leaf"}
    - {requirement: SN-3, title: "a snapshot's identity comes from its content", checked: sealing, evidence: structural, gap: by_construction, proof: "format: digest is lowercase sha256; construction: the same proposal twice builds the same snapshot", reason: "Same as SN-2"}
    - {requirement: SN-4, title: "execution uses only what the snapshot holds", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a component the snapshot lacks stops the run", reason: "The runtime takes the plan, the declarations and every component from the snapshot's own leaves"}
    - {requirement: SN-5, title: "a snapshot says what it holds and what it claims", checked: sealing, evidence: derivational, gap: by_construction, proof: "acceptance: the profile names a discharge acceptance cannot perform", reason: "The self-description lists leaves, integrity, provenance and profile"}
    - {requirement: SN-6, title: "a snapshot says what it holds and what it claims", checked: sealing, evidence: derivational, gap: by_construction, proof: "acceptance: the sealed genesis", reason: "The snapshot's identity covers what the snapshot says about itself"}
    - {requirement: SN-7, title: "a proposal never carries the policy that judges it", checked: construction.admission, refuses_when: proposal_carries_policy_artifact, evidence: observational}
    - {requirement: SN-8, title: "acceptance checks the whole snapshot before anything runs", checked: acceptance, evidence: structural, gap: by_construction, proof: "inspector: a changed leaf is refused; acceptance: a projection the profile selects is gone", reason: "Acceptance checks integrity, identity, totality and the profile"}
    - {requirement: SN-9, title: "acceptance checks the whole snapshot before anything runs", checked: acceptance, evidence: structural, gap: by_construction, proof: "inspector: a changed leaf is refused; acceptance: a projection the profile selects is gone", reason: "Same as RT-3"}
    - {requirement: SN-10, title: "execution uses only what the snapshot holds", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a module with an unknown import is refused", reason: "Same as RT-11"}
    - {requirement: SN-11, title: "a snapshot means the same on every agent", checked: execution, evidence: comparative, gap: pending, reason: "The release cases run a package again in an empty folder, with the same outcomes. A second runtime, which would show it for any agent, does not exist"}
    - {requirement: SN-12, title: "a sealed snapshot never changes", checked: sealing, evidence: structural, gap: by_construction, proof: "baseline: a tampered baseline", reason: "Change goes through a successor snapshot"}
    - {requirement: SN-13, title: "the first snapshot meets every snapshot rule", checked: acceptance, evidence: structural, gap: by_construction, proof: "acceptance: the sealed genesis", reason: "Genesis passes the same acceptance as any snapshot"}
    - {requirement: SN-14, title: "a snapshot says what it holds and what it claims", checked: sealing, evidence: derivational, gap: by_construction, proof: "acceptance: the sealed genesis", reason: "The specification states what the snapshot's digest covers"}
    - {requirement: SN-15, title: "each part names the parts it rests on, and a missing part refuses", checked: construction.composition, evidence: structural, gap: by_construction, proof: "runtime: a whole plan holds; runtime: a component the snapshot lacks stops the run", reason: "The runtime runs only a snapshot whose every member holds its policy, its behavior and each binding it needs"}
    - {requirement: SN-16, title: "a stranger can check a snapshot without its producer", checked: sealing, evidence: structural, gap: by_construction, proof: "release: the package verifies and runs from an empty folder", reason: "A package carries the snapshot, its signature and the tools that check it"}
```
