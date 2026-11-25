# PPKC_INTENT_V0 — Kind contract: intent

identity: `platform::PPKC_INTENT_V0`

This contract sets the full rules for every `intent` artifact: what a caller may ask the domain for, and the typed inputs it must supply. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `intent`, code `DBIN`, lane domain behavior |
| **Restates** | Execution Model (`3a`) |

## Identity

**Each artifact's identity takes the form `<domain>::DBIN_<NAME>_V<version>`.** `<domain>` is
the domain's own namespace, such as `collatz_conjecture`. `<NAME>` comes from the ledger, in capitals.
The number after `_V` equals the `version` in the envelope.

## Governance

**Each artifact names what governs it:** the domain profile that judges it. It may never write `governed_by: genesis`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `operation` | Yes | The operation's name, as a word (O-1) |
| `inputs` | Yes | Each input, defined in the field language (O-1) |
| `affects` | No | Each object type or link type the operation changes. An object type names its state change by `from` and `to`. A link type says in `link` whether the operation `adds` or `ends` it. The runtime grants a run exactly these changes. The whole set commits as one atomic change (O-1) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## References

**`provenance` is a trace field.** Construction records it without resolving it. Every other reference resolves to an admitted artifact of the kind its field names.

## Versions

**A change to any declaration field makes a new version.** Rewording the prose keeps the same
version.

## Projection

This kind has no projection of its own. Each artifact appears in the snapshot's kind index and
identity index.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_INTENT_V0
  version: 0
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: intent
  identity_rules:
    namespace: domain
    pattern: DBIN_<NAME>_V<version>
    name_characters: capitals_digits_underscores
    version_suffix_matches_envelope: true
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    operation: {required: true, holds: word}
    inputs: {required: true, holds: field_definitions}
    affects:
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        target: {required: true, holds: reference, to_kind: [object_type, link_type]}
        change: {required: true, holds: text}
        from: {required: false, holds: word}
        to: {required: false, holds: word}
        link: {required: false, holds: one_of, values: [adds, ends]}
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
  versions:
    new_version_when: [any_declaration_field]
    same_version_when: [prose]
  projection: none
  conditions:
    - condition: declaration_value_misfits_contract
      over: block
      each: 'as_list(get(x, "declaration.affects")).filter(a, a.target in admitted && admitted[a.target].envelope.kind == "link_type")'
      check: '!has(it.from) && !has(it.to) && has(it.link)'
      at: declaration.affects
      says: '"K2: " + it.target + " is a link, so it has no state, and says whether the operation adds or ends it"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'as_list(get(x, "declaration.affects")).filter(a, a.target in admitted && admitted[a.target].envelope.kind == "object_type")'
      check: '!has(it.link)'
      at: declaration.affects
      says: '"K2: " + it.target + " is an object type, so it changes by a transition, not as a link"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'as_list(get(x, "declaration.affects")).filter(a, a.target in admitted && admitted[a.target].envelope.kind == "object_type" && (has(a.from) || has(a.to)))'
      check: 'admitted[it.target].declaration.lifecycle.transitions.exists(t, get(t, "from") == get(it, "from") && t.to == get(it, "to") && t.by == x.declaration.operation)'
      at: declaration.affects
      says: '"K2: " + it.target + " declares no transition from " + string(get(it, "from")) + " to " + string(get(it, "to")) + " by " + x.declaration.operation'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'flatten(artifacts("object_type").filter(o, o.envelope.governance.governed_by.exists(g, g in x.envelope.governance.governed_by)).map(o, o.declaration.lifecycle.transitions.filter(t, t.by == x.declaration.operation).map(t, {"target": o.envelope.identity, "from": get(t, "from"), "to": t.to})))'
      check: 'as_list(get(x, "declaration.affects")).exists(a, a.target == it.target && get(a, "from") == it.from && get(a, "to") == it.to)'
      at: declaration.affects
      says: '"K2: the transition by " + x.declaration.operation + " to " + it.to + " on " + it.target + " is missing from affects"'
```
