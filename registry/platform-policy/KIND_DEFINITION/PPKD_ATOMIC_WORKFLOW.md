# PPKD_ATOMIC_WORKFLOW — Kind definition: atomic workflow

identity: `platform::PPKD_ATOMIC_WORKFLOW`

This definition sets the full rules for every atomic workflow: one business decision of a domain. One
artifact holds the whole operation. Its intent says what a caller may ask for, and what the workflow takes,
reads and changes. Its fragments hold the rest: who and what may start it, how it works, what a caller
hears, and what everybody else may hear. The generator writes each workflow from a domain's rules,
and nobody edits it. Construction checks every such artifact against this definition, and refuses anything it
does not allow.

| | |
|---|---|
| **Restates** | Execution Model (`3a`), Interaction (`3g`), Governed Interaction Boundary (`5a`) §6 to §9 |

## The fragments of a workflow

**Reserved codes lay out every workflow.** Each code heads one fragment, and the same code stands in the address of
everything inside it. So a reader who knows the codes sees the structure of any workflow at once.

**A workflow holds five fragments, and may hold two more.** It holds each of them once. The addresses below are
those of `web_contacts::DBWF_REGISTER_CONTACT`:

| Code | In a workflow | What it holds | An address in it, after the identity |
|---|---|---|---|
| `TI` | Exactly one | Its start paths, one or more. Each has one trigger, and says how it fills the inputs | `#TI/command` |
| `GS` | Exactly one | Its grants, one for each start path, under the same name. Each says who or what may take that path, and why the owner lets them | `#GS/command` |
| `ST` | Exactly one | Its steps, one or more. Each says what it calls, its inputs and its routes | `#ST/create_contact` |
| `GD` | Optional | Its guards, at most one for each step, under the same name. Each says what its step tests: who acts and whose record it is, or what the caller gives | `#GD/create_contact` |
| `TE` | Exactly one | Its outcomes, one or more. Each has a result class and its words | `#TE/contact_registered` |
| `EV` | Exactly one | The one event it announces, and what that event carries | `#EV/contact_registered` |
| `RQ` | Optional | Its service requests, each to another member | `#RQ/notice` |

**Construction counts the fragments, and what stands in them.** The machine block lists each code with its count, and
construction refuses a workflow that breaks one. It refuses a start path without its grant, and a guard of no
step (O2).

**What serves one workflow alone is a part of it, not an artifact of its own.** Such a part changes only with its
workflow. Its address is the workflow's identity, `#`, the code of its fragment, `/` and its name.

**An address states its code.** So an outcome and an event may share a name, as those two do, and each address
still leads to one thing. A path that hears an event, the federation's manifest, its duties and the trail name
the event by its address.

**Evidence names, by its address, what decided.** The runtime judges a command by six checks of its path: `needs`,
`role`, `account` and `on_record` of its grant, as in `#GS/command/needs`, and `normalization` and
`request_identity` of its start path, as in `#TI/command/normalization`. A run that an event, a deadline, a
request or a reply starts has one, the grant of its path, such as `#GS/event_user_enrolled`. A guard that
refuses is named by its step, and a test of an entry by its own name after that, as in
`#GD/check_register_contact/first_name_and_current_email`. A shared test is named by its row in the constitution.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The
brackets say where each value comes from: a category of rule, the first lines of a change request, or its bindings.

| Field | Required | What it holds |
|---|---|---|
| `subdomain` | Yes | The subdomain the workflow belongs to (bindings) |
| `intent` | Yes | What the operation is and what it takes and changes, in the fields below (Action) |
| `intent.operation` | Yes | The operation's name, as a word (first lines) |
| `intent.inputs` | Yes | Each input, defined in the field language. An optional input states `when_empty`, the value a run takes when the entry is empty. An input that names a record holds a `reference`, and `of` names its record type. An input whose word the constitution tests names that test in `word` (They give, Definition) |
| `intent.key` | No | The input that names the existing record the operation changes (They give) |
| `intent.affects` | No | Each record type or relation type the operation changes. A record type names its state change by `from` and `to`. A change that leaves several states lists them all in `from`, and the lifecycle declares a transition from each (D132). A change that says `every` moves each record that belongs to the one `key` names: `every` is the field that holds that owner (D158). A relation type says in `link` whether the operation `adds` or `ends` it. The runtime grants a run exactly these changes. The whole set commits as one atomic change (Action) |
| `intent.reads` | No | Each record type or relation type a run reads without changing it. The runtime grants a run reads of these and of what it affects, and refuses any other read (Guard, Grant, Response) |
| `intent.works_out` | No | The computation the operation runs before it changes anything: `from`, the inputs it reads, and `gives`, the fields it works out (Action) |
| `operation_identity` | Yes | The operation's public name, which the boundary resolves (bindings). Every workflow has one, whatever starts it |
| `refuses_with` | Yes | What a caller reads when no grant lets them start the workflow (bindings) |
| `returns` | No | Each output the caller receives, and how the output becomes what they receive (Response) |
| `TI` | Yes | Each way a run starts, at least one. A start path holds its name and one trigger (Grant, Trigger) |
| `TI[].path` | Yes | The path's name, which no other path of the workflow takes. The path a command starts is named `command` |
| `TI[].command` | No | A caller's command. `normalization` says how each entry the caller sent becomes an input of the intent (They give) |
| `TI[].event` | No | An event, by its address: one the domain announces, or one another member publishes. `inputs` fills each input from `carried`, a record the event carries, from `field`, one of the fields it carries with that record, or from a fixed `value`. With `carried` alone, the input takes the record's identity. `when` is a join: the path takes the event only while the record it names in `carried` stands in one of the states `in` lists (Trigger) |
| `TI[].deadline` | No | A deadline: the `record` type and the `state` a record waits in, `after` how many seconds the platform raises a time event, and the input the record that waited fills (Trigger) |
| `TI[].service` | No | A request under the domain's own service contract. Each input takes a `field` of the request or a fixed `value` (Trigger) |
| `TI[].reply` | No | A reply under another member's contract, with its `outcome`. Each input takes a `field` of the reply, or the record the request was `about`. `when` holds the path to the states that record may stand in (Trigger) |
| `TI[].*.when.otherwise` | When the arrival can find the record in another state | The answer for each such state: `later_path`, when another path starts the workflow later, or `no_longer_matters`; and the reason (Guard, Trigger) |
| `GS` | Yes | The grant of each start path, under the path's name |
| `GS[].actors` | For a command | Each person and role the command admits (Grant) |
| `GS[].needs` | For a command | The facts about the caller the platform must have proved (Grant, Trust) |
| `GS[].account` | No | The record type and field that find the caller's account by the caller's name. `if_none` says whether a caller with no account is refused or admitted (Grant) |
| `GS[].on_record` | No | Each record the request names that must belong to the caller's account. A grant that names it also names the `account` (Grant) |
| `GS[].from` | For a service request | The member that may ask, an actor of the domain (Trigger) |
| `GS[].refuses_when` | No | A condition over the event, in the domain's constitution, that each delivery must meet (Trigger) |
| `GS[].reason` | Yes | Why the owner grants the path (Grant, Trigger) |
| `ST` | Yes | The steps, in the order the workflow runs them (Guard, Action). Each step takes one of four forms, as below. It names its own identity in `step`, a word unique within the workflow. It says for each of its outcomes which later step follows, or which workflow outcome ends the run. A route may list several outcomes that lead to one place. Each input names where its value comes from: `request` and a field of `intent.inputs`, or an earlier step, by its identity, and one of its outputs (EX-7, D24) |
| `GD` | No | The guard of a step, under the name of the step. It takes one of two forms |
| `GD[].any_of` | For a state operation | What the guard tests about the caller and the record. The step acts when one of them holds (Grant) |
| `GD[].tests` | For a rule check | Each test of what the caller gives, in the order in which they refuse. A `guard` of the workflow's own gives its `check`, over the entries, and what it `says`. One that workflows share names the `constitution` that states it under the same name, and the `entries` it tests (Guard, Definition) |
| `TE` | Yes | Each outcome of the workflow, with its result class. `says` is the sentence a person sees, and `adds` the words that sentence gains `when` a condition over the request holds (Response) |
| `EV` | Yes | The one event the workflow announces: its name, and each record it carries. A run announces it when the run changed every record it carries. `subject` names the carried record the fact is about, and its identity is the event's partition key. `meaning` is one sentence for the fact. `published: true` lets other members of a federation subscribe (Action) |
| `RQ` | No | Each service request the workflow makes, under a name of its own in `request`: the provider's `contract`, by identity; the outcome it makes the request `on`; the record type it is `about`, by its object word; and each field the request `takes`, with the place it comes `from`: an input of the intent, or `reference`, the provider's own reference for the record. An input that names a record also crosses as the provider's own reference for it. The request commits with the run (`2g` §7.3) |
| `provenance` | Yes | The rules it came from, each by its address and digest. A trace field |

## The four forms of a step

**Each step takes exactly one form, and resolves to exactly one operation.**

| Form | The step names | What runs |
|---|---|---|
| State operation | `state`, one of the eight, and the `record_type` it acts on. It may name the fields it `erases`, and a guard may stand before it | The platform's own operation on the domain's records (D104) |
| Rule check | `check`, the platform's condition evaluator | The tests that the step's guard lists. The check reads the whole request, so the step names no inputs |
| Component contract | `contract`, a transform or a side effect of the domain, whose interface the step calls (`CC`) | The component that its realization binding names |
| Service request | `ask`, another member's interactive service contract, with the reply fields it uses in `gives` | The one workflow of that member that answers it |

**A workflow may use any mix of the forms.** Most workflows only read and change records, so they hold
state operations and call no component at all.

## Rules within the declaration

**A workflow never loops.** Each step's `next` names a later step or ends the workflow, so a checker finds every reachable outcome.

**Each step's inputs come from declared references (EX-7).** A step declares every required input of the transform or side effect it calls. An input from `request` names a field of the workflow's `intent.inputs`. An input from a step names that step's identity. The step routes an outcome to this one, and each such outcome gives the output. The value holds what the input holds. Construction refuses any other input under `step_input_unresolved` (`platform::PPCN_EXECUTION_MODEL#EX-7`).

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
- **K4: an optional input states its value when empty.** The runtime fills an empty entry with it. An
  entry of only white space counts as empty, for every input.
- **I1: an input that names a record says which record type.** Each input that holds a
  `reference` names in `of` a record type construction has admitted.
- **I2: an input found by a field names a field unique within the service.** An input that names
  `by` names in `of` a record type, and `by` is a field of that type unique within the service.
  Before the run, the runtime finds the one record whose field holds the input's value, in the form the
  record type keeps that field in. A value no record holds stays as given, so the run finds nothing (D141).
- **K10: a workflow that changes an existing record names it in `key`.** Each record type the
  intent moves `from` a state is the `of` of the input that `key` names. That input holds a
  `reference`. The runtime and its readers find the record by that one input. A change that says
  `every` moves all the records of one owner, as closing every wallet of one user does. The key
  then names the owner, and `every` names the required reference field that holds it. The run
  calls the state operation once for each such record in the `from` state, and commits them
  together. No event carries such a record, and no request is about one (D158).
- **K9: a check step runs at least one test.** Its guard lists them. Construction refuses a check step with
  no test, because that step would pass every request. A test of the workflow's own gives its check and its words. A shared one names a
  condition over a value that the domain's own constitution states, and the entries it tests.
- **K15: a workflow tests each entry whose word its domain tests.** Such an entry names the test in `word`.
  Construction refuses a workflow that takes the entry and leaves its test out, and one that runs a shared test on
  another entry.

**Each start path holds one trigger, and a grant of its name.**

- **T1: a path has a name and a trigger of its own.** Construction refuses two paths of one name, a path that
  holds no trigger or more than one, and a second command path. A command's path is named `command`.
  Construction also refuses two paths that take the same event, request, reply or deadline. The listener gives each arrival to one path of a workflow, so the second path would never hear
  it (IA-8). Two replies of one contract with different outcomes are different triggers. Each path fills
  every required input of the intent, and names no input the intent lacks.
- **T3: a grant fits its start path.** A command's grant names the people and roles it admits, and the facts it
  needs about them. A service request's grant names the member that may ask. An event, a reply and a deadline
  bring no caller, so their grants name nobody.
- **T2: a path fills each input from one place.** An event path takes an input from a record the event
  carries, from a field the event carries with that record, or from a fixed value. A service path takes an
  input from a field of the request, or from a fixed value the serving domain chooses (D142).
- **T4: an operation has a name of its own.** Its `operation_identity` is a word such as
  `shop.cancel_order`. The word is no artifact's identity, and no other workflow of the domain takes it. So
  each name a caller gives leads to one workflow.
- **C1: an event finds the record a run advances through the key.** An event path into a workflow
  that names a `key` fills that input from a record the event carries, of the key's type, and never
  from a field.
- **W1: a join waits on a record the workflow reads.** The record an event path's `when` names is
  one the event carries. Its type is among the workflow's reads or the records it changes, and each
  state `in` lists is a state of that type's lifecycle.
- **W2: every arrival has an answer.** A path with a `when` leaves some states out. Construction works out
  each state in which the event or the reply can find its record. Some path takes it there, or this path
  says why it does not. A reply counts only for the latest request, so construction leaves out the states a
  record reaches only after the domain asks again.
- **D1: a deadline waits in a state a record can leave.** A deadline path names a state of its record
  type's lifecycle that is not final, waits a positive number of seconds, and fills the workflow's
  `key`, of that record type, with the record that waited.

**A path may take another member's published event.** The domain's snapshot holds no other member's
artifact, so construction leaves the address to the federation. The manifest lists the subscription,
and construction checks it against the publisher's sealed binding (laws F3 and F4). Such a path waits
on no state, because the record belongs to the other member.

**A grant permits the start path of its name.** The owner approves each grant with its `reason`. A trigger no
path names starts nothing, and the execution record names the grant that admitted or refused a run.

- **U2: a command admits people and roles, and a service request a member.** Another member never calls by
  command. It starts a workflow by a service request, a reply or a published event, so the federation's
  manifest judges every start that crosses members. Each actor belongs to the domain, because a domain's
  snapshot holds only its own.
- **U3: a grant's condition is its own domain's.** The constitution that `refuses_when` names belongs to the
  domain, and states the condition over an event for the workflow's operation.
- **G5: a command needs the facts the constitution sets.** The constitution sets the facts, because they
  depend on the harm a wrong caller could do. When the domain's binding seals, the identification of each
  actor the command admits proves them all. `platform::PPCN_MODEL_RULES` holds the rule, because only the
  binding says how the platform knows an actor.
- **G7: the constitution says whether a role may act on its holder's own record.** Construction finds each
  workflow that a role may start and that changes a record about a person. It refuses the workflow until
  exactly one separation of the constitution answers for it.
- **S13: an account is found by a field that names a person.**

**The runtime settles who asks before anything else.** It checks the facts first, then the role, then the
caller's account and the records it owns, then the constitution's separations. The workflow's rules and
guards come after. So a caller who only states a name never learns who holds a role.

**Nothing starts before the domain's binding seals.** Until then the platform knows none of the domain's
actors, and the sealed plan names no workflow that may start.

**The subdomain bounds what a workflow takes and changes.**

- **M1: a workflow names one subdomain of its own domain.**
- **M2: a workflow changes only its own subdomain's record types.** Each record type its intent
  affects belongs to its subdomain. So each run commits inside one subdomain, and a workflow owns only
  transitions of its own subdomain.
- **M5: a workflow declares every record type it reads.** Each read names a record type of its own
  domain. A read into another subdomain is a dependency, and the inspector lists it. The runtime
  refuses a read the workflow does not declare.

**A workflow announces one event.** The declaration requires it, so a committed run always has a fact to report.

- **E1: an event that carries nothing takes the name of an outcome.** The run announces it when it ends in
  that outcome.
- **V1: an event that carries a record names its subject.** The subject names one of the event's
  carried records. With one carried record, the machine names it. With several, the designer does.
- **V2: an event carries only records its workflow changes.** Each carried value is a reference to a record
  type, in `of`, and the workflow's intent affects that type.
- **V3: a carried field belongs to its record type.** Each name in a carried record's `with` is a
  field of the record type it references.
- **V4: an event carries no field that a workflow erases.** Construction refuses an event whose `with`
  names a field that a workflow's intent erases. The trail keeps every event, and the relay
  copies an event into other members' trails. So a value that can be erased stays in its record, and
  never enters a trail or another member.

**A workflow reaches records only through state operation steps (D104).** It may hold no component
at all: a check step and its state steps are enough.

- **S1: a step takes one form.** Each step names exactly one of a transform or side effect in `contract`, the
  condition evaluator in `check`, a state operation in `state`, or an interactive service contract in `ask`.
  The platform profile lists the forms it admits, and construction refuses any other.
- **S2: each platform operation a step calls is one a run may call.** A `state` names a state operation that
  a run calls, and its `record_type` names a record type. A `check` names the door that realizes the check.
- **S3: a change names a record type the intent affects.** A state step that creates, updates or
  deletes names a record type in `intent.affects`, so the step takes a transition its workflow owns
  (K2). A read names one in `intent.affects` or `intent.reads`.
- **S4: an erasure names only fields the intent erases.** A state step's `erases` lists only fields
  that the intent's `affects` entry for its record type lists in `erases`.
- **S5: a guard tests only what it may.** The guard of a rule check lists `tests`, and one before a state operation lists its
  alternatives in `any_of`, and the step acts when one holds. An alternative tests the caller's name
  (`caller_is`), a field of the record against the caller (`field` and `equals`), or the record's
  lifecycle state (`in_state`). Each field it names is a field of the step's record type. The
  definition admits no other test.
- **G10: whose record it is comes before everything else about it.** A workflow whose guard compares the
  caller with a field of an existing record asks that first. Its first step reads the record under that guard,
  shows nothing it does not need, and only then a check, a request or a component runs. So a stranger hears
  nothing about the entries they sent (`3g` §5). The step that changes the record tests the guard again.
- **S13: a guard compares the caller only with a field that names a person, or with a name that awaits
  its proof.** The record type marks the first with `names_principal` and the second with `awaits_proof`.
  An account needs the first.
- **S7: a state step's inputs are fields of its record type.** Each input names a field of the
  step's record type, and takes its value from `request` and a field of `intent.inputs`, or from an
  earlier step, by its identity. A read gives only the fields it shows. The platform supplies the
  record type, the record's identity from `intent.key`, and the caller.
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
  the workflow uses, and never `request`, the word an input uses for the request itself. Each route's `next`
  names one of the workflow's steps by that identity, and no route leads back to a step that ran. So every run
  reaches an end. A workflow may therefore call one state
  operation several times, as a registration creates several records in one transaction.
- **S12: a step routes every outcome its operation gives.** Each outcome that the transform, the side effect,
  the evaluator or the state operation declares has exactly one route, and `on` names no other. So a run always
  knows where an outcome leads, a failure included.

**Q1: a request rests on what the workflow does.** Each request names one of the workflow's own
outcomes in `on`, names in `about` the object word of a record type its intent affects, and takes
each field from an input of its intent or from `reference`. An input that names a record crosses
as the provider's own reference for it, so no record's identity leaves its domain.

**A1: a workflow owns its members.** Each transform and side effect it steps through, and each service contract
it serves, belong to no other workflow. The field that names each one counts it: `reached_by: exactly_one`.
The eight state operations and the condition evaluator serve every workflow.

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
    operation_identity: {position: 3, required: true, holds: word}
    refuses_with: {position: 4, required: true, holds: text}
    returns:
      position: 5
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        output: {position: 1, required: true, holds: word}
        to: {position: 2, required: true, holds: text}
    TI:
      position: 6
      required: true
      holds: list
      min_items: 1
      unique: path
      of: mapping
      fields:
        path: {position: 1, required: true, holds: word}
        command:
          position: 2
          required: false
          holds: mapping
          fields:
            normalization:
              position: 1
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
            event: {position: 1, required: true, holds: fragment, to_kind: atomic_workflow, fragment: EV, crosses: true}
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
    GS:
      position: 7
      required: true
      holds: list
      min_items: 1
      unique: path
      of: mapping
      fields:
        path: {position: 1, required: true, holds: word}
        actors: {position: 2, required: false, holds: list, min_items: 1, of: reference, to_kind: actor, reached_by: any}
        needs: {position: 3, required: false, holds: list, of: one_of, values: [controls_the_address, holds_the_key, one_principal_per_person]}
        account:
          position: 4
          required: false
          holds: mapping
          fields:
            record_type: {position: 1, required: true, holds: reference, to_kind: record_type, reached_by: any}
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
            record_type: {position: 2, required: true, holds: reference, to_kind: record_type, reached_by: any}
        from: {position: 6, required: false, holds: reference, to_kind: actor, reached_by: any}
        refuses_when:
          position: 7
          required: false
          holds: mapping
          fields:
            constitution: {position: 1, required: true, holds: reference, to_kind: domain_constitution, reached_by: any}
            condition: {position: 2, required: true, holds: word}
        reason: {position: 8, required: true, holds: text}
    ST:
      position: 8
      required: true
      holds: list
      min_items: 1
      unique: step
      of: mapping
      fields:
        step: {position: 1, required: true, holds: word}
        contract: {position: 2, required: false, holds: reference, to_kind: [transform, side_effect], reached_by: exactly_one}
        check: {position: 3, required: false, holds: reference, to_kind: door, reached_by: any}
        state: {position: 4, required: false, holds: reference, to_kind: state_operation, reached_by: any}
        record_type: {position: 5, required: false, holds: reference, to_kind: record_type, reached_by: any}
        ask: {position: 6, required: false, holds: reference, to_kind: service_contract, reached_by: any, crosses: true}
        inputs:
          position: 7
          required: false
          holds: list
          min_items: 1
          of: mapping
          fields:
            input: {position: 1, required: true, holds: word}
            from: {position: 2, required: true, holds: word}
            field: {position: 3, required: true, holds: word}
        erases: {position: 8, required: false, holds: list, min_items: 1, of: word}
        visible: {position: 9, required: false, holds: list, of: word}
        at_most: {position: 10, required: false, holds: number}
        answers: {position: 11, required: false, holds: word}
        states: {position: 12, required: false, holds: list, min_items: 1, of: word}
        when_none: {position: 13, required: false, holds: one_of, values: [lists_nothing, lists_every_record]}
        gives: {position: 14, required: false, holds: field_definitions}
        on:
          position: 15
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            outcome:
              position: 1
              required: true
              holds: either
              options:
                - {holds: word}
                - {holds: list, min_items: 2, of: word}
            next:
              position: 2
              required: true
              holds: either
              options:
                - {holds: word}
                - holds: mapping
                  fields:
                    end: {position: 1, required: true, holds: word}
    GD:
      position: 9
      required: false
      holds: list
      min_items: 1
      unique: step
      of: mapping
      fields:
        step: {position: 1, required: true, holds: word}
        any_of:
          position: 2
          required: false
          holds: list
          min_items: 1
          of: mapping
          fields:
            caller_is: {position: 1, required: false, holds: text}
            field: {position: 2, required: false, holds: word}
            equals: {position: 3, required: false, holds: one_of, values: [caller]}
            in_state: {position: 4, required: false, holds: list, min_items: 1, of: word}
        tests:
          position: 3
          required: false
          holds: list
          min_items: 1
          unique: guard
          of: mapping
          fields:
            guard: {position: 1, required: true, holds: word}
            check: {position: 2, required: false, holds: text}
            says: {position: 3, required: false, holds: text}
            constitution: {position: 4, required: false, holds: reference, to_kind: domain_constitution, reached_by: any}
            entries: {position: 5, required: false, holds: list, min_items: 1, of: word}
    TE:
      position: 10
      required: true
      holds: list
      min_items: 1
      unique: outcome
      of: mapping
      fields:
        outcome: {position: 1, required: true, holds: word}
        result_class: {position: 2, required: true, holds: one_of, values: [accepted, refused, unavailable]}
        says: {position: 3, required: false, holds: text}
        adds:
          position: 4
          required: false
          holds: mapping
          fields:
            when: {position: 1, required: true, holds: text}
            words: {position: 2, required: true, holds: text}
    EV:
      position: 11
      required: true
      holds: mapping
      fields:
        event: {position: 1, required: true, holds: word}
        meaning: {position: 2, required: false, holds: text}
        subject: {position: 3, required: false, holds: word, listed_in: EV.carries}
        carries: {position: 4, required: true, holds: field_definitions}
        published: {position: 5, required: false, holds: yes_no}
    RQ:
      position: 12
      required: false
      holds: list
      min_items: 1
      unique: request
      of: mapping
      fields:
        request: {position: 1, required: true, holds: word}
        contract: {position: 2, required: true, holds: reference, to_kind: service_contract, reached_by: any, crosses: true}
        on: {position: 3, required: true, holds: word}
        about: {position: 4, required: true, holds: word}
        takes:
          position: 5
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            field: {position: 1, required: true, holds: word}
            from: {position: 2, required: true, holds: word}
    provenance:
      position: 13
      required: true
      holds: mapping
      fields:
        rules: {position: 1, required: true, holds: identity}
        from:
          position: 2
          required: true
          holds: list
          min_items: 1
          of: mapping
          fields:
            rule: {position: 1, required: true, holds: word}
            digest: {position: 2, required: true, holds: digest}
  closed: true
  trace_fields: [provenance]
  fragments:
    - {fragment: TI, named_by: path, count: exactly_one}
    - {fragment: GS, named_by: path, count: exactly_one, for_each: TI}
    - {fragment: ST, named_by: step, count: exactly_one}
    - {fragment: GD, named_by: step, count: at_most_one, for_each: ST}
    - {fragment: TE, named_by: outcome, count: exactly_one}
    - {fragment: EV, named_by: event, count: exactly_one}
    - {fragment: RQ, named_by: request, count: at_most_one}
  conditions:
    - condition: resolved_step
      over: block
      each: 'as_list(get(x, "declaration.ST"))'
      check: 'size(["contract", "check", "state", "ask"].filter(k, get(it, k) != null)) == 1'
      at: declaration.ST
      says: '"S1: a step of " + x.envelope.identity + " names a transform or side effect, a rule check, a state operation or a service it asks, and exactly one"'
    - condition: resolved_step
      over: block
      each: 'distinct(as_list(get(x, "declaration.ST")).map(s, get(s, "contract") != null ? "component_contract" : (get(s, "check") != null ? "rule_check" : (get(s, "state") != null ? "state_operation" : "service_request"))))'
      check: 'profile_id in admitted && it in as_list(get(admitted[profile_id], "declaration.call_forms"))'
      at: declaration.ST
      says: '"S1: a step of " + x.envelope.identity + " takes the form " + it + ", which the platform profile does not admit"'
    - condition: resolved_step
      over: block
      let:
        - name: routes
          value: 'flatten(as_list(get(x, "declaration.ST")).map(s, flatten(as_list(get(s, "on")).map(o, (size(as_list(get(o, "outcome"))) > 0 ? o.outcome : [get(o, "outcome")]).map(w, {"step": get(s, "step"), "outcome": w, "next": get(o, "next")})))))'
      each: 'as_list(get(x, "declaration.ST"))'
      check: '(get(it, "ask") != null) == (get(it, "gives") != null) && (get(it, "ask") == null || routes.exists(r, r.step == get(it, "step") && r.outcome == "no_reply"))'
      at: declaration.ST
      says: '"S11: a step of " + x.envelope.identity + " asks a service without naming the fields it uses or routing no_reply, or names gives without asking"'
    - condition: resolved_step
      over: block
      each: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "state") != null)'
      check: 'get(it, "record_type") != null && it.state in admitted && admitted[it.state].declaration.called_by == "run"'
      at: declaration.ST
      says: '"S2: " + x.envelope.identity + " calls " + it.state + ", and a state step calls a state operation a run calls, on a record type it names"'
    - condition: resolved_step
      over: block
      each: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "check") != null)'
      check: 'it.check in admitted && get(admitted[it.check], "declaration.realizes.form") == "check" && get(it, "inputs") == null'
      at: declaration.ST
      says: '"S2: " + x.envelope.identity + " checks its request with " + it.check + ", and a check step names the door that realizes a check, and no inputs, since a check reads the whole request"'
    - condition: declared_transition
      over: block
      each: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "state") != null && s.state in admitted && admitted[s.state].declaration.verb != "read")'
      check: 'as_list(get(x, "declaration.intent.affects")).exists(a, a.target == get(it, "record_type"))'
      at: declaration.ST
      says: '"S3: " + x.envelope.identity + " calls " + it.state + " on " + string(get(it, "record_type")) + ", which its intent does not affect"'
    - condition: declared_reads
      over: block
      each: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "state") != null && s.state in admitted && admitted[s.state].declaration.verb == "read")'
      check: 'as_list(get(x, "declaration.intent.affects")).exists(a, a.target == get(it, "record_type")) || get(it, "record_type") in as_list(get(x, "declaration.intent.reads"))'
      at: declaration.ST
      says: '"S3: " + x.envelope.identity + " reads " + string(get(it, "record_type")) + ", which its intent neither affects nor reads"'
    - condition: erasable_fields
      over: block
      each: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "erases") != null)'
      check: 'it.erases.all(f, as_list(get(x, "declaration.intent.affects")).exists(a, a.target == get(it, "record_type") && f in as_list(get(a, "erases"))))'
      at: declaration.ST
      says: '"S4: " + x.envelope.identity + " erases a field of " + string(get(it, "record_type")) + " that its intent does not erase"'
    - condition: closed_contract
      over: block
      let:
        - name: steps
          value: 'as_list(get(x, "declaration.ST"))'
      each: 'as_list(get(x, "declaration.GD")).filter(g, get(g, "tests") == null && steps.exists(s, get(s, "step") == get(g, "step"))).map(g, {"step": string(get(g, "step")), "any_of": as_list(get(g, "any_of")), "record_type": lookup(steps, "step", get(g, "step"), "record_type")})'
      check: 'it.record_type != null && (!(it.record_type in admitted) || it.any_of.all(g, (get(g, "field") == null) == (get(g, "equals") == null) && (get(g, "field") == null || admitted[it.record_type].declaration.fields.exists(f, f.name == g.field)) && (get(g, "caller_is") != null || get(g, "field") != null || get(g, "in_state") != null)))'
      at: declaration.GD
      says: '"S5: " + x.envelope.identity + "#GD/" + it.step + (it.record_type == null ? " guards a step that acts on no record" : " tests something other than the caller, a field of " + it.record_type + " against the caller, or its state")'
    - condition: owner_checked
      over: block
      let:
        - name: steps
          value: 'as_list(get(x, "declaration.ST"))'
      each: 'flatten(as_list(get(x, "declaration.GD")).map(g, {"step": string(get(g, "step")), "any_of": as_list(get(g, "any_of")), "record_type": lookup(steps, "step", get(g, "step"), "record_type")}).filter(g, g.record_type in admitted).map(g, g.any_of.filter(a, get(a, "field") != null).map(a, {"step": g.step, "type": g.record_type, "field": a.field})))'
      check: 'as_list(get(admitted[it.type], "declaration.fields")).exists(f, f.name == it.field && (get(f, "names_principal") == true || get(f, "awaits_proof") == true))'
      at: declaration.GD
      says: '"S13: " + x.envelope.identity + "#GD/" + it.step + " compares the caller with " + it.field + ", and " + it.type + " says neither that it names a person nor that it awaits their proof"'
    - condition: resolved_step
      over: block
      check: '!as_list(get(x, "declaration.ST")).exists(s, get(s, "step") == "request")'
      at: declaration.ST
      says: '"S6: " + x.envelope.identity + " names a step request, the word an input uses for the request itself"'
    - condition: routed_outcome
      over: block
      let:
        - name: routes
          value: 'flatten(as_list(get(x, "declaration.ST")).map(s, flatten(as_list(get(s, "on")).map(o, (size(as_list(get(o, "outcome"))) > 0 ? o.outcome : [get(o, "outcome")]).map(w, {"step": get(s, "step"), "outcome": w, "next": get(o, "next")})))))'
      each: 'routes.filter(r, get(r, "next.end") == null)'
      check: 'as_list(get(x, "declaration.ST")).exists(s, get(s, "step") == get(it, "next"))'
      at: declaration.ST
      says: '"S6: " + x.envelope.identity + " routes " + string(it.outcome) + " to " + string(get(it, "next")) + ", which is none of its steps"'
    - condition: routed_outcome
      over: block
      let:
        - name: routes
          value: 'flatten(as_list(get(x, "declaration.ST")).map(s, flatten(as_list(get(s, "on")).map(o, (size(as_list(get(o, "outcome"))) > 0 ? o.outcome : [get(o, "outcome")]).map(w, {"step": get(s, "step"), "outcome": w, "next": get(o, "next")})))))'
      each: 'as_list(get(x, "declaration.ST")).map(s, {"step": get(s, "step"), "at": get(s, "contract") != null ? "declaration.CC.outcomes" : "declaration.outcomes", "runs": string(get(s, "contract") != null ? s.contract : (get(s, "check") != null ? s.check : get(s, "state")))}).filter(s, s.runs in admitted).map(s, {"step": s.step, "gives": as_list(get(admitted[s.runs], s.at)).map(o, o.outcome), "routes": routes.filter(r, r.step == s.step).map(r, r.outcome)})'
      check: 'size(duplicates(it.routes)) == 0 && sorted(it.routes) == sorted(it.gives)'
      at: declaration.ST
      says: '"S12: the step " + string(it.step) + " of " + x.envelope.identity + " routes " + join(it.routes, ", ") + ", and its operation gives " + join(it.gives, ", ")'
    - condition: declared_transition
      over: block
      each: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "state") != null && s.state in admitted && admitted[s.state].declaration.verb != "read")'
      check: 'as_list(get(x, "declaration.intent.affects")).filter(a, a.target == get(it, "record_type")).all(a, (admitted[it.state].declaration.verb == "create") == (get(a, "from") == null))'
      at: declaration.ST
      says: '"S8: " + x.envelope.identity + " calls " + it.state + ", whose verb does not take the transition its intent declares on " + string(get(it, "record_type"))'
    - condition: closed_contract
      over: block
      each: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "state") != null && get(s, "record_type") in admitted)'
      check: 'as_list(get(it, "inputs")).all(i, admitted[it.record_type].declaration.fields.exists(f, f.name == i.input) && (i.from == "request" ? i.field in keys(get(x, "declaration.intent.inputs")) : as_list(get(x, "declaration.ST")).exists(s, get(s, "step") == i.from && (get(s, "visible") == null || i.field in s.visible))))'
      at: declaration.ST
      says: '"S7: " + x.envelope.identity + " gives " + string(get(it, "state")) + " an input that is no field of " + it.record_type + ", or that resolves to nothing"'
    - condition: closed_contract
      over: block
      each: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "state") != null && s.state in admitted)'
      check: '(get(it, "visible") != null) == (admitted[it.state].declaration.verb == "read") && (get(it, "at_most") == null || get(it, "visible") != null) && (admitted[it.state].declaration.verb == "read" || (get(it, "answers") == null && get(it, "states") == null && get(it, "when_none") == null))'
      at: declaration.ST
      says: '"S9: " + x.envelope.identity + " calls " + it.state + ", and only a read names the fields it shows and how many"'
    - condition: closed_contract
      over: block
      each: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "visible") != null && get(s, "record_type") in admitted)'
      check: 'as_list(it.visible).all(v, admitted[it.record_type].declaration.fields.exists(f, f.name == v))'
      at: declaration.ST
      says: '"S9: " + x.envelope.identity + " shows a field that is no field of " + it.record_type'
    - condition: closed_contract
      over: block
      each: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "state") != null && s.state in admitted && (admitted[s.state].declaration.verb == "create" || get(s, "at_most") != null))'
      check: 'as_list(lookup(as_list(get(x, "declaration.GD")), "step", get(it, "step"), "any_of")).all(g, get(g, "in_state") == null && (get(g, "field") == null || (admitted[it.state].declaration.verb == "create" && as_list(get(it, "inputs")).exists(i, i.input == g.field))))'
      at: declaration.GD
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
    - condition: lasting_event_fields
      over: block
      when: 'get(x, "declaration.EV.event") != null && size(keys(get(x, "declaration.EV.carries"))) == 0'
      check: 'as_list(get(x, "declaration.TE")).exists(o, get(o, "outcome") == x.declaration.EV.event)'
      at: declaration.EV
      says: '"E1: " + x.envelope.identity + " announces " + string(x.declaration.EV.event) + ", which carries nothing and takes the name of none of its outcomes, so it never announces"'
    - condition: lasting_event_fields
      over: block
      check: 'size(keys(get(x, "declaration.EV.carries"))) == 0 || get(x, "declaration.EV.subject") != null'
      at: declaration.EV
      says: '"V1: the event of " + x.envelope.identity + " carries " + join(sorted(keys(get(x, "declaration.EV.carries"))), ", ") + ", and names no subject"'
    - condition: lasting_event_fields
      over: block
      each: 'keys(get(x, "declaration.EV.carries")).map(c, {"record": c, "holds": get(x.declaration.EV.carries[c], "holds"), "of": get(x.declaration.EV.carries[c], "of")})'
      check: 'it.holds == "reference" && it.of in admitted && admitted[it.of].envelope.kind == "record_type" && as_list(get(x, "declaration.intent.affects")).exists(a, a.target == it.of)'
      at: declaration.EV
      says: '"V2: the event of " + x.envelope.identity + " carries " + it.record + ", which references no record type the workflow changes"'
    - condition: lasting_event_fields
      over: block
      each: 'keys(get(x, "declaration.EV.carries")).filter(c, get(x.declaration.EV.carries[c], "of") in admitted)'
      check: 'as_list(get(x.declaration.EV.carries[it], "with")).all(f, as_list(get(admitted[x.declaration.EV.carries[it].of], "declaration.fields")).exists(g, g.name == f))'
      at: declaration.EV
      says: '"V3: the event of " + x.envelope.identity + " carries fields of " + it + " that its record type does not declare"'
    - condition: lasting_event_fields
      over: block
      each: 'keys(get(x, "declaration.EV.carries")).filter(c, get(x.declaration.EV.carries[c], "of") in admitted)'
      check: 'as_list(get(x.declaration.EV.carries[it], "with")).all(f, !artifacts("atomic_workflow").exists(w, as_list(get(w, "declaration.intent.affects")).exists(a, a.target == x.declaration.EV.carries[it].of && f in as_list(get(a, "erases")))))'
      at: declaration.EV
      says: '"V4: the event of " + x.envelope.identity + " carries a field of " + it + " that a workflow erases, and no event may carry one"'
    - condition: check_has_rules
      over: block
      let:
        - name: guards
          value: 'as_list(get(x, "declaration.GD"))'
      each: 'as_list(get(x, "declaration.ST"))'
      check: 'get(it, "check") != null ? guards.exists(g, get(g, "step") == get(it, "step") && get(g, "any_of") == null && size(as_list(get(g, "tests"))) > 0) : !guards.exists(g, get(g, "step") == get(it, "step") && get(g, "tests") != null)'
      at: declaration.GD
      says: '"K9: " + x.envelope.identity + "#GD/" + string(get(it, "step")) + (get(it, "check") != null ? " checks the request and lists no test of it" : " lists tests of the request, and its step checks none")'
    - condition: check_has_rules
      over: block
      let:
        - name: takes
          value: 'keys(get(x, "declaration.intent.inputs"))'
      each: 'flatten(as_list(get(x, "declaration.GD")).map(g, as_list(get(g, "tests"))))'
      check: 'get(it, "constitution") == null ? get(it, "check") != null && get(it, "says") != null && get(it, "entries") == null : get(it, "check") == null && get(it, "says") == null && as_list(get(it, "entries")).all(e, e in takes) && artifacts("domain_constitution").exists(c, c.envelope.identity == it.constitution && identity_namespace(c.envelope.identity) == identity_namespace(x.envelope.identity) && as_list(get(c, "declaration.conditions")).exists(r, get(r, "over") == "value" && get(r, "condition") == it.guard))'
      at: declaration.GD
      says: '"K9: " + x.envelope.identity + " runs the test " + string(get(it, "guard")) + ", which gives neither its own check and words, nor a condition over a value of its own domain constitution with the entries it tests"'
    - condition: check_has_rules
      over: block
      let:
        - name: takes
          value: 'get(x, "declaration.intent.inputs")'
        - name: words
          value: 'keys(takes).filter(k, get(takes[k], "word") != null).map(k, k + " with " + string(takes[k].word))'
        - name: runs
          value: 'flatten(flatten(as_list(get(x, "declaration.GD")).map(g, as_list(get(g, "tests")).filter(t, get(t, "constitution") != null).map(t, as_list(get(t, "entries")).map(e, e + " with " + string(get(t, "guard")))))))'
      each: 'distinct(words + runs)'
      check: 'it in words && it in runs'
      at: declaration.GD
      says: '"K15: " + x.envelope.identity + (it in words ? " takes " + it + " as its word, and never tests it" : " tests " + it + ", which is not the word of that entry")'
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
      check: '!values(get(x, "declaration.EV.carries")).exists(c, get(c, "of") == it.target) && !as_list(get(x, "declaration.RQ")).exists(r, r.about == get(admitted[it.target], "declaration.object"))'
      at: declaration.intent.affects
      says: '"K10: " + x.envelope.identity + " changes every " + it.target + " of one owner, so no event carries one of them and no request is about one"'
    - condition: path_has_grant
      over: block
      check: 'as_list(get(x, "declaration.TI")).all(p, size(["command", "event", "deadline", "service", "reply"].filter(k, get(p, k) != null)) == 1 && (get(p, "command") != null) == (get(p, "path") == "command"))'
      at: declaration.TI
      says: '"T1: " + x.envelope.identity + " holds a start path that is not exactly one command, event, deadline, service or reply, or a command path of another name than command"'
    - condition: path_has_grant
      over: block
      let:
        - name: starts
          value: 'as_list(get(x, "declaration.TI"))'
      each: 'as_list(get(x, "declaration.GS")).filter(g, starts.exists(p, get(p, "path") == get(g, "path"))).map(g, {"path": string(get(g, "path")), "grant": g, "command": lookup(starts, "path", get(g, "path"), "command") != null, "service": lookup(starts, "path", get(g, "path"), "service") != null})'
      check: '["actors", "needs"].all(k, (get(it.grant, k) != null) == it.command) && ["account", "on_record"].all(k, get(it.grant, k) == null || it.command) && (get(it.grant, "from") != null) == it.service'
      at: declaration.GS
      says: '"T3: " + x.envelope.identity + "#GS/" + it.path + (it.command ? " grants a command, so it names people or roles and the facts it needs about them, and no member" : (it.service ? " grants a service request, so it names the one member that may ask, and nobody else" : " grants a start that brings no caller, so it names nobody"))'
    - condition: path_fills_inputs
      over: block
      let:
        - name: takes
          value: 'as_list(get(x, "declaration.TI")).filter(p, get(p, "command") == null).map(p, join(["event.event", "service.contract", "reply.contract", "reply.outcome", "deadline.record", "deadline.state", "deadline.after"].map(k, string(get(p, k))), " "))'
      check: 'size(duplicates(takes)) == 0'
      at: declaration.TI
      says: '"T1: " + x.envelope.identity + " holds two start paths that take the same event, request, reply or deadline, and only one of them would hear it"'
    - condition: path_fills_inputs
      over: block
      each: 'as_list(get(x, "declaration.TI")).map(p, {"path": get(p, "path"), "inputs": flatten(["command.normalization", "event.inputs", "deadline.inputs", "service.inputs", "reply.inputs"].map(k, as_list(get(p, k)))).map(i, get(i, "input"))})'
      check: 'keys(x.declaration.intent.inputs).filter(k, get(x.declaration.intent.inputs[k], "required") == true).all(k, k in it.inputs) && it.inputs.all(k, k in keys(x.declaration.intent.inputs))'
      at: declaration.TI
      says: '"T1: the start path " + string(it.path) + " of " + x.envelope.identity + " leaves a required input of its intent unfilled, or fills an input its intent lacks"'
    - condition: path_fills_inputs
      over: block
      let:
        - name: events
          value: 'artifacts("atomic_workflow").map(w, {"address": w.envelope.identity + "#EV/" + string(get(w, "declaration.EV.event")), "carries": get(w, "declaration.EV.carries")})'
      each: 'as_list(get(x, "declaration.TI")).filter(p, get(p, "event") != null)'
      check: 'as_list(get(it, "event.inputs")).all(i, (get(i, "carried") != null) != (get(i, "value") != null) && (get(i, "field") == null || get(i, "carried") != null)) && (get(it, "event.when") == null || events.exists(e, e.address == get(it, "event.event")))'
      at: declaration.TI
      says: '"T2: " + x.envelope.identity + " fills an input of " + string(get(it, "path")) + " from neither or both a carried record and a fixed value, or waits on the state of another member record"'
    - condition: path_fills_inputs
      over: block
      each: 'as_list(get(x, "declaration.TI")).filter(p, get(p, "service") != null)'
      check: 'as_list(get(it, "service.inputs")).all(i, (get(i, "field") != null) != (get(i, "value") != null))'
      at: declaration.TI
      says: '"T2: " + x.envelope.identity + " takes an input from " + string(get(it, "service.contract")) + " that names neither or both a field and a fixed value"'
    - condition: path_fills_inputs
      over: block
      let:
        - name: events
          value: 'artifacts("atomic_workflow").map(w, {"address": w.envelope.identity + "#EV/" + string(get(w, "declaration.EV.event")), "carries": get(w, "declaration.EV.carries")})'
      each: 'flatten(as_list(get(x, "declaration.TI")).filter(p, events.exists(e, e.address == get(p, "event.event"))).map(p, as_list(get(p, "event.inputs")).filter(i, get(i, "carried") != null).map(i, {"event": p.event.event, "carries": lookup(events, "address", p.event.event, "carries"), "carried": i.carried, "field": get(i, "field")})))'
      check: 'it.carried in keys(it.carries) && (it.field == null || it.field in as_list(get(it.carries, it.carried + ".with")))'
      at: declaration.TI
      says: '"T2: " + x.envelope.identity + " takes an input from " + it.event + " that the event does not carry"'
    - condition: one_operation_name
      over: block
      when: 'get(x, "declaration.operation_identity") != null'
      check: '!matches(string(x.declaration.operation_identity), "::") && !artifacts("atomic_workflow").exists(w, w.envelope.identity != x.envelope.identity && get(w, "declaration.operation_identity") == x.declaration.operation_identity)'
      at: declaration.operation_identity
      says: '"T4: " + x.envelope.identity + " offers the operation " + string(x.declaration.operation_identity) + ", and an operation has a name of its own, which no artifact and no other workflow bears"'
    - condition: path_fills_inputs
      over: block
      let:
        - name: events
          value: 'artifacts("atomic_workflow").map(w, {"address": w.envelope.identity + "#EV/" + string(get(w, "declaration.EV.event")), "carries": get(w, "declaration.EV.carries")})'
      each: 'get(x, "declaration.intent.key") != null ? as_list(get(x, "declaration.TI")).filter(p, events.exists(e, e.address == get(p, "event.event"))) : []'
      check: 'as_list(get(it, "event.inputs")).exists(i, i.input == x.declaration.intent.key && get(i, "field") == null && get(lookup(events, "address", it.event.event, "carries"), string(get(i, "carried")) + ".of") == get(x.declaration.intent.inputs[x.declaration.intent.key], "of"))'
      at: declaration.TI
      says: '"C1: " + x.envelope.identity + " starts on " + it.event.event + " and fills its key from no record the event carries of the type the key takes"'
    - condition: coherent_wait
      over: block
      let:
        - name: events
          value: 'artifacts("atomic_workflow").map(w, {"address": w.envelope.identity + "#EV/" + string(get(w, "declaration.EV.event")), "carries": get(w, "declaration.EV.carries")})'
      each: 'as_list(get(x, "declaration.TI")).filter(p, get(p, "event.when") != null && events.exists(e, e.address == get(p, "event.event"))).map(p, {"in": as_list(get(p, "event.when.in")), "of": get(lookup(events, "address", p.event.event, "carries"), string(get(p, "event.when.carried")) + ".of")})'
      check: 'it.of != null && it.of in admitted && it.in.all(st, st in as_list(get(admitted[it.of], "declaration.lifecycle.states"))) && (it.of in as_list(get(x, "declaration.intent.reads")) || as_list(get(x, "declaration.intent.affects")).exists(a, a.target == it.of))'
      at: declaration.TI
      says: '"W1: " + x.envelope.identity + " joins on a record its event does not carry, a state its lifecycle lacks, or a record type it neither reads nor changes"'
    - condition: coherent_wait
      over: block
      each: 'as_list(get(x, "declaration.TI")).filter(p, get(p, "deadline") != null)'
      check: 'get(it, "deadline.record") in admitted && get(it, "deadline.state") in as_list(get(admitted[it.deadline.record], "declaration.lifecycle.states")) && !(get(it, "deadline.state") in as_list(get(admitted[it.deadline.record], "declaration.lifecycle.final"))) && get(it, "deadline.after") > 0 && get(x, "declaration.intent.key") != null && get(x.declaration.intent.inputs[x.declaration.intent.key], "of") == it.deadline.record && as_list(get(it, "deadline.inputs")).exists(i, i.input == x.declaration.intent.key)'
      at: declaration.TI
      says: '"D1: " + x.envelope.identity + " waits in a state its record type lacks or cannot leave, for no time, or without its key taking the record"'
    - condition: grant_within_policy
      over: block
      each: 'as_list(get(x, "declaration.GS")).filter(g, get(g, "refuses_when") != null)'
      check: 'identity_namespace(it.refuses_when.constitution) == identity_namespace(x.envelope.identity) && it.refuses_when.constitution in admitted && as_list(get(admitted[it.refuses_when.constitution], "declaration.conditions")).exists(c, c.condition == it.refuses_when.condition && c.over == "event" && c.operation == get(x, "declaration.intent.operation"))'
      at: declaration.GS
      says: '"U3: " + x.envelope.identity + "#GS/" + string(get(it, "path")) + " names a condition its own constitution does not state over the event for its operation"'
    - condition: declared_interaction
      over: block
      each: 'flatten(as_list(get(x, "declaration.GS")).map(g, as_list(get(g, "actors")).map(a, {"path": get(g, "path"), "actor": a, "by": "command"}) + (get(g, "from") == null ? [] : [{"path": get(g, "path"), "actor": g.from, "by": "service"}])))'
      check: '!(it.actor in admitted) || (get(admitted[it.actor], "declaration.kind") == "member") == (it.by == "service")'
      at: declaration.GS
      says: '"U2: " + x.envelope.identity + "#GS/" + string(it.path) + (it.by == "command" ? " lets the member " + it.actor + " start the workflow by command, and a member starts one by a request, a reply or an event" : " takes a service request from " + it.actor + ", which is no member")'
    - condition: acts_kept_apart
      over: block
      let:
        - name: operation
          value: 'get(x, "declaration.intent.operation")'
        - name: naming
          value: 'artifacts("record_type").filter(r, as_list(get(r, "declaration.fields")).exists(f, get(f, "names_principal") == true)).map(r, r.envelope.identity)'
        - name: about_people
          value: 'naming + artifacts("record_type").filter(r, get(r, "declaration.object_owner") != null && as_list(get(r, "declaration.fields")).exists(f, f.name == r.declaration.object_owner && get(f, "of") in naming)).map(r, r.envelope.identity)'
        - name: answers
          value: 'flatten(artifacts("domain_constitution").map(c, as_list(get(c, "declaration.separations")))).filter(s, operation in as_list(get(s, "operations")))'
      when: 'as_list(get(x, "declaration.intent.affects")).exists(a, a.target in about_people) && as_list(get(x, "declaration.GS")).exists(g, as_list(get(g, "actors")).exists(a, a in admitted && get(admitted[a], "declaration.kind") == "role"))'
      check: 'size(answers) == 1'
      at: declaration.GS
      says: '"G7: a role may start " + x.envelope.identity + ", which changes a record about a person, and " + (size(answers) == 0 ? "no separation" : "more than one separation") + " of the constitution says whether its holder may act on their own"'
    - condition: owner_checked
      over: block
      each: 'as_list(get(x, "declaration.GS")).filter(g, get(g, "account.record_type") in admitted)'
      check: 'as_list(get(admitted[it.account.record_type], "declaration.fields")).exists(f, f.name == it.account.field && get(f, "names_principal") == true)'
      at: declaration.GS
      says: '"S13: " + x.envelope.identity + "#GS/" + string(get(it, "path")) + " finds the caller account by " + it.account.field + ", which its record type does not say names a person"'
    - condition: inputs_serve_decision
      over: block
      each: 'keys(x.declaration.intent.inputs).filter(k, get(x.declaration.intent.inputs[k], "required") == false)'
      check: 'get(x.declaration.intent.inputs[it], "when_empty") != null'
      at: declaration.intent.inputs
      says: '"K4: optional input " + it + " states no when_empty value"'
    - condition: path_fills_inputs
      over: block
      each: 'as_list(get(x, "declaration.RQ"))'
      check: 'as_list(get(x, "declaration.TE")).exists(o, get(o, "outcome") == it.on) && as_list(get(x, "declaration.intent.affects")).exists(a, a.target in admitted && get(admitted[a.target], "declaration.object") == it.about) && it.takes.all(t, t.from == "reference" || t.from in keys(get(x, "declaration.intent.inputs")))'
      at: declaration.RQ
      says: '"Q1: " + x.envelope.identity + " requests " + it.contract + " on " + it.on + " about " + it.about + ", and rests on an outcome, a record type or an input it does not have"'
    - condition: routed_outcome
      over: block
      let:
        - name: routes
          value: 'flatten(as_list(get(x, "declaration.ST")).map(s, flatten(as_list(get(s, "on")).map(o, (size(as_list(get(o, "outcome"))) > 0 ? o.outcome : [get(o, "outcome")]).map(w, {"step": get(s, "step"), "outcome": w, "next": get(o, "next")})))))'
        - name: edges
          value: 'routes.filter(r, get(r, "next.end") == null).map(r, [r.step, r.next])'
      each: 'distinct(edges.map(e, e[0]))'
      check: '!(it in reachable(edges, edges.filter(e, e[0] == it).map(e, e[1])))'
      at: declaration.ST
      says: '"S6: the step " + string(it) + " of " + x.envelope.identity + " leads back to itself, and every run reaches an end"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
