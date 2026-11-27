# PPKC_WORKFLOW — Kind contract: workflow

identity: `platform::PPKC_WORKFLOW`

This contract sets the full rules for every `workflow` artifact: the order of capability contracts an operation runs, and where each outcome goes. A workflow never loops. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `workflow`, code `DBWF`, lane domain behavior |
| **Restates** | Execution Model (`3a`) |

## Identity

**Each artifact's identity takes the form `<domain>::DBWF_<NAME>`.** `<domain>` is the domain's own
namespace, such as `collatz_conjecture`. `<NAME>` comes from the ledger, in capitals.

## Governance

**Each artifact names what governs it:** the domain profile that judges it. It may never write `governed_by: genesis`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `intent` | Yes | The intent it serves (O-1) |
| `outcomes` | Yes | The workflow's own outcomes (O-1) |
| `steps` | Yes | Each capability contract, its inputs, and for each of its outcomes, the next contract or the workflow outcome it ends with (O-1). Each input names where its value comes from: `request` and a field of the intent, or an earlier step's contract and one of its outputs (EX-7, D24) |
| `announces` | No | Each event the workflow announces when its run changes a record of every state the event carries (O-4) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**A workflow never loops.** Each step's `next` names a later step or ends the workflow, so a checker finds every reachable outcome.

**Each step's inputs come from declared references (EX-7).** A step declares every required input of its contract. An input from `request` names a field of the workflow's intent. An input from a contract names a step whose outcome routes to this one, and an output that each such outcome gives. The value holds what the input holds. Construction refuses any other input under `step_input_unresolved` (`platform::PPCN_EXECUTION_MODEL#EX-7`).

**N1: a workflow carries its intent's name.** `DBWF_<NAME>` runs `DBIN_<NAME>`, and the check contract it steps through first is `DBCC_CHECK_<NAME>`. A reader finds every artifact of an operation from the workflow's name, and construction refuses a name that does not mirror its reference.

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
  identity: platform::PPKC_WORKFLOW
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: workflow
  identity_rules:
    namespace: domain
    pattern: DBWF_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    intent: {required: true, holds: reference, to_kind: intent}
    outcomes: {required: true, holds: list, min_items: 1, of: word}
    steps:
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        contract: {required: true, holds: reference, to_kind: capability_contract}
        inputs:
          required: true
          holds: list
          of: mapping
          fields:
            input: {required: true, holds: word}
            from:
              required: true
              holds: either
              options:
                - {holds: fixed, value: request}
                - {holds: reference, to_kind: capability_contract}
            field: {required: true, holds: word}
        on:
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            outcome: {required: true, holds: word}
            next:
              required: true
              holds: either
              options:
                - {holds: reference, to_kind: capability_contract}
                - holds: mapping
                  fields:
                    end: {required: true, holds: word}
    announces: {required: false, holds: list, of: reference, to_kind: domain_event}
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
      when: 'has(x.declaration.intent)'
      check: 'identity_name(x.envelope.identity) == identity_name(x.declaration.intent)'
      at: envelope.identity
      says: '"N1: " + x.envelope.identity + " names intent " + x.declaration.intent + ", so its name ends in " + identity_name(x.declaration.intent)'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'get(x, "declaration.steps") == null ? [] : x.declaration.steps.map(s, s.contract).filter(c, identity_name(c).matches("^CHECK_"))'
      check: 'identity_name(it) == "CHECK_" + identity_name(x.envelope.identity)'
      at: declaration.steps
      says: '"N1: " + x.envelope.identity + " checks its request with " + it + ", and a check contract carries its workflow name, CHECK_" + identity_name(x.envelope.identity)'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
