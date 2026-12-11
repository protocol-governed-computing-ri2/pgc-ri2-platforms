# PPKC_DOMAIN_EXECUTION_RUNTIME_BINDING — Kind contract: domain execution runtime binding

identity: `platform::PPKC_DOMAIN_EXECUTION_RUNTIME_BINDING`

This contract sets the full rules for every `domain_execution_runtime_binding` artifact: which
component realizes a domain capability, and which place on this platform serves it. It names a component
and a place, never an authority, and holds no business decision. It belongs to the domain's binding
part, which is not a lane. The machine generates each one from a domain's ledger and a passing
component check, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Contract for** | `domain_execution_runtime_binding`, code `DERB`, the domain binding part |
| **Restates** | Capability Standard (`3d`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `capability` | Yes | The transform or side effect it binds (C-2, C-3) |
| `component` | Yes | The digest of the component the binding runs |
| `check` | Yes | The component-check record that passed for that digest, by its digest. Provenance only: construction never reads evidence (AI-15, EV-4). The derivation measure proves the record passed and checked this capability's declaration (D20) |
| `place` | Yes | The place on this platform that serves the capability's declared effect (M-1). When the capability declares a store, the place names that store |
| `budget` | Yes | The fuel each run of the component may use. The machine sets it to the most fuel the component check measured, times the margin the platform's `BUDGET` declares (C10-2). The runtime gives each run exactly this fuel |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**N1: a binding carries its capability's name.** `DERB_<NAME>` binds `DBCS_<NAME>` or `DBCT_<NAME>`. Construction refuses a name that does not mirror its reference.

**B1: a binding's budget is the measured fuel times the platform's margin.** The build measures the
most fuel the component check uses, and the binding's budget is that measure times the margin. The
build then runs every run case under these budgets, and refuses the domain when a case runs out of
fuel. Construction refuses a budget below one unit of fuel.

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
    capability: {position: 1, required: true, holds: reference, to_kind: [domain_capability_transform, domain_capability_side_effect]}
    component:
      position: 2
      required: true
      holds: mapping
      fields:
        digest: {position: 1, required: true, holds: digest}
    check:
      position: 3
      required: true
      holds: mapping
      fields:
        record: {position: 1, required: true, holds: digest}
    place: {position: 4, required: true, holds: text}
    budget: {position: 5, required: true, holds: number}
    provenance:
      position: 6
      required: true
      holds: mapping
      fields:
        ledger: {position: 1, required: true, holds: identity}
        answers:
          position: 2
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            question: {position: 1, required: true, holds: word}
            digest: {position: 2, required: true, holds: digest}
  closed: true
  trace_fields: [provenance]
  conditions:
    - condition: declaration_value_misfits_contract
      over: block
      when: 'has(x.declaration.capability)'
      check: 'identity_name(x.envelope.identity) == identity_name(x.declaration.capability)'
      at: envelope.identity
      says: '"N1: " + x.envelope.identity + " binds capability " + x.declaration.capability + ", so its name ends in " + identity_name(x.declaration.capability)'
    - condition: declaration_value_misfits_contract
      over: block
      when: 'has(x.declaration.budget)'
      check: 'x.declaration.budget > 0'
      at: declaration.budget
      says: '"B1: " + x.envelope.identity + " gives its component a budget of " + string(x.declaration.budget) + " fuel, and a run needs at least one"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
