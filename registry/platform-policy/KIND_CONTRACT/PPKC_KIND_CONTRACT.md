# PPKC_KIND_CONTRACT — Kind contract: kind contract

identity: `platform::PPKC_KIND_CONTRACT`

This contract sets the rules every kind contract follows, including this one. A kind contract tells
construction what an artifact of one kind may hold. This contract tells construction what a kind
contract may hold. Construction checks this contract against itself, and refuses it if it breaks
its own rules.

| | |
|---|---|
| **Restates** | Machine Block §9 to §12 (`2c`) and Kind Vocabulary §3 and §5.1 (`2d`) |

## Identity

**Each kind contract's identity takes the form `platform::PPKC_<NAME>`.** `<NAME>` is the kind's
full name in capitals, such as `PLATFORM_CONSTITUTION`.

## Governance

**At genesis, a kind contract may write `governed_by: genesis`.** After genesis, every new contract
names the kind vocabulary in `governed_by`.

## The declaration

A contract's declaration holds exactly these fields. Construction refuses any other field.

| Field | Required | What it holds |
|---|---|---|
| `contract_for` | Yes | The full name of the kind this contract governs |
| `identity_rules` | Yes | The namespace, the identity pattern and the characters a name may use |
| `governance_assertion` | Yes | `genesis_may_omit` or `required`. It must match the kind vocabulary |
| `after_genesis_governed_by` | No | What an artifact of this kind names in `governed_by` after genesis |
| `fields` | Yes | Every field the kind's declaration may hold, each with its definition |
| `closed` | Yes | Always `true`. A declaration holds only the fields listed |
| `trace_fields` | Yes | The fields that point at things outside the snapshot, such as a seed. Construction records them and never resolves them. The list may be empty |
| `semantic_constraints` | No | Named rules that need more than the field definitions, such as "both ends name each other" |
| `changes` | Yes | Which changes change the meaning, and which keep it |
| `projection` | Yes | The kind's own projection, or `none` |
| `field_language` | No | Each value type a field definition may name in `holds`, and the keys it also needs. Only this contract declares it |

## How a field is defined

Each entry under `fields` names one field and says what it may hold. Every definition has
`required` and `holds`. A definition inside the `fields` of a kind or of a mapping also has
`position`. Some kinds of value need one more entry:

| `holds` | Means | Also needs |
|---|---|---|
| `word` | One word or phrase, joined by underscores | — |
| `text` | A short phrase on one line, which may hold spaces. Only people read it | — |
| `number` | A whole number | — |
| `yes_no` | `true` or `false` | — |
| `identity` | An artifact's own identity, in the form `<namespace>::<IDENTITY>` | — |
| `kind` | The full name of a kind the vocabulary lists | — |
| `standard_requirement_id` | A requirement of the standard, such as `ID-14` | — |
| `reference` | The identity of an admitted artifact | `to_kind`: the kind it must point at, a list of kinds it may point at, or `any` |
| `digest` | A SHA-256 digest of some bytes, written as 64 lowercase hex characters | — |
| `either` | A value that matches exactly one of several definitions | `options`: those definitions |
| `kind_declaration` | A declaration, as the artifact's own kind contract defines it | — |
| `one_of` | One value from a fixed list | `values`: the list |
| `fixed` | Exactly one allowed value | `value`: that value |
| `list` | A list of values | `of`: what each item holds, plus whatever that kind of value needs, such as `fields` for a mapping. Optional `min_items` |
| `mapping` | Named fields of its own | `fields`: their definitions, written the same way |
| `field_definitions` | A set of field definitions like this one | — |

Every mapping is closed too. A field nested inside a mapping must appear in that mapping's `fields`.

Three optional entries add a check to a definition:

- **`unique`** goes on a list of mappings and names one of their fields. Construction refuses the
  list when two items hold the same value in that field.
- **`listed_in`** names another field of the same declaration, by its path from the declaration's
  top. Construction refuses a value that field does not hold. When that field is a mapping, the
  value must be one of its field names. On a list, the check applies to each item.
- **`positioned`** goes on a `field_definitions` definition. It says that the definitions it holds,
  and every definition in a `fields` mapping nested inside them, carry positions (law O1). This
  contract puts it on `fields`, so every kind contract numbers its fields.

**Each field has a position among its siblings (law O1).** Every definition inside a `fields`
mapping of a kind contract holds `position`: a whole number from 1 to the number of fields there,
each number once. A writer lays the fields out in that order. Sealing sorts a mapping's keys, so a
position is the only order that survives sealing. Construction refuses a position that is missing,
repeated, or out of that range, at every level.

## Rules that span artifacts

Construction checks four rules that reach beyond one field. The field definition of `contract_for`
checks rule 1. `platform::PPCN_GOVERNANCE_STANDARD#GS-2` checks rules 2 and 3. The `listed_in` entry on
`trace_fields` checks rule 4:

1. **The vocabulary lists the kind.** `contract_for` names a kind in `platform::PPKV`.
2. **Both ends agree.** The vocabulary's registry names this contract for that kind, and this
   contract names that kind (GS-2).
3. **The governance answers match.** `governance_assertion` equals the vocabulary's answer for the
   kind.
4. **Trace fields exist.** Each name in `trace_fields` is a field in `fields`.

**The field definitions name the reference fields.** A field whose definition holds a `reference`,
directly or inside its value, is a reference field. Construction resolves each one exactly. A
contract keeps no separate list of them, so no second list can disagree with the definitions.

A kind without an accepted contract admits nothing. Construction never treats a missing contract as
permission (`2d` §3).

## Changes

**A change to any rule changes the contract's meaning.** The contract keeps its identity, and the
change arrives in a new snapshot. Construction then checks every artifact of the kind again.
Rewording the prose changes no meaning.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_KIND_CONTRACT
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: kind_contract
  identity_rules:
    namespace: platform
    pattern: PPKC_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: genesis_may_omit
  after_genesis_governed_by: kind_vocabulary
  fields:
    contract_for:
      position: 1
      required: true
      holds: kind
    identity_rules:
      position: 2
      required: true
      holds: mapping
      fields:
        namespace: {position: 1, required: true, holds: word}
        pattern: {position: 2, required: true, holds: word}
        name_characters: {position: 3, required: true, holds: one_of, values: [capitals_digits_underscores]}
    governance_assertion:
      position: 3
      required: true
      holds: one_of
      values: [genesis_may_omit, required]
    after_genesis_governed_by:
      position: 4
      required: false
      holds: word
    fields:
      position: 5
      required: true
      holds: field_definitions
      positioned: true
    closed:
      position: 6
      required: true
      holds: fixed
      value: true
    trace_fields:
      position: 7
      required: true
      holds: list
      of: word
      listed_in: fields
    semantic_constraints:
      position: 8
      required: false
      holds: list
      of: word
    changes:
      position: 9
      required: true
      holds: mapping
      fields:
        meaning_changes_when: {position: 1, required: true, holds: list, of: word}
        meaning_kept_when: {position: 2, required: true, holds: list, of: word}
    projection:
      position: 10
      required: true
      holds: word
    field_language:
      position: 11
      required: false
      holds: list
      min_items: 1
      unique: holds
      of: mapping
      fields:
        holds: {position: 1, required: true, holds: word}
        needs: {position: 2, required: true, holds: list, of: word}
    conditions:
      position: 12
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        condition: {position: 1, required: true, holds: word}
        over: {position: 2, required: true, holds: one_of, values: [block]}
        let:
          position: 3
          required: false
          holds: list
          min_items: 1
          of: mapping
          fields:
            name: {position: 1, required: true, holds: word}
            value: {position: 2, required: true, holds: text}
        when: {position: 4, required: false, holds: text}
        each: {position: 5, required: false, holds: text}
        check: {position: 6, required: true, holds: text}
        blame: {position: 7, required: false, holds: text}
        at: {position: 8, required: true, holds: word}
        says: {position: 9, required: true, holds: text}
  field_language:
    - {holds: word, needs: []}
    - {holds: text, needs: []}
    - {holds: number, needs: []}
    - {holds: yes_no, needs: []}
    - {holds: identity, needs: []}
    - {holds: kind, needs: []}
    - {holds: standard_requirement_id, needs: []}
    - {holds: reference, needs: [to_kind]}
    - {holds: digest, needs: []}
    - {holds: either, needs: [options]}
    - {holds: kind_declaration, needs: []}
    - {holds: one_of, needs: [values]}
    - {holds: fixed, needs: [value]}
    - {holds: list, needs: [of]}
    - {holds: mapping, needs: [fields]}
    - {holds: field_definitions, needs: []}
  closed: true
  trace_fields: []
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
