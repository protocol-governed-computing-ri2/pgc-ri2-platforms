# PPKC_FEDERATION_CONSTITUTION — Kind contract: federation constitution

identity: `platform::PPKC_FEDERATION_CONSTITUTION`

This contract sets the full rules for every `federation_constitution` artifact. A federation's
constitution states the duties its members owe together, such as forgetting a person everywhere. A
federation holds one only when it creates a duty. The machine generates it from the federation's
ledger, and nobody edits it. Construction checks every such artifact against this contract, and
refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Domain Profiles (`2c`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `federation` | Yes | The federation's profile. A reference to a `federation_profile` (F-1) |
| `duties` | Yes | Each duty, in the fields below (F-5) |
| `duties[].duty` | Yes | The duty's name, as a word |
| `duties[].rule` | Yes | What each bound member must do, in one sentence |
| `duties[].concerns` | Yes | The class of data, kind of record or operation the duty is about, as a word |
| `duties[].covers` | Yes | What that class covers, in one sentence |
| `duties[].action` | Yes | One of `erase`, `keep`, `disclose`, `notify`, `withhold`, `perform` or `refrain` |
| `duties[].recipient` | No | Who learns something, for a duty to disclose, notify or withhold |
| `duties[].starts` | Yes | The `member` where the duty starts, and the `event` of that member that starts it |
| `duties[].binds` | Yes | Each member the duty binds: the `member`, the service `contract` through which it hears of the duty, and the reply outcome it `owes` |
| `duties[].within` | Yes | How many seconds the bound members have, from the event that starts the duty |
| `duties[].exceptions` | Yes | Each other duty of this constitution that comes before this one |
| `duties[].answers` | Yes | The actor of the starting member who answers for a missing reply |
| `duties[].reason` | Yes | Why the members owe the duty |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**The member that starts a duty joins the answers.** It asks each bound member through a request of
its own, and keeps each request on record until the answer arrives. So one member knows which
answers are missing, and no bound member learns of another's.

**F9: each member a duty names can do its part.** Construction reads each member's seal, looked up
through the manifest the constitution builds on. It refuses the duty unless all of these hold:

- the starting member and each bound member are members of the manifest, and the starting member binds itself to
  nothing;
- the starting member's event exists, and starts a workflow that requests each bound member's contract;
- the manifest permits each of those requests;
- each bound member serves its contract, and the contract gives the reply it owes;
- the starting member takes that reply, and waits for it no longer than `within`;
- the starting member declares the actor who answers for a missing reply.

**F10: two duties of one constitution never conflict.** Two duties conflict when they concern the
same thing, bind a common member and name opposite actions. Keep opposes erase. Disclose and notify
oppose withhold, for the same recipient. Perform opposes refrain. A conflict stands unless one duty
names the other in `exceptions`. Construction compares every pair, and treats any two times as
overlapping. Two duties that concern the same thing say the same in `covers`.

**A bound member accepts its part by serving it.** Its own release publishes the contract and the
reply it owes, and its own profile accepts the federation (F6). The constitution grants nothing
inside a member.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_FEDERATION_CONSTITUTION
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: federation_constitution
  identity_rules:
    namespace: federation
    pattern: FPCN_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: federation_profile
  fields:
    federation: {position: 1, required: true, holds: reference, to_kind: federation_profile}
    duties:
      position: 2
      required: true
      holds: list
      unique: duty
      min_items: 1
      of: mapping
      fields:
        duty: {position: 1, required: true, holds: word}
        rule: {position: 2, required: true, holds: text}
        concerns: {position: 3, required: true, holds: word}
        covers: {position: 4, required: true, holds: text}
        action: {position: 5, required: true, holds: one_of, values: [erase, keep, disclose, notify, withhold, perform, refrain]}
        recipient: {position: 6, required: false, holds: text}
        starts:
          position: 7
          required: true
          holds: mapping
          fields:
            member: {position: 1, required: true, holds: word}
            event: {position: 2, required: true, holds: word}
        binds:
          position: 8
          required: true
          holds: list
          unique: member
          min_items: 1
          of: mapping
          fields:
            member: {position: 1, required: true, holds: word}
            contract: {position: 2, required: true, holds: identity}
            owes: {position: 3, required: true, holds: word}
        within: {position: 9, required: true, holds: number}
        exceptions: {position: 10, required: true, holds: list, of: word}
        answers: {position: 11, required: true, holds: word}
        reason: {position: 12, required: true, holds: text}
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
      let:
        - name: opposed
          value: '[["erase", "keep"], ["keep", "erase"], ["disclose", "withhold"], ["withhold", "disclose"], ["notify", "withhold"], ["withhold", "notify"], ["perform", "refrain"], ["refrain", "perform"]]'
      each: 'as_list(get(x, "declaration.duties"))'
      check: 'x.declaration.duties.filter(d, d.duty != it.duty && d.concerns == it.concerns && [d.action, it.action] in opposed && get(d, "recipient") == get(it, "recipient") && d.binds.exists(b, it.binds.exists(c, c.member == b.member))).all(d, d.duty in as_list(it.exceptions) || it.duty in as_list(d.exceptions))'
      at: declaration.duties
      says: '"F10: " + x.envelope.identity + " binds one member to " + it.duty + " and to its opposite over " + it.concerns + ", and neither duty names the other as an exception"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'as_list(get(x, "declaration.duties"))'
      check: 'x.declaration.duties.filter(d, d.concerns == it.concerns).all(d, d.covers == it.covers) && as_list(it.exceptions).all(e, e != it.duty && x.declaration.duties.exists(d, d.duty == e)) && it.within > 0 && (get(it, "recipient") != null) == (it.action in ["disclose", "notify", "withhold"])'
      at: declaration.duties
      says: '"F10: " + x.envelope.identity + " cannot compare " + it.duty + ": it covers one class in two ways, names an unknown exception, gives no time, or leaves out who learns something"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
