# PPKC_DOMAIN_SECURITY_BINDING — Kind contract: domain security binding

identity: `platform::PPKC_DOMAIN_SECURITY_BINDING`

This contract sets the full rules for every `domain_security_binding` artifact: the grants that let
one atomic workflow start. Each grant names one way the workflow may start, and the authority
behind it. The binding belongs to the domain's binding part, which is not a lane, and stands outside
the workflow's membership. The machine generates each one from a domain's ledger, and nobody edits
it. Construction checks every such artifact against this contract, and refuses anything the
contract does not allow.

| | |
|---|---|
| **Contract for** | `domain_security_binding`, code `DESB`, the domain binding part |
| **Restates** | Governed Interaction Boundary (`5a`) §6 and §8 |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `workflow` | Yes | The workflow it grants (O-1) |
| `grants` | Yes | One grant per way the workflow may start. A grant holds one trigger |
| `grants[].grant` | Yes | The grant's name. A refusal names the grant as `<binding>#<grant>` |
| `grants[].command` | No | A caller's command. `actors` names each actor it admits by the word its actor declares, since a binding never refers to a participant (B-5). `authorization` holds the CEL condition over the actor and the request, the refusal note, and when it is checked. Its `account` names the object type and field that find the caller's account by the caller's identity, and `if_none` says whether a caller with no account is refused or admitted. When it names `on_record`, it also names the `account`. Each record the request names must belong to that account (B-5) |
| `grants[].event` | No | An event the domain announces, by its identity (O-6) |
| `grants[].member_event` | No | Another member's event: the member in `from`, and the event by its word (O-6) |
| `grants[].service` | No | A request under the domain's own service contract, with the member that asks in `from` (O-6) |
| `grants[].reply` | No | A reply under another member's contract, with its `outcome` (O-6) |
| `grants[].deadline` | No | A deadline: the record type and the state a record waits in (O-7) |
| `grants[].refuses_when` | No | A condition over the event, in the domain's constitution, that each delivery must meet (O-6) |
| `grants[].reason` | Yes | Why the owner grants it (B-5, O-6, O-7) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**N1: a security binding carries its workflow's name.** `DESB_<NAME>` grants `DBWF_<NAME>`.

**U1: each grant holds exactly one trigger, under a name of its own.** A binding holds at most one
command grant.

**T3: each path of the workflow's ingress has a grant, and each grant matches a path.** Construction refuses a path that no grant
matches. A command grant matches the command path. An event grant matches the path of the same
event, a member event grant the same member and event, a service grant the same contract, a reply
grant the same contract and outcome, and a deadline grant the same record type and state.

Construction also refuses a grant for a trigger the ingress does not take. A grant therefore stays inside every limit the ingress and the workflow contract set on that
path: an event the domain announces, a deadline on a record the workflow changes, in a state of that
record's lifecycle.

**U2: a command grant names only actors its domain declares.** Each word names the actor
`<domain>::DBAC_<WORD>`.

**U3: a grant's condition is its own domain's.** The constitution `refuses_when` names belongs to the
domain, and states the condition over an event for the workflow's operation.

**A trigger with no grant starts nothing.** The runtime admits a run only through a grant, and the
execution record names the grant that admitted or refused it.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_DOMAIN_SECURITY_BINDING
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: domain_security_binding
  identity_rules:
    namespace: domain
    pattern: DESB_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    workflow: {position: 1, required: true, holds: reference, to_kind: workflow}
    grants:
      position: 2
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        grant: {position: 1, required: true, holds: word}
        command:
          position: 2
          required: false
          holds: mapping
          fields:
            actors: {position: 1, required: true, holds: list, min_items: 1, of: word}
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
        event:
          position: 3
          required: false
          holds: mapping
          fields:
            event: {position: 1, required: true, holds: reference, to_kind: domain_event}
        member_event:
          position: 4
          required: false
          holds: mapping
          fields:
            from: {position: 1, required: true, holds: word}
            event: {position: 2, required: true, holds: word}
        service:
          position: 5
          required: false
          holds: mapping
          fields:
            contract: {position: 1, required: true, holds: reference, to_kind: service_contract}
            from: {position: 2, required: true, holds: word}
        reply:
          position: 6
          required: false
          holds: mapping
          fields:
            contract: {position: 1, required: true, holds: identity}
            outcome: {position: 2, required: true, holds: word}
        deadline:
          position: 7
          required: false
          holds: mapping
          fields:
            record: {position: 1, required: true, holds: reference, to_kind: object_type}
            state: {position: 2, required: true, holds: word}
        refuses_when:
          position: 8
          required: false
          holds: mapping
          fields:
            constitution: {position: 1, required: true, holds: reference, to_kind: domain_constitution}
            condition: {position: 2, required: true, holds: word}
        reason: {position: 9, required: true, holds: text}
    provenance:
      position: 3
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
      when: 'has(x.declaration.workflow)'
      check: 'identity_name(x.envelope.identity) == identity_name(x.declaration.workflow)'
      at: envelope.identity
      says: '"N1: " + x.envelope.identity + " grants workflow " + x.declaration.workflow + ", so its name ends in " + identity_name(x.declaration.workflow)'
    - condition: declaration_value_misfits_contract
      over: block
      check: 'as_list(x.declaration.grants).all(g, size(["command", "event", "member_event", "service", "reply", "deadline"].filter(k, get(g, k) != null)) == 1) && size(as_list(x.declaration.grants).filter(g, get(g, "command") != null)) <= 1 && size(duplicates(as_list(x.declaration.grants).map(g, g.grant))) == 0'
      at: declaration.grants
      says: '"U1: " + x.envelope.identity + " holds a grant that is not exactly one trigger, a second command grant, or two grants of one name"'
    - condition: declaration_value_misfits_contract
      over: block
      each: '(get(x, "declaration.workflow") in admitted && get(admitted[x.declaration.workflow], "declaration.ingress") in admitted ? as_list(get(admitted[admitted[x.declaration.workflow].declaration.ingress], "declaration.paths")) : [])'
      check: 'as_list(x.declaration.grants).exists(g, ((get(it, "command") != null && get(g, "command") != null) || (get(it, "event") != null && get(g, "event.event") == get(it, "event.event")) || (get(it, "member_event") != null && get(g, "member_event.from") == get(it, "member_event.from") && get(g, "member_event.event") == get(it, "member_event.event")) || (get(it, "service") != null && get(g, "service.contract") == get(it, "service.contract")) || (get(it, "reply") != null && get(g, "reply.contract") == get(it, "reply.contract") && get(g, "reply.outcome") == get(it, "reply.outcome")) || (get(it, "deadline") != null && get(g, "deadline.record") == get(it, "deadline.record") && get(g, "deadline.state") == get(it, "deadline.state"))))'
      at: declaration.grants
      says: '"T3: " + x.envelope.identity + " gives no grant to a path of the ingress of " + x.declaration.workflow'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'as_list(x.declaration.grants)'
      check: '(get(x, "declaration.workflow") in admitted && get(admitted[x.declaration.workflow], "declaration.ingress") in admitted ? as_list(get(admitted[admitted[x.declaration.workflow].declaration.ingress], "declaration.paths")) : []).exists(p, ((get(p, "command") != null && get(it, "command") != null) || (get(p, "event") != null && get(it, "event.event") == get(p, "event.event")) || (get(p, "member_event") != null && get(it, "member_event.from") == get(p, "member_event.from") && get(it, "member_event.event") == get(p, "member_event.event")) || (get(p, "service") != null && get(it, "service.contract") == get(p, "service.contract")) || (get(p, "reply") != null && get(it, "reply.contract") == get(p, "reply.contract") && get(it, "reply.outcome") == get(p, "reply.outcome")) || (get(p, "deadline") != null && get(it, "deadline.record") == get(p, "deadline.record") && get(it, "deadline.state") == get(p, "deadline.state"))))'
      at: declaration.grants
      says: '"T3: " + x.envelope.identity + "#" + it.grant + " grants a trigger the ingress of " + x.declaration.workflow + " does not take"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'as_list(x.declaration.grants).filter(g, get(g, "command") != null)'
      check: 'as_list(get(it, "command.actors")).all(a, (identity_namespace(x.envelope.identity) + "::DBAC_" + upper(a)) in admitted && admitted[identity_namespace(x.envelope.identity) + "::DBAC_" + upper(a)].envelope.kind == "actor")'
      at: declaration.grants
      says: '"U2: " + x.envelope.identity + "#" + it.grant + " admits an actor its domain does not declare"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'as_list(x.declaration.grants).filter(g, get(g, "refuses_when") != null)'
      check: 'identity_namespace(it.refuses_when.constitution) == identity_namespace(x.envelope.identity) && it.refuses_when.constitution in admitted && get(x, "declaration.workflow") in admitted && as_list(get(admitted[it.refuses_when.constitution], "declaration.conditions")).exists(c, c.condition == it.refuses_when.condition && c.over == "event" && c.operation == get(admitted[x.declaration.workflow], "declaration.intent.operation"))'
      at: declaration.grants
      says: '"U3: " + x.envelope.identity + "#" + it.grant + " names a condition its own constitution does not state over the event for its operation"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
