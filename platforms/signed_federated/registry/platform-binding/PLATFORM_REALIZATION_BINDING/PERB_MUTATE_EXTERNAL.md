# PERB_MUTATE_EXTERNAL — Binding: the component behind PBCS_MUTATE_EXTERNAL

identity: `platform::PERB_MUTATE_EXTERNAL`

This artifact names the component that realizes `platform::PBCS_MUTATE_EXTERNAL` on the
signed_federated platform. It holds no decision of the platform's behavior. Construction keeps the component
as a component leaf of the snapshot, and the runtime loads it by this digest.

| | |
|---|---|
| **Kind** | `platform_realization_binding`, code `PERB` |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_SIGNED_FEDERATED` |
| **Binds** | `platform::PBCS_MUTATE_EXTERNAL` |

## Why it is believed fit

**The platform architect trusts this component.** The decision covers this: the component writes an
intent before each change and a receipt after it, and never repeats a change blindly. The architect
looked at its source, and the cases that stop a run just before and just after a send, and that lose the
mail server's answer. They look again when its crate builds another digest, or a domain reaches another
kind of system.

## Machine block

```yaml
envelope:
  identity: platform::PERB_MUTATE_EXTERNAL
  kind: platform_realization_binding
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by:
      - platform::PPNP_SIGNED_FEDERATED
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  capability: platform::PBCS_MUTATE_EXTERNAL
  component:
    digest: 5794ee1d3684b11f43072a555f7af6d300dc05112622df0b3cb383d2c36453e4
  basis:
    trust:
      covers: the component writes an intent before each change and a receipt after it, and never repeats a change blindly
      looked_at: its source, and the cases that stop a run just before and just after a send, and that lose the mail server's answer
      look_again: when its crate builds another digest, or a domain reaches another kind of system
  provenance:
    seed: platform::SEED_BEHAVIOR_SIGNED_FEDERATED
    items: [C6-1, C6-2, C6-3]
```
