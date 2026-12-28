# PERB_CONDITION_EVALUATOR — Binding: the machine behind PBCS_CONDITION_EVALUATOR

identity: `platform::PERB_CONDITION_EVALUATOR`

This artifact names what realizes `platform::PBCS_CONDITION_EVALUATOR` on the signed_federated platform. It holds no
decision of the platform's behavior. The runtime provides the evaluator itself, so the binding names that
machine, and the snapshot holds no component for it.

| | |
|---|---|
| **Kind** | `platform_realization_binding`, code `PERB` |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_SIGNED_FEDERATED` |
| **Binds** | `platform::PBCS_CONDITION_EVALUATOR` |

## Why it is believed fit

**The platform architect trusts the runtime here.** The decision covers this: the runtime judges a
request rule as construction and the Python checker judge a condition. The architect looked at the
shared cases of the condition language. The evaluator that construction and the runtime share passes
them, and so does the Python checker's. They look again when the condition language changes, or another
reader of it joins.

## Machine block

```yaml
envelope:
  identity: platform::PERB_CONDITION_EVALUATOR
  kind: platform_realization_binding
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by:
      - platform::PPNP_SIGNED_FEDERATED
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  capability: platform::PBCS_CONDITION_EVALUATOR
  component:
    machine: runtime
  basis:
    trust:
      covers: the runtime judges a request rule as construction and the Python checker judge a condition
      looked_at: the shared cases of the condition language. The evaluator that construction and the runtime share passes them, and so does the Python checker's
      look_again: when the condition language changes, or another reader of it joins
  provenance:
    seed: platform::SEED_POLICY_SIGNED_FEDERATED
    items: [A-27]
```
