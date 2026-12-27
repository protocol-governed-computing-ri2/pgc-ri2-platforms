# PPCN_GOVERNED_INSPECTION — Constitution: governed inspection

identity: `platform::PPCN_GOVERNED_INSPECTION`

This constitution sets how anyone reads the platform. Inspection is a governed boundary with the
same standing as the interaction boundary. A caller asks only declared questions. Inspection
answers from the sealed system, changes nothing, runs nothing, and refuses what it cannot answer.

| | |
|---|---|
| **Restates** | Governed Inspection (`5b`) |
| **Obligations** | IN-1 to IN-17, every requirement of `5b` |

## What it holds

**Answering a question changes nothing and runs nothing.**

**Every question is a declared read operation**, and no other read path exists. Each one says
whether it reads or queries.

**The system answers; the caller does not assemble.** An unanswerable question is refused, never
answered empty.

**Inspection reads the sealed system, never its machinery**, and can answer what the system
contains, what governs what, what it determined and what it is.

**Every read proceeds by a determination.** Reaching a read operation is not permission.

**Inspection is its own boundary**, apart from the interaction boundary.

## Conditions it defines

**This constitution states each rule below as a condition, in the condition language.**
The checker evaluates the condition, and refuses where it finds a violation.

| Condition | Refuses |
|---|---|
| `read_surface_reach_unstated` | A profile without an interaction boundary leaves its read surface's reach unstated |
| `read_surface_leaves_a_question_unanswered` | The read operations leave one of the four questions unanswered |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_GOVERNED_INSPECTION
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 5b
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "v2"
  enforcement:
    - {requirement: IN-1, title: "answering a question changes nothing and runs nothing", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: every declared read leaves the snapshot as it was", reason: "The inspector opens the snapshot to read, and writes one record of the read beside it"}
    - {requirement: IN-2, title: "answering a question changes nothing and runs nothing", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: the inspector links no component host", reason: "The inspector holds nothing that could run a component"}
    - {requirement: IN-3, title: "every question is a declared read operation", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: a question nobody declared is refused", reason: "Each question is a read operation of the sealed platform"}
    - {requirement: IN-4, title: "a read operation says whether it reads or queries", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: every declared read says whether it reads or queries", reason: "A read operation's class says read, or names the relations it follows"}
    - {requirement: IN-5, title: "a read operation says whether it reads or queries", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: every declared read leaves the snapshot as it was", reason: "The inspector follows only the relations the read's class names, over sealed leaves"}
    - {requirement: IN-6, title: "the system can answer what it contains, governs, determined and is", checked: construction.composition, refuses_when: read_surface_leaves_a_question_unanswered, evidence: observational}
    - {requirement: IN-7, title: "inspection reads the sealed system, never its machinery", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: a folder nobody sealed is refused", reason: "The inspector reads sealed leaves, projections and evidence, and takes no other folder"}
    - {requirement: IN-8, title: "the system answers; the caller does not assemble", checked: inspection, evidence: comparative, gap: by_construction, proof: "inspector: every declared read answers in its declared shape", reason: "The inspector compares each answer with the read's declared shape before it gives it"}
    - {requirement: IN-9, title: "an unanswerable question is refused, never answered empty", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: an input of the wrong form is refused; inspector: an identity nobody declared is refused", reason: "The inspector refuses a question it cannot answer, and names why"}
    - {requirement: IN-10, title: "an unanswerable question is refused, never answered empty", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: a snapshot without a projection the read needs is refused", reason: "The inspector reads the projections a read names, and falls back to nothing"}
    - {requirement: IN-11, title: "the system can answer what it contains, governs, determined and is", checked: construction.composition, refuses_when: read_surface_leaves_a_question_unanswered, evidence: observational}
    - {requirement: IN-12, title: "every read proceeds by a determination", checked: construction.composition, refuses_when: governed_by_names_an_element_without_authority, evidence: observational}
    - {requirement: IN-13, title: "every question is a declared read operation", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: a question nobody declared is refused", reason: "Same as IN-3"}
    - {requirement: IN-14, title: "inspection reads the sealed system, never its machinery", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: a folder nobody sealed is refused", reason: "The inspector opens a snapshot only after acceptance checks 1 to 5 pass"}
    - {requirement: IN-15, title: "inspection is its own boundary", checked: construction.declaration, refuses_when: read_surface_reach_unstated, evidence: observational}
    - {requirement: IN-16, title: "every read proceeds by a determination", checked: inspection, evidence: structural, gap: by_construction, proof: "inspector: every read and every refusal writes a record", reason: "The inspector determines each read against the profile's readers, under every openness, and writes a record of the read or the refusal"}
    - {requirement: IN-17, title: "standing to read declarations opens no business record", checked: execution, evidence: structural, gap: by_construction, proof: "regression: a person registers through the pages, only the administrator reads the contacts database", reason: "The inspector reads snapshots and evidence. Reading a business record is a workflow, with a grant of its own"}
  conditions:
    - condition: read_surface_reach_unstated
      over: closure
      kind: platform_profile
      check: '"interaction_boundary" in x.declaration.facilities || x.declaration.read_surface.reach != "not_applicable"'
      at: declaration.read_surface.reach
      says: '"facilities leave out interaction_boundary, and reach is not_applicable"'
    - condition: read_surface_leaves_a_question_unanswered
      over: candidates
      kind: platform_profile
      let:
        - name: reads
          value: 'artifacts("read_operation").map(r, r.declaration)'
        - name: open
          value: '["what_it_contains", "what_governs_what", "what_it_determined", "what_it_is"].filter(q, !(q in reads.map(r, r.answers)))'
        - name: named
          value: 'reads.exists(r, r.answers == "what_it_contains" && values(r.inputs).exists(d, get(d, "holds") == "identity"))'
        - name: gaps
          value: 'open + (named ? [] : ["what it contains, about one named artifact"])'
        - name: ro
          value: 'proposed.filter(c, get(c, "envelope.kind") == "read_operation").map(c, get(c, "envelope.identity"))'
      when: 'x.envelope.identity == profile_id && "inspection_read_surface" in x.declaration.facilities'
      check: 'size(gaps) == 0'
      blame: 'size(ro) > 0 ? ro : proposed.map(c, get(c, "envelope.identity"))'
      at: declaration.answers
      says: '"no admitted read operation answers " + join(gaps, ", ")'
```
