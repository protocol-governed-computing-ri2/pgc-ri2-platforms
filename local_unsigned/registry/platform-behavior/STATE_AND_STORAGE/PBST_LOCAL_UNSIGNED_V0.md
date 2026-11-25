# PBST_LOCAL_UNSIGNED_V0 — State and storage: local unsigned

identity: `platform::PBST_LOCAL_UNSIGNED_V0`

This artifact describes how the platform keeps governed state: the store classes it offers, its own
stores, how many writers a store may have, and how one execution commits its writes.

| | |
|---|---|
| **Kind** | `state_and_storage`, code `PBST` |
| **Lane** | Platform behavior |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_LOCAL_UNSIGNED_V0` |
| **Seeded from** | `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, items C3-1 to C3-3 |

## Store classes

**The platform offers three store classes: mutable records, append-only logs and registries.** A
mutable record holds one value per key and lets an execution replace it. An append-only log holds
entries in order and never changes one. A registry holds entries an execution adds and never
changes. (C3-1)

## The platform's own stores

**The platform keeps one store of its own: `intents_and_receipts`, an append-only log.** It holds
the intent written before each change to the outside world and the receipt written after it, so
the platform can reconcile after a crash (C6-2). Every other store comes with the capability that
needs it (C5), and each domain declares its own stores.

## Writers

**Each store has one writer.** The platform orders every write to a store through that one writer.
(C3-2)

## Commit

**Each execution commits its writes in one transaction.** Either every write of the execution lands,
or none does. An interrupted execution leaves the state as it was. (C3-3)

## Machine block

```yaml
envelope:
  identity: platform::PBST_LOCAL_UNSIGNED_V0
  version: 0
  kind: state_and_storage
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by: [platform::PPNP_LOCAL_UNSIGNED_V0]
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  store_classes: [mutable_record, append_only_log, registry]
  stores:
    - {store: intents_and_receipts, class: append_only_log}
    - {store: domain_records, class: mutable_record}
  writers: one_writer
  commit: one_transaction_per_execution
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C3-1, C3-2, C3-3]
```
