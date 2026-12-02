# PPCN_ARCHITECTURAL_INVARIANTS — Constitution: the architectural invariants

identity: `platform::PPCN_ARCHITECTURAL_INVARIANTS`

This constitution restates the seventeen architectural invariants of the standard. They are the
consequences of the semantic model for how a platform is built. Most of them restate a rule that
another part also states, and a row's reason names that part where it matters.

| | |
|---|---|
| **Kind** | `platform_constitution`, code `PPCN` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Restates** | Architectural Invariants (`1c`) |
| **Obligations** | AI-1 to AI-18, every requirement of `1c` with AI-18 from the `v2` draft |
| **Standard revision** | `06749db` |
| **Applies to** | Artifacts in all four lanes |

## How each requirement is enforced

**The machine block's `enforcement` holds one row for each requirement of part `1c`.** A row
names where the rule runs, and the condition the checker reports when it refuses. A row with no
condition names its gap instead: `pending` when a later activity or slice refuses it,
`by_construction` when construction's own code makes it hold, and `not_platform` when it binds
the standard. A refusal names the row by its constitution and requirement:
`platform::PPCN_ARCHITECTURAL_INVARIANTS#AI-1`. Read each requirement
in part `1c` of the standard, at the revision this constitution names.

## Machine block

```yaml
envelope:
  identity: platform::PPCN_ARCHITECTURAL_INVARIANTS
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 1c
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "06749db"
  enforcement:
    - {requirement: AI-1, title: "Behavior originates in declaration", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: AI-2, title: "No ambient authority", checked: construction.throughout, evidence: structural, gap: pending, reason: "Capabilities run at execution. Construction's part is CA-2 and CA-3"}
    - {requirement: AI-3, title: "The activities do not trade places", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: judging seals nothing, and acceptance writes nothing", reason: "Construction, sealing and acceptance are separate commands, and none executes"}
    - {requirement: AI-4, title: "Determination precedes effect", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "Construction seals only after it admits. A refused proposal leaves the state nothing_proceeded"}
    - {requirement: AI-5, title: "Resolution completes before what depends on it", checked: construction.declaration, refuses_when: declaration_value_misfits_contract, evidence: observational}
    - {requirement: AI-6, title: "Absence is not permission", checked: construction.throughout, refuses_when: kind_absent_or_unregistered, evidence: observational, reason: "Construction admits only listed kinds and fields. Anything unlisted is refused, never allowed by default"}
    - {requirement: AI-7, title: "Refusal dominates", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "One finding refuses the whole proposal"}
    - {requirement: AI-8, title: "Refusal leaves no residue", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "A refused proposal writes no snapshot, only its record"}
    - {requirement: AI-9, title: "Identity is derived, sealing is real", checked: sealing, evidence: structural, gap: by_construction, proof: "baseline: a tampered baseline", reason: "Sealing works out the identity from the canonical form, and acceptance computes it again"}
    - {requirement: AI-10, title: "Execution consumes a verified sealed representation", checked: acceptance, evidence: structural, gap: pending, reason: "Execution does not exist yet. Acceptance itself is SN-8 and SN-9. It claimed `snapshot_fails_an_acceptance_check`, which nothing evaluates"}
    - {requirement: AI-11, title: "Structure is complete before execution", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: AI-12, title: "Nothing enters by discovery", checked: construction.admission, refuses_when: candidate_differs_from_proposal, evidence: observational}
    - {requirement: AI-13, title: "Effects occur only through declared surfaces", checked: execution, evidence: structural, gap: pending, reason: "waits for execution"}
    - {requirement: AI-14, title: "Every determination is evidenced", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: record checks", reason: "Construction writes one record per determination. Construction refuses to judge a proposal without its evidence folder"}
    - {requirement: AI-15, title: "Evidence is output only", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: a full evidence folder", reason: "Construction writes evidence/ and never reads it. Test: run with the folder missing and get the same result"}
    - {requirement: AI-16, title: "Evidence is checkable without its producer", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: record checks", reason: "The Python reader checks every record that the Rust construction writes"}
    - {requirement: AI-17, title: "Change occurs only by governed transformation", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "baseline: an amendment admitted through a proposal", reason: "Construction admits a change only through a proposal against a sealed baseline, and seals it in a new snapshot"}
    - {requirement: AI-18, title: "standing is declared, never reached", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: a read without the operator token is refused", reason: "The inspector answers a reader only when it identifies the reader as a declared platform actor, by the way that actor names, and the profile's readers name that actor. Reaching 127.0.0.1 gives no standing"}
```
