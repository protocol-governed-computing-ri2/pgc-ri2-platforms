# pgc-ri2-platforms

Every RI-2 platform, one folder each. The platform architect and the owner work here, under the
platform authority and the owner.

Each platform's folder, such as `local_unsigned/`, groups its files by who writes them:

| Folder | Holds |
|---|---|
| `dossier/` | The platform ledger the platform designer answers (`CR_0_FULL_PLATFORM_LEDGER_<PLATFORM>.md`), its decision log, its change requests, and the seeds a tool writes from it |
| `registry/` | The platform policy and platform behavior lanes |
| `implementation/` | One folder per platform component (`PBCT`, `PBCS`), holding its Rust source |
| `construction_proposals/` | The genesis and change proposals construction seals |
| `verification/` | `defects/`: the parity, baseline and acceptance cases that prove each rule refuses | The tools live in `pgc-ri2-transformation` and hold no content. The runbook in
`.github` gives every command.
