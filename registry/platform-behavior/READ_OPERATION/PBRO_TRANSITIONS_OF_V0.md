# PBRO_TRANSITIONS_OF_V0 — Query: what moves one object type between states

identity: `platform::PBRO_TRANSITIONS_OF_V0`

This read operation answers what moves one object type between its states. A caller gives the
type's identity, and the read tool returns each transition of its lifecycle, with the intent that
takes it.

| | |
|---|---|
| **Kind** | `read_operation`, code `PBRO` |
| **Lane** | Platform behavior |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_LOCAL_UNSIGNED_V0` |
| **Seeded from** | `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, item C8-2 |

## What it answers

**It answers what governs what.** It reads the named object type's lifecycle, and returns one entry
for each transition: its `from`, its `to`, the operation `by` that takes it, and the `intent` whose
`affects` declares it. A transition with no `from` creates the object. It reads no evidence.

## Who may ask

**The platform profile decides.** Under the local profile, only the operator asks, with the read
tool on the same machine.

## Machine block

```yaml
envelope:
  identity: platform::PBRO_TRANSITIONS_OF_V0
  version: 0
  kind: read_operation
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by: [platform::PPNP_LOCAL_UNSIGNED_V0]
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  answers: what_governs_what
  class: read
  reads: [platform::PPPJ_IDENTITY_INDEX_V0, platform::PPPJ_KIND_INDEX_V0, platform::PPPJ_CANONICAL_FORM_V0]
  evidence: false
  inputs:
    identity: {required: true, holds: identity}
  answer:
    transitions: {required: true, holds: list, of: mapping}
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C8-2]
```
