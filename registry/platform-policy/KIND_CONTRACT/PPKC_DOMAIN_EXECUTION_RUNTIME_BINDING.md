# PPKC_DOMAIN_EXECUTION_RUNTIME_BINDING — Kind contract: domain execution runtime binding

identity: `platform::PPKC_DOMAIN_EXECUTION_RUNTIME_BINDING`

This contract sets the full rules for every `domain_execution_runtime_binding` artifact: which
module realizes a domain capability, and which place on this platform serves it. It names a module
and a place, never an authority, and holds no business decision. It belongs to the domain's binding
part, which is not a lane. The machine generates each one from a domain's ledger and a passing
component check, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `domain_execution_runtime_binding`, code `DERB`, the domain binding part |
| **Restates** | Capability Standard (`3d`) |

## Identity

**Each artifact's identity takes the form `<domain>::DERB_<NAME>`.** `<domain>` is the domain's own
namespace, such as `collatz_conjecture`. `<NAME>` comes from the ledger, in capitals.

## Governance

**Each artifact names what governs it:** the domain profile that judges it. It may never write `governed_by: genesis`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `capability` | Yes | The transform or side effect it binds (C-2, C-3) |
| `component` | Yes | The digest of the WebAssembly module the binding runs |
| `check` | Yes | The component-check record that passed for that digest, by its digest. Provenance only: construction never reads evidence (AI-15, EV-4). The derivation measure proves the record passed and checked this capability's declaration (D20) |
| `place` | Yes | The place on this platform that serves the capability's declared effect (M-1). When the capability declares a store, the place names that store |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**N1: a binding carries its capability's name.** `DERB_<NAME>` binds `DBCS_<NAME>` or `DBCT_<NAME>`. Construction refuses a name that does not mirror its reference.

## References

**`provenance` is a trace field.** Construction records it without resolving it. Every other reference resolves to an admitted artifact of the kind its field names.

## Changes

**A change to any declaration field changes the artifact's meaning.** The artifact keeps its
identity, and the change arrives in a new snapshot. Rewording the prose changes no meaning.

## Projection

This kind has no projection of its own. Each artifact appears in the snapshot's kind index and
identity index.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_DOMAIN_EXECUTION_RUNTIME_BINDING
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: domain_execution_runtime_binding
  identity_rules:
    namespace: domain
    pattern: DERB_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    capability: {required: true, holds: reference, to_kind: [domain_capability_transform, domain_capability_side_effect]}
    component:
      required: true
      holds: mapping
      fields:
        digest: {required: true, holds: digest}
    check:
      required: true
      holds: mapping
      fields:
        record: {required: true, holds: digest}
    place: {required: true, holds: text}
    provenance:
      required: true
      holds: mapping
      fields:
        ledger: {required: true, holds: identity}
        answers:
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            question: {required: true, holds: word}
            digest: {required: true, holds: digest}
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
