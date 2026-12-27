# PERB_OBSERVE_EXTERNAL — Binding: the component behind PBCS_OBSERVE_EXTERNAL

identity: `platform::PERB_OBSERVE_EXTERNAL`

This artifact names the component that realizes `platform::PBCS_OBSERVE_EXTERNAL` on the
signed_federated platform. It holds no decision of the platform's behavior. Construction keeps the component
as a component leaf of the snapshot, and the runtime loads it by this digest.

| | |
|---|---|
| **Kind** | `platform_realization_binding`, code `PERB` |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_SIGNED_FEDERATED` |
| **Binds** | `platform::PBCS_OBSERVE_EXTERNAL` |

## Why it is believed fit

**The platform architect trusts this component.** The decision covers this: the component passes on the
server's answer unchanged, and names a declared outcome when no answer comes. The architect looked at
its source, and the mail cases that run against a stand-in server, one that gives no answer included.
They look again when its crate builds another digest, or a domain reaches another kind of system.

## Machine block

```yaml
envelope:
  identity: platform::PERB_OBSERVE_EXTERNAL
  kind: platform_realization_binding
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by:
      - platform::PPNP_SIGNED_FEDERATED
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  capability: platform::PBCS_OBSERVE_EXTERNAL
  component:
    digest: 2617278e34ab5ed13edee072fcb665d2db04a05beaa6786808e0e74415a7bb3b
  basis:
    trust:
      covers: the component passes on the server's answer unchanged, and names a declared outcome when no answer comes
      looked_at: its source, and the mail cases that run against a stand-in server, one that gives no answer included
      look_again: when its crate builds another digest, or a domain reaches another kind of system
  provenance:
    seed: platform::SEED_BEHAVIOR_SIGNED_FEDERATED
    items: [C6-1, C6-3, C6-5]
```
