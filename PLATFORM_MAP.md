# Platform map

Every artifact of `signed_federated`, under the question it answers. `tools/lanes/draw_platform_map.py` in
`pgc-ri2-transformation` draws this page from the genesis proposal and `catalogs/PLATFORM_CONCERNS.md`. Nobody edits it.

## Seven concerns

| | The question it answers | Policy | Behavior | Binding |
|---|---|---|---|---|
| **Trigger** | What may start a run, and how does it arrive? | — | `PBOM` · delivery | `PEIB` boundary: 1 |
| **Execution** | Where, when and within what limits does a run work? | `PPEP` environment profile: 1 | `PBOM` · placement<br>`PBOM` · scheduling<br>`PBOM` · budget | — |
| **Persistence** | What does the platform remember, and what survives a failure? | — | `PBSW` state operation: 8<br>`PBST` storage: 1 | — |
| **Reach** | Which operations can components call, and which outside systems do they reach? | `PPOS` outside system: 2 | `PBCS` door: 4<br>`PBOM` · external effects | `PERB` realization binding: 4 |
| **Evidence** | What proves an outcome, and what is kept only for diagnosis? | `PPEC` evidence content rule: 1 | `PBOM` · evidence store<br>`PBOM` · debug log | `PEEO` evidence obligation: 0 |
| **Audience** | Who may read the governance, and what do they see? | `PPDV` disclosure view: 6 | `PBRO` read operation: 9<br>`PBAC` reader: 3 | `PEID` identification: 1 |
| **Change** | How does the platform move to a new release? | — | — | — |

## The frame that serves all seven

| | The question it answers | Policy | Behavior | Binding |
|---|---|---|---|---|
| **Language** | What can we say? | `PPKV` kind vocabulary: 1<br>`PPKD` kind definition: 39 | — | — |
| **Authority** | Who decides? | `PPAU` authority: 4 | — | — |
| **Promise** | What does this platform claim to be? | `PPNP` profile: 1 | — | — |
| **Rules** | What must hold, and which sources count? | `PPCN` constitution: 27<br>`PPAD` admissibility table: 1 | — | — |

**The seven concerns hold 41 artifacts, the frame holds 73, and one serves several concerns.** That one is `PBOM_SIGNED_FEDERATED`,
which says how the platform runs, with a section for each subject. Together they are the 115 artifacts of the genesis. A number
counts a kind's artifacts. A dash means that no kind of that lane has its home there.

## Trigger

What may start a run, and how does it arrive?

| Artifact | What it is | Why it is here |
|---|---|---|
| `PEIB_SIGNED_FEDERATED` | The protocols that reach the platform, the methods by which it knows a caller, and who can reach it | Ledger A-24, C7-1 to C7-3 |
| `PBOM_SIGNED_FEDERATED`, section `delivery` | How the platform delivers events and queued requests to the workflows they start | Ledger C15-1 to C15-4 |

Its rules: `PPCN_INTERACTION`, `PPCN_GOVERNED_INTERACTION_BOUNDARY`.

- **Decided in code alone:** A sign-in link lasts 15 minutes, and a session has no time limit. No ledger question asks for either.
- **Decided in code alone:** The timeouts of the link between two nodes. No ledger question asks for them.
- **Missing:** A limit on how often a caller may ask. No use needs it yet.

## Execution

Where, when and within what limits does a run work?

| Artifact | What it is | Why it is here |
|---|---|---|
| `PPEP_SIGNED_FEDERATED` | What the platform needs from the environment it runs in, and what it takes on trust there | Ledger B-1 to B-9, B-11 to B-14 |
| `PBOM_SIGNED_FEDERATED`, section `placement` | Which roles the platform runs, and what keeps executions apart | Ledger C1-1, C1-4 |
| `PBOM_SIGNED_FEDERATED`, section `scheduling` | When and in what order work runs | Ledger C2-1 |
| `PBOM_SIGNED_FEDERATED`, section `budget` | How the platform enforces the fuel, memory and output limits of each execution | Ledger C10-1 |

Its rules: `PPCN_EXECUTION_MODEL`, `PPCN_RUNTIME`, `PPCN_EXECUTION_ENVIRONMENT_PROFILES`.

- **Missing:** The operator's stop of one workflow. RT-15 is pending (R8).
- **Missing:** Several workers for one domain, and isolation by a process or a container. No code runs them. Each becomes an option with its code and its test.

## Persistence

What does the platform remember, and what survives a failure?

| Artifact | What it is | Why it is here |
|---|---|---|
| `PBSW_CREATE_RECORD` | Create record | Every platform shares it |
| `PBSW_CREATE_RECORD_TYPE` | Create record type | Every platform shares it |
| `PBSW_DELETE_RECORD` | Delete record | Every platform shares it |
| `PBSW_DELETE_RECORD_TYPE` | Delete record type | Every platform shares it |
| `PBSW_READ_RECORD` | Read record | Every platform shares it |
| `PBSW_READ_RECORD_TYPE` | Read record type | Every platform shares it |
| `PBSW_UPDATE_RECORD` | Update record | Every platform shares it |
| `PBSW_UPDATE_RECORD_TYPE` | Update record type | Every platform shares it |
| `PBST_SIGNED_FEDERATED` | Which stores the platform keeps, and their format | Ledger C3-1, C3-4, C13-1, C13-2 |

Its rules: `PPCN_RECORDS_AND_TRANSACTIONS`.

- **Decided in code alone:** A run that a crash stops before its commit leaves nothing, and no record of the attempt. Ledger C4-1 answers no. Another answer needs the door `PBCS_RECORD_ATTEMPT`.
- **Decided in code alone:** A run that loses a commit race decides again, up to 3 attempts. No ledger question asks for the number.
- **Missing:** Backup and restore, large objects, and confidentiality for each record type. No member needs them yet.

## Reach

Which operations can components call, and which outside systems do they reach?

| Artifact | What it is | Why it is here |
|---|---|---|
| `PPOS_LOCAL_PLACE` | A log on the local machine, outside the records the platform keeps for a domain | Ledger C6-3, C6-7 |
| `PPOS_MAIL_SERVER` | A mail server on which a domain has an account | Ledger C6-3, C6-7 |
| `PBCS_CONDITION_EVALUATOR` | Judge a request by a domain's rules | Ledger A-27. `PERB_CONDITION_EVALUATOR` names what realizes it |
| `PBCS_KEYED_HASH` | Hash a value with the domain's secret | Ledger C14-1, C14-2. `PERB_KEYED_HASH` names what realizes it |
| `PBCS_MUTATE_EXTERNAL` | Change the outside world | Ledger C6-1 to C6-3. `PERB_MUTATE_EXTERNAL` names what realizes it |
| `PBCS_OBSERVE_EXTERNAL` | Read the outside world | Ledger C6-1, C6-3, C6-5. `PERB_OBSERVE_EXTERNAL` names what realizes it |
| `PERB_CONDITION_EVALUATOR` | The machine behind PBCS_CONDITION_EVALUATOR | Ledger A-27 |
| `PERB_KEYED_HASH` | The component behind PBCS_KEYED_HASH | Ledger C14-1, C14-2 |
| `PERB_MUTATE_EXTERNAL` | The component behind PBCS_MUTATE_EXTERNAL | Ledger C6-1 to C6-3 |
| `PERB_OBSERVE_EXTERNAL` | The component behind PBCS_OBSERVE_EXTERNAL | Ledger C6-1, C6-3, C6-5 |
| `PBOM_SIGNED_FEDERATED`, section `external_effects` | What evidence keeps of an outside system's answer | Ledger C6-5 |

Its rules: `PPCN_COMPONENT`.

- **Decided in code alone:** A mail call ends after 30 seconds. The environment profile promises the same number, and the code holds its own copy.

## Evidence

What proves an outcome, and what is kept only for diagnosis?

| Artifact | What it is | Why it is here |
|---|---|---|
| `PPEC` | Evidence content rule | Every platform shares it |
| `PEEO`, none | A claim about the platform, and the observations that settle it | No claim of the platform has its obligation written yet. It waits for the work on evidence obligations (R35) |
| `PBOM_SIGNED_FEDERATED`, section `evidence_store` | What protects evidence, and the envelope of every event | Ledger C9-2 |
| `PBOM_SIGNED_FEDERATED`, section `debug_log` | The log support staff read to troubleshoot a run. Never evidence | Ledger C12-1 to C12-4 |

Its rules: `PPCN_EVIDENCE_ATTESTATION_PROVENANCE`.

- **Missing:** Measures of a running platform, beyond the debug log. No use needs them yet.
- **Missing:** Signed checkpoints on the chain of evidence, and a debug log that the platform's readers may see. No code does either. Each becomes an option with its code and its test.
- **Missing:** Evidence that expires, a quorum of keys, and a key held in hardware. No code does any of them. Each becomes an option with its code and its test.

## Audience

Who may read the governance, and what do they see?

| Artifact | What it is | Why it is here |
|---|---|---|
| `PPDV_ADDRESSES` | Addresses | Every platform shares it |
| `PPDV_CANONICAL_FORM` | Canonical form | Every platform shares it |
| `PPDV_EXECUTION_PLAN` | Execution plan | Every platform shares it |
| `PPDV_IDENTITY_INDEX` | Identity index | Every platform shares it |
| `PPDV_KIND_INDEX` | Kind index | Every platform shares it |
| `PPDV_STORE_INDEX` | Store index | Every platform shares it |
| `PBRO_ARTIFACTS_BY_KIND` | Artifacts by kind. It answers *what it contains* | Ledger C8-2 |
| `PBRO_ARTIFACT_BY_IDENTITY` | Artifact by identity. It answers *what it contains* | Ledger C8-2 |
| `PBRO_DETERMINATIONS_ABOUT` | Determinations about. It answers *what it determined* | Ledger C8-2 |
| `PBRO_GOVERNANCE_OF` | Governance of. It answers *what governs what* | Ledger C8-2 |
| `PBRO_OPERATIONS` | Operations. It answers *what governs what* | Ledger C8-2 |
| `PBRO_PROFILE` | Profile. It answers *what it determined* | Ledger C10-1 |
| `PBRO_SNAPSHOT_SELF` | Snapshot self. It answers *what it is* | Ledger C8-2 |
| `PBRO_TRANSITIONS_OF` | Transitions of. It answers *what governs what* | Ledger C8-2 |
| `PBRO_WRITERS_OF` | Writers of. It answers *what governs what* | Ledger C8-2 |
| `PBAC_CHECKER` | The checker | Ledger A-24, A-26 |
| `PBAC_CLIENT` | The client | Ledger A-24, A-26 |
| `PBAC_OPERATOR` | The operator | Ledger A-24, A-26 |
| `PEID_OPERATOR` | How the platform knows `PBAC_OPERATOR` | Ledger A-24, A-26 |

Its rules: `PPCN_GOVERNED_INSPECTION`, `PPCN_PROJECTION`.

## Change

How does the platform move to a new release?

No artifact has its home here. The rules below govern it.

Its rules: `PPCN_SNAPSHOT`, `PPCN_GOVERNED_CONSTRUCTION`, `PPCN_GOVERNED_TRANSFORMATION`, `PPCN_SUPERSESSION`.

- **Decided in code alone:** A node stops, the operator activates the release, and the node starts on it. The runtime offers one way, and the architecture of `pgc-ri2-execution` describes it.
- **Decided in code alone:** Which public key a node trusts. The key stands outside the snapshot on purpose, because a snapshot never vouches for itself.
- **Missing:** The replacement of a key, a member's exit, and the deletion of an old release. CO-15 and SU-12 are pending, and no requirement names the key.

## Language

What can we say?

| Artifact | What it is | Why it is here |
|---|---|---|
| `PPKV` | Kind vocabulary | Every platform shares it |

Its rules: `PPCN_KIND_VOCABULARY`, `PPCN_MACHINE_BLOCK`, `PPCN_GOVERNANCE_ONTOLOGY`, `PPCN_IDENTITY_AND_ADDRESSING`.

## Authority

Who decides?

| Artifact | What it is | Why it is here |
|---|---|---|
| `PPAU_DOMAINS` | The domains | Every platform shares it |
| `PPAU_FEDERATIONS` | The federations | Every platform shares it |
| `PPAU_OWNER` | The owner | Every platform shares it |
| `PPAU_PLATFORM` | The platform | Every platform shares it |

Its rules: `PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY`.

## Promise

What does this platform claim to be?

| Artifact | What it is | Why it is here |
|---|---|---|
| `PPNP_SIGNED_FEDERATED` | What the platform guarantees, the call forms it admits, its trust root and its read policy | Ledger A-1, A-3 to A-18, A-21, A-25 to A-27 |

Its rules: `PPCN_NORMATIVE_PLATFORM_PROFILE`, `PPCN_DOMAIN_PROFILES`.

## Rules

What must hold, and which sources count?

| Artifact | What it is | Why it is here |
|---|---|---|
| `PPAD` | Admissibility table | Every platform shares it |

Its rules: `PPCN_GOVERNANCE_STANDARD`, `PPCN_ENFORCEMENT_AND_REFUSAL`, `PPCN_PGC_MODEL`, `PPCN_ARCHITECTURAL_INVARIANTS`, `PPCN_MODEL_RULES`, `PPCN_COMPOSITION_AND_FEDERATION`.

## What another answer would bring

The capability map names these, and this platform chose otherwise. No platform has built them yet.

| Artifact | The answer that brings it |
|---|---|
| `PBCS_RECORD_ATTEMPT` | C4-1: yes |

## The two libraries

Most policy artifacts belong to two libraries. Look things up in them, and start reading with the concerns above.

**The constitutions (27)** hold the rules. Each one restates one document of the standard, and `PPCN_MODEL_RULES` holds the rules of the model. Each
section above names its own.

**The kind definitions (39)** say what an artifact of each kind may hold: 20 for the platform, 14 for a domain, 3 for a federation, 7 for what runs produce. 5 of them serve two owners, so they count twice.
