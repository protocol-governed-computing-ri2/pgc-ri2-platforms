# PPCN_GOVERNED_TRANSFORMATION — Constitution: governed transformation

identity: `platform::PPCN_GOVERNED_TRANSFORMATION`

This constitution sets how a stated need becomes governed artifacts. A transformation takes one
baseline to the next. People answer the questions only they can answer. Declared rules judge every
phase. The design must fix every fact before anything is realized, and the result must run against
real state before the transformation is complete.

| | |
|---|---|
| **Restates** | Governed Transformation (`4d`) |
| **Obligations** | TR-1 to TR-26, with TR-3a, TR-5a and TR-15a, every requirement of `4d` |

## What it holds

**A transformation is a governed transition.** Its dossier is evidence and never joins the system.

**Declared registers carry every decision, and declared rules judge them.** Every rule runs, and
each one shows a document it refuses.

**People decide; workers draft.** A question is asked, never guessed. Human content enters once and
survives both ways, and a person accepts at a declared gate.

**A transformation is judged against a frozen baseline**, and its claims about that baseline are
read, never asserted. Genesis alone has no baseline, and names a profile it did not author.

**Realization follows the design alone**, covers everything asked, and never narrows an amendment.

**A transformation is complete only when its result runs against real state.**

## Machine block

```yaml
envelope:
  identity: platform::PPCN_GOVERNED_TRANSFORMATION
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 4d
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior, federation_policy]
  standard_revision: "v2"
  enforcement:
    - {requirement: TR-1, title: "a dossier records a change and never joins the system", checked: transformation, evidence: structural, gap: by_construction, proof: "construction: no input but a proposal and its declared flags", reason: "A change reaches construction as a proposal against a sealed baseline. No snapshot holds a dossier, and an artifact names its ledger only as a trace"}
    - {requirement: TR-2, title: "governed content lives in declared registers", checked: transformation, evidence: structural, gap: by_construction, proof: "contract: a clause that feeds no element is refused", reason: "Each numbered clause of a contract feeds an answer in the ledger, and the generators read the answers alone"}
    - {requirement: TR-3, title: "phase rules are declared data, and every one runs", checked: transformation, evidence: structural, gap: by_construction, proof: "regression: the checker evaluates the shared condition cases as construction does; parity: every refusal case", reason: "Rules are conditions in artifacts and in the law catalogs. The language's functions are a closed set, and an unknown one stops the checker"}
    - {requirement: TR-3a, title: "every refusal row can actually refuse", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "coverage: at least one planted defect", reason: "The suite of planted defects refuses each condition at least once"}
    - {requirement: TR-4, title: "phase rules are declared data, and every one runs", checked: transformation, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "A finding names the row, the condition, the artifact and the field. The ledger's checker names the question"}
    - {requirement: TR-5, title: "governed content lives in declared registers", checked: transformation, evidence: structural, gap: by_construction, proof: "regression: the build refuses each planted breach of a ledger law", reason: "A question lists its options, an empty answer is written [], and an open one ~"}
    - {requirement: TR-5a, title: "governed content lives in declared registers", checked: transformation, evidence: structural, gap: by_construction, proof: "contract: a renamed heading keeps every name", reason: "Each clause carries a permanent name, and each answer a question and an item"}
    - {requirement: TR-6, title: "business language stays apart from bound identity", checked: transformation, evidence: comparative, gap: by_construction, proof: "contract: identity: a contract that names an identity a machine builds is refused", reason: "The contracts hold business words, and the ledger holds none of the identities a machine builds. The contract reader refuses a clause that names one"}
    - {requirement: TR-7, title: "business language stays apart from bound identity", checked: transformation, evidence: comparative, gap: by_construction, proof: "regression: every regenerated file equals its committed bytes", reason: "The generator works each identity out from the ledger's word, and the derivation check does it again and compares"}
    - {requirement: TR-8, title: "only the rule set decides whether a document proceeds", checked: transformation, evidence: structural, gap: by_construction, proof: "none needed", reason: "No tool scores a change. The rules admit it or refuse it"}
    - {requirement: TR-9, title: "an open question is asked, never guessed", checked: transformation, evidence: structural, gap: by_construction, proof: "ledger: an answer nobody has decided", reason: "An open answer stays ~, and the question's entry in X-1 says who it waits on. The generators refuse a ledger with one"}
    - {requirement: TR-10, title: "human content enters once and survives both ways", checked: transformation, evidence: comparative, gap: by_construction, proof: "regression: the build refuses a ledger the contracts no longer project", reason: "People write a requirement once, in a contract. The tools project the ledger from it"}
    - {requirement: TR-11, title: "human content enters once and survives both ways", checked: transformation, evidence: comparative, gap: by_construction, proof: "contract: a clause that feeds no element is refused; regression: every regenerated file equals its committed bytes", reason: "The projection refuses a clause without an element, and the derivation check refuses an artifact without an answer"}
    - {requirement: TR-12, title: "a person accepts at a declared gate", checked: transformation, evidence: structural, gap: by_construction, proof: "regression: the build refuses a change the owner has not approved", reason: "The owner approves a change by its digest. Passing the checks never counts as approval"}
    - {requirement: TR-13, title: "any worker gives the same registers from the same answers", checked: transformation, evidence: comparative, gap: by_construction, proof: "regression: every regenerated file equals its committed bytes", reason: "The same answers give the same bytes, whoever runs the tools"}
    - {requirement: TR-14, title: "a projected phase is generated, never hand-written", checked: transformation, evidence: derivational, gap: by_construction, proof: "regression: the build refuses each planted breach of a ledger law", reason: "The generators refuse a ledger that does not check clean"}
    - {requirement: TR-15, title: "a transformation is judged against a frozen baseline", checked: transformation, evidence: structural, gap: by_construction, proof: "baseline: a baseline nobody sealed; baseline: a tampered baseline", reason: "A proposal names its baseline by identity, and construction accepts that snapshot first"}
    - {requirement: TR-15a, title: "genesis meets its own rules and its profile", checked: construction.admission, refuses_when: proposal_carries_policy_artifact, evidence: observational}
    - {requirement: TR-16, title: "a claim about the system is read, never asserted", checked: transformation, evidence: structural, gap: pending, reason: "The dossier keeps answers and open questions apart, and the inspector answers about any sealed artifact. No register yet holds what someone only believes about the system"}
    - {requirement: TR-17, title: "realization follows the design alone", checked: transformation, evidence: comparative, gap: by_construction, proof: "ledger: an answer nobody has decided", reason: "The generators refuse a ledger with an open answer, so nothing is built from a design with a hole in it"}
    - {requirement: TR-18, title: "realization follows the design alone", checked: transformation, evidence: comparative, gap: by_construction, proof: "regression: every regenerated file equals its committed bytes", reason: "A generated artifact comes from the ledger and the generator alone"}
    - {requirement: TR-19, title: "an amendment never states less than it replaces", checked: construction.composition, refuses_when: compatible_change, evidence: observational, reason: "An amendment restates the whole artifact. Construction compares a changed record type with the one stored records follow, and judges every other dependent again in the whole release"}
    - {requirement: TR-20, title: "realization covers everything asked, and nothing else", checked: transformation, evidence: structural, gap: by_construction, proof: "baseline: a domain's policy with the behavior it judges", reason: "A change seals its policy first, then its behavior, then its binding. Construction refuses a later part beside an earlier one it depends on"}
    - {requirement: TR-21, title: "realization covers everything asked, and nothing else", checked: transformation, evidence: structural, gap: by_construction, proof: "release: a root rewritten to leave an artifact out of changed", reason: "The derivation check compares the registry with a new generation both ways, and the release lists every artifact the change touched"}
    - {requirement: TR-22, title: "a transformation is complete only when its result runs", checked: transformation, evidence: structural, gap: by_construction, proof: "regression: the state cases pass on release 0; regression: the scenario runs every operation of release 0", reason: "A change is complete when its cases pass on real stores, and each state case compares the records it leaves"}
    - {requirement: TR-23, title: "a transformation is complete only when its result runs", checked: transformation, evidence: structural, gap: by_construction, proof: "regression: every case runs as its rules say", reason: "Each refusal a contract declares has a case, and the case must end in that refusal"}
    - {requirement: TR-24, title: "two readers of a rule set read one declaration", checked: transformation, evidence: structural, gap: by_construction, proof: "parity: every case; regression: the checker evaluates the shared condition cases as construction does", reason: "Construction and the Python checker read the same artifacts, and the parity check compares their reports byte for byte"}
    - {requirement: TR-25, title: "governed content lives in declared registers", checked: transformation, evidence: structural, gap: by_construction, proof: "regression: CR_0's contracts read clean", reason: "Each answer sits in the ledger under its question, and the decision log names the answer by digest"}
    - {requirement: TR-26, title: "each phase records its decisions, their reasons and what stays open", checked: transformation, evidence: structural, gap: by_construction, proof: "ledger: an answer nobody has decided; contract: a clause that feeds no element is refused", reason: "The decision log holds each answer with who decided it, and the ledger refuses an open question at completion"}
```
