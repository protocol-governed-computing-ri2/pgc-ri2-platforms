# PPKC_DOMAIN_CAPABILITY_SIDE_EFFECT — Kind contract: domain capability side effect

identity: `platform::PPKC_DOMAIN_CAPABILITY_SIDE_EFFECT`

This contract sets the full rules for every `domain_capability_side_effect` artifact: an effect the domain has on its own state or on the outside world. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `domain_capability_side_effect`, code `DBCS`, lane domain behavior |
| **Restates** | Capability Standard (`3d`) and Domain Profiles (`6c`) §6 |

## Identity

**Each artifact's identity takes the form `<domain>::DBCS_<NAME>`.** `<domain>` is the domain's own
namespace, such as `collatz_conjecture`. `<NAME>` comes from the ledger, in capitals.

## Governance

**Each artifact names what governs it:** the domain profile that judges it. It may never write `governed_by: genesis`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `realizes` | Yes | The capability contract it realizes (C-3). An operational artifact names the contract, never the reverse |
| `inputs` | Yes | Each input (C-1, C-3) |
| `outcomes` | Yes | Its closed set of outcomes (C-3) |
| `effect` | Yes | The store it reads or writes (C-1); or the external effect: whether it observes or mutates, the outside system it `reaches`, and its `mode` or what it `asks`, a request that a door it imports declares (C-3, C-6); or `reads: domain_secret`, for a computation that hashes values with the domain's secret through the platform's keyed-hash door (C-2) |
| `determinism` | Yes | `deterministic`, or what it captures: `clock`, `random`, or `outside` for what an outside system answers |
| `idempotent` | Yes | Whether a repeated call changes nothing more (C-3) |
| `imports` | Yes | The host imports its contract names. May be empty |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**A copied side effect inherits no authority.** It names no component: the domain execution runtime binding (`DERB`) does.

**A side effect that reads the domain's secret imports exactly `keyed_hash`, and is deterministic.**
It works out values with the domain's secret, which only the platform's keyed-hash door holds, so a
replay with the same secret gives the same values. A side effect that imports `keyed_hash` declares
that it reads the domain's secret.

**N1: a side effect carries the name of the contract it realizes.** `DBCS_<NAME>` realizes `DBCC_<NAME>`. Construction refuses a name that does not mirror its reference.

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
  identity: platform::PPKC_DOMAIN_CAPABILITY_SIDE_EFFECT
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: domain_capability_side_effect
  identity_rules:
    namespace: domain
    pattern: DBCS_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    realizes: {required: true, holds: reference, to_kind: capability_contract}
    inputs: {required: true, holds: field_definitions}
    outcomes:
      required: true
      holds: list
      min_items: 1
      unique: outcome
      of: mapping
      fields:
        outcome: {required: true, holds: word}
        failure: {required: true, holds: yes_no}
        outputs: {required: true, holds: field_definitions}
    effect:
      required: true
      holds: either
      options:
        - holds: mapping
          fields:
            store: {required: true, holds: word}
            access: {required: true, holds: one_of, values: [read, write, read_and_write]}
        - holds: mapping
          fields:
            external: {required: true, holds: one_of, values: [observing, mutating]}
            reaches: {required: true, holds: one_of, values: [local_place, mail_server]}
            mode: {required: false, holds: one_of, values: [append_only, replace]}
            asks: {required: false, holds: word}
            removed_by: {required: false, holds: text}
        - holds: mapping
          fields:
            reads: {required: true, holds: one_of, values: [domain_secret]}
    determinism:
      required: true
      holds: either
      options:
        - {holds: fixed, value: deterministic}
        - holds: mapping
          fields:
            captures: {required: true, holds: list, min_items: 1, of: one_of, values: [clock, random, outside]}
    idempotent: {required: true, holds: yes_no}
    imports: {required: true, holds: list, of: word}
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
      each: 'get(x, "declaration.effect.asks") == null ? [] : [get(x, "declaration.effect.asks")]'
      check: 'artifacts("platform_capability_side_effect").exists(d, d.declaration.serves in as_list(get(x, "declaration.imports")) && as_list(get(d, "declaration.asks")).exists(a, a.ask == it))'
      at: declaration.effect.asks
      says: '"asks " + it + ", which no door the side effect imports answers"'
    - condition: declaration_value_misfits_contract
      over: block
      when: 'get(x, "declaration.effect.reads") != null'
      check: 'size(as_list(get(x, "declaration.imports"))) == 1 && "keyed_hash" in as_list(get(x, "declaration.imports")) && get(x, "declaration.determinism") == "deterministic"'
      at: declaration.effect.reads
      says: '"reads the domain secret, so it imports exactly keyed_hash and is deterministic"'
    - condition: declaration_value_misfits_contract
      over: block
      when: '"keyed_hash" in as_list(get(x, "declaration.imports"))'
      check: 'get(x, "declaration.effect.reads") == "domain_secret"'
      at: declaration.imports
      says: '"imports keyed_hash, so its effect reads domain_secret"'
    - condition: declaration_value_misfits_contract
      over: block
      when: 'has(x.declaration.realizes)'
      check: 'identity_name(x.envelope.identity) == identity_name(x.declaration.realizes)'
      at: envelope.identity
      says: '"N1: " + x.envelope.identity + " realizes contract " + x.declaration.realizes + ", so its name ends in " + identity_name(x.declaration.realizes)'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
