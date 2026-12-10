# PBCS_KEYED_HASH — Side effect: hash a value with the domain's secret

identity: `platform::PBCS_KEYED_HASH`

This artifact describes the one way a domain side effect hashes a value with the secret that only the
domain's service holds, on the signed_federated platform. It describes behavior. The platform profile judges it.

| | |
|---|---|
| **Kind** | `platform_capability_side_effect`, code `PBCS` |
| **Lane** | Platform behavior |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_SIGNED_FEDERATED` |
| **Seeded from** | `platform::SEED_BEHAVIOR_SIGNED_FEDERATED`, items C14-1, C14-2 |

## What it does

**A domain side effect hands one request to this capability, and nothing else reaches the domain's
secret.** The request names each value to hash: `{"values": {"<name>": "<text>"}}`. The capability
replies `hashed`, with each name and the hash of its value. (C14-1)

**The hash is HMAC-SHA-256 of the value's UTF-8 bytes, keyed with the domain's secret, in lowercase
hex.** The same secret and the same value always give the same hash, so a replay that holds the
secret gives the same values. Nobody without the secret can test a guess against a hash. (C14-1)

**The platform keeps each domain's secret in a local secrets file,** `data/platform/secrets/<domain>.secret`:
64 hex characters that only the file's owner can read. No snapshot, ledger, request, record or
evidence holds it. The host computes the hash itself, so the secret never enters this component's
memory or the side effect's. (C14-2)

**A domain side effect imports it as `pgc.keyed_hash`.** This capability declares that it `serves`
`keyed_hash`, so construction links the import to it by that field. The host links the one
primitive it needs, `pgc.secret_hash`, into this component alone. A transform imports nothing, so it
never reaches the secret (D22).

## Machine block

```yaml
envelope:
  identity: platform::PBCS_KEYED_HASH
  kind: platform_capability_side_effect
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by:
      - platform::PPNP_SIGNED_FEDERATED
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  serves: keyed_hash
  inputs:
    values: {required: true, holds: mapping}
  outcomes:
    - outcome: hashed
      failure: false
      outputs: {}
  determinism: deterministic
  touches: []
  calls: []
  provenance:
    seed: platform::SEED_BEHAVIOR_SIGNED_FEDERATED
    items: [C14-1, C14-2]
```
