# PPDV_KIND_INDEX — Disclosure view: kind index

identity: `platform::PPDV_KIND_INDEX`

The kind index lists, for each kind, its road, its track, its definition and the identities of its
admitted artifacts. Classification and inspection read it.

## What it governs

| | |
|---|---|
| **Use** | Finding every artifact of a kind, and the definition that judges it |
| **Source** | The envelope of each admitted artifact, and the kind vocabulary |

## How it is derived

1. Read each kind that people author, with its code, its road, its track and its definition, from the
   kind vocabulary. Runs produce the other kinds, and a snapshot holds none of their records.
2. Group the admitted identities by the kind each envelope names.
3. Sort the kinds, and the identities within each kind.

The derivation reads only its source. It reads no clock, no environment and no earlier projection.

## When the derivation refuses

An envelope that names a kind the vocabulary does not list. The index has no row to put it in, and
guessing one would add meaning.

## Machine block

```yaml
envelope:
  identity: platform::PPDV_KIND_INDEX
  kind: disclosure_view
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  projection: kind_index
  use: classification_and_inspection
  source: envelope_of_each_admitted_artifact_and_the_kind_vocabulary
  carries: [kind, code, road, track, definition, identities]
  omits: [declaration, prose, kinds_that_runs_produce]
  derivation:
    - read_each_kind_from_the_vocabulary
    - group_admitted_identities_by_the_kind_in_their_envelope
    - sort_kinds_and_identities
  refuses_when: [envelope_names_a_kind_the_vocabulary_omits]
  provenance:
    seed: platform::SEED_POLICY_LOCAL_UNSIGNED
    items: [A-5]
```
