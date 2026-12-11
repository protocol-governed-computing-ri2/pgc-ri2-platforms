# PPKC_TRANSPORT_INGRESS — Kind contract: transport ingress

identity: `platform::PPKC_TRANSPORT_INGRESS`

This contract sets the full rules for every `transport_ingress` artifact: how a request enters the domain through the interaction boundary: the operation identity, who it admits, and how it normalizes what the caller sent. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Governed Interaction Boundary (`5a`) §6 and §8 |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `paths` | Yes | Each way a run of the workflow starts. A path holds one `command` or one `event`. An ingress holds at most one command path |
| `paths[].command.operation_identity` | Yes | The public name the boundary resolves (B-6) |
| `paths[].command.authorization` | Yes | The CEL condition over the actor and the request, the refusal note, and when it is checked. The condition names the actors it admits: a contract never refers to a participant (B-5). Its `account` names the object type and field that find the caller's account by the caller's identity, and `if_none` says whether a caller with no account is refused or admitted. Only an operation that creates the account admits one. When it names `on_record`, it also names the `account`. Each record the request names must belong to that account (B-5) |
| `paths[].command.normalization` | Yes | How each entry the caller sent becomes an input of the workflow's intent (P-3, O-1). An operation that takes no entries gives an empty list |
| `paths[].event.event` | Yes | The event whose announcement starts a run |
| `paths[].event.authorized_by` | Yes | The standing policy that authorizes the run: a domain constitution and the requirement of its row that authorizes this workflow on this event (O-6) |
| `paths[].event.inputs` | Yes | How each input of the workflow's intent comes from the event: `carried`, the record the event carries, and `field`, one of the fields the event carries with it. Without `field`, the input takes the record's identity |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**T1: each path is one command or one event.** Construction refuses a path that holds both or
neither, and a second command path. The workflow contract also holds each path to its intent: the
path fills every required input, and names no input the intent lacks.

**T2: an event path takes only what its event carries.** Each input comes from a record the event
carries, or from a field the event carries with that record.

**T3: an event path names its authority.** The event grants no authority. The path's
`authorized_by` names a row of its own domain's constitution, and the workflow contract checks that
the row authorizes this workflow's operation on this event.

**N1: an ingress carries its workflow's name.** The workflow `DBWF_<NAME>` names its ingress `DBTI_<NAME>`, and the workflow contract refuses a name that does not mirror it.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_TRANSPORT_INGRESS
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: transport_ingress
  identity_rules:
    namespace: domain
    pattern: DBTI_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    paths:
      position: 1
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        command:
          position: 1
          required: false
          holds: mapping
          fields:
            operation_identity: {position: 1, required: true, holds: word}
            authorization:
              position: 2
              required: true
              holds: mapping
              fields:
                when: {position: 1, required: true, holds: text}
                refuses_with: {position: 2, required: true, holds: text}
                checked: {position: 3, required: true, holds: fixed, value: before_the_entries}
                account:
                  position: 4
                  required: false
                  holds: mapping
                  fields:
                    object_type: {position: 1, required: true, holds: reference, to_kind: object_type}
                    field: {position: 2, required: true, holds: word}
                    if_none: {position: 3, required: true, holds: one_of, values: [refuse, admit]}
                on_record:
                  position: 5
                  required: false
                  holds: list
                  min_items: 1
                  of: mapping
                  fields:
                    input: {position: 1, required: true, holds: word}
                    object_type: {position: 2, required: true, holds: reference, to_kind: object_type}
            normalization:
              position: 3
              required: true
              holds: list
              of: mapping
              fields:
                input: {position: 1, required: true, holds: word}
                from: {position: 2, required: true, holds: text}
        event:
          position: 2
          required: false
          holds: mapping
          fields:
            event: {position: 1, required: true, holds: reference, to_kind: domain_event}
            authorized_by:
              position: 2
              required: true
              holds: mapping
              fields:
                constitution: {position: 1, required: true, holds: reference, to_kind: domain_constitution}
                requirement: {position: 2, required: true, holds: standard_requirement_id}
            inputs:
              position: 3
              required: true
              holds: list
              min_items: 1
              of: mapping
              fields:
                input: {position: 1, required: true, holds: word}
                carried: {position: 2, required: true, holds: word}
                field: {position: 3, required: false, holds: word}
    provenance:
      position: 2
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
      check: 'x.declaration.paths.all(p, (get(p, "command") != null) != (get(p, "event") != null)) && size(x.declaration.paths.filter(p, get(p, "command") != null)) <= 1'
      at: declaration.paths
      says: '"T1: " + x.envelope.identity + " holds a path that is neither one command nor one event, or a second command path"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'x.declaration.paths.filter(p, get(p, "event.event") in admitted)'
      check: 'as_list(get(it, "event.inputs")).all(i, i.carried in keys(admitted[it.event.event].declaration.carries) && (get(i, "field") == null || i.field in as_list(get(admitted[it.event.event].declaration.carries[i.carried], "with"))))'
      at: declaration.paths
      says: '"T2: " + x.envelope.identity + " takes an input from " + it.event.event + " that the event does not carry"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
