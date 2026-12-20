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
| `paths` | Yes | Each way a run of the workflow starts. A path holds one `command`, one `event` or one `deadline`. An ingress holds at most one command path |
| `paths[].command.operation_identity` | Yes | The public name the boundary resolves (B-6) |
| `paths[].command.authorization` | Yes | The CEL condition over the actor and the request, the refusal note, and when it is checked. The condition names the actors it admits: a contract never refers to a participant (B-5). Its `account` names the object type and field that find the caller's account by the caller's identity, and `if_none` says whether a caller with no account is refused or admitted. Only an operation that creates the account admits one. When it names `on_record`, it also names the `account`. Each record the request names must belong to that account (B-5) |
| `paths[].command.normalization` | Yes | How each entry the caller sent becomes an input of the workflow's intent (P-3, O-1). An operation that takes no entries gives an empty list |
| `paths[].event.event` | Yes | The event whose announcement starts a run |
| `paths[].event.authorized_by` | Yes | The standing policy that authorizes the run: a domain constitution and the requirement of its row that authorizes this workflow on this event (O-6) |
| `paths[].event.inputs` | Yes | How each input of the workflow's intent comes from the event: `carried`, the record the event carries, and `field`, one of the fields the event carries with it. Without `field`, the input takes the record's identity |
| `paths[].event.when` | No | The join (design 3d §3.3): the path takes the event only when the record it names in `carried` stands in one of the lifecycle states `in` lists (O-6) |
| `paths[].deadline.record` | Yes | The object type whose records wait (O-7) |
| `paths[].deadline.state` | Yes | The lifecycle state a record waits in (O-7) |
| `paths[].deadline.after` | Yes | How many seconds a record may stay in that state before the platform raises a time event (O-7) |
| `paths[].deadline.authorized_by` | Yes | The standing policy that authorizes the run, as on an event path (O-7) |
| `paths[].deadline.inputs` | Yes | Each input of the intent, `from: record`, the identity of the record that waited (O-7) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**T1: each path is one command, event, deadline, member event, service or reply.** Construction refuses a
path that holds none or more than one, and a second command path. The workflow contract also holds each path to its intent: the
path fills every required input, and names no input the intent lacks.

**T2: an event path takes only what its event carries.** Each input comes from a record the event
carries, or from a field the event carries with that record.

**A member event path takes another member's published event.** It names the member in `from` and
the event by its word in `event`. Each input comes from a record the event carries, from a field it
carries with that record, or from a fixed `value`. Construction admits the path without resolving
the event, since the domain's snapshot holds no other member's artifact. The federation's manifest
checks it against the publisher's sealed binding (laws S1 and S2).

**A service path takes another member's request.** Each input comes from a field the request takes,
or from a fixed `value` the serving domain chooses (D142).

**T3: an event path names its authority.** The event grants no authority. The path's
`authorized_by` names a row of its own domain's constitution, and the workflow contract checks that
the row authorizes this workflow's operation on this event.

**Time enters only through a deadline path.** The platform scheduler raises a time event when a
record has stayed in the declared state for the declared seconds. The workflow contract holds the
path to its record type (law D1), and the join on an event path to the record's lifecycle (law W1).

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
            when:
              position: 4
              required: false
              holds: mapping
              fields:
                carried: {position: 1, required: true, holds: word}
                in: {position: 2, required: true, holds: list, min_items: 1, of: word}
        deadline:
          position: 3
          required: false
          holds: mapping
          fields:
            record: {position: 1, required: true, holds: reference, to_kind: object_type}
            state: {position: 2, required: true, holds: word}
            after: {position: 3, required: true, holds: number}
            authorized_by:
              position: 4
              required: true
              holds: mapping
              fields:
                constitution: {position: 1, required: true, holds: reference, to_kind: domain_constitution}
                requirement: {position: 2, required: true, holds: standard_requirement_id}
            inputs:
              position: 5
              required: true
              holds: list
              min_items: 1
              of: mapping
              fields:
                input: {position: 1, required: true, holds: word}
                from: {position: 2, required: true, holds: fixed, value: record}
        member_event:
          position: 4
          required: false
          holds: mapping
          fields:
            from: {position: 1, required: true, holds: word}
            event: {position: 2, required: true, holds: word}
            authorized_by:
              position: 3
              required: true
              holds: mapping
              fields:
                constitution: {position: 1, required: true, holds: reference, to_kind: domain_constitution}
                requirement: {position: 2, required: true, holds: standard_requirement_id}
            inputs:
              position: 4
              required: true
              holds: list
              min_items: 1
              of: mapping
              fields:
                input: {position: 1, required: true, holds: word}
                carried: {position: 2, required: false, holds: word}
                field: {position: 3, required: false, holds: word}
                value: {position: 4, required: false, holds: text}
        service:
          position: 5
          required: false
          holds: mapping
          fields:
            contract: {position: 1, required: true, holds: reference, to_kind: service_contract}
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
              of: mapping
              fields:
                input: {position: 1, required: true, holds: word}
                field: {position: 2, required: false, holds: word}
                value: {position: 3, required: false, holds: text}
        reply:
          position: 6
          required: false
          holds: mapping
          fields:
            contract: {position: 1, required: true, holds: identity}
            outcome: {position: 2, required: true, holds: word}
            authorized_by:
              position: 3
              required: true
              holds: mapping
              fields:
                constitution: {position: 1, required: true, holds: reference, to_kind: domain_constitution}
                requirement: {position: 2, required: true, holds: standard_requirement_id}
            inputs:
              position: 4
              required: true
              holds: list
              min_items: 1
              of: mapping
              fields:
                input: {position: 1, required: true, holds: word}
                from: {position: 2, required: false, holds: fixed, value: about}
                field: {position: 3, required: false, holds: word}
            when:
              position: 5
              required: false
              holds: mapping
              fields:
                in: {position: 1, required: true, holds: list, min_items: 1, of: word}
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
      check: 'x.declaration.paths.all(p, size(["command", "event", "deadline", "member_event", "service", "reply"].filter(k, get(p, k) != null)) == 1) && size(x.declaration.paths.filter(p, get(p, "command") != null)) <= 1'
      at: declaration.paths
      says: '"T1: " + x.envelope.identity + " holds a path that is not exactly one command, event, deadline, member event, service or reply, or a second command path"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'x.declaration.paths.filter(p, get(p, "member_event") != null)'
      check: 'as_list(get(it, "member_event.inputs")).all(i, (get(i, "carried") != null) != (get(i, "value") != null) && (get(i, "field") == null || get(i, "carried") != null))'
      at: declaration.paths
      says: '"T2: " + x.envelope.identity + " takes an input from " + it.member_event.from + " that names neither or both a carried record and a fixed value"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'x.declaration.paths.filter(p, get(p, "service") != null)'
      check: 'as_list(get(it, "service.inputs")).all(i, (get(i, "field") != null) != (get(i, "value") != null))'
      at: declaration.paths
      says: '"T2: " + x.envelope.identity + " takes an input from " + it.service.contract + " that names neither or both a field and a fixed value"'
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
