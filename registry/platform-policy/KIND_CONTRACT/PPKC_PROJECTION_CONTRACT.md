# PPKC_PROJECTION_CONTRACT — Kind contract: projection contract

identity: `platform::PPKC_PROJECTION_CONTRACT`

This contract sets the full rules for every `projection_contract` artifact. A projection contract
governs one projection: what it derives from, what it carries and leaves out, how the derivation
works, and when the derivation refuses. Construction checks every projection contract against this
contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Projection §3.1 (`4b`) |

## Identity

**Each projection contract's identity takes the form `platform::PPPJ_<NAME>`.** `<NAME>` is the
projection's name in capitals, such as `KIND_INDEX` for `kind_index`.

## Governance

**At genesis, a projection contract may write `governed_by: genesis`.** After genesis, a new
projection contract names the platform profile in `governed_by`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field.

| Field | Required | What it holds |
|---|---|---|
| `projection` | Yes | The projection this contract governs, by the name the profile uses |
| `use` | Yes | What the projection is for |
| `source` | Yes | The governed information it derives from |
| `carries` | Yes | What it carries, at least one item |
| `omits` | Yes | What it leaves out on purpose. May be empty |
| `derivation` | Yes | The steps that produce it from the source, in order |
| `refuses_when` | Yes | Where the source leaves something open, so the derivation refuses instead of choosing (PJ-5). May be empty |
| `provenance` | Yes | The seed and checklist item it came from. A trace field |

`carries` and `omits` together make an omission checkable. A projection that lacks something in
`carries` breaks its contract. A projection that lacks something in `omits` works as declared
(`4b` §4.1).

## Rules that span artifacts

Construction checks two rules that span artifacts. The row
`platform::PPCN_PROJECTION#PJ-3` refuses a contract that breaks either one:

1. **Each projection has at most one contract.**
2. **The name in the identity matches `projection`.**

## Machine block

```yaml
envelope:
  identity: platform::PPKC_PROJECTION_CONTRACT
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: projection_contract
  identity_rules:
    namespace: platform
    pattern: PPPJ_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: genesis_may_omit
  after_genesis_governed_by: platform_profile
  fields:
    projection:
      position: 1
      required: true
      holds: one_of
      values: [canonical_form, kind_index, identity_index, store_index, addresses, execution_plan, boundary_table, read_surface, closure_table]
    use:
      position: 2
      required: true
      holds: word
    source:
      position: 3
      required: true
      holds: word
    carries:
      position: 4
      required: true
      holds: list
      min_items: 1
      of: word
    omits:
      position: 5
      required: true
      holds: list
      of: word
    derivation:
      position: 6
      required: true
      holds: list
      min_items: 1
      of: word
    refuses_when:
      position: 7
      required: true
      holds: list
      of: word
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
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
