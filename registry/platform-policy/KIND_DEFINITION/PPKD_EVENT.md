# PPKD_EVENT — Kind definition: event

identity: `platform::PPKD_EVENT`

This definition sets the full rules for every event: a fact a committed run
announces. An event decides nothing. The workflow names the event it announces, and each receiver
decides for itself what the event starts. The machine generates each one from a domain's ledger, and
nobody edits it. Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Execution Model (`3a`) §8 |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `event` | Yes | The event's name (O-4) |
| `meaning` | No | One sentence for the fact the event reports (O-4). A domain answers it when its ledger does |
| `subject` | No | The carried record the fact is about, by its name in `carries` (O-4). Its identity is the event's partition key |
| `carries` | Yes | Each record the event carries, by state name. Each is a reference to its record type, and may name in `with` the fields it brings along (O-4) |
| `published` | No | `true` when other members of a federation may subscribe to the event (O-4). An event without it stays inside its domain |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

**V1: an event that carries a record names its subject.** The subject names one of the event's
carried records. With one carried record, the machine names it. With several, the designer does.

**V2: a carried record is typed.** Each carried value is a reference to a record type, in `of`.
The workflow that announces the event changes a record of that type.

**V3: a carried field belongs to its record type.** Each name in a carried record's `with` is a
field of the record type it references.

**V4: an event carries no field that a workflow erases.** Construction refuses an event whose `with`
names a field that a workflow's intent erases. The trail keeps every event, and the relay
copies an event into other members' trails. So a value that can be erased stays in its record, and
never enters a trail or another member.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_EVENT
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: event, namespace: domain, pattern: DBEV_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    event: {position: 1, required: true, holds: word}
    meaning: {position: 2, required: false, holds: text}
    subject: {position: 3, required: false, holds: word, listed_in: carries}
    carries: {position: 4, required: true, holds: field_definitions}
    published: {position: 5, required: false, holds: yes_no}
    provenance:
      position: 6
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
  conditions:
    - condition: lasting_event_fields
      over: block
      check: 'size(keys(x.declaration.carries)) == 0 || get(x, "declaration.subject") != null'
      at: declaration.subject
      says: '"V1: " + x.envelope.identity + " carries " + join(sorted(keys(x.declaration.carries)), ", ") + ", and names no subject"'
    - condition: lasting_event_fields
      over: block
      each: 'keys(x.declaration.carries)'
      check: 'get(x.declaration.carries[it], "holds") == "reference" && get(x.declaration.carries[it], "of") in admitted && admitted[x.declaration.carries[it].of].envelope.kind == "record_type"'
      at: declaration.carries
      says: '"V2: " + x.envelope.identity + " carries " + it + ", which references no record type in `of`"'
    - condition: lasting_event_fields
      over: block
      each: 'keys(x.declaration.carries).filter(c, get(x.declaration.carries[c], "of") in admitted)'
      check: 'as_list(get(x.declaration.carries[it], "with")).all(f, admitted[x.declaration.carries[it].of].declaration.fields.exists(g, g.name == f))'
      at: declaration.carries
      says: '"V3: " + x.envelope.identity + " carries fields of " + it + " that its record type does not declare"'
    - condition: lasting_event_fields
      over: block
      each: 'keys(x.declaration.carries).filter(c, get(x.declaration.carries[c], "of") in admitted)'
      check: 'as_list(get(x.declaration.carries[it], "with")).all(f, !artifacts("atomic_workflow").exists(w, as_list(get(w, "declaration.intent.affects")).exists(a, a.target == x.declaration.carries[it].of && f in as_list(get(a, "erases")))))'
      at: declaration.carries
      says: '"V4: " + x.envelope.identity + " carries a field of " + it + " that a workflow erases, and no event may carry one"'
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
