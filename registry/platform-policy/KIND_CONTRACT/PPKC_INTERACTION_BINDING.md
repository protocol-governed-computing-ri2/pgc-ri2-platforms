# PPKC_INTERACTION_BINDING — Kind contract: interaction binding

identity: `platform::PPKC_INTERACTION_BINDING`

This contract sets the full rules for every `interaction_binding` artifact: which external
protocols connect to the platform's interaction boundary, how the platform establishes who an actor
is, and who can reach the boundary. Construction checks every such artifact against this contract,
and refuses anything the contract does not allow.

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
| `actor_identity` | Yes | How the platform establishes who an actor is: `declared_by_caller` or `verified_credential_at_adapter` (C7-2) |
| `reach` | Yes | Who can reach the boundary: `this_host_only`, `local_network` or `anyone` (C7-3) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules within the declaration

**A binding names protocol mechanics only.** It carries no governed or domain meaning. Each
protocol's adapter translates between the protocol and the canonical interaction form, and decides
nothing about what a request means (`5a` §10).

## Machine block

```yaml
envelope:
  identity: platform::PPKC_INTERACTION_BINDING
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: interaction_binding
  identity_rules:
    namespace: platform
    pattern: PEIB_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile
  fields:
    protocols:
      position: 1
      required: true
      holds: list
      min_items: 1
      of: one_of
      values: [http, cli, mcp]
    actor_identity:
      position: 2
      required: true
      holds: one_of
      values: [declared_by_caller, verified_credential_at_adapter]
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
