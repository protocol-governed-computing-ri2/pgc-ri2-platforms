# PPCN_KIND_VOCABULARY — Constitution: the kind vocabulary

identity: `platform::PPCN_KIND_VOCABULARY`

This constitution sets how the platform decides which kinds of artifact exist. The profile names one
vocabulary. The vocabulary lists the kinds, and its registry names each kind's definition. Nothing
else admits a kind.

| | |
|---|---|
| **Restates** | Kind Vocabulary (`2d`) |
| **Obligations** | KV-1 to KV-11, every requirement of `2d` |
| **Applies to** | Artifacts in every lane |

## What it holds

**The profile names the one vocabulary in force.** Construction finds the vocabulary through the
profile, never by a fixed name.

**Only the vocabulary admits a kind.** The registry binds each admitted kind to its definition, and
invents none. The vocabulary and its registry must agree.

**A kind has one name**, and the envelope writes it in full. Construction never works one out from a
code or a convention.

**Kinds change only through a new vocabulary**, accepted like any other governed change. The
standard requires no particular kind. The profile chooses them.

**Canonical forms decide a change of meaning.** Rewriting how an artifact is written keeps its
canonical form, and so its meaning.

## How each requirement is enforced

**The machine block's `enforcement` holds one row for each requirement of part `2d`.** A row
names where the rule runs, and the condition the checker reports when it refuses. A row with no
condition names its gap instead: `pending` when a later activity or slice refuses it,
`by_construction` when construction's own code makes it hold, and `not_platform` when it binds
the standard. A refusal names the row by its constitution and requirement:
`platform::PPCN_KIND_VOCABULARY#KV-1`. Read each requirement
in part `2d` of the standard, at the revision this constitution names.

Four rows share the unknown-kind condition. An alias, a kind read from a prefix and a missing
discriminator all leave the envelope without a registered kind. KV-6 shares the condition that
refuses a policy artifact among the candidates, because a vocabulary revision arrives only through
a governed change of policy. KV-9 binds the standard itself, not a platform, so nothing refuses it.
The tool reports it as a coverage finding.

## Conditions it defines

**This constitution states each rule below as a condition, in the condition language.**
The checker evaluates the condition, and refuses where it finds a violation.

| Condition | Refuses |
|---|---|
| `vocabulary_and_registry_disagree` | The vocabulary lists a kind twice |
| `vocabulary_and_registry_disagree` | The vocabulary lists a code twice |
| `vocabulary_and_registry_disagree` | An authored kind lacks a code, a track or a governance answer, or a kind that runs produce has one |
| `vocabulary_and_registry_disagree` | A code lacks the prefix of its road and track |
| `vocabulary_and_registry_disagree` | A binding kind names no facet, or another kind names one |
| `vocabulary_and_registry_disagree` | A kind's name differs from its concept's, with its road in front when several roads have the concept |
| `vocabulary_and_registry_disagree` | The registry names a kind the vocabulary lacks |
| `vocabulary_and_registry_disagree` | The registry lists a kind other than once |
| `vocabulary_and_registry_disagree` | The registry names a definition that defines another kind |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_KIND_VOCABULARY
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 2d
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior, federation_policy]
  standard_revision: "v2"
  enforcement:
    - {requirement: KV-1, title: "the profile names the vocabulary", checked: construction.composition, refuses_when: vocabulary_not_named_by_profile, evidence: observational}
    - {requirement: KV-2, title: "the vocabulary is closed", checked: construction.classification, refuses_when: kind_absent_or_unregistered, evidence: observational}
    - {requirement: KV-3, title: "only the vocabulary admits a kind", checked: construction.composition, refuses_when: vocabulary_and_registry_disagree, evidence: observational}
    - {requirement: KV-4, title: "one kind name per machine block", checked: construction.classification, refuses_when: kind_absent_or_unregistered, evidence: observational}
    - {requirement: KV-5, title: "no kind read from a name or place", checked: construction.classification, refuses_when: kind_absent_or_unregistered, evidence: observational}
    - {requirement: KV-6, title: "vocabulary revisions are governed", checked: construction.admission, refuses_when: proposal_carries_policy_artifact, evidence: observational}
    - {requirement: KV-7, title: "aliases never classify", checked: construction.classification, refuses_when: kind_absent_or_unregistered, evidence: observational}
    - {requirement: KV-8, title: "canonical forms decide a change of meaning", checked: construction.admission, evidence: structural, gap: by_construction, proof: "baseline: a baseline artifact listed again", reason: "Construction compares canonical forms, never a counter. A rewritten artifact with the same canonical form keeps its meaning"}
    - {requirement: KV-9, title: "no kind is required", checked: construction.throughout, evidence: structural, gap: not_platform}
    - {requirement: KV-10, title: "the vocabulary says which kinds need governance", checked: construction.classification, refuses_when: governance_assertion_missing_where_kind_requires, evidence: observational}
    - {requirement: KV-11, title: "the vocabulary gives each kind its level, road, category and track", checked: construction.structure, evidence: structural, gap: by_construction, proof: "parity: a required field left out", reason: "The definition of the vocabulary requires each of them"}
  conditions:
    - condition: vocabulary_and_registry_disagree
      over: closure
      kind: kind_vocabulary
      when: 'x.envelope.identity == vocabulary_id'
      each: 'duplicates(x.declaration.vocabulary.map(e, e.kind))'
      check: 'count(x.declaration.vocabulary.map(e, e.kind), it) < 2'
      at: declaration.vocabulary
      says: '"kind " + it + " listed twice"'
    - condition: vocabulary_and_registry_disagree
      over: closure
      kind: kind_vocabulary
      when: 'x.envelope.identity == vocabulary_id'
      each: 'duplicates(x.declaration.vocabulary.filter(e, has(e.code)).map(e, e.code))'
      check: 'count(x.declaration.vocabulary.filter(e, has(e.code)).map(e, e.code), it) < 2'
      at: declaration.vocabulary
      says: '"code " + it + " listed twice"'
    - condition: vocabulary_and_registry_disagree
      over: closure
      kind: kind_vocabulary
      when: 'x.envelope.identity == vocabulary_id'
      each: 'x.declaration.vocabulary'
      check: 'it.level == 0 ? !has(it.code) && !has(it.track) && !has(it.governance_assertion) : has(it.code) && has(it.track) && has(it.governance_assertion)'
      at: declaration.vocabulary
      says: '"kind " + it.kind + " of level " + string(it.level) + (it.level == 0 ? " is produced by runs, so it has no code, no track and no governance answer" : " needs a code, a track and a governance answer")'
    - condition: vocabulary_and_registry_disagree
      over: closure
      kind: kind_vocabulary
      let:
        - name: prefix
          value: '{"platform_policy": "PP", "platform_behavior": "PB", "platform_binding": "PE", "domain_policy": "DP", "domain_behavior": "DB", "domain_binding": "DE", "federation_policy": "FP"}'
      when: 'x.envelope.identity == vocabulary_id'
      each: 'x.declaration.vocabulary.filter(e, has(e.code) && has(e.track))'
      check: 'it.road + "_" + it.track in keys(prefix) && starts_with(it.code, prefix[it.road + "_" + it.track])'
      at: declaration.vocabulary
      says: '"code " + it.code + " lacks the prefix of " + it.road + " " + it.track'
    - condition: vocabulary_and_registry_disagree
      over: closure
      kind: kind_vocabulary
      when: 'x.envelope.identity == vocabulary_id'
      each: 'x.declaration.vocabulary'
      check: 'has(it.facet) == (get(it, "track") == "binding")'
      at: declaration.vocabulary
      says: '"kind " + it.kind + (has(it.facet) ? " names a facet, and only a binding kind has one" : " is a binding kind, and names no facet")'
    - condition: vocabulary_and_registry_disagree
      over: closure
      kind: kind_vocabulary
      when: 'x.envelope.identity == vocabulary_id'
      each: 'x.declaration.vocabulary'
      check: 'it.kind == (size(distinct(x.declaration.vocabulary.filter(e, e.concept == it.concept).map(e, e.road))) > 1 ? it.road + "_" + it.concept : it.concept)'
      at: declaration.vocabulary
      says: '"kind " + it.kind + " takes the name of its concept, " + it.concept + ", with its road in front when several roads have one"'
    - condition: vocabulary_and_registry_disagree
      over: closure
      kind: kind_vocabulary
      when: 'x.envelope.identity == vocabulary_id'
      each: 'x.declaration.registry.map(e, e.kind)'
      check: 'it in x.declaration.vocabulary.map(e, e.kind)'
      at: declaration.registry
      says: '"registry names " + it + ", which the vocabulary lacks"'
    - condition: vocabulary_and_registry_disagree
      over: closure
      kind: kind_vocabulary
      when: 'x.envelope.identity == vocabulary_id'
      each: 'sorted(distinct(x.declaration.vocabulary.map(e, e.kind)))'
      check: 'count(x.declaration.registry.map(e, e.kind), it) == 1'
      at: declaration.registry
      says: '"registry lists " + it + " " + string(count(x.declaration.registry.map(e, e.kind), it)) + " times"'
    - condition: vocabulary_and_registry_disagree
      over: closure
      kind: kind_vocabulary
      when: 'x.envelope.identity == vocabulary_id'
      each: 'x.declaration.registry.filter(e, e.definition in admitted)'
      check: 'it.kind in as_list(get(admitted[it.definition], "declaration.defines")).map(d, d.kind)'
      at: declaration.registry
      says: 'it.definition + " defines " + join(as_list(get(admitted[it.definition], "declaration.defines")).map(d, d.kind), " and ") + ", not " + it.kind'
```
