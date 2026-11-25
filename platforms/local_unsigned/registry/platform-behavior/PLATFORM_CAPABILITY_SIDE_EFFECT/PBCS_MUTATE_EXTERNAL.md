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
world.** The capability writes the intent to the `intents_and_receipts` log, appends the entry to
the place the side effect is bound to, and writes the receipt. The intent's line number in the log
is its id, and the appended entry carries it, so the runtime reconciles any intent that has no
receipt. It reads no clock. (C6-1, C6-2; D23)

**It replies `mutated` when the place took the entry, and `not_mutated` otherwise.** A domain side
effect imports it as `pgc.mutate_external`, and this capability declares that it `serves`
`mutate_external`, so construction links the import to it by that field. The host links the two
primitives it needs into this module alone.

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
  determinism: deterministic
  touches:
    - {state: platform::PBST_LOCAL_UNSIGNED, store: intents_and_receipts, access: write}
  calls: []
  binding:
    component: fdaa36fee0ae9787cea8fc80e272a26e4f2b7bac37c84e545b9fa13f44178f54
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED
    items: [C6-1, C6-2]
```
