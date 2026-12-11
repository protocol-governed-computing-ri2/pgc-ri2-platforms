# PPKC_READ_OPERATION — Kind contract: read operation

identity: `platform::PPKC_READ_OPERATION`

This contract sets the full rules for every `read_operation` artifact: one question a caller may ask
the platform. A read operation holds no code. The read tool answers it from the projections it
names. The platform profile's read surface decides who may ask.

| | |
|---|---|
| **Restates** | Governed Inspection §4 and §5 (`5b`) |

## Identity

**Each artifact's identity takes the form `platform::PBRO_<NAME>`.** `<NAME>` names the question,
such as `ARTIFACT_BY_IDENTITY`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers a field, where one does, is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `answers` | Yes | Which of the four questions it answers: what the system contains, what governs what, what it determined, or what it is (IN-11) |
| `class` | Yes | `read`, or a query with the relations it follows (IN-4) |
| `reads` | Yes | The projection contracts it reads, at least one |
| `evidence` | Yes | Whether it also reads the evidence record |
| `inputs` | Yes | Each input it takes, defined in the field language. May be empty |
| `answer` | Yes | The shape of its answer, defined in the field language |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## References

**`reads` is the reference field.** Each entry must resolve exactly, to an admitted projection
contract. `provenance` is a trace field. Construction records it without resolving it.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_READ_OPERATION
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: read_operation
  identity_rules:
    namespace: platform
    pattern: PBRO_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile
  fields:
    answers:
      position: 1
      required: true
      holds: one_of
      values: [what_it_contains, what_governs_what, what_it_determined, what_it_is]
    class:
      position: 2
      required: true
      holds: either
      options:
        - {holds: fixed, value: read}
        - holds: mapping
          fields:
            follows: {position: 1, required: true, holds: list, min_items: 1, of: one_of, values: [references, governed_by, supersedes, constituted_by]}
    reads:
      position: 3
      required: true
      holds: list
      min_items: 1
      of: reference
      to_kind: projection_contract
    evidence:
      position: 4
      required: true
      holds: yes_no
    inputs:
      position: 5
      required: true
      holds: field_definitions
    answer:
      position: 6
      required: true
      holds: field_definitions
    provenance:
      position: 7
      required: true
      holds: mapping
      fields:
        seed: {position: 1, required: true, holds: identity}
        items: {position: 2, required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
