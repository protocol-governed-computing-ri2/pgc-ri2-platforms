# PPKD_OUTSIDE_SYSTEM — Kind definition: outside system

identity: `platform::PPKD_OUTSIDE_SYSTEM`

This definition sets the full rules for every outside system: a system beyond the platform that holds
state of its own, such as a mail server. It says what domains may do there, and what its answers are
trusted for. Construction checks every such artifact against this definition, and refuses anything it
does not allow.

| | |
|---|---|
| **Defines** | `outside_system`, code `PPOS` |
| **Restates** | Capability (`3d`) and Execution Environment Profiles (`4b`) |

## Identity

**Each artifact's identity takes the form `platform::PPOS_<NAME>`.** `<NAME>` names the system, such as
`MAIL_SERVER`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers a field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `system` | Yes | What the system is, in a few words (C6-1) |
| `domains_may` | Yes | Whether a domain may observe it, change it, or both (C6-1) |
| `answers` | Yes | The trust decision about its answers: what they are trusted for, what its maker looked at, and when to look again (C6-7) |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## Rules that span artifacts

**A side effect names the outside system it reaches,** and may do there only what `domains_may` allows.
`platform::PPKD_SIDE_EFFECT` states the rule.

**A door names each outside system it reaches.** `platform::PPKD_DOOR` states the rule.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_OUTSIDE_SYSTEM
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: outside_system, namespace: platform, pattern: PPOS_<NAME>, governance_assertion: genesis_may_omit, after_genesis_governed_by: platform_profile}
  fields:
    system: {position: 1, required: true, holds: text}
    domains_may: {position: 2, required: true, holds: one_of, values: [observe, change, observe_and_change]}
    answers: {position: 3, required: true, holds: trust_decision}
    provenance:
      position: 4
      required: true
      holds: mapping
      fields:
        seed: {position: 1, required: true, holds: identity}
        items: {position: 2, required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
