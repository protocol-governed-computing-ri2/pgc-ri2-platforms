# PERB_STORE_RECORDS — Binding: the module behind PBCS_STORE_RECORDS

identity: `platform::PERB_STORE_RECORDS`

This artifact names the WebAssembly module that realizes `platform::PBCS_STORE_RECORDS` on the
signed_federated platform. It holds no decision of the platform's behavior. Construction keeps the module
as a component leaf of the snapshot, and the runtime loads it by this digest.

| | |
|---|---|
| **Kind** | `platform_execution_runtime_binding`, code `PERB` |
| **Part** | Platform binding |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_SIGNED_FEDERATED` |
| **Binds** | `platform::PBCS_STORE_RECORDS` |

## Machine block

```yaml
envelope:
  identity: platform::PERB_STORE_RECORDS
  kind: platform_execution_runtime_binding
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by:
      - platform::PPNP_SIGNED_FEDERATED
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  capability: platform::PBCS_STORE_RECORDS
  component:
    digest: 8210c24f928d869abfde0fd8fd67b54cebc9099b5975c7fc5034f2074595b285
  provenance:
    seed: platform::SEED_BEHAVIOR_SIGNED_FEDERATED
    items: [C3-1, C3-3]
```
