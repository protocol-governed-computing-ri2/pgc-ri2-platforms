# PPCN_ENFORCEMENT_AND_REFUSAL — Constitution: enforcement and refusal

identity: `platform::PPCN_ENFORCEMENT_AND_REFUSAL`

This constitution sets how the platform turns obligations into refusals. An obligation is a
requirement of the standard. A row of a constitution is the form the platform checks. A refusal is what happens
when the check fails. Each step can fail on its own while the platform still looks governed, so each
step has its own rule.

| | |
|---|---|
| **Restates** | Enforcement & Refusal (`2f`) |
| **Obligations** | EN-1 to EN-17, every requirement of `2f` |

## What it holds

**Every obligation in force has an assertion.** Each row of a constitution's decision table is
one obligation. Its condition is the assertion, or its gap says why none exists yet.

**Every assertion names its obligation, refuses only what it forbids, and can actually refuse.** Each
condition carries one name, and a row holds that name. So a refusal names the rule it rests on, and no
other.

**Every determination runs every rule its closure supplies, before the effect it governs.**

**A refusal shows its grounds and its cause.** A rule refusal and a closure failure look different.

**A refusal is total.** Nothing overrides it, nothing partly goes ahead, and no rule only warns.

## Two ways an obligation is covered

`2f` speaks of assertions that refuse a proposal. A **refusal** row, one that names a condition, is such an assertion.
Some obligations constrain the platform's own mechanism instead, such as "construction is
reproducible". No proposal can violate those, so no determination can refuse one. A **property**
row covers them, and conformance proves it by structure, comparison or re-derivation
(`7a` §7). Such a property names its gap `by_construction`, and the test that proves it. A property
with the gap `pending` covers nothing yet: it marks a check a later activity or slice must build.

## Conditions it defines

**This constitution states each rule below as a condition, in the condition language.**
The checker evaluates the condition, and refuses where it finds a violation.

| Condition | Refuses |
|---|---|
| `row_form_and_evidence_disagree` | A row that names a condition takes evidence other than observational, or a gap; a row without one takes observational evidence |
| `row_form_and_evidence_disagree` | A pending row gives no reason, or a row that holds by construction names no proof |
| `row_form_and_evidence_disagree` | A row runs ahead of the standard and names no change, or names a change and does not run ahead |
| `obligation_without_assertion` | A row names neither a condition nor a gap |
| `condition_has_no_home` | A row names a condition that construction does not report itself, and that no constitution and no kind definition states |
| `condition_has_no_home` | A constitution defines a condition that construction reports itself, or that another constitution or a kind definition also states |
| `condition_has_no_home` | K14: a domain states a condition that the engine cannot evaluate: it does not read, or it names something else than the entries of its operation, or the event |
| `condition_no_row_names` | No row names a condition that a constitution or a kind definition states, or that construction reports itself |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_ENFORCEMENT_AND_REFUSAL
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 2f
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "v2"
  enforcement:
    - {requirement: EN-1, title: "every obligation in force has an assertion", checked: construction.composition, refuses_when: obligation_without_assertion, evidence: observational}
    - {requirement: EN-2, title: "every assertion names the obligation it enforces", checked: construction.composition, refuses_when: condition_no_row_names, evidence: observational, reason: "A row names each condition, and a row belongs to one requirement. Construction refuses a condition no row names"}
    - {requirement: EN-3, title: "an assertion refuses only what its obligation forbids", checked: construction.throughout, evidence: derivational, gap: by_construction, proof: "parity: every lookalike case", reason: "A lookalike changes what a condition reads and stays within its requirement, and construction admits it. Lookalikes sample the permitted side, and prove nothing for all of it"}
    - {requirement: EN-4, title: "an assertion refuses only what its obligation forbids", checked: construction.throughout, evidence: derivational, gap: by_construction, proof: "parity: every lookalike case", reason: "A lookalike that construction refuses shows a condition that differs from its obligation. The condition is then fixed to match the obligation"}
    - {requirement: EN-5, title: "every refusal row can actually refuse", checked: construction.composition, refuses_when: row_form_and_evidence_disagree, evidence: observational}
    - {requirement: EN-6, title: "every supplied rule runs, before its effect", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "Construction applies every condition of the closure to every proposal"}
    - {requirement: EN-7, title: "every supplied rule runs, before its effect", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "Same as AI-4"}
    - {requirement: EN-8, title: "a refusal shows what refused what, and why", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: record checks; construction: a closure failure names what was missing and why; regression: every decision this regression recorded follows again from its record and the sealed snapshot", reason: "The record names the proposal, the closure, the authority and each rule that failed. For a closure failure it names the missing prerequisite and the basis in their place. A proposal that names no profile leaves no record, because nothing would govern it"}
    - {requirement: EN-9, title: "a rule refusal and a closure failure look different", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: a closure failure and a rule refusal leave different consequences; runtime: an outcome its step does not route stops the run", reason: "Same as CA-12. Construction and the runtime record a closure failure as `refused_closure_failure` and a rule refusal as `refused_by_rule`"}
    - {requirement: EN-10, title: "a refusal is total, final and never a warning", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "Same as AI-7 and GC-6"}
    - {requirement: EN-11, title: "a refusal is total, final and never a warning", checked: construction.composition, refuses_when: condition_has_no_home, evidence: observational, reason: "Construction refuses a row whose condition nothing evaluates. Its violation would produce not even a report"}
    - {requirement: EN-12, title: "refusals leave full evidence, and evidence decides nothing", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: record checks", reason: "Same as AI-14"}
    - {requirement: EN-13, title: "refusals leave full evidence, and evidence decides nothing", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: a full evidence folder", reason: "Same as AI-15"}
    - {requirement: EN-14, title: "a refusal shows what refused what, and why", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: every refusal case", reason: "A refusal exits with failure and writes no snapshot"}
    - {requirement: EN-15, title: "every evaluation ends within a declared bound", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "regression: the checker evaluates the shared condition cases as construction does", reason: "Same as SM-16. An evaluation that reaches the bound refuses"}
    - {requirement: EN-16, title: "each obligation has one source and a record of every check", checked: construction.throughout, evidence: structural, gap: pending, reason: "Each row has one source, its stage and its gap. No field states what a check assumes yet"}
    - {requirement: EN-17, title: "each check step has a rule behind it", checked: construction.declaration, refuses_when: check_has_rules, evidence: observational, reason: "Construction refuses a check with no request rule for its operation (K9)"}
  conditions:
    - condition: condition_has_no_home
      over: closure
      kind: platform_constitution
      each: 'as_list(get(x, "declaration.enforcement")).filter(r, has(r.refuses_when)).map(r, r.refuses_when)'
      check: 'it in built_in || (artifacts("platform_constitution") + artifacts("kind_definition")).exists(c, it in as_list(get(c, "declaration.conditions")).map(e, e.condition))'
      at: declaration.enforcement
      says: '"nothing evaluates " + it'
    - condition: condition_has_no_home
      over: closure
      kind: platform_constitution
      each: 'distinct(as_list(get(x, "declaration.conditions")).map(e, e.condition))'
      check: '!(it in built_in) && size(artifacts("platform_constitution").filter(c, it in as_list(get(c, "declaration.conditions")).map(e, e.condition))) == 1 && !artifacts("kind_definition").exists(d, it in as_list(get(d, "declaration.conditions")).map(e, e.condition))'
      at: declaration.conditions
      says: 'it in built_in ? it + " is reported by construction itself, and defined again here" : it + " is defined by more than one constitution, or by a kind definition as well"'
    - condition: condition_has_no_home
      over: block
      kind: domain_constitution
      each: 'as_list(get(x, "declaration.conditions"))'
      check: 'readable(it.check) && readable(it.says) && size(names_in(it.says)) == 0 && (it.over != "event" || names_in(it.check).all(n, n == "event"))'
      at: declaration.conditions
      says: '"K14: the engine cannot evaluate " + it.condition + " of " + x.envelope.identity + ", which says " + (readable(it.says) && size(names_in(it.says)) == 0 ? it.check : it.says)'
    - condition: condition_has_no_home
      over: candidates
      kind: atomic_workflow
      let:
        - name: takes
          value: 'keys(get(x, "declaration.intent.inputs"))'
        - name: rules
          value: 'flatten(artifacts("domain_constitution").filter(c, identity_namespace(c.envelope.identity) == identity_namespace(x.envelope.identity)).map(c, as_list(get(c, "declaration.conditions")).filter(r, r.over == "request" && r.operation == get(x, "declaration.intent.operation")).map(r, {"named": r.condition, "text": r.check})))'
        - name: added
          value: 'as_list(get(x, "declaration.outcomes")).filter(o, get(o, "adds.when") != null).map(o, {"named": "the words added to " + o.outcome, "text": o.adds.when})'
      each: 'rules + added'
      check: 'readable(it.text) && names_in(it.text).all(n, n in takes)'
      at: declaration.intent
      says: '"K14: the engine cannot evaluate " + it.named + " over the entries of " + x.envelope.identity + ", which says " + it.text'
    - condition: row_form_and_evidence_disagree
      over: closure
      kind: platform_constitution
      each: 'as_list(get(x, "declaration.enforcement"))'
      check: 'has(it.refuses_when) ? (it.evidence == "observational" && !has(it.gap)) : it.evidence != "observational"'
      at: declaration.enforcement
      says: 'it.requirement + (has(it.refuses_when) ? " names a condition, so it takes observational evidence and no gap" : " names no condition, so it takes evidence other than observational")'
    - condition: obligation_without_assertion
      over: closure
      kind: platform_constitution
      each: 'as_list(get(x, "declaration.enforcement"))'
      check: 'has(it.refuses_when) || has(it.gap)'
      at: declaration.enforcement
      says: 'it.requirement + " names neither a condition nor a gap"'
    - condition: row_form_and_evidence_disagree
      over: closure
      kind: platform_constitution
      each: 'as_list(get(x, "declaration.enforcement"))'
      check: '(get(it, "gap") != "pending" || has(it.reason)) && (get(it, "gap") != "by_construction" || has(it.proof))'
      at: declaration.enforcement
      says: 'it.requirement + (get(it, "gap") == "pending" ? " is pending, and gives no reason to wait" : " holds by construction, and names no proof")'
    - condition: row_form_and_evidence_disagree
      over: closure
      kind: platform_constitution
      each: 'as_list(get(x, "declaration.enforcement"))'
      check: 'has(it.ahead) == has(it.change)'
      at: declaration.enforcement
      says: 'it.requirement + (has(it.ahead) ? " runs ahead of the standard, and names no change" : " names a change, and says nothing about running ahead")'
    - condition: condition_no_row_names
      over: closure
      kind: platform_constitution
      each: 'distinct(as_list(get(x, "declaration.conditions")).map(e, e.condition))'
      check: 'artifacts("platform_constitution").exists(c, as_list(get(c, "declaration.enforcement")).exists(r, get(r, "refuses_when") == it))'
      at: declaration.conditions
      says: '"no row names " + it + ", so a refusal under it names no requirement"'
    - condition: condition_no_row_names
      over: closure
      kind: kind_definition
      each: 'distinct(as_list(get(x, "declaration.conditions")).map(e, e.condition))'
      check: 'artifacts("platform_constitution").exists(c, as_list(get(c, "declaration.enforcement")).exists(r, get(r, "refuses_when") == it))'
      at: declaration.conditions
      says: '"no row names " + it + ", so a refusal under it names no requirement"'
    - condition: condition_no_row_names
      over: closure
      kind: kind_vocabulary
      when: 'x.envelope.identity == vocabulary_id'
      each: 'built_in'
      check: 'artifacts("platform_constitution").exists(c, as_list(get(c, "declaration.enforcement")).exists(r, get(r, "refuses_when") == it))'
      at: declaration
      says: '"no row names " + it + ", which construction itself reports"'
```
