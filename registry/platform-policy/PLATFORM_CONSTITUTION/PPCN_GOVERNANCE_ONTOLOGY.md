# PPCN_GOVERNANCE_ONTOLOGY — Constitution: the governance ontology

identity: `platform::PPCN_GOVERNANCE_ONTOLOGY`

This constitution sets how the platform classifies what it governs. Every kind belongs to one of
seven semantic categories, and every element has one provenance. Each category carries a contract:
what its members may refer to, and whether they can govern. Only normative elements govern.

| | |
|---|---|
| **Restates** | Governance Semantic Ontology (`2b`) |
| **Obligations** | GO-1 to GO-14, every requirement of `2b` |

## What it holds

**Every kind belongs to one category**: definitional, normative, contractual, operational,
participatory, binding or evidential. The vocabulary `platform::PPKV` states each kind's category and the provenance values it
permits. The definition `platform::PPKD_KIND_DEFINITION` states each category's contract.

**An artifact refers only where its category allows.**

**Only normative elements govern.** Evidence, behavior and identity never do.

**An element's provenance is fixed when it comes to exist**, and relationships never change a
category.

**Adding a kind names a category.** It never changes the categories themselves.

## Conditions it defines

**This constitution states each rule below as a condition, in the condition language.**
The checker evaluates the condition, and refuses where it finds a violation.

| Condition | Refuses |
|---|---|
| `category_outside_its_track` | The vocabulary places a kind on a track that does not admit its category, or a kind that runs produce outside the evidential category |
| `reference_outside_category_contract` | A declaration refers to an artifact of a category its own category may not reference |
| `governed_by_names_an_element_without_authority` | An artifact is governed by an element that grants no authority |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_GOVERNANCE_ONTOLOGY
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 2b
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior, federation_policy]
  standard_revision: "v2"
  enforcement:
    - {requirement: GO-1, title: "every kind declares one category and its provenance", checked: construction.classification, refuses_when: category_outside_its_track, evidence: observational, reason: "The vocabulary gives each kind one category, and its track admits that category"}
    - {requirement: GO-2, title: "an element's provenance is fixed when it comes to exist", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "release: artifacts of the domain trace to rules that their owner approved", reason: "Each kind permits one provenance. People author the platform's artifacts, a machine derives a domain's, and runs produce the records"}
    - {requirement: GO-3, title: "every kind declares one category and its provenance", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: a required field left out", reason: "The definition of the kind vocabulary requires a category and the permitted provenance for every kind"}
    - {requirement: GO-4, title: "relationships never change a category", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "none needed", reason: "Construction reads the category only from the vocabulary"}
    - {requirement: GO-5, title: "an artifact refers only where its category allows", checked: construction.composition, refuses_when: reference_outside_category_contract, evidence: observational}
    - {requirement: GO-6, title: "only normative elements govern", checked: construction.composition, refuses_when: governed_by_names_an_element_without_authority, evidence: observational}
    - {requirement: GO-7, title: "only normative elements govern", checked: construction.composition, refuses_when: governed_by_names_an_element_without_authority, evidence: observational}
    - {requirement: GO-8, title: "only normative elements govern", checked: construction.composition, refuses_when: governed_by_names_an_element_without_authority, evidence: observational}
    - {requirement: GO-9, title: "an element's provenance is fixed when it comes to exist", checked: construction.throughout, evidence: structural, gap: pending, reason: "A machine derives a domain's policy from the rules its owner approved, and that policy governs. Its authority rests on the approval. The standard does not say so yet"}
    - {requirement: GO-10, title: "authority, ownership, scope and concern stay apart", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "none needed", reason: "Construction reads jurisdiction from authorities, never from a category"}
    - {requirement: GO-11, title: "a namespace names, and grants nothing", checked: construction.throughout, refuses_when: envelope_field_missing_or_unlisted, evidence: observational, reason: "Same as MB-7"}
    - {requirement: GO-12, title: "adding a kind leaves the machine block alone", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: lookalike: the first artifact of a registered kind", reason: "A new kind needs a vocabulary entry and a definition, and nothing else"}
    - {requirement: GO-13, title: "a binding stays within policy", checked: construction.declaration, refuses_when: grant_within_policy, evidence: observational, reason: "Construction refuses a grant whose condition the constitution does not state (U3). A binding names what it ties, and its definition holds no field that could change that thing"}
    - {requirement: GO-14, title: "an authored element belongs to the one track that admits its category", checked: construction.structure, refuses_when: category_outside_its_track, evidence: observational, reason: "The vocabulary gives each kind its track and category"}
  conditions:
    - condition: category_outside_its_track
      over: closure
      kind: kind_vocabulary
      let:
        - name: language
          value: 'lookup(vocab.registry, "kind", "kind_definition", "definition") in admitted ? admitted[lookup(vocab.registry, "kind", "kind_definition", "definition")].declaration : {}'
      when: 'x.envelope.identity == vocabulary_id'
      each: 'x.declaration.vocabulary'
      check: 'it.level == 0 ? it.category == "evidential" : it.category in as_list(lookup(get(language, "tracks"), "track", get(it, "track"), "admits"))'
      at: declaration.vocabulary
      says: '"kind " + it.kind + " is " + it.category + ", which " + (it.level == 0 ? "no kind that runs produce may be" : "the " + string(get(it, "track")) + " track does not admit")'
    - condition: reference_outside_category_contract
      over: block
      let:
        - name: kind
          value: 'get(x, "envelope.kind")'
        - name: definition
          value: 'lookup(vocab.registry, "kind", kind, "definition")'
        - name: language
          value: 'lookup(vocab.registry, "kind", "kind_definition", "definition") in admitted ? admitted[lookup(vocab.registry, "kind", "kind_definition", "definition")].declaration : {}'
        - name: own
          value: 'lookup(vocab.vocabulary, "kind", kind, "category")'
        - name: may
          value: 'lookup(get(language, "categories"), "category", own, "may_reference")'
      when: 'kind in vocab.vocabulary.map(e, e.kind) && definition in admitted && has(x.declaration) && may != null'
      each: 'references(x.declaration, admitted[definition].declaration.trace_fields).filter(r, r in admitted)'
      check: 'lookup(vocab.vocabulary, "kind", admitted[it].envelope.kind, "category") in may'
      at: declaration
      says: 'string(own) + " " + kind + " refers to " + it + ", which is " + string(lookup(vocab.vocabulary, "kind", admitted[it].envelope.kind, "category"))'
    - condition: governed_by_names_an_element_without_authority
      over: block
      let:
        - name: kind
          value: 'get(x, "envelope.kind")'
        - name: definition
          value: 'lookup(vocab.registry, "kind", kind, "definition")'
        - name: language
          value: 'lookup(vocab.registry, "kind", "kind_definition", "definition") in admitted ? admitted[lookup(vocab.registry, "kind", "kind_definition", "definition")].declaration : {}'
      when: 'kind in vocab.vocabulary.map(e, e.kind) && definition in admitted && has(x.declaration)'
      each: 'as_list(get(x, "envelope.governance.governed_by")).filter(g, g in admitted)'
      check: 'lookup(get(language, "categories"), "category", lookup(vocab.vocabulary, "kind", admitted[it].envelope.kind, "category"), "grants_authority") == "grants_authority"'
      at: block.envelope.governance.governed_by
      says: 'it + " is " + string(lookup(vocab.vocabulary, "kind", admitted[it].envelope.kind, "category")) + ", and only normative elements govern"'
```
