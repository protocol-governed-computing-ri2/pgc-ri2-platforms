# PPKC_KIND_VOCABULARY — Kind contract: kind vocabulary

identity: `platform::PPKC_KIND_VOCABULARY`

This contract sets the full rules for a `kind_vocabulary` artifact: the list of kinds a platform
admits, and the contract for each. Construction checks the vocabulary against this contract, and
refuses anything the contract does not allow.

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
| `vocabulary` | Yes | One entry per kind: its full name, its code, its lane or its binding part, whether it must name what governs it, its semantic category, and the provenance values it permits |
| `categories` | Yes | The contract of each of the six semantic categories: which categories it may refer to, whether it carries authority, and how it stands toward execution |
| `registry` | Yes | One entry per kind: the kind and its contract, or `pending` |
| `pending_contract_admits` | Yes | Always `nothing` |
| `provenance` | Yes | The seed and checklist items the vocabulary came from. A trace field |

## Rules that span entries

Construction checks five rules the field definitions alone cannot show. The row
`platform::PPCN_KIND_VOCABULARY#KV-3` refuses a vocabulary that breaks any of them:

1. **Each kind appears once** in `vocabulary` and once in `registry`.
2. **Each entry names its lane or its binding part, and never both.**
3. **Each code starts with the prefix of its lane or part:** `PP` for platform policy, `PB` for
   platform behavior, `PE` for the platform binding, `DP` for domain policy, `DB` for domain
   behavior, `DE` for the domain binding, `FP` for federation policy.
4. **Both ends agree.** Each contract the registry names has `contract_for` set to that kind (GS-2).
5. **No two kinds share a name or a code.**

## References

**`registry` is the only reference field.** Each named contract must resolve exactly, to an admitted
`kind_contract`. `provenance` is a trace field. It points at a seed outside the snapshot, and
construction records it without resolving it.

## Changes

**Adding, removing or changing a kind changes the vocabulary's meaning.** So does a change to
`vocabulary` or `registry`. The vocabulary keeps its identity, and the change arrives in a new
snapshot. Rewording the prose changes no meaning.

## Projection

The vocabulary projects into the snapshot's kind index.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_KIND_VOCABULARY
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: kind_vocabulary
  identity_rules:
    namespace: platform
    pattern: PPKV
    name_characters: capitals_digits_underscores
  governance_assertion: genesis_may_omit
  after_genesis_governed_by: platform_profile
  fields:
    restates:
      position: 1
      required: true
      holds: fixed
      value: 2d
    aliases:
      position: 2
      required: true
      holds: fixed
      value: none
    naming_convention:
      position: 3
      required: true
      holds: fixed
      value: identity_starts_with_code
    vocabulary:
      position: 4
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        kind: {position: 1, required: true, holds: word}
        code: {position: 2, required: true, holds: word}
        lane: {position: 3, required: false, holds: one_of, values: [platform_policy, platform_behavior, domain_policy, domain_behavior, federation_policy]}
        part: {position: 4, required: false, holds: one_of, values: [platform_binding, domain_binding]}
        governance_assertion: {position: 5, required: true, holds: one_of, values: [genesis_may_omit, required]}
        category: {position: 6, required: true, holds: one_of, values: [definitional, normative, contractual, operational, participatory, evidential]}
        provenance_values: {position: 7, required: true, holds: list, min_items: 1, of: one_of, values: [authored, derived, produced]}
    categories:
      position: 5
      required: true
      holds: list
      min_items: 6
      of: mapping
      fields:
        category: {position: 1, required: true, holds: one_of, values: [definitional, normative, contractual, operational, participatory, evidential]}
        may_reference: {position: 2, required: true, holds: list, of: one_of, values: [definitional, normative, contractual, operational, participatory, evidential]}
        grants_authority: {position: 3, required: true, holds: one_of, values: [grants_authority, no_authority]}
        runs: {position: 4, required: true, holds: one_of, values: [not_executable, not_independently_executable, executable, through_an_operational_element, produced_by_execution]}
    registry:
      position: 6
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        kind: {position: 1, required: true, holds: kind}
        contract:
          position: 2
          required: true
          holds: either
          options:
            - {holds: reference, to_kind: kind_contract}
            - {holds: fixed, value: pending}
    pending_contract_admits:
      position: 7
      required: true
      holds: fixed
      value: nothing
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
    meaning_changes_when: [vocabulary, categories, registry]
    meaning_kept_when: [prose]
  projection: kind_index
```
