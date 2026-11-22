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

From nothing but the dossier and the authored registry, build construction, write the seeds, draft
the genesis, check it, seal it, accept it, and seal the evidence change on top of it:

```sh
. "$HOME/.cargo/env"
W=~/protocol-governed-computing-ri2
(cd $W/pgc-ri2-snapshot && cargo build --release)
(cd $W/pgc-ri2-construction && cargo build --release)
B=$W/pgc-ri2-construction/target/release/construct
T=$W/pgc-ri2-transformation
cd $W/pgc-ri2-platforms/local_unsigned
P="$T/catalogs/PLATFORM_LEDGER_TEMPLATE_V0.md dossier/CR_0_FULL_PLATFORM_LEDGER_LOCAL_UNSIGNED.md dossier/PLATFORM_DECISIONS_LOCAL_UNSIGNED.md"
python3 -I $T/tools/ledger/ledger.py check ${=P}
python3 -I $T/tools/ledger/platform_seeds.py ${=P} dossier/seeds
python3 -I $T/tools/generator/draft_proposal.py registry GENESIS_LOCAL_UNSIGNED_V0 platform::PPNP_LOCAL_UNSIGNED_V0 platform_architect construction_proposals/GENESIS_LOCAL_UNSIGNED_V0.yaml
sed -i '' '/PBEV_LOCAL_UNSIGNED_V1/d' construction_proposals/GENESIS_LOCAL_UNSIGNED_V0.yaml
python3 -I $T/tools/checker/check_lanes.py construction_proposals/GENESIS_LOCAL_UNSIGNED_V0.yaml
$B construction_proposals/GENESIS_LOCAL_UNSIGNED_V0.yaml --seal $W/snapshots --evidence $W/evidence
G=$(basename $(dirname $(grep -l '"proposal":"GENESIS_LOCAL_UNSIGNED_V0"' $W/snapshots/*/root.json)))
$B --accept $W/snapshots/$G
python3 -I $T/tools/generator/draft_proposal.py registry EVIDENCE_HASH_CHAIN_LOCAL_UNSIGNED_V0 platform::PPNP_LOCAL_UNSIGNED_V0 platform_architect \
  construction_proposals/EVIDENCE_HASH_CHAIN_LOCAL_UNSIGNED_V0.yaml --baseline $G registry/platform-behavior/PLATFORM_EVIDENCE/PBEV_LOCAL_UNSIGNED_V1.md
$B construction_proposals/EVIDENCE_HASH_CHAIN_LOCAL_UNSIGNED_V0.yaml --snapshots $W/snapshots --seal $W/snapshots --evidence $W/evidence
```

The draft lists every artifact in the registry. The `sed` line removes `PBEV_LOCAL_UNSIGNED_V1`
from the genesis, because that successor seals next, as the evidence change. Then `git status`
shows any regenerated file that differs from the committed one. The genesis seals as `db9588c8…`.

The other platform has a dossier only. Write its seeds the same way:

```sh
cd $W/pgc-ri2-platforms/signed_federated
P="$T/catalogs/PLATFORM_LEDGER_TEMPLATE_V0.md dossier/CR_0_FULL_PLATFORM_LEDGER_SIGNED_FEDERATED.md dossier/PLATFORM_DECISIONS_SIGNED_FEDERATED.md"
python3 -I $T/tools/ledger/platform_seeds.py ${=P} dossier/seeds
```

Runbook sections 4 to 8 give the checks that run alongside: the rows, the census, parity, and the
comparison with the capability map.

## What it produces

A tool writes the seeds and the proposals here. Everything else is authored. Construction writes each sealed
snapshot to the workspace's `snapshots/`, and each record to `evidence/`. Anyone can rebuild both
from the proposals here and get the same identities.
