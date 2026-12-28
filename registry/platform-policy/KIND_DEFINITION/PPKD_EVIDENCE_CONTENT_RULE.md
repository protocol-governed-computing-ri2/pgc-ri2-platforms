# PPKD_EVIDENCE_CONTENT_RULE — Kind definition: evidence content rule

identity: `platform::PPKD_EVIDENCE_CONTENT_RULE`

This definition sets the full rules for the evidence content rule: the fields each kind of evidence
record may hold, and the class of each field. Construction checks the rule against this definition, and
refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Evidence, Attestation & Provenance §5 (`3e`) |

## Identity

**The rule's identity takes the form `platform::PPEC`.** A platform has one such rule, so the name
carries no other part.

## Governance

**At genesis, the rule may write `governed_by: genesis`.** After genesis, a new one names the platform
profile in `governed_by`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field.

| Field | Required | What it holds |
|---|---|---|
| `requirement` | Yes | The standard's requirements it meets |
| `record_types` | Yes | The activities that write a record |
| `classifies` | Yes | Each kind of evidence record, with the activities that write one of that kind |
| `fields` | Yes | One entry per record field: its name, its class, and the records it appears in |
| `unlisted_field` | Yes | Always `never_written` |
| `observational_read_by` | Yes | Always `nothing` |
| `provenance` | Yes | The seed and checklist item it came from. A trace field |

## Rules that span entries

Construction checks four rules across entries. The field definitions keep the first two, with
`unique` on `fields` and `listed_in` on each field's `in`:

1. **Each field appears once.**
2. **Each record type a field names is listed in `record_types`.**
3. **Each activity writes one kind of evidence record.** The kinds are the level 0 kinds that take their
   fields from this rule, and `classifies` names each of them once.
4. **The rule meets the evidence floor.** It lists exactly the fields of the determination record that
   `platform::PPCN_EVIDENCE_ATTESTATION_PROVENANCE` defines, and keeps every determinative field
   determinative. Construction refuses, under `classification_misses_the_evidence_floor`, a rule that
   falls below the floor.

## Changes

**A change to `record_types`, `classifies` or `fields` changes the artifact's meaning.** Moving a field from one
class to the other is such a change. The artifact keeps its identity, and the change arrives in a
new snapshot. Rewording the prose changes no meaning.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_EVIDENCE_CONTENT_RULE
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: evidence_content_rule, namespace: platform, pattern: PPEC, governance_assertion: genesis_may_omit, after_genesis_governed_by: platform_profile}
  fields:
    requirement:
      position: 1
      required: true
      holds: list
      min_items: 1
      of: requirement_id
    record_types:
      position: 2
      required: true
      holds: list
      min_items: 1
      of: one_of
      values: [transformation, construction, acceptance, execution, derivation, component_check, run_cases, read, role_change]
    classifies:
      position: 3
      required: true
      holds: list
      min_items: 1
      unique: kind
      of: mapping
      fields:
        kind: {position: 1, required: true, holds: kind}
        written_by: {position: 2, required: true, holds: list, min_items: 1, of: word, listed_in: record_types}
    fields:
      position: 4
      required: true
      holds: list
      min_items: 1
      unique: field
      of: mapping
      fields:
        field: {position: 1, required: true, holds: word}
        class: {position: 2, required: true, holds: one_of, values: [determinative, observational]}
        in:
          position: 3
          required: true
          holds: either
          options:
            - {holds: fixed, value: every_record}
            - {holds: list, min_items: 1, of: one_of, values: [transformation, construction, acceptance, execution, derivation, component_check, run_cases, read, role_change], listed_in: record_types}
    unlisted_field:
      position: 5
      required: true
      holds: fixed
      value: never_written
    observational_read_by:
      position: 6
      required: true
      holds: fixed
      value: nothing
    provenance:
      position: 7
      required: true
      holds: mapping
      fields:
        seed: {position: 1, required: true, holds: identity}
        items: {position: 2, required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  conditions:
    - condition: listed_evidence_fields
      over: block
      let:
        - name: written
          value: 'flatten(as_list(get(x, "declaration.classifies")).map(c, as_list(get(c, "written_by"))))'
      check: 'size(duplicates(written)) == 0 && as_list(get(x, "declaration.record_types")).all(r, r in written)'
      at: declaration.classifies
      says: '"one_kind_per_activity: " + x.envelope.identity + " lists an activity under no kind of evidence record, or under two"'
    - condition: listed_evidence_fields
      over: block
      let:
        - name: listed
          value: 'as_list(get(x, "declaration.classifies")).map(c, get(c, "kind"))'
      each: 'flatten(artifacts("kind_definition").filter(d, get(d, "declaration.produced") != null).map(d, as_list(get(d, "declaration.defines")).map(k, {"kind": k.kind, "here": get(d, "declaration.produced.fields_from") == "evidence_content_rule"})))'
      check: 'it.here == (it.kind in listed)'
      at: declaration.classifies
      says: '"each_evidence_kind_once: " + it.kind + " takes its fields from " + (it.here ? "the evidence content rule, which leaves it out" : "elsewhere, and the evidence content rule lists it")'
  changes:
    meaning_changes_when: [record_types, classifies, fields]
    meaning_kept_when: [prose]
  projection: none
```
