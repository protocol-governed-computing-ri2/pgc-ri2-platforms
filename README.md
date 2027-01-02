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
| `platforms/signed_federated/` | The platform every RI-2 domain runs on. The operator signs every snapshot, and each node verifies the signature. Each domain runs in one worker. Its promises name roles, such as the worker and the signer, so one machine or many can keep them |
| `platforms/local_unsigned/` | An example of a smaller platform: one machine, no signing key. No regression, release or test drive uses it |
| `PLATFORM_MAP.md` | Every artifact of `signed_federated` under the question it answers, with the reason it is there and the gaps. Start here. A tool draws it |
| `CONDITIONS.md` | Each condition of the shared registry in one plain sentence, with one example that it refuses. It explains, and the sealed conditions decide |
| `OWNER.pub` | The owner's public key. It checks who the owner appointed to approve each domain's rules |
| `registry/` | What every platform shares: kind definitions, constitutions, disclosure views, authorities and the eight state operations |

## Each platform's folder

| Folder | Holds |
|---|---|
| `dossier/` | The platform ledger (`CR_<n>_FULL_PLATFORM_LEDGER_<PLATFORM>.md`), its decision log, its change requests, and the seeds a tool writes from it |
| `registry/` | The platform's own lane artifacts, one folder per kind. `seeds_to_platform_lanes.py` generates all but the doors and their bindings from the seeds, as `.yaml` that nobody edits |
| `implementation/` | One folder per door that a component realizes, holding its Rust source |
| `construction_proposals/` | The genesis and each change proposal construction seals |
| `verification/` | `defects/`: the parity, baseline and acceptance cases that prove each rule refuses. `stand_ins/`: what stands in for each outside system when a domain's case runs, for the generator to read |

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
