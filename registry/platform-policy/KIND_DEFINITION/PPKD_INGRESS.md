# PPKD_INGRESS — Kind definition: ingress

identity: `platform::PPKD_INGRESS`

This definition sets the full rules for every ingress: each way a run of the workflow starts, and how
the inputs of its intent are filled. The ingress says how the workflow reads each trigger. The workflow's
grant set says whether that trigger may start it. The machine generates each one from a domain's ledger,
and nobody edits it. Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Governed Interaction Boundary (`5a`) §6 and §8 |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `paths` | Yes | Each way a run of the workflow starts. A path holds its name and one trigger: a `command`, an `event`, a `deadline`, a `service` request or a `reply`. An ingress holds at most one command path |
| `paths[].path` | Yes | The path's name, a word unique within the ingress. The grant of the same name grants this path |
| `paths[].command.operation_identity` | Yes | The public name the boundary resolves (B-6). A workflow that no person and no role may start has no command path, and the egress alone keeps its public name |
| `paths[].command.normalization` | Yes | How each entry the caller sent becomes an input of the workflow's intent (P-3, O-1). An operation that takes no entries gives an empty list |
| `paths[].event.event` | Yes | The event whose announcement starts a run: one of the domain's own, or one another member publishes |
| `paths[].event.inputs` | Yes | How each input of the workflow's intent is filled: from `carried`, a record the event carries, from `field`, one of the fields it carries with that record, or from a fixed `value`. With `carried` alone, the input takes the record's identity |
| `paths[].event.when` | No | The join (`3g` §8.1): the path takes the event only when the record it names in `carried` stands in one of the lifecycle states `in` lists (O-6) |
| `paths[].reply.when` | No | The same for a reply: the path takes it only while the record its request is about stands in one of the states `in` lists (O-6) |
| `paths[].*.when.otherwise` | When the arrival can find the record in another state | The answer for each such state: `later_path`, when another path of this ingress starts the workflow later, or `no_longer_matters`; and the reason (O-6) |
| `paths[].deadline.record` | Yes | The record type whose records wait (O-7) |
| `paths[].deadline.state` | Yes | The lifecycle state a record waits in (O-7) |
| `paths[].deadline.after` | Yes | How many seconds a record may stay in that state before the platform raises a time event (O-7) |
| `paths[].deadline.inputs` | Yes | Each input of the intent, `from: record`, the identity of the record that waited (O-7) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**T1: each path has a name and a trigger of its own.** Construction refuses a path that holds no
trigger or more than one, a second command path, and two paths of one name. It also refuses two paths that take
the same event, request, reply or deadline. The listener gives each arrival to one path of a workflow, so the
second path would never hear it (IA-8). Two replies of one contract with different outcomes are different
triggers. The workflow definition also
holds each path to its intent: the path fills every required input, and names no input the intent lacks.

**T2: a path fills each input from one place.** An event path takes an input from a record the event
carries, from a field the event carries with that record, or from a fixed value. A service path takes an
input from a field of the request, or from a fixed value the serving domain chooses (D142).

**T4: an operation has a name of its own.** A command path offers its operation under a word such as
`shop.cancel_order`. The word is no artifact's identity, and no other ingress of the domain offers it. So
each name a caller gives leads to one workflow.

**W2: every arrival has an answer.** A path with a `when` leaves some states out. Construction works out
each state in which the event or the reply can find its record. Some path takes it there, or this path
says why it does not. A reply counts only for the latest request, so construction leaves out the states a
record reaches only after the domain asks again.

**A path may take another member's published event.** The domain's snapshot holds no other member's
artifact, so construction leaves the reference to the federation. The manifest lists the subscription,
and construction checks it against the publisher's sealed binding (laws F3 and F4). Such a path waits
on no state, because the record belongs to the other member.

**The grant set grants each path.** The ingress holds no authority. The workflow's grant set holds one
grant for each path, under the path's name.

**Time enters only through a deadline path.** The platform scheduler raises a time event when a
record has stayed in the declared state for the declared seconds. The workflow definition holds the
path to its record type (law D1), and the join on an event path to the record's lifecycle (law W1).

**N1: an ingress carries its workflow's name.** The workflow `DBWF_<NAME>` names its ingress `DBTI_<NAME>`, and the workflow definition refuses a name that does not mirror it.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_INGRESS
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: ingress, namespace: domain, pattern: DBTI_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    paths:
      position: 1
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        path: {position: 1, required: true, holds: word}
        command:
          position: 2
          required: false
          holds: mapping
          fields:
            operation_identity: {position: 1, required: true, holds: word}
            normalization:
              position: 2
              required: true
              holds: list
              of: mapping
              fields:
                input: {position: 1, required: true, holds: word}
                from: {position: 2, required: true, holds: text}
        event:
          position: 3
          required: false
          holds: mapping
          fields:
            event: {position: 1, required: true, holds: reference, to_kind: event, reached_by: any, crosses: true}
            inputs:
              position: 2
              required: true
              holds: list
              min_items: 1
              of: mapping
              fields:
                input: {position: 1, required: true, holds: word}
                carried: {position: 2, required: false, holds: word}
                field: {position: 3, required: false, holds: word}
                value: {position: 4, required: false, holds: text}
            when:
              position: 3
              required: false
              holds: mapping
              fields:
                carried: {position: 1, required: true, holds: word}
                in: {position: 2, required: true, holds: list, min_items: 1, of: word}
                otherwise:
                  position: 3
                  required: false
                  holds: list
                  min_items: 1
                  of: mapping
                  fields:
                    in: {position: 1, required: true, holds: list, min_items: 1, of: word}
                    answer: {position: 2, required: true, holds: one_of, values: [later_path, no_longer_matters]}
                    reason: {position: 3, required: true, holds: text}
        deadline:
          position: 4
          required: false
          holds: mapping
          fields:
            record: {position: 1, required: true, holds: reference, to_kind: record_type, reached_by: any}
            state: {position: 2, required: true, holds: word}
            after: {position: 3, required: true, holds: number}
            inputs:
              position: 4
              required: true
              holds: list
              min_items: 1
              of: mapping
              fields:
                input: {position: 1, required: true, holds: word}
                from: {position: 2, required: true, holds: fixed, value: record}
        service:
          position: 5
          required: false
          holds: mapping
          fields:
            contract: {position: 1, required: true, holds: reference, to_kind: service_contract, reached_by: exactly_one}
            inputs:
              position: 2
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
            contract: {position: 1, required: true, holds: reference, to_kind: service_contract, reached_by: any, crosses: true}
            outcome: {position: 2, required: true, holds: word}
            inputs:
              position: 3
              required: true
              holds: list
              min_items: 1
              of: mapping
              fields:
                input: {position: 1, required: true, holds: word}
                from: {position: 2, required: false, holds: fixed, value: about}
                field: {position: 3, required: false, holds: word}
            when:
              position: 4
              required: false
              holds: mapping
              fields:
                in: {position: 1, required: true, holds: list, min_items: 1, of: word}
                otherwise:
                  position: 2
                  required: false
                  holds: list
                  min_items: 1
                  of: mapping
                  fields:
                    in: {position: 1, required: true, holds: list, min_items: 1, of: word}
                    answer: {position: 2, required: true, holds: one_of, values: [later_path, no_longer_matters]}
                    reason: {position: 3, required: true, holds: text}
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
    - condition: path_fills_inputs
      over: block
      check: 'x.declaration.paths.all(p, size(["command", "event", "deadline", "service", "reply"].filter(k, get(p, k) != null)) == 1) && size(x.declaration.paths.filter(p, get(p, "command") != null)) <= 1 && size(duplicates(x.declaration.paths.map(p, get(p, "path")))) == 0'
      at: declaration.paths
      says: '"T1: " + x.envelope.identity + " holds a path that is not exactly one command, event, deadline, service or reply, a second command path, or two paths of one name"'
    - condition: path_fills_inputs
      over: block
      let:
        - name: takes
          value: 'x.declaration.paths.filter(p, get(p, "command") == null).map(p, join(["event.event", "service.contract", "reply.contract", "reply.outcome", "deadline.record", "deadline.state", "deadline.after"].map(k, string(get(p, k))), " "))'
      check: 'size(duplicates(takes)) == 0'
      at: declaration.paths
      says: '"T1: " + x.envelope.identity + " holds two paths that take the same event, request, reply or deadline, and only one of them would hear it"'
    - condition: path_fills_inputs
      over: block
      each: 'x.declaration.paths.filter(p, get(p, "event") != null)'
      check: 'as_list(get(it, "event.inputs")).all(i, (get(i, "carried") != null) != (get(i, "value") != null) && (get(i, "field") == null || get(i, "carried") != null)) && (get(it, "event.when") == null || get(it, "event.event") in admitted)'
      at: declaration.paths
      says: '"T2: " + x.envelope.identity + " fills an input of " + string(get(it, "path")) + " from neither or both a carried record and a fixed value, or waits on the state of another member record"'
    - condition: path_fills_inputs
      over: block
      each: 'x.declaration.paths.filter(p, get(p, "service") != null)'
      check: 'as_list(get(it, "service.inputs")).all(i, (get(i, "field") != null) != (get(i, "value") != null))'
      at: declaration.paths
      says: '"T2: " + x.envelope.identity + " takes an input from " + it.service.contract + " that names neither or both a field and a fixed value"'
    - condition: path_fills_inputs
      over: block
      each: 'x.declaration.paths.filter(p, get(p, "event.event") in admitted)'
      check: 'as_list(get(it, "event.inputs")).filter(i, get(i, "carried") != null).all(i, i.carried in keys(admitted[it.event.event].declaration.carries) && (get(i, "field") == null || i.field in as_list(get(admitted[it.event.event].declaration.carries[i.carried], "with"))))'
      at: declaration.paths
      says: '"T2: " + x.envelope.identity + " takes an input from " + it.event.event + " that the event does not carry"'
    - condition: one_operation_name
      over: block
      each: 'x.declaration.paths.filter(p, get(p, "command") != null)'
      check: '!matches(it.command.operation_identity, "::") && !artifacts("ingress").exists(i, i.envelope.identity != x.envelope.identity && as_list(get(i, "declaration.paths")).exists(p, get(p, "command.operation_identity") == it.command.operation_identity))'
      at: declaration.paths
      says: '"T4: " + x.envelope.identity + " offers the operation " + it.command.operation_identity + ", and an operation has a name of its own, which no artifact and no other ingress bears"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
