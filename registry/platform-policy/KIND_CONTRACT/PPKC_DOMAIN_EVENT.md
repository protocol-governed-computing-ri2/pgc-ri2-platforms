# PPKC_DOMAIN_EVENT — Kind contract: domain event

identity: `platform::PPKC_DOMAIN_EVENT`

This contract sets the full rules for every `domain_event` artifact: a governed fact a workflow announces. An event never triggers anything. The workflow names the
events it announces, because an event is definitional and may refer only to definitional artifacts. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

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

**V2: a carried record is typed.** Each carried value is a reference to an object type, in `of`.
The workflow that announces the event changes a record of that type.

**V3: a carried field belongs to its record type.** Each name in a carried record's `with` is a
field of the object type it references.

**V4: an event carries no field that an operation erases.** Construction refuses an event whose
`with` names a field its object type marks `erased_by`. The trail keeps every event, and the relay
copies an event into other members' trails. So a value that can be erased stays in its record, and
never enters a trail or another member.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_DOMAIN_EVENT
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: domain_event
  identity_rules:
    namespace: domain
    pattern: DBEV_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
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
    - condition: declaration_value_misfits_contract
      over: block
      check: 'size(keys(x.declaration.carries)) == 0 || get(x, "declaration.subject") != null'
      at: declaration.subject
      says: '"V1: " + x.envelope.identity + " carries " + join(sorted(keys(x.declaration.carries)), ", ") + ", and names no subject"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'keys(x.declaration.carries)'
      check: 'get(x.declaration.carries[it], "holds") == "reference" && get(x.declaration.carries[it], "of") in admitted && admitted[x.declaration.carries[it].of].envelope.kind == "object_type"'
      at: declaration.carries
      says: '"V2: " + x.envelope.identity + " carries " + it + ", which references no object type in `of`"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'keys(x.declaration.carries).filter(c, get(x.declaration.carries[c], "of") in admitted)'
      check: 'as_list(get(x.declaration.carries[it], "with")).all(f, admitted[x.declaration.carries[it].of].declaration.fields.exists(g, g.name == f))'
      at: declaration.carries
      says: '"V3: " + x.envelope.identity + " carries fields of " + it + " that its object type does not declare"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'keys(x.declaration.carries).filter(c, get(x.declaration.carries[c], "of") in admitted)'
      check: 'as_list(get(x.declaration.carries[it], "with")).all(f, !admitted[x.declaration.carries[it].of].declaration.fields.exists(g, g.name == f && has(g.erased_by)))'
      at: declaration.carries
      says: '"V4: " + x.envelope.identity + " carries a field of " + it + " that an operation erases, and no event may carry one"'
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
