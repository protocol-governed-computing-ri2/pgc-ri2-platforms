# PPKC_PLATFORM_EXECUTION_RUNTIME_BINDING — Kind contract: platform execution runtime binding

identity: `platform::PPKC_PLATFORM_EXECUTION_RUNTIME_BINDING`

This contract sets the full rules for every `platform_execution_runtime_binding` artifact: which
component realizes a platform capability. It names a component, never an authority, and holds no
decision of the platform's behavior. It belongs to the platform binding part, which is not a lane.
The platform architect writes each one after the component builds. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Contract for** | `platform_execution_runtime_binding`, code `PERB`, the platform binding part |
| **Restates** | Capability (`3d`) |

## Identity

**Each artifact's identity takes the form `platform::PERB_<NAME>`.** `<NAME>` is the name of the
capability it binds, such as `STORE_RECORDS`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field.

| Field | Required | What it holds |
|---|---|---|
| `capability` | Yes | The platform transform or side effect it binds |
| `component` | Yes | The digest of the component that realizes the capability |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules within the declaration

**N1: a binding carries its capability's name.** `PERB_<NAME>` binds `PBCS_<NAME>` or `PBCT_<NAME>`. Construction refuses a name that does not mirror its reference.

## References

**`capability` is the reference field.** It must resolve exactly, to an admitted platform
transform or side effect. `provenance` is a trace field. Construction records it without resolving
it.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_PLATFORM_EXECUTION_RUNTIME_BINDING
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: platform_execution_runtime_binding
  identity_rules:
    namespace: platform
    pattern: PERB_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile
  fields:
    capability: {position: 1, required: true, holds: reference, to_kind: [platform_capability_transform, platform_capability_side_effect]}
    component:
      position: 2
      required: true
      holds: mapping
      fields:
        digest: {position: 1, required: true, holds: digest}
    provenance:
      position: 3
      required: true
      holds: mapping
      fields:
        seed: {position: 1, required: true, holds: identity}
        items: {position: 2, required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  conditions:
    - condition: declaration_value_misfits_contract
      over: block
      when: 'has(x.declaration.capability)'
      check: 'identity_name(x.envelope.identity) == identity_name(x.declaration.capability)'
      at: envelope.identity
      says: '"N1: " + x.envelope.identity + " binds capability " + x.declaration.capability + ", so its name ends in " + identity_name(x.declaration.capability)'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
