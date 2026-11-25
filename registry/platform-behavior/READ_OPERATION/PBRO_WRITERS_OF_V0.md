# PBRO_WRITERS_OF_V0 — Query: what writes one object or link type

identity: `platform::PBRO_WRITERS_OF_V0`

This read operation answers what writes one object type or link type. A caller gives the type's
identity, and the read tool returns every intent that changes it, with the change each one makes.

| | |
|---|---|
| **Kind** | `read_operation`, code `PBRO` |
| **Lane** | Platform behavior |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_LOCAL_UNSIGNED_V0` |
| **Seeded from** | `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, item C8-2 |

## What it answers

**It answers what governs what.** It reads each intent in the kind index, and returns one entry for
each change an intent's `affects` makes to the named type: the intent, its operation, and the change
with its `from`, `to` or `link`. The runtime grants a run exactly these changes, so the answer is
everything that can write the type. It reads no evidence.

## Who may ask

**The platform profile decides.** Under the local profile, only the operator asks, with the read
tool on the same machine.

## Machine block

```yaml
envelope:
  identity: platform::PBRO_WRITERS_OF_V0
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
    writers: {required: true, holds: list, of: mapping}
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C8-2]
```
