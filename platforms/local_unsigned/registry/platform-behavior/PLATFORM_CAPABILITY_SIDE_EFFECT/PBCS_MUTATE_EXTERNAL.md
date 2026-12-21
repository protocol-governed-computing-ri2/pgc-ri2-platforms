# PBCS_MUTATE_EXTERNAL — Side effect: change the outside world

identity: `platform::PBCS_MUTATE_EXTERNAL`

This artifact describes the one way a domain side effect changes the outside world on the local
platform. It describes behavior. The platform profile judges it.

| | |
|---|---|
| **Kind** | `platform_capability_side_effect`, code `PBCS` |
| **Lane** | Platform behavior |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_LOCAL_UNSIGNED` |
| **Seeded from** | `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED`, items C6-1, C6-2 |

## What it does

**A domain side effect hands one entry to this capability, and nothing else changes the outside
world.** The capability writes the intent to the `intents_and_receipts` log, hands the entry to
the place the side effect is bound to, and writes the receipt. A local place appends the entry as one
line. A mail server answers the two requests `asks` declares: `mark` changes one flag, and `send` sends a
plain-text message (C6-3). The intent's line number in the log is its id. It reads no clock.
(C6-1, C6-2; D23)

**The run's cause keys each entry (D131).** The host hands the entry with its digest and a key that
the runtime works out from the run's cause or request identity. A run that runs again after a stop
gives the same entry the same key.

- A key whose intent has a receipt of `mutated` or `unchanged` gets that outcome again, and the
  capability writes nothing and hands nothing to the place. A run that stops after its side effect
  and before its commit therefore sends once.
- A key whose intent has no receipt goes to the place again under that intent. The place checks the
  key first: a mail server looks for the key's message id in its sent folder, and a local place for
  a line with the key.
- Any other key gets a new intent.

**The log keeps no entry.** The intent keeps the entry's digest, its key and its `asks`, and the
receipt keeps the intent's id, the key and the outcome. An address or a text in the entry never
enters the log (SF-06). The runtime reconciles an intent by its key.

**It replies with the place's answer.** `mutated` means the place took the entry, and `unchanged`
means it already held what the entry asks. `not_mutated` means it refused the entry. `unknown` means
its answer does not say, as when a mail server breaks off after the message. The capability writes no
receipt for `unknown`, so the runtime reconciles the intent when it next starts, and nobody repeats
the entry blindly. A domain side
effect imports it as `pgc.mutate_external`, and this capability declares that it `serves`
`mutate_external`, so construction links the import to it by that field. The host links the three
primitives it needs into this component alone.

## Machine block

```yaml
envelope:
  identity: platform::PBCS_MUTATE_EXTERNAL
  kind: platform_capability_side_effect
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  serves: mutate_external
  inputs:
    entry: {required: true, holds: mapping}
  outcomes:
    - outcome: mutated
      failure: false
      outputs: {}
    - outcome: not_mutated
      failure: true
      outputs: {}
    - outcome: unknown
      failure: true
      outputs: {}
    - outcome: unchanged
      failure: false
      outputs: {}
  determinism: deterministic
  touches:
    - {state: platform::PBST_LOCAL_UNSIGNED, store: intents_and_receipts, access: write}
  calls: []
  asks:
    - ask: mark
      blocks: change
      repeats_safely: true
      request:
        message: {required: true, holds: text}
        mark: {required: true, holds: one_of, values: [read, unread, flagged, unflagged]}
      outputs: {}
    - ask: send
      blocks: write
      repeats_safely: false
      request:
        to: {required: true, holds: text}
        subject: {required: true, holds: text}
        text: {required: false, holds: text}
      outputs: {}
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED
    items: [C6-1, C6-2, C6-3]
```
