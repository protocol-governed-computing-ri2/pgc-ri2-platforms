# PBCS_OBSERVE_EXTERNAL — Side effect: read the outside world

identity: `platform::PBCS_OBSERVE_EXTERNAL`

This artifact describes the one way a domain side effect reads the outside world on the local
platform. It describes behavior. The platform profile judges it.

| | |
|---|---|
| **Kind** | `platform_capability_side_effect`, code `PBCS` |
| **Lane** | Platform behavior |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_LOCAL_UNSIGNED` |
| **Seeded from** | `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED`, items C6-1, C6-3, C6-5 |

## What it does

**A domain side effect hands one query to this capability, and nothing else reads the outside
world.** The capability asks the place the side effect is bound to, and gives the place's answer back
unchanged. Reading changes nothing outside, so it writes no intent and no receipt. (C6-1, C6-3)

**A mail server answers the two requests `asks` declares.** The query names what it `asks` and
carries the domain's `request`. `list` takes a page, 1 when empty, and `open` takes a message's id.
A page holds 50 messages, newest first. Opening a message changes none of its flags. `text` is empty
when `has_text` is false: the message has no plain-text part.

**Every answer names its outcome.** `answered` carries the outputs above. A failure carries no
outputs: `not_found`, `credentials_rejected`, `unreachable` or `timed_out`. A call that passes the
deadline in the environment profile ends `timed_out` (B-6).

**The answer reaches only the domain side effect, never the evidence.** The run records the outcome
and the request's digest. Message content goes to the caller's page alone (C6-5).

**A domain side effect imports it as `pgc.observe_external`.** This capability declares that it
`serves` `observe_external`, so construction links the import to it by that field. The host links
the one primitive it needs into this module alone.

## Machine block

```yaml
envelope:
  identity: platform::PBCS_OBSERVE_EXTERNAL
  kind: platform_capability_side_effect
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  serves: observe_external
  inputs:
    query: {required: true, holds: mapping}
  outcomes:
    - outcome: answered
      failure: false
      outputs: {}
    - outcome: not_found
      failure: true
      outputs: {}
    - outcome: credentials_rejected
      failure: true
      outputs: {}
    - outcome: unreachable
      failure: true
      outputs: {}
    - outcome: timed_out
      failure: true
      outputs: {}
  determinism:
    captures: [outside]
  touches: []
  calls: []
  asks:
    - ask: list
      blocks: read
      repeats_safely: true
      request:
        page: {required: false, holds: text}
      outputs:
        messages:
          required: true
          holds: list
          of: mapping
          fields:
            message: {required: true, holds: text}
            from: {required: true, holds: text}
            subject: {required: true, holds: text}
            date: {required: true, holds: text}
            seen: {required: true, holds: yes_no}
            flagged: {required: true, holds: yes_no}
            attachment: {required: true, holds: yes_no}
        more: {required: true, holds: yes_no}
    - ask: open
      blocks: read
      repeats_safely: true
      request:
        message: {required: true, holds: text}
      outputs:
        message: {required: true, holds: text}
        from: {required: true, holds: text}
        to: {required: true, holds: text}
        subject: {required: true, holds: text}
        date: {required: true, holds: text}
        text: {required: true, holds: text}
        has_text: {required: true, holds: yes_no}
        seen: {required: true, holds: yes_no}
        flagged: {required: true, holds: yes_no}
        attachment: {required: true, holds: yes_no}
  binding:
    component: 2617278e34ab5ed13edee072fcb665d2db04a05beaa6786808e0e74415a7bb3b
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED
    items: [C6-1, C6-3, C6-5]
```
