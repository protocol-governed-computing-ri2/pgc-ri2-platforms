# pgc-ri2-platforms

**RI-2 — every platform, one folder each.**

Defines each platform as readable artifacts: its ledger, its platform policy and platform behavior
lanes, the source of its own capabilities, and the proposals construction seals into its genesis
snapshot. [ARCHITECTURE.md](ARCHITECTURE.md) describes what this repository owns.

> The platform architect and the owner work here, under the platform authority and the owner. The
> tools live in `pgc-ri2-transformation` and hold no content.

```
platform ledger → seeds → registry → construction_proposals → construction → genesis snapshot
```

## The platforms

| Platform | Is |
|---|---|
| `local_unsigned/` | One machine, no signing key, evidence kept on the machine. Its genesis is sealed, and every RI-2 domain runs on it |
| `signed_federated/` | A second platform, still being designed. It holds a dossier only |

## Each platform's folder

| Folder | Holds |
|---|---|
| `dossier/` | The platform ledger (`CR_0_FULL_PLATFORM_LEDGER_<PLATFORM>.md`), its decision log, its change requests, and the seeds a tool writes from it |
| `registry/` | The platform policy and platform behavior lanes, one folder per kind |
| `implementation/` | One folder per platform component (`PBCT`, `PBCS`), holding its Rust source |
| `construction_proposals/` | The genesis and each change proposal construction seals |
| `verification/` | `defects/`: the parity, baseline and acceptance cases that prove each rule refuses |

## Use

From a platform folder, check its ledger, write its seeds, and seal its genesis:

```sh
cd ~/protocol-governed-computing-ri2/pgc-ri2-platforms/local_unsigned
T=../../pgc-ri2-transformation
P="$T/catalogs/PLATFORM_LEDGER_TEMPLATE_V0.md dossier/CR_0_FULL_PLATFORM_LEDGER_LOCAL_UNSIGNED.md dossier/PLATFORM_DECISIONS_LOCAL_UNSIGNED.md"
python3 -I $T/tools/ledger/ledger.py check ${=P}
python3 -I $T/tools/ledger/platform_seeds.py ${=P} dossier/seeds
python3 -I $T/tools/checker/check_lanes.py construction_proposals/GENESIS_LOCAL_UNSIGNED_V0.yaml
../../pgc-ri2-construction/target/release/construct construction_proposals/GENESIS_LOCAL_UNSIGNED_V0.yaml --seal ../../snapshots --evidence ../../evidence
```

Runbook sections 4 to 8 give every command, including how to redraft and reseal the genesis after a
policy change.

## What it produces

Nothing in this repository is produced by a machine except the seeds. Construction writes each sealed
snapshot to the workspace's `snapshots/`, and each record to `evidence/`. Anyone can rebuild both
from the proposals here and get the same identities.
