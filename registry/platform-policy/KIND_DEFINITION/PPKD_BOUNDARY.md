# PPKD_BOUNDARY — Kind definition: boundary

identity: `platform::PPKD_BOUNDARY`

This definition sets the full rules for every boundary: which external
protocols connect to the platform's interaction boundary, by which methods the platform establishes who
asks, and who can reach the boundary. Construction checks every such artifact against this
definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Governed Interaction Boundary §10 |

## Identity

**Each artifact's identity takes the form `platform::PEIB_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `protocols` | Yes | The external protocols that connect to the boundary: one or more of `http`, `cli` and `mcp` (C7-1) |
| `identifies_by` | Yes | Each method by which the platform establishes who asks: its `method`, its `credential` when it verifies one, and the facts it `proves` (C7-2, A-24) |
| `reach` | Yes | Who can reach the boundary: `this_host_only`, `local_network` or `anyone` (C7-3) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules within the declaration

**An identification uses only a method the boundary lists.** So a platform never claims to know a caller
in a way none of its adapters supports.

**A boundary names protocol mechanics only.** It carries no governed or domain meaning. Each
protocol's adapter translates between the protocol and the canonical interaction form, and decides
nothing about what a request means (`5a` §10).

## Machine block

```yaml
envelope:
  identity: platform::PPKD_BOUNDARY
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: boundary, namespace: platform, pattern: PEIB_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
  fields:
    protocols:
      position: 1
      required: true
      holds: list
      min_items: 1
      of: one_of
      values: [http, cli, mcp]
    identifies_by:
      position: 2
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        method: {position: 1, required: true, holds: one_of, values: [declared_name, verified_credential, sign_in_through_member]}
        credential: {position: 2, required: false, holds: one_of, values: [mailed_link, member_key, operator_token]}
        proves: {position: 3, required: true, holds: list, of: one_of, values: [controls_the_address, holds_the_key, one_principal_per_person]}
    reach:
      position: 3
      required: true
      holds: one_of
      values: [this_host_only, local_network, anyone]
    provenance:
      position: 4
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
