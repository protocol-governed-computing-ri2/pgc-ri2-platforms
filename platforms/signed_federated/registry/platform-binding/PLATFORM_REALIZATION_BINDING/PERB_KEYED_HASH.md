# PERB_KEYED_HASH — Binding: the component behind PBCS_KEYED_HASH

identity: `platform::PERB_KEYED_HASH`

This artifact names the component that realizes `platform::PBCS_KEYED_HASH` on the
signed_federated platform. It holds no decision of the platform's behavior. Construction keeps the component
as a component leaf of the snapshot, and the runtime loads it by this digest.

| | |
|---|---|
| **Kind** | `platform_realization_binding`, code `PERB` |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_SIGNED_FEDERATED` |
| **Binds** | `platform::PBCS_KEYED_HASH` |

## Why it is believed fit

**The platform architect trusts this component.** The decision covers this: the component hands each
value to the hash the host works out, and returns that hash and nothing else. The architect looked at
its source, and two published test cases of the hash (RFC 4231) that the host passes. They look again
when its crate builds another digest, or the host works the hash out in another way.

## Machine block

```yaml
envelope:
  identity: platform::PERB_KEYED_HASH
  kind: platform_realization_binding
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
  basis:
    trust:
      covers: the component hands each value to the hash the host works out, and returns that hash and nothing else
      looked_at: its source, and two published test cases of the hash (RFC 4231) that the host passes
      look_again: when its crate builds another digest, or the host works the hash out in another way
  provenance:
    seed: platform::SEED_BEHAVIOR_SIGNED_FEDERATED
    items: [C14-1, C14-2]
```
