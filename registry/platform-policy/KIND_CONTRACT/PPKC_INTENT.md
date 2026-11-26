# PPKC_INTENT — Kind contract: intent

identity: `platform::PPKC_INTENT`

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

**Each artifact's identity takes the form `<domain>::DBIN_<NAME>`.** `<domain>` is the domain's own
namespace, such as `collatz_conjecture`. `<NAME>` comes from the ledger, in capitals.

## Governance

**Each artifact names what governs it:** the domain profile that judges it. It may never write `governed_by: genesis`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `operation` | Yes | The operation's name, as a word (O-1) |
| `inputs` | Yes | Each input, defined in the field language. An optional input states `when_empty`, the value a run takes when the entry is empty (O-1) |
| `affects` | No | Each object type or link type the operation changes. An object type names its state change by `from` and `to`. A link type says in `link` whether the operation `adds` or `ends` it. The runtime grants a run exactly these changes. The whole set commits as one atomic change (O-1) |
| `works_out` | No | The computation the operation runs before it changes anything: `from`, the inputs it reads, and `gives`, the fields it works out (O-1, C-2) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

- **K1: an intent that changes something takes only what it changes.** Each input is a field of an
  object type it affects, or names one of those records. For a link, the records are its two ends.
  An input the operation's computation reads counts too, when everything the computation gives is
  a field of an object type the intent affects.
- **K2: every state change is a declared transition.** Each object type it affects changes along a
  transition its lifecycle declares for this operation, and the intent lists every such transition.
  A link says whether the operation adds or ends it.
- **K4: an optional input states its value when empty.** The runtime fills an empty entry with it.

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
  identity: platform::PPKC_INTENT
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: intent
  identity_rules:
    namespace: domain
    pattern: DBIN_<NAME>
    name_characters: capitals_digits_underscores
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
    works_out:
      required: false
      holds: mapping
      fields:
        from: {required: true, holds: list, min_items: 1, of: word}
        gives: {required: true, holds: list, min_items: 1, of: word}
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
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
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
    - condition: declaration_value_misfits_contract
      over: block
      let:
        - name: targets
          value: 'as_list(get(x, "declaration.affects")).map(a, a.target).filter(t, t in admitted)'
        - name: objects
          value: 'flatten(targets.map(t, admitted[t].envelope.kind == "link_type" ? [admitted[t].declaration.from, admitted[t].declaration.to] : [t])).filter(o, o in admitted)'
        - name: allowed
          value: 'flatten(objects.map(o, [admitted[o].declaration.object] + admitted[o].declaration.fields.map(f, f.name)))'
      each: 'size(targets) == 0 ? [] : keys(x.declaration.inputs)'
      check: 'it in allowed || it in as_list(get(x, "declaration.works_out.from"))'
      at: declaration.inputs
      says: '"K1: input " + it + " is neither a field of what " + x.declaration.operation + " affects nor one of those records"'
    - condition: declaration_value_misfits_contract
      over: block
      let:
        - name: targets
          value: 'as_list(get(x, "declaration.affects")).map(a, a.target).filter(t, t in admitted)'
        - name: objects
          value: 'flatten(targets.map(t, admitted[t].envelope.kind == "link_type" ? [admitted[t].declaration.from, admitted[t].declaration.to] : [t])).filter(o, o in admitted)'
        - name: allowed
          value: 'flatten(objects.map(o, admitted[o].declaration.fields.map(f, f.name)))'
      each: 'as_list(get(x, "declaration.works_out.gives"))'
      check: 'it in allowed'
      at: declaration.works_out
      says: '"K1: the computation of " + x.declaration.operation + " gives " + it + ", which is no field of what it affects"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'keys(x.declaration.inputs).filter(k, get(x.declaration.inputs[k], "required") == false)'
      check: 'get(x.declaration.inputs[it], "when_empty") != null'
      at: declaration.inputs
      says: '"K4: optional input " + it + " states no when_empty value"'
```
