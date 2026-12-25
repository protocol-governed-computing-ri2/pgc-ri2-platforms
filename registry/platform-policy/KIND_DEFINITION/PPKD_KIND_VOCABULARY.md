# PPKD_KIND_VOCABULARY — Kind definition: kind vocabulary

identity: `platform::PPKD_KIND_VOCABULARY`

This definition sets the full rules for the kind vocabulary: the list of kinds a platform knows, their
coordinates, the definition of each, and the wholes they form. Construction checks the vocabulary
against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Kind Vocabulary (`2d`) |

## Identity

**A vocabulary's identity takes the form `platform::PPKV`.** A platform has one vocabulary, so the
name carries no other part.

## Governance

**At genesis, a vocabulary may write `governed_by: genesis`.** After genesis, a new vocabulary names
the platform profile in `governed_by`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field.

| Field | Required | What it holds |
|---|---|---|
| `restates` | Yes | The part of the standard it restates: `2d` |
| `aliases` | Yes | Always `none`. Construction accepts no other name for a kind |
| `naming_convention` | Yes | Always `identity_starts_with_code` |
| `vocabulary` | Yes | One entry per kind: its full name, its code, its six coordinates, whether it must name what governs it, and the provenance values it permits |
| `registry` | Yes | One entry per kind: the kind and its definition, or `pending` |
| `aggregates` | Yes | Each whole that several declarations form: its root, its members, how many of each, and the relation that joins a member to its root |
| `pending_definition_admits` | Yes | Always `nothing` |
| `provenance` | Yes | The seed and checklist items the vocabulary came from. A trace field |

## Rules that span entries

Construction checks nine rules the field definitions alone cannot show. The row
`platform::PPCN_KIND_VOCABULARY#KV-3` refuses a vocabulary that breaks one of the first eight, and
`platform::PPCN_GOVERNANCE_ONTOLOGY#GO-1` refuses the ninth:

1. **Each kind appears once** in `vocabulary` and once in `registry`.
2. **No two kinds share a name or a code.**
3. **Each code starts with the prefix of its road and track:** `PP` for platform policy, `PB` for
   platform behavior, `PE` for platform binding, `DP` for domain policy, `DB` for domain behavior,
   `DE` for domain binding, `FP` for federation policy.
4. **Both ends agree.** Each definition the registry names lists that kind in `defines` (GS-2).
5. **A kind takes its concept's name,** with its road in front when the concept has several roads.
6. **A kind of level 1 or 2 has a code, a track and a governance answer.** A kind of level 0 has none
   of them.
7. **A binding kind names its facet,** and no other kind does.
8. **Each aggregate's `through` names a field that a kind definition declares,** and the definition's
   counts agree with the aggregate's. Construction checks this one itself, under
   `relation_count_wrong`.
9. **Each kind's track admits its category.**

## References

**`registry` is the only reference field.** Each named definition must resolve exactly, to an admitted
`kind_definition`. Each definition serves one kind or more, so the registry may name it more than once.
`provenance` is a trace field. It points at a seed outside the snapshot, and construction records it
without resolving it.

## Changes

**Adding, removing or changing a kind changes the vocabulary's meaning.** So does a change to
`registry` or `aggregates`. The vocabulary keeps its identity, and the change arrives in a new
snapshot. Rewording the prose changes no meaning.

## Projection

The vocabulary projects into the snapshot's kind index.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_KIND_VOCABULARY
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: kind_vocabulary, namespace: platform, pattern: PPKV, governance_assertion: genesis_may_omit, after_genesis_governed_by: platform_profile}
  fields:
    restates: {position: 1, required: true, holds: fixed, value: 2d}
    aliases: {position: 2, required: true, holds: fixed, value: none}
    naming_convention: {position: 3, required: true, holds: fixed, value: identity_starts_with_code}
    vocabulary:
      position: 4
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        kind: {position: 1, required: true, holds: word}
        code: {position: 2, required: false, holds: word}
        concept: {position: 3, required: true, holds: word}
        level: {position: 4, required: true, holds: one_of, values: [0, 1, 2]}
        road: {position: 5, required: true, holds: one_of, values: [platform, domain, federation]}
        track: {position: 6, required: false, holds: one_of, values: [policy, behavior, binding]}
        facet: {position: 7, required: false, holds: one_of, values: [security, runtime, evidence]}
        category: {position: 8, required: true, holds: one_of, values: [definitional, normative, contractual, operational, participatory, binding, evidential]}
        governance_assertion: {position: 9, required: false, holds: one_of, values: [genesis_may_omit, required]}
        provenance_values: {position: 10, required: true, holds: list, min_items: 1, of: one_of, values: [authored, derived, produced]}
    registry:
      position: 5
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        kind: {position: 1, required: true, holds: kind}
        definition:
          position: 2
          required: true
          holds: either
          options:
            - {holds: reference, to_kind: kind_definition, reached_by: one_or_more}
            - {holds: fixed, value: pending}
    aggregates:
      position: 6
      required: true
      holds: list
      min_items: 1
      unique: aggregate
      of: mapping
      fields:
        aggregate: {position: 1, required: true, holds: word}
        root: {position: 2, required: true, holds: kind}
        members:
          position: 3
          required: true
          holds: list
          min_items: 1
          unique: kind
          of: mapping
          fields:
            kind: {position: 1, required: true, holds: kind}
            count: {position: 2, required: true, holds: one_of, values: [one, at_most_one, one_or_more, two_or_more, any]}
            through: {position: 3, required: false, holds: word}
    pending_definition_admits: {position: 7, required: true, holds: fixed, value: nothing}
    provenance:
      position: 8
      required: true
      holds: mapping
      fields:
        seed: {position: 1, required: true, holds: identity}
        items: {position: 2, required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [vocabulary, registry, aggregates]
    meaning_kept_when: [prose]
  projection: kind_index
```
