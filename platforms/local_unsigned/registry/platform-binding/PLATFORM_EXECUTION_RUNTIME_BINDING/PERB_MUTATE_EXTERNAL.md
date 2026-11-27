# PERB_MUTATE_EXTERNAL — Binding: the module behind PBCS_MUTATE_EXTERNAL

identity: `platform::PERB_MUTATE_EXTERNAL`

This artifact names the WebAssembly module that realizes `platform::PBCS_MUTATE_EXTERNAL` on the
local_unsigned platform. It holds no decision of the platform's behavior. Construction keeps the module
as a component leaf of the snapshot, and the runtime loads it by this digest.

| | |
|---|---|
| **Kind** | `platform_execution_runtime_binding`, code `PERB` |
| **Part** | Platform binding |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_LOCAL_UNSIGNED` |
| **Binds** | `platform::PBCS_MUTATE_EXTERNAL` |

## Machine block

```yaml
envelope:
  identity: platform::PERB_MUTATE_EXTERNAL
  kind: platform_execution_runtime_binding
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  capability: platform::PBCS_MUTATE_EXTERNAL
  component:
    digest: 4d8c622ec2c4ade0c7c12f5dfa656d43ef9dc870d51f67f4a3e32cd0c1c923e8
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED
    items: [C6-1, C6-2, C6-3]
```
