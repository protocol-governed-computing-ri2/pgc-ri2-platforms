# pgc-ri2-platforms

**RI-2 — every platform, one folder each.**

Defines each platform as readable artifacts: its ledger, its policy, behavior and binding lanes, the
source behind its doors, and the proposals construction seals into its genesis
snapshot. [ARCHITECTURE.md](ARCHITECTURE.md) describes what this repository owns.

> The platform architect and the owner work here, under the platform authority and the owner. The
> tools live in `pgc-ri2-transformation` and hold no content.

```
platform ledger → seeds → registry (generated, with the shared registry) → construction_proposals → construction → genesis snapshot
```

## The platforms

| Platform | Is |
|---|---|
| `platforms/local_unsigned/` | One machine, no signing key, evidence kept on the machine. Its genesis is sealed, and every RI-2 domain runs on it |
| `platforms/signed_federated/` | A second platform: several node roles, no external effects, and every snapshot signed by the operator's key. Its genesis seals from its ledger, and web_wallet's first release builds on it unchanged |
| `registry/` | What every platform shares: kind definitions, constitutions, disclosure views, authorities and the eight state operations |

## Each platform's folder

| Folder | Holds |
|---|---|
| `dossier/` | The platform ledger (`CR_<n>_FULL_PLATFORM_LEDGER_<PLATFORM>.md`), its decision log, its change requests, and the seeds a tool writes from it |
| `registry/` | The platform's own lane artifacts, one folder per kind. `seeds_to_platform_lanes.py` generates all but the doors and their bindings from the seeds, as `.yaml` that nobody edits |
| `implementation/` | One folder per door that a component realizes, holding its Rust source |
| `construction_proposals/` | The genesis and each change proposal construction seals |
| `verification/` | `defects/`: the parity, baseline and acceptance cases that prove each rule refuses |

## Use

The runbook, `pgc-ri2-transformation/doc/RUNBOOK.md`, holds every command:

| Task | Runbook section |
|---|---|
| Build a platform from its dossier: seeds, lanes, components and genesis | 3 |
| Check the platform: parity, baseline, acceptance, census and rows | 5 |
| Check a platform ledger, regenerate its seeds, compare it with the capability map | 9b |
| Redraft and reseal the genesis after a policy change | 9c |
| Seal a change against the genesis | 9d |
| Clean the workspace to ground zero | 10 |

## What it produces

A tool writes the seeds and the proposals here. Everything else is authored. Construction writes each sealed
snapshot to the workspace's `snapshots/`, and each record to `evidence/`. Anyone can rebuild both
from the proposals here and get the same identities.

## Licence

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
