# PPPJ_STORE_INDEX — Projection contract: store index

identity: `platform::PPPJ_STORE_INDEX`

The store index lists every leaf of the snapshot by digest, with its size. Acceptance reads it to
fetch each leaf's bytes and recompute the digest, so it trusts no recorded value.

## What it governs

| | |
|---|---|
| **Use** | Recomputing every digest from the bytes at acceptance |
| **Source** | Every leaf of the snapshot: each artifact's canonical form, each component and each other projection |

## How it is derived

1. Compute the digest and size of each leaf.
2. Write one entry per digest.
3. Sort the entries by digest.

The derivation reads only its source. It reads no clock, no environment and no earlier projection.

## When the derivation refuses

A leaf that has no bytes to digest. The derivation refuses instead of writing an empty entry.

## Machine block

```yaml
envelope:
  identity: platform::PPPJ_STORE_INDEX
  kind: projection_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  projection: store_index
  use: acceptance
  source: every_leaf_of_the_snapshot
  carries: [digest, size, leaf_type]
  omits: [identity, prose]
  derivation:
    - compute_the_digest_and_size_of_each_leaf
    - write_one_entry_per_digest
    - sort_entries_by_digest
  refuses_when: [leaf_has_no_bytes]
  provenance:
    seed: platform::SEED_POLICY_LOCAL_UNSIGNED
    items: [A-5]
```
