# PPKC_PLATFORM_EVIDENCE — Kind contract: platform evidence

identity: `platform::PPKC_PLATFORM_EVIDENCE`

This contract sets the full rules for every `platform_evidence` artifact: where the platform keeps
evidence and what protects the evidence log from changes. Construction checks every such artifact
against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Evidence, Attestation & Provenance (`3e`) |

## Identity

**Each artifact's identity takes the form `platform::PBEV_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `location` | Yes | Where evidence lives (C9-1) |
| `protection` | Yes | What protects the evidence log from changes (C9-2) |
| `event_envelope` | Yes | The fields the runtime adds to each event it announces in a domain's log, in the field language. Every platform declares the same envelope, from the lane map. A logged event holds exactly these fields and its `carries` |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Machine block

```yaml
envelope:
  identity: platform::PPKC_PLATFORM_EVIDENCE
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: platform_evidence
  identity_rules:
    namespace: platform
    pattern: PBEV_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile_and_environment_profile
  fields:
    location: {position: 1, required: true, holds: one_of, values: [per_node, shared_store_held_by_no_executing_node]}
    protection: {position: 2, required: true, holds: one_of, values: [none, hash_chain, hash_chain_with_signed_checkpoints]}
    event_envelope: {position: 3, required: true, holds: field_definitions}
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
