# PERB_OBSERVE_EXTERNAL — Binding: the module behind PBCS_OBSERVE_EXTERNAL

identity: `platform::PERB_OBSERVE_EXTERNAL`

This artifact names the WebAssembly module that realizes `platform::PBCS_OBSERVE_EXTERNAL` on the
local_unsigned platform. It holds no decision of the platform's behavior. Construction keeps the module
as a component leaf of the snapshot, and the runtime loads it by this digest.

| | |
|---|---|
| **Kind** | `platform_execution_runtime_binding`, code `PERB` |
| **Part** | Platform binding |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_LOCAL_UNSIGNED` |
| **Binds** | `platform::PBCS_OBSERVE_EXTERNAL` |

## Machine block

```yaml
envelope:
  identity: platform::PERB_OBSERVE_EXTERNAL
  kind: platform_execution_runtime_binding
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  capability: platform::PBCS_OBSERVE_EXTERNAL
  component:
    digest: 2617278e34ab5ed13edee072fcb665d2db04a05beaa6786808e0e74415a7bb3b
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED
    items: [C6-1, C6-3, C6-5]
```
