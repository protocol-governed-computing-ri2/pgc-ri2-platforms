# PPKC_PLATFORM_EVIDENCE — Kind contract: platform evidence

identity: `platform::PPKC_PLATFORM_EVIDENCE`

This contract sets the full rules for every `platform_evidence` artifact: where the platform keeps
evidence and what protects the evidence log from changes. Construction checks every such artifact
against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `platform_evidence`, code `PBEV` |
| **Restates** | Evidence, Attestation & Provenance (`3e`) |

## Identity

**Each artifact's identity takes the form `platform::PBEV_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## Governance

**Each artifact always names what governs it:** the platform profile and the environment profile
that judge it. It may never write `governed_by: genesis`, even at genesis.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `location` | Yes | Where evidence lives (C9-1) |
| `protection` | Yes | What protects the evidence log from changes (C9-2) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## References

**The declaration has no reference fields.** The envelope's `governed_by` carries the profiles that
judge it. `provenance` is a trace field. Construction records it without resolving it.

## Changes

**A change to any declaration field changes the artifact's meaning.** The artifact keeps its
identity, and the change arrives in a new snapshot. Rewording the prose changes no meaning.

## Projection

This kind has no projection of its own. Each artifact appears in the snapshot's kind index and
identity index.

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
    location: {required: true, holds: one_of, values: [per_node, shared_store_held_by_no_executing_node]}
    protection: {required: true, holds: one_of, values: [none, hash_chain, hash_chain_with_signed_checkpoints]}
    provenance:
      required: true
      holds: mapping
      fields:
        seed: {required: true, holds: identity}
        items: {required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
