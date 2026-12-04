# PERB_KEYED_HASH — Binding: the module behind PBCS_KEYED_HASH

identity: `platform::PERB_KEYED_HASH`

This artifact names the WebAssembly module that realizes `platform::PBCS_KEYED_HASH` on the
signed_federated platform. It holds no decision of the platform's behavior. Construction keeps the module
as a component leaf of the snapshot, and the runtime loads it by this digest.

| | |
|---|---|
| **Kind** | `platform_execution_runtime_binding`, code `PERB` |
| **Part** | Platform binding |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_SIGNED_FEDERATED` |
| **Binds** | `platform::PBCS_KEYED_HASH` |

## Machine block

```yaml
envelope:
  identity: platform::PERB_KEYED_HASH
  kind: platform_execution_runtime_binding
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by:
      - platform::PPNP_SIGNED_FEDERATED
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  capability: platform::PBCS_KEYED_HASH
  component:
    digest: d881caf43098505a545e3f24357bdbdf4e722d35c8bd6d7bd6c1b1a9aae00db3
  provenance:
    seed: platform::SEED_BEHAVIOR_SIGNED_FEDERATED
    items: [C14-1, C14-2]
```
