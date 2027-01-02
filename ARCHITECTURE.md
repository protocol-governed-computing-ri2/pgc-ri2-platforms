# Architecture — `pgc-ri2-platforms`

This document describes what this repository is, what it owns, and what it never does. Read it
before any code. It assumes no prior familiarity with Protocol-Governed Computing.

For how the RI-2 repositories compose, see `.github/ARCHITECTURE.md`.

---

## 1. What this repo is

This is **where each platform is defined.** A platform is the system a profile governs: what it
keeps, how it records evidence, what anyone may read from it, and which capabilities it offers its
domains. Each platform has one folder here, and the folder holds everything a person writes about
it.

> A platform is not code that happens to enforce rules. It is a set of artifacts that state the
> rules, sealed into a snapshot that construction checked against them.

The platform architect and the owner work here, under the platform authority and the owner.

**What this repo is not.** It holds no machine. Construction, the snapshot format and the runtime
live in their own repositories. It holds no domain: every domain lives in `pgc-ri2-conformance` and
reaches a platform only through the platform's sealed snapshot.

## 2. Where it sits

```
   platform ledger                                   pgc-ri2-transformation
   (dossier/)  ──── seeds ───▶  the architect  ◀──── checks · seeds · draft
                                    │
                                    ▼
                         registry/  platform policy + platform behavior
                                    │
                                    ▼
                         construction_proposals/  GENESIS_*  ──▶  construction  ──▶  genesis snapshot
                                                                                         │
                                                       every domain's baseline  ◀────────┘
```

Notice the direction. **The platform seals first, and holds no business content.** Every domain
arrives later, as a governed change against the platform's sealed snapshot.

## 3. The central idea: policy judges behavior

A platform has three lanes, and they are not peers.

| Lane | States | Example kinds |
|---|---|---|
| **Platform policy** (`PP`) | What must hold: the profile, the constitutions, the kind definitions, the outside systems it trusts | `PPNP` profile · `PPCN` constitution · `PPKD` kind definition · `PPOS` outside system |
| **Platform behavior** (`PB`) | How this platform runs: placement, storage, delivery, evidence, read operations, the state operations and the doors | `PBSW` state operation · `PBCS` door · `PBST` storage · `PBOM` operating model |
| **Platform binding** (`PE`) | What ties the platform to the outside: the protocols that reach it, how it knows a reader, and the components that realize its doors | `PEIB` boundary · `PEID` identification · `PERB` realization binding |

**Behavior claims policy, and policy judges behavior.** The platform's behavior claims exactly one
profile, and the profile's constitutions judge every artifact construction admits.

**The profile stays external to the platform that claims it.** The platform architect proposes every
profile change, and the owner also accepts it. The architect never accepts a profile change alone, and a profile change never travels with the content it
judges.

## 4. Each requirement is decided once

Each constitution restates one part of the standard. Its machine block holds one row for each
requirement of that part. A row names the condition that refuses a violation, or names its gap:

| Gap | Means |
|---|---|
| `pending` | Nothing refuses it yet, and the row's reason names what it waits for |
| `by_construction` | The machines' own code makes it hold. The row names the test that shows it, or says why nothing can break it |
| `not_platform` | It binds the standard, not a platform |

A refusal names its row as `<constitution>#<requirement>`, such as
`platform::PPCN_IDENTITY_AND_ADDRESSING#ID-1`. The profile names each part of the standard that no constitution
restates, with a reason. **So every requirement of the standard sits in exactly one place**, and
`tools/lanes/check_census.py` proves it. One more constitution, `PPCN_MODEL_RULES`, holds the two
rules RI-2 adds, and the conditions that join the artifacts of a whole release.

**Each rule names how anyone knows it holds** (D4). Observation proves a refusal: a planted defect shows the row refusing.
A rule that says something *cannot* happen needs a proof of another class, structural, comparative or derivational, because
watching one refusal never shows what cannot happen (`7a` §7.5).

**Four rules keep the rows exact:**

- **One condition per row.** A condition may serve several rows, and a refusal then names every row on it.
- **Every condition has one home:** construction's own steps, one constitution or the kind definitions.
- **The condition language is a subset of CEL** (`pgc-ri2-snapshot/SPECIFICATION.md` §6), with a small evaluator in each reader.
- **A snapshot is judged by its own policy.**

A platform code is closed. **A concept earns a kind of its own only through a separate owner, a separate rhythm of change, or
reuse across artifacts.**

## 5. What it owns, and what it never does

**It owns, for each platform:**

- **its dossier:** the platform ledger, its decision log, its change requests, and the seeds a tool
  writes from it;
- **its registry:** the platform's own lane artifacts. A tool generates most of them from the seeds,
  by the rules of `catalogs/PLATFORM_LANE_MAP.md`. People write only its doors and their realization
  bindings;
- **the shared registry,** `registry/`: the policy artifacts every platform shares. They are the
  kind definitions, disclosure views, constitutions, authorities, kind vocabulary, evidence content rule and
  admissibility table, with the eight state operations beside them. A platform's answers select them, and
  nothing generates them. Their authors write only what each block cannot say, and each reading
  view adds the parts its kind shares (D59). `check_lane_map.py` proves the lane map
  writes only what these definitions admit (D58);
- **its components:** the Rust source behind its doors, such as the one through which a domain's side
  effect changes an outside system;
- **its proposals:** the genesis and each platform change;
- **its planted defects:** the parity, baseline and acceptance cases that prove each rule refuses.

**It never:**

- **shares a domain's component.** The platform owns its doors, and each domain owns its own
  components.
- **edits a seed.** A tool writes the seeds from the ledger. Change the ledger, and write them again.
- **names a file by its path.** Each artifact declares its identity inside itself.
- **holds a snapshot.** Construction writes snapshots to the workspace, outside every repository.

## 6. Try it: read the genesis

Seal the platform with the regression first (`pgc-ri2-conformance/conform.sh --clean`). Then check the
sealed genesis, and ask it one declared question:

```sh
W=~/protocol-governed-computing-ri2
S=$W/snapshots/signed_federated.0/genesis/releases/0/binding
$W/pgc-ri2-construction/target/release/construct --accept $S
$W/pgc-ri2-snapshot/target/release/inspect $S --evidence $W/evidence --token $W/data/platform/operator.token platform::PBRO_ARTIFACTS_BY_KIND kind=platform_authority
```

```
accepted snapshot f36b64ae…: 123 leaves, claims platform::PPNP_SIGNED_FEDERATED; pending: externality
{"identities":["platform::PPAU_DOMAINS","platform::PPAU_FEDERATIONS","platform::PPAU_OWNER","platform::PPAU_PLATFORM"]}
```

### What just happened

Acceptance recomputed every digest from the bytes, ran the composition rules again and verified the
operator's signature, then named the one requirement still pending. The inspector answered only because the platform itself declares
that read, `PBRO_ARTIFACTS_BY_KIND`, and because the operator's token identified the reader. **A
question no read operation declares gets a refusal**, and so does a reader the profile gives no
standing. The profile names the readers in `read_surface.readers`: the operator, a client and a checker
on `signed_federated`. Reaching the inspector on the same machine gives no standing (AI-18). The read left
a record in `evidence/`.

Add `--serve` in place of the read to browse the same answers as a web page. Open the address it
prints, which carries the token once.

## 7. Layout

```
PLATFORM_MAP.md                 every artifact under one of seven concerns, drawn by a tool. No seal holds it
CONDITIONS.md                   each shared condition in one plain sentence, with an example it refuses. No seal holds it
OWNER.pub                       the owner's public key, which checks who approves each domain's rules. No seal holds it
registry/                       shared by every platform
    platform-policy/<KIND>/     constitutions, kind vocabulary and definitions, evidence content rule, admissibility, disclosure views, authorities
    platform-behavior/<KIND>/   the eight state operations
platforms/
    signed_federated/               the platform every domain runs on: every snapshot signed, one worker per domain
        dossier/                    CR_0_FULL_PLATFORM_LEDGER_SIGNED_FEDERATED.md · PLATFORM_DECISIONS_… · seeds/
        registry/
            platform-policy/<KIND>/     profiles and outside systems: generated .yaml
            platform-behavior/<KIND>/   the operating model, storage, readers and read operations:
                                        generated .yaml; the doors: authored .md
            platform-binding/<KIND>/    boundary and identification: generated .yaml;
                                        the doors' realization bindings: authored .md
        implementation/             the source behind the doors, in Rust, built to WebAssembly
        construction_proposals/     GENESIS_SIGNED_FEDERATED
        verification/defects/       parity, baseline and acceptance cases, with their fixtures
        verification/stand_ins/     what stands in for an outside system in a case
    local_unsigned/                 an example: one machine, no signing key. Nothing runs on it
```

Every platform folder takes the same five folders, and a folder appears when the platform first needs
it. A platform's proposals cite the shared registry through `../../../registry/`, and the draft
tool reads it with `--shared ../../registry`. A person writes `.md`, with prose and one machine
block. A tool writes `.yaml`, the machine block alone, and nobody edits it. Each kind folder is named by the kind's full name in capitals, such as
`registry/platform-policy/PLATFORM_CONSTITUTION/`.

## 8. Rules this repo enforces

1. **A platform's behavior claims exactly one profile**, and that profile's constitutions judge it.
2. **Two parties accept every profile change**, and the change travels alone.
3. **Each requirement of the standard sits in exactly one place.**
4. **A refusal names its constitution row.**
5. **A domain reaches the outside only through the platform's doors.**
6. **Every platform ledger asks the same questions with the same options.**
7. **Seeds are generated.** Nobody edits one.
8. **The genesis holds no business content.**

## 9. How to know it works

```sh
cd ~/protocol-governed-computing-ri2
bash pgc-ri2-conformance/conform.sh --clean
```

For `signed_federated`, the regression regenerates the seeds from its ledger and compares them, checks
every constitution's rows against the standard, checks that every requirement sits in one place,
compares the genesis with what the capability map implies, seals the genesis and the platform
change, and runs every planted defect through both readers. The genesis must come back with the
same identity.

## 10. Where the architecture is explained

- `platform::PPKD_CONSTITUTION`, in `registry/`: what a constitution row holds.
- `pgc-ri2-transformation/doc/TERMS.md`: every kind code.
- `pgc-ri2-transformation/doc/DOSSIER_PROCESS.md`: how the designer answers the platform ledger.
