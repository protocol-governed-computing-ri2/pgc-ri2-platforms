# PPKD_ATOMIC_WORKFLOW — Kind definition: atomic workflow

identity: `platform::PPKD_ATOMIC_WORKFLOW`

This definition sets the full rules for every atomic workflow: one business decision of a domain. Its
intent says what a caller may ask for, what the workflow takes, and what it reads and changes. Its
steps say how it works, and where each outcome goes. The machine generates each one from a domain's
ledger, and nobody edits it. Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Execution Model (`3a`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `subdomain` | Yes | The subdomain the workflow belongs to (O-1) |
| `intent` | Yes | What the operation is and what it takes and changes, in the fields below (O-1) |
| `intent.operation` | Yes | The operation's name, as a word (O-1) |
| `intent.inputs` | Yes | Each input, defined in the field language. An optional input states `when_empty`, the value a run takes when the entry is empty. An input that names a record holds a `reference`, and `of` names its record type (O-1, C-1) |
| `intent.key` | No | The input that names the existing record the operation changes (O-1) |
| `intent.affects` | No | Each record type or relation type the operation changes. A record type names its state change by `from` and `to`. A change that leaves several states lists them all in `from`, and the lifecycle declares a transition from each (D132). A change that says `every` moves each record that belongs to the one `key` names: `every` is the field that holds that owner (D158). A relation type says in `link` whether the operation `adds` or `ends` it. The runtime grants a run exactly these changes. The whole set commits as one atomic change (O-1) |
| `intent.reads` | No | Each record type or relation type a run reads without changing it. The runtime grants a run reads of these and of what it affects, and refuses any other read (O-1, B-5) |
| `intent.works_out` | No | The computation the operation runs before it changes anything: `from`, the inputs it reads, and `gives`, the fields it works out (O-1, C-2) |
| `ingress` | Yes | The ingress through which a request enters the workflow (O-1, B-5, B-6) |
| `egress` | Yes | The egress that carries the workflow's outcomes to the caller (O-1, B-6) |
| `outcomes` | Yes | The workflow's own outcomes (O-1) |
| `steps` | Yes | The steps, in the order the workflow runs them (O-1). Each step takes one of three forms, as below. It names its own identity in `step`, a word unique within the workflow, and says for each of its outcomes which later step follows or which workflow outcome ends the run. Each input names where its value comes from: `request` and a field of `intent.inputs`, or an earlier step, by its identity, and one of its outputs (EX-7, D24) |
| `announces` | No | Each event the workflow announces when its run changes a record of every state the event carries (O-4) |
| `requests` | No | Each service request the workflow makes: the provider's `contract`, by identity; the outcome it makes the request `on`; the record type it is `about`, by its object word; and each field the request `takes`, with the place it comes `from`: an input of the intent, or `reference`, the provider's own reference for the record. An input that names a record also crosses as the provider's own reference for it. The request commits with the run (design 2a §7.4) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## The three forms of a step

**Each step takes exactly one form, and resolves to exactly one operation.**

| Form | The step names | What runs |
|---|---|---|
| State operation | `state`, one of the eight, and the `record_type` it acts on. It may name a `guard` and the fields it `erases` | The platform's own operation on the domain's records (D104) |
| Component contract | `contract`, a component contract of the domain | The one transform or side effect that realizes it, or the condition evaluator for a check |
| Service request | `ask`, another member's interactive service contract, with the reply fields it uses in `gives` | The one workflow of that member that answers it |

**A workflow may use any mix of the forms.** Most workflows only read and change records, so they hold
state operations and no component contract at all.

## Rules within the declaration

**A workflow never loops.** Each step's `next` names a later step or ends the workflow, so a checker finds every reachable outcome.

**Each step's inputs come from declared references (EX-7).** A step declares every required input of its component contract. An input from `request` names a field of the workflow's `intent.inputs`. An input from a step names that step's identity. The step routes an outcome to this one, and each such outcome gives the output. The value holds what the input holds. Construction refuses any other input under `step_input_unresolved` (`platform::PPCN_EXECUTION_MODEL#EX-7`).

**The intent declares what the workflow may take and change.**

- **K1: an intent that changes something takes only what it changes.** Each input is a field of an
  record type it affects, or names one of those records. For a link, the records are its two ends.
  An input the operation's computation reads counts too, when everything the computation gives is
  a field of a record type the intent affects.
- **K2: every change of state is a declared transition.** The workflow claims each transition in
  `affects`: the record type, and the move from one state to another. Each such move is one the record
  type's lifecycle lists. A link says whether the operation adds or ends it.
- **P1: an erased field is an attribute no record requires.** Each field an `affects` entry `erases`
  belongs to that entry's record type.
- **K4: an optional input states its value when empty.** The runtime fills an empty entry with it.
- **I1: an input that names a record says which record type.** Each input that holds a
  `reference` names in `of` a record type construction has admitted.
- **I2: an input found by a field names a field unique within the service.** An input that names
  `by` names in `of` a record type, and `by` is a field of that type unique within the service.
  The runtime finds the one record whose field holds the input's value before the run, and a value
  no record holds stays as given, so the run finds nothing (D141).
- **K10: a workflow that changes an existing record names it in `key`.** Each record type the
  intent moves `from` a state is the `of` of the input that `key` names. That input holds a
  `reference`. The runtime and its readers find the record by that one input. A change that says
  `every` moves all the records of one owner, as closing every wallet of one user does. The key
  then names the owner, and `every` names the required reference field that holds it. The run
  calls the state operation once for each such record in the `from` state, and commits them
  together. No event carries such a record, and no request is about one (D158).
- **T1: each path of its ingress fills its intent.** A command path normalizes, and an event path
  maps, every required input of the intent, and names no input the intent lacks.
- **C1: an event finds the record a run advances through the key.** An event path into a workflow
  that names a `key` fills that input from a record the event carries, of the key's type, and never
  from a field.
- **W1: a join waits on a record the workflow reads.** The record an event path's `when` names is
  one the event carries. Its type is among the workflow's reads or the records it changes, and each
  state `in` lists is a state of that type's lifecycle.
- **D1: a deadline waits in a state a record can leave.** A deadline path names a state of its record
  type's lifecycle that is not final, waits a positive number of seconds, and fills the workflow's
  `key`, of that record type, with the record that waited.
- **K9: a check step runs at least one rule.** Each check contract a workflow steps through runs
  the request rules its domain constitution states for the workflow's operation. Construction
  refuses a check step with no such rule, because that step would pass every request.

**The subdomain bounds what a workflow takes and changes.**

- **M1: a workflow names one subdomain of its own domain.**
- **M2: a workflow changes only its own subdomain's record types.** Each record type its intent
  affects belongs to its subdomain. So each run commits inside one subdomain, and a workflow owns only
  transitions of its own subdomain.
- **M5: a workflow declares every record type it reads.** Each read names a record type of its own
  domain. A read into another subdomain is a dependency, and the inspector lists it. The runtime
  refuses a read the workflow does not declare.

**V2: a workflow announces only records it changes.** Each record type an announced event carries is
one the workflow's intent affects.

**A workflow reaches records only through state operation steps (D104).** It may hold no component
at all: a check step and its state steps are enough.

- **S1: a step takes one form.** Each step names exactly one of a component contract in `contract`, a
  state operation in `state`, or an interactive service contract in `ask`. The platform profile lists
  the forms it admits, and construction refuses any other.
- **S2: a state step acts on records, in a run.** Its `state` names a state operation that a run
  calls, and its `record_type` names a record type.
- **S3: a change names a record type the intent affects.** A state step that creates, updates or
  deletes names a record type in `intent.affects`, so the step takes a transition its workflow owns
  (K2). A read names one in `intent.affects` or `intent.reads`.
- **S4: an erasure names only fields the intent erases.** A state step's `erases` lists only fields
  that the intent's `affects` entry for its record type lists in `erases`.
- **S5: a guard tests only what it may.** A guard is a list of alternatives, and a step passes when
  one holds. An alternative tests the caller's name (`caller_is`), a field of the record against the
  caller (`field` and `equals`), or the record's lifecycle state (`in_state`). Each field it names is
  a field of the step's record type. The definition admits no other test.
- **S13: a guard compares the caller only with a field that names a person.** The record type marks that
  field with `names_principal`.
- **S7: a state step's inputs are fields of its record type.** Each input names a field of the
  step's record type, and takes its value from `request` and a field of `intent.inputs`, or from an
  earlier step, by its identity. The platform supplies the record type, the record's identity from
  `intent.key`, and the caller.
- **S10: a guard with no record tests only the caller, or a value the step stores.** A guard on a
  create may compare the caller with a field that the step fills. The check comes before the search for a
  value in use, so a stranger learns nothing about a value that is not theirs. A guard on a read that
  selects records names only `caller_is` alternatives.
- **S9: a read names what it shows.** A step that calls a read state operation names `visible`, the
  fields of its record type it shows, and may name `at_most`, the most records a selection shows. No
  other step names either. A read may also name `states`: a selection lists only the records in
  them, and a read of one record finds it only in one of them.
- **S8: a state step takes the transition its verb names.** A create takes a transition into the
  record's lifecycle, so its `affects` entry names no `from`. An update or a delete moves an
  existing record, so its entry names a `from`.
- **S11: an ask step waits for a reply, and may get none.** A step that names `ask` names the
  reply fields it uses in `gives`, and routes `no_reply`, the outcome the platform gives when no
  reply arrives within the contract's `reply_within`. Only an ask step names `gives`. The reply's
  fields reach the steps after it in the same run, and no trail, event, log or evidence record
  keeps them.
- **S6: each step has its own identity.** Each step names in `step` a word that no other step of
  the workflow uses, and never `request`, the word an input uses for the request. Each route's `next`
  names one of the workflow's steps by that identity. A workflow may therefore call one state
  operation several times, as a registration creates several records in one transaction.
- **S12: a step routes every outcome its operation gives.** Each outcome the component contract or the
  state operation declares has exactly one route, and `on` names no other. So a run always knows where
  an outcome leads, a failure included.

**Q1: a request rests on what the workflow does.** Each request names one of the workflow's own
outcomes in `on`, names in `about` the object word of a record type its intent affects, and takes
each field from an input of its intent or from `reference`. An input that names a record crosses
as the provider's own reference for it, so no record's identity leaves its domain.

**A1: a workflow owns its members.** Its ingress, its egress, its event and each component contract it
steps through serve no other workflow. The field that names each one counts it: `reached_by: exactly_one`.
The eight state operations serve every workflow.

**N1: a workflow's name runs through its operation.** A workflow `DBWF_<NAME>` names its ingress `DBTI_<NAME>` and its egress `DBTE_<NAME>`, and the check contract it steps through first is `DBCC_CHECK_<NAME>`. A reader finds every artifact of an operation from the workflow's name, and construction refuses a name that does not mirror its reference.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_ATOMIC_WORKFLOW
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: atomic_workflow, namespace: domain, pattern: DBWF_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    subdomain: {position: 1, required: true, holds: reference, to_kind: subdomain, reached_by: one_or_more}
    intent:
      position: 2
      required: true
      holds: mapping
      fields:
        operation: {position: 1, required: true, holds: word}
        inputs: {position: 2, required: true, holds: field_definitions}
        key: {position: 3, required: false, holds: word}
        reads: {position: 4, required: false, holds: list, min_items: 1, of: reference, to_kind: [record_type, relation_type], reached_by: any}
        affects:
          position: 5
          required: false
          holds: list
          min_items: 1
          of: mapping
          fields:
            target: {position: 1, required: true, holds: reference, to_kind: [record_type, relation_type], reached_by: any}
            change: {position: 2, required: true, holds: text}
            from:
              position: 3
              required: false
              holds: either
              options:
                - {holds: word}
                - {holds: list, min_items: 2, of: word}
            to: {position: 4, required: false, holds: word}
            link: {position: 5, required: false, holds: one_of, values: [adds, ends]}
            erases: {position: 6, required: false, holds: list, min_items: 1, of: word}
            every: {position: 7, required: false, holds: word}
        works_out:
          position: 6
          required: false
          holds: mapping
          fields:
            from: {position: 1, required: true, holds: list, min_items: 1, of: word}
            gives: {position: 2, required: true, holds: list, min_items: 1, of: word}
    ingress: {position: 3, required: true, holds: reference, to_kind: ingress, reached_by: exactly_one}
    egress: {position: 4, required: true, holds: reference, to_kind: egress, reached_by: exactly_one}
    outcomes: {position: 5, required: true, holds: list, min_items: 1, of: word}
    steps:
      position: 6
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        step: {position: 1, required: true, holds: word}
        contract: {position: 2, required: false, holds: reference, to_kind: component_contract, reached_by: exactly_one}
        state: {position: 5, required: false, holds: reference, to_kind: state_operation, reached_by: any}
        record_type: {position: 6, required: false, holds: reference, to_kind: record_type, reached_by: any}
        guard:
          position: 7
          required: false
          holds: list
          min_items: 1
          of: mapping
          fields:
            caller_is: {position: 1, required: false, holds: text}
            field: {position: 2, required: false, holds: word}
            equals: {position: 3, required: false, holds: one_of, values: [caller]}
            in_state: {position: 4, required: false, holds: list, min_items: 1, of: word}
        erases: {position: 8, required: false, holds: list, min_items: 1, of: word}
        visible: {position: 9, required: false, holds: list, of: word}
        at_most: {position: 10, required: false, holds: number}
        answers: {position: 11, required: false, holds: word}
        states: {position: 12, required: false, holds: list, min_items: 1, of: word}
        when_none: {position: 13, required: false, holds: one_of, values: [lists_nothing, lists_every_record]}
        ask: {position: 14, required: false, holds: reference, to_kind: service_contract, reached_by: any, crosses: true}
        gives: {position: 15, required: false, holds: field_definitions}
        inputs:
          position: 3
          required: true
          holds: list
          of: mapping
          fields:
            input: {position: 1, required: true, holds: word}
            from: {position: 2, required: true, holds: word}
            field: {position: 3, required: true, holds: word}
        on:
          position: 4
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            outcome: {position: 1, required: true, holds: word}
            next:
              position: 2
              required: true
              holds: either
              options:
                - {holds: word}
                - holds: mapping
                  fields:
                    end: {position: 1, required: true, holds: word}
    announces: {position: 7, required: false, holds: list, of: reference, to_kind: event, reached_by: exactly_one}
    requests:
      position: 8
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        contract: {position: 1, required: true, holds: reference, to_kind: service_contract, reached_by: any, crosses: true}
        on: {position: 2, required: true, holds: word}
        about: {position: 3, required: true, holds: word}
        takes:
          position: 4
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            field: {position: 1, required: true, holds: word}
            from: {position: 2, required: true, holds: word}
    provenance:
      position: 9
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
    - condition: resolved_step
      over: block
      each: 'as_list(get(x, "declaration.steps"))'
      check: '(get(it, "contract") != null ? 1 : 0) + (get(it, "state") != null ? 1 : 0) + (get(it, "ask") != null ? 1 : 0) == 1'
      at: declaration.steps
      says: '"S1: a step of " + x.envelope.identity + " names a component contract, a state operation or a service it asks, and exactly one"'
    - condition: resolved_step
      over: block
      each: 'distinct(as_list(get(x, "declaration.steps")).map(s, get(s, "contract") != null ? "component_contract" : (get(s, "state") != null ? "state_operation" : "service_request")))'
      check: 'profile_id in admitted && it in as_list(get(admitted[profile_id], "declaration.call_forms"))'
      at: declaration.steps
      says: '"S1: a step of " + x.envelope.identity + " takes the form " + it + ", which the platform profile does not admit"'
    - condition: resolved_step
      over: block
      each: 'as_list(get(x, "declaration.steps"))'
      check: '(get(it, "ask") != null) == (get(it, "gives") != null) && (get(it, "ask") == null || as_list(get(it, "on")).exists(o, o.outcome == "no_reply"))'
      at: declaration.steps
      says: '"S11: a step of " + x.envelope.identity + " asks a service without naming the fields it uses or routing no_reply, or names gives without asking"'
    - condition: resolved_step
      over: block
      each: 'as_list(get(x, "declaration.steps")).filter(s, get(s, "state") != null)'
      check: 'get(it, "record_type") != null && it.state in admitted && admitted[it.state].declaration.called_by == "run"'
      at: declaration.steps
      says: '"S2: " + x.envelope.identity + " calls " + it.state + ", and a state step calls a state operation a run calls, on a record type it names"'
    - condition: declared_transition
      over: block
      each: 'as_list(get(x, "declaration.steps")).filter(s, get(s, "state") != null && s.state in admitted && admitted[s.state].declaration.verb != "read")'
      check: 'as_list(get(x, "declaration.intent.affects")).exists(a, a.target == get(it, "record_type"))'
      at: declaration.steps
      says: '"S3: " + x.envelope.identity + " calls " + it.state + " on " + string(get(it, "record_type")) + ", which its intent does not affect"'
    - condition: declared_reads
      over: block
      each: 'as_list(get(x, "declaration.steps")).filter(s, get(s, "state") != null && s.state in admitted && admitted[s.state].declaration.verb == "read")'
      check: 'as_list(get(x, "declaration.intent.affects")).exists(a, a.target == get(it, "record_type")) || get(it, "record_type") in as_list(get(x, "declaration.intent.reads"))'
      at: declaration.steps
      says: '"S3: " + x.envelope.identity + " reads " + string(get(it, "record_type")) + ", which its intent neither affects nor reads"'
    - condition: erasable_fields
      over: block
      each: 'as_list(get(x, "declaration.steps")).filter(s, get(s, "erases") != null)'
      check: 'it.erases.all(f, as_list(get(x, "declaration.intent.affects")).exists(a, a.target == get(it, "record_type") && f in as_list(get(a, "erases"))))'
      at: declaration.steps
      says: '"S4: " + x.envelope.identity + " erases a field of " + string(get(it, "record_type")) + " that its intent does not erase"'
    - condition: closed_contract
      over: block
      each: 'as_list(get(x, "declaration.steps")).filter(s, get(s, "guard") != null && get(s, "record_type") in admitted)'
      check: 'it.guard.all(g, (get(g, "field") == null) == (get(g, "equals") == null) && (get(g, "field") == null || admitted[it.record_type].declaration.fields.exists(f, f.name == g.field)) && (get(g, "caller_is") != null || get(g, "field") != null || get(g, "in_state") != null))'
      at: declaration.steps
      says: '"S5: a guard of " + x.envelope.identity + " tests something other than the caller, a field of " + string(get(it, "record_type")) + " against the caller, or its state"'
    - condition: owner_checked
      over: block
      each: 'flatten(as_list(get(x, "declaration.steps")).filter(s, get(s, "guard") != null && get(s, "record_type") in admitted).map(s, s.guard.filter(g, get(g, "field") != null).map(g, {"type": s.record_type, "field": g.field})))'
      check: 'as_list(get(admitted[it.type], "declaration.fields")).exists(f, f.name == it.field && get(f, "names_principal") == true)'
      at: declaration.steps
      says: '"S13: a guard of " + x.envelope.identity + " compares the caller with " + it.field + ", which " + it.type + " does not say names a person"'
    - condition: resolved_step
      over: block
      check: 'size(distinct(as_list(get(x, "declaration.steps")).map(s, get(s, "step")))) == size(as_list(get(x, "declaration.steps"))) && !as_list(get(x, "declaration.steps")).exists(s, get(s, "step") == "request")'
      at: declaration.steps
      says: '"S6: " + x.envelope.identity + " gives two steps one identity, or names a step request"'
    - condition: routed_outcome
      over: block
      each: 'flatten(as_list(get(x, "declaration.steps")).map(s, as_list(get(s, "on")))).filter(o, get(o, "next.end") == null)'
      check: 'as_list(get(x, "declaration.steps")).exists(s, get(s, "step") == get(it, "next"))'
      at: declaration.steps
      says: '"S6: " + x.envelope.identity + " routes " + string(get(it, "outcome")) + " to " + string(get(it, "next")) + ", which is none of its steps"'
    - condition: routed_outcome
      over: block
      each: 'as_list(get(x, "declaration.steps")).filter(s, string(get(s, "contract") != null ? s.contract : get(s, "state")) in admitted)'
      check: 'size(duplicates(as_list(get(it, "on")).map(o, o.outcome))) == 0 && sorted(as_list(get(it, "on")).map(o, o.outcome)) == sorted(as_list(get(admitted[get(it, "contract") != null ? it.contract : it.state], "declaration.outcomes")).map(o, o.outcome))'
      at: declaration.steps
      says: '"S12: the step " + string(get(it, "step")) + " of " + x.envelope.identity + " routes " + join(as_list(get(it, "on")).map(o, o.outcome), ", ") + ", and its operation gives " + join(as_list(get(admitted[get(it, "contract") != null ? it.contract : it.state], "declaration.outcomes")).map(o, o.outcome), ", ")'
    - condition: declared_transition
      over: block
      each: 'as_list(get(x, "declaration.steps")).filter(s, get(s, "state") != null && s.state in admitted && admitted[s.state].declaration.verb != "read")'
      check: 'as_list(get(x, "declaration.intent.affects")).filter(a, a.target == get(it, "record_type")).all(a, (admitted[it.state].declaration.verb == "create") == (get(a, "from") == null))'
      at: declaration.steps
      says: '"S8: " + x.envelope.identity + " calls " + it.state + ", whose verb does not take the transition its intent declares on " + string(get(it, "record_type"))'
    - condition: closed_contract
      over: block
      each: 'as_list(get(x, "declaration.steps")).filter(s, get(s, "state") != null && get(s, "record_type") in admitted)'
      check: 'as_list(get(it, "inputs")).all(i, admitted[it.record_type].declaration.fields.exists(f, f.name == i.input) && (i.from == "request" ? i.field in keys(get(x, "declaration.intent.inputs")) : as_list(get(x, "declaration.steps")).exists(s, get(s, "step") == i.from)))'
      at: declaration.steps
      says: '"S7: " + x.envelope.identity + " gives " + string(get(it, "state")) + " an input that is no field of " + it.record_type + ", or that resolves to nothing"'
    - condition: closed_contract
      over: block
      each: 'as_list(get(x, "declaration.steps")).filter(s, get(s, "state") != null && s.state in admitted)'
      check: '(get(it, "visible") != null) == (admitted[it.state].declaration.verb == "read") && (get(it, "at_most") == null || get(it, "visible") != null) && (admitted[it.state].declaration.verb == "read" || (get(it, "answers") == null && get(it, "states") == null && get(it, "when_none") == null))'
      at: declaration.steps
      says: '"S9: " + x.envelope.identity + " calls " + it.state + ", and only a read names the fields it shows and how many"'
    - condition: closed_contract
      over: block
      each: 'as_list(get(x, "declaration.steps")).filter(s, get(s, "visible") != null && get(s, "record_type") in admitted)'
      check: 'as_list(it.visible).all(v, admitted[it.record_type].declaration.fields.exists(f, f.name == v))'
      at: declaration.steps
      says: '"S9: " + x.envelope.identity + " shows a field that is no field of " + it.record_type'
    - condition: closed_contract
      over: block
      each: 'as_list(get(x, "declaration.steps")).filter(s, get(s, "state") != null && s.state in admitted && get(s, "guard") != null && (admitted[s.state].declaration.verb == "create" || get(s, "at_most") != null))'
      check: 'as_list(it.guard).all(g, get(g, "in_state") == null && (get(g, "field") == null || (admitted[it.state].declaration.verb == "create" && as_list(get(it, "inputs")).exists(i, i.input == g.field))))'
      at: declaration.steps
      says: '"S10: " + x.envelope.identity + " guards " + it.state + " with a test on a record or a value it does not have, and with no record it may test only the caller, or a value the step stores"'
    - condition: one_subdomain
      over: block
      when: 'get(x, "declaration.subdomain") in admitted'
      check: 'admitted[x.declaration.subdomain].envelope.governance.governed_by == x.envelope.governance.governed_by'
      at: declaration.subdomain
      says: '"M1: " + x.envelope.identity + " names the subdomain " + x.declaration.subdomain + ", which is not of its own domain"'
    - condition: changes_stay_home
      over: block
      each: 'as_list(get(x, "declaration.intent.affects")).map(a, a.target).filter(t, t in admitted)'
      check: 'get(admitted[it], "declaration.subdomain") == get(x, "declaration.subdomain")'
      at: declaration.intent.affects
      says: '"M2: " + x.envelope.identity + " changes " + it + ", which belongs to another subdomain"'
    - condition: declared_reads
      over: block
      each: 'as_list(get(x, "declaration.intent.reads")).filter(r, r in admitted)'
      check: 'admitted[it].envelope.governance.governed_by == x.envelope.governance.governed_by'
      at: declaration.intent.reads
      says: '"M5: " + x.envelope.identity + " reads " + it + ", which is not of its own domain; across domains a subdomain reads only its own projections"'
    - condition: relation_count_wrong
      over: block
      when: 'get(x, "declaration.steps") != null'
      check: 'size(as_list(get(x, "declaration.announces"))) == 1'
      at: declaration.announces
      says: '"E1: " + x.envelope.identity + " announces " + string(size(as_list(get(x, "declaration.announces")))) + " events, and a workflow announces exactly one"'
    - condition: relation_count_wrong
      over: block
      each: 'as_list(get(x, "declaration.announces")).filter(e, e in admitted && size(keys(get(admitted[e], "declaration.carries"))) == 0)'
      check: 'as_list(get(x, "declaration.outcomes")).exists(o, upper(o) == identity_name(it))'
      at: declaration.outcomes
      says: '"E1: " + x.envelope.identity + " announces " + it + ", which carries nothing and takes the name of none of its outcomes, so it never announces"'
    - condition: lasting_event_fields
      over: block
      each: 'as_list(get(x, "declaration.announces")).filter(e, e in admitted)'
      check: 'values(admitted[it].declaration.carries).all(c, as_list(get(x, "declaration.intent.affects")).exists(a, a.target == get(c, "of")))'
      at: declaration.announces
      says: '"V2: " + x.envelope.identity + " announces " + it + ", which carries a record of a type the workflow does not change"'
    - condition: name_mirrors_its_reference
      over: block
      each: '[get(x, "declaration.ingress"), get(x, "declaration.egress")].filter(r, r != null)'
      check: 'identity_name(it) == identity_name(x.envelope.identity)'
      at: envelope.identity
      says: '"N1: " + x.envelope.identity + " names " + it + ", so that name ends in " + identity_name(x.envelope.identity)'
    - condition: name_mirrors_its_reference
      over: block
      each: 'get(x, "declaration.steps") == null ? [] : x.declaration.steps.filter(s, get(s, "contract") != null).map(s, s.contract).filter(c, identity_name(c).matches("^CHECK_"))'
      check: 'identity_name(it) == "CHECK_" + identity_name(x.envelope.identity)'
      at: declaration.steps
      says: '"N1: " + x.envelope.identity + " checks its request with " + it + ", and a check contract carries its workflow name, CHECK_" + identity_name(x.envelope.identity)'
    - condition: check_has_rules
      over: block
      each: 'get(x, "declaration.steps") == null ? [] : x.declaration.steps.filter(s, get(s, "contract") != null).map(s, s.contract).filter(c, c in admitted && "check" in as_list(get(admitted[c], "declaration.blocks")))'
      check: 'artifacts("domain_constitution").exists(c, c.envelope.governance.governed_by.exists(g, g in x.envelope.governance.governed_by) && as_list(get(c, "declaration.conditions")).exists(r, get(r, "over") == "request" && get(r, "operation") == get(x, "declaration.intent.operation")))'
      at: declaration.steps
      says: '"K9: " + x.envelope.identity + " checks its request with " + it + ", and its domain constitution states no request rule for " + string(get(x, "declaration.intent.operation"))'
    - condition: declared_transition
      over: block
      each: 'as_list(get(x, "declaration.intent.affects")).filter(a, a.target in admitted && admitted[a.target].envelope.kind == "relation_type")'
      check: '!has(it.from) && !has(it.to) && has(it.link)'
      at: declaration.intent.affects
      says: '"K2: " + it.target + " is a link, so it has no state, and says whether the operation adds or ends it"'
    - condition: declared_transition
      over: block
      each: 'as_list(get(x, "declaration.intent.affects")).filter(a, a.target in admitted && admitted[a.target].envelope.kind == "record_type")'
      check: '!has(it.link)'
      at: declaration.intent.affects
      says: '"K2: " + it.target + " is a record type, so it changes by a transition, not as a link"'
    - condition: declared_transition
      over: block
      each: 'as_list(get(x, "declaration.intent.affects")).filter(a, a.target in admitted && admitted[a.target].envelope.kind == "record_type" && (has(a.from) || has(a.to)))'
      check: '(size(as_list(get(it, "from"))) > 0 ? as_list(get(it, "from")) : [get(it, "from")]).all(f, admitted[it.target].declaration.lifecycle.moves.exists(m, get(m, "from") == f && m.to == get(it, "to")))'
      at: declaration.intent.affects
      says: '"K2: " + it.target + " lists no move from " + (get(it, "from") == null ? "nothing" : string(it.from)) + " to " + string(get(it, "to")) + ", which " + x.envelope.identity + " claims"'
    - condition: erasable_fields
      over: block
      each: 'as_list(get(x, "declaration.intent.affects")).filter(a, a.target in admitted && size(as_list(get(a, "erases"))) > 0)'
      check: 'it.erases.all(e, as_list(get(admitted[it.target], "declaration.fields")).exists(f, f.name == e && f.required == false && f.role == "attribute"))'
      at: declaration.intent.affects
      says: '"P1: " + x.envelope.identity + " erases a field of " + it.target + " that is no attribute of it, or that each record requires"'
    - condition: inputs_serve_decision
      over: block
      let:
        - name: targets
          value: 'as_list(get(x, "declaration.intent.affects")).map(a, a.target).filter(t, t in admitted)'
        - name: objects
          value: 'flatten(targets.map(t, admitted[t].envelope.kind == "relation_type" ? [admitted[t].declaration.from, admitted[t].declaration.to] : [t])).filter(o, o in admitted)'
        - name: allowed
          value: 'flatten(objects.map(o, [admitted[o].declaration.object] + admitted[o].declaration.fields.map(f, f.name)))'
      each: 'size(targets) == 0 ? [] : keys(x.declaration.intent.inputs)'
      check: 'it in allowed || it in as_list(get(x, "declaration.intent.works_out.from"))'
      at: declaration.intent.inputs
      says: '"K1: input " + it + " is neither a field of what " + x.declaration.intent.operation + " affects nor one of those records"'
    - condition: inputs_serve_decision
      over: block
      let:
        - name: targets
          value: 'as_list(get(x, "declaration.intent.affects")).map(a, a.target).filter(t, t in admitted)'
        - name: objects
          value: 'flatten(targets.map(t, admitted[t].envelope.kind == "relation_type" ? [admitted[t].declaration.from, admitted[t].declaration.to] : [t])).filter(o, o in admitted)'
        - name: allowed
          value: 'flatten(objects.map(o, admitted[o].declaration.fields.map(f, f.name)))'
      each: 'as_list(get(x, "declaration.intent.works_out.gives"))'
      check: 'it in allowed'
      at: declaration.intent.works_out
      says: '"K1: the computation of " + x.declaration.intent.operation + " gives " + it + ", which is no field of what it affects"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'keys(x.declaration.intent.inputs).filter(k, get(x.declaration.intent.inputs[k], "holds") == "reference")'
      check: 'get(x.declaration.intent.inputs[it], "of") in admitted && admitted[x.declaration.intent.inputs[it].of].envelope.kind == "record_type"'
      at: declaration.intent.inputs
      says: '"I1: " + x.envelope.identity + " takes " + it + ", which references no record type in `of`"'
    - condition: named_key
      over: block
      each: 'keys(x.declaration.intent.inputs).filter(k, get(x.declaration.intent.inputs[k], "by") != null)'
      check: 'get(x.declaration.intent.inputs[it], "of") in admitted && as_list(get(admitted[x.declaration.intent.inputs[it].of], "declaration.fields")).exists(f, f.name == x.declaration.intent.inputs[it].by && get(f, "unique_within") == "service" && get(f, "held_in") == null)'
      at: declaration.intent.inputs
      says: '"I2: " + x.envelope.identity + " finds " + it + " by a field its record type keeps unique within no service, or frees in some state"'
    - condition: named_key
      over: block
      each: 'as_list(get(x, "declaration.intent.affects")).filter(a, get(a, "from") != null && get(a, "every") == null).map(a, a.target)'
      check: 'get(x, "declaration.intent.key") != null && get(x.declaration.intent.inputs, x.declaration.intent.key) != null && get(x.declaration.intent.inputs[x.declaration.intent.key], "holds") == "reference" && get(x.declaration.intent.inputs[x.declaration.intent.key], "of") == it'
      at: declaration.intent.key
      says: '"K10: " + x.envelope.identity + " changes an existing " + it + ", and its key names no input that references it"'
    - condition: named_key
      over: block
      each: 'as_list(get(x, "declaration.intent.affects")).filter(a, get(a, "every") != null)'
      check: 'get(it, "from") != null && it.target in admitted && get(x, "declaration.intent.key") != null && get(x.declaration.intent.inputs, x.declaration.intent.key) != null && get(x.declaration.intent.inputs[x.declaration.intent.key], "holds") == "reference" && as_list(get(admitted[it.target], "declaration.fields")).exists(f, f.name == it.every && get(f, "type") == "reference" && get(f, "required") == true && get(f, "of") == get(x.declaration.intent.inputs[x.declaration.intent.key], "of"))'
      at: declaration.intent.key
      says: '"K10: " + x.envelope.identity + " changes every " + it.target + " by " + it.every + ", which is no required field of it that holds the record its key names"'
    - condition: named_key
      over: block
      each: 'as_list(get(x, "declaration.intent.affects")).filter(a, get(a, "every") != null && a.target in admitted)'
      check: '!as_list(get(x, "declaration.announces")).filter(e, e in admitted).exists(e, values(admitted[e].declaration.carries).exists(c, get(c, "of") == it.target)) && !as_list(get(x, "declaration.requests")).exists(r, r.about == get(admitted[it.target], "declaration.object"))'
      at: declaration.intent.affects
      says: '"K10: " + x.envelope.identity + " changes every " + it.target + " of one owner, so no event carries one of them and no request is about one"'
    - condition: path_fills_inputs
      over: block
      each: 'get(x, "declaration.ingress") in admitted ? as_list(get(admitted[x.declaration.ingress], "declaration.paths")) : []'
      check: 'keys(x.declaration.intent.inputs).filter(k, get(x.declaration.intent.inputs[k], "required") == true).all(k, k in (get(it, "command") != null ? as_list(get(it, "command.normalization")).map(n, n.input) : as_list(get(it, get(it, "event") != null ? "event.inputs" : (get(it, "deadline") != null ? "deadline.inputs" : (get(it, "service") != null ? "service.inputs" : "reply.inputs")))).map(i, i.input))) && (get(it, "command") != null ? as_list(get(it, "command.normalization")).map(n, n.input) : as_list(get(it, get(it, "event") != null ? "event.inputs" : (get(it, "deadline") != null ? "deadline.inputs" : (get(it, "service") != null ? "service.inputs" : "reply.inputs")))).map(i, i.input)).all(k, k in keys(x.declaration.intent.inputs))'
      at: declaration.ingress
      says: '"T1: " + x.envelope.identity + " has an ingress path that leaves a required input of its intent unfilled, or fills an input its intent lacks"'
    - condition: path_fills_inputs
      over: block
      each: 'get(x, "declaration.intent.key") != null && get(x, "declaration.ingress") in admitted ? as_list(get(admitted[x.declaration.ingress], "declaration.paths")).filter(p, get(p, "event.event") in admitted) : []'
      check: 'as_list(get(it, "event.inputs")).exists(i, i.input == x.declaration.intent.key && get(i, "field") == null && get(admitted[it.event.event], "declaration.carries." + i.carried + ".of") == get(x.declaration.intent.inputs[x.declaration.intent.key], "of"))'
      at: declaration.ingress
      says: '"C1: " + x.envelope.identity + " starts on " + it.event.event + " and fills its key from no record the event carries of the type the key takes"'
    - condition: coherent_wait
      over: block
      each: 'get(x, "declaration.ingress") in admitted ? as_list(get(admitted[x.declaration.ingress], "declaration.paths")).filter(p, get(p, "event.when") != null && get(p, "event.event") in admitted) : []'
      check: 'get(admitted[it.event.event], "declaration.carries." + get(it, "event.when.carried") + ".of") != null && get(admitted[it.event.event], "declaration.carries." + get(it, "event.when.carried") + ".of") in admitted && as_list(get(it, "event.when.in")).all(st, st in as_list(get(admitted[get(admitted[it.event.event], "declaration.carries." + get(it, "event.when.carried") + ".of")], "declaration.lifecycle.states"))) && (get(admitted[it.event.event], "declaration.carries." + get(it, "event.when.carried") + ".of") in as_list(get(x, "declaration.intent.reads")) || as_list(get(x, "declaration.intent.affects")).exists(a, a.target == get(admitted[it.event.event], "declaration.carries." + get(it, "event.when.carried") + ".of")))'
      at: declaration.ingress
      says: '"W1: " + x.envelope.identity + " joins on a record its event does not carry, a state its lifecycle lacks, or a record type it neither reads nor changes"'
    - condition: coherent_wait
      over: block
      each: 'get(x, "declaration.ingress") in admitted ? as_list(get(admitted[x.declaration.ingress], "declaration.paths")).filter(p, get(p, "deadline") != null) : []'
      check: 'get(it, "deadline.record") in admitted && get(it, "deadline.state") in as_list(get(admitted[it.deadline.record], "declaration.lifecycle.states")) && !(get(it, "deadline.state") in as_list(get(admitted[it.deadline.record], "declaration.lifecycle.final"))) && get(it, "deadline.after") > 0 && get(x, "declaration.intent.key") != null && get(x.declaration.intent.inputs[x.declaration.intent.key], "of") == it.deadline.record && as_list(get(it, "deadline.inputs")).exists(i, i.input == x.declaration.intent.key)'
      at: declaration.ingress
      says: '"D1: " + x.envelope.identity + " waits in a state its record type lacks or cannot leave, for no time, or without its key taking the record"'
    - condition: inputs_serve_decision
      over: block
      each: 'keys(x.declaration.intent.inputs).filter(k, get(x.declaration.intent.inputs[k], "required") == false)'
      check: 'get(x.declaration.intent.inputs[it], "when_empty") != null'
      at: declaration.intent.inputs
      says: '"K4: optional input " + it + " states no when_empty value"'
    - condition: path_fills_inputs
      over: block
      each: 'as_list(get(x, "declaration.requests"))'
      check: 'it.on in as_list(get(x, "declaration.outcomes")) && as_list(get(x, "declaration.intent.affects")).exists(a, a.target in admitted && get(admitted[a.target], "declaration.object") == it.about) && it.takes.all(t, t.from == "reference" || t.from in keys(get(x, "declaration.intent.inputs")))'
      at: declaration.requests
      says: '"Q1: " + x.envelope.identity + " requests " + it.contract + " on " + it.on + " about " + it.about + ", and rests on an outcome, a record type or an input it does not have"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
