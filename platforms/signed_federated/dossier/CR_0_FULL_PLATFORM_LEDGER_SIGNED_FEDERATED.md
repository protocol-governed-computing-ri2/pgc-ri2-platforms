# CR_0_FULL_PLATFORM_LEDGER_SIGNED_FEDERATED

identity: `platform::PLATFORM_LEDGER_SIGNED_FEDERATED` · template `platform::PLATFORM_LEDGER_TEMPLATE` · cr 0

## P. Purpose

### P-1 · What is this platform, in the designer's own words?
`value` · seeds nothing · traces `6a` §3
fields: `statement`
```yaml
statement: A signed federated platform.
```

## A. Platform policy — the profile

### A-1 · Which facilities does the platform use?
`many` · seeds `PPNP` · traces `6a` §3.2
options: interaction boundary · inspection read surface · transformation · federation
```yaml
- interaction boundary
- inspection read surface
- transformation
- federation
```

### A-2 · Which artifact kinds does the platform admit?
`many` · seeds `PPKV` · traces `6a` §7, KV-9
options: PPNP platform profile · PPEP environment profile · PPKV kind vocabulary · PPKD kind definition · PPEC evidence content rule · PPAD admissibility table · PPDV disclosure view · PPAU platform authority · PPCN platform constitution · PPOS outside system · PBPL placement · PBSH scheduling · PBST storage · PBRC recovery · PBCS door · PBSW state operation · PBEF external effects · PBDL debug log · PBRO read operation · PBAC reader · PBED evidence store · PBBG budget · PBDY delivery · PBCV change and versioning · PEIB boundary · PERB platform realization binding · PEID platform identification · PEEO platform evidence obligation · DBAC actor · DBWF atomic workflow · DBCC component contract · DBCT transform · DBCS side effect · DBSC service contract · DPNP domain profile · DPCN domain constitution · DPAU domain authority · DPSD subdomain · DPRT record type · DPRL relation type · DERB domain realization binding · DEID domain identification · DEEO domain evidence obligation · FPNP federation profile · FPMF manifest · FPCN federation constitution
```yaml
- PPNP platform profile
- PPEP environment profile
- PPKV kind vocabulary
- PPKD kind definition
- PPEC evidence content rule
- PPAD admissibility table
- PPDV disclosure view
- PPAU platform authority
- PPCN platform constitution
- PPOS outside system
- PBPL placement
- PBSH scheduling
- PBST storage
- PBRC recovery
- PBCS door
- PBSW state operation
- PBEF external effects
- PBDL debug log
- PBRO read operation
- PBAC reader
- PBED evidence store
- PBBG budget
- PBDY delivery
- PBCV change and versioning
- PEIB boundary
- PERB platform realization binding
- PEID platform identification
- PEEO platform evidence obligation
- DBAC actor
- DBWF atomic workflow
- DBCC component contract
- DBCT transform
- DBCS side effect
- DBSC service contract
- DPNP domain profile
- DPCN domain constitution
- DPAU domain authority
- DPSD subdomain
- DPRT record type
- DPRL relation type
- DERB domain realization binding
- DEID domain identification
- DEEO domain evidence obligation
- FPNP federation profile
- FPMF manifest
- FPCN federation constitution
```

### A-3 · Which outcomes may a contract declare?
`many` · seeds `PPNP` · traces `6a` §7
options: succeeded · refused · not applicable · failed
```yaml
- succeeded
- refused
- not applicable
- failed
```

### A-4 · Which result classes does the interaction boundary return?
`many` · seeds `PPNP` · traces `6a` §7, `5a`
options: accepted · refused · invalid · unavailable
```yaml
- accepted
- refused
- invalid
- unavailable
```

### A-5 · Which projections does a snapshot carry?
`many` · seeds `PPNP` · traces `6a` §7, `4b`
options: canonical form · kind index · identity index · store index · addresses · execution plan · boundary table · read surface · closure table
```yaml
- canonical form
- kind index
- identity index
- store index
- addresses
- execution plan
```

### A-6 · What form do names take, and does the profile list every namespace?
`one` · seeds `PPNP` · traces `6a` §7, ID-12
options: <namespace>::<IDENTITY>, closed set · <namespace>::<IDENTITY>, open set
```yaml
<namespace>::<IDENTITY>, closed set
```

### A-7 · What does a checker trust when it verifies the platform's evidence?
`one` · seeds `PPNP` · traces `6a` §7, EV-10
options: none: the platform vouches for its own evidence · one operator key · separate builder and operator keys · quorum of keys · hardware-backed key
```yaml
one operator key
```

### A-8 · How long does the platform keep evidence?
`value` · seeds `PPNP` · traces `6a` §7
fields: `days`
```yaml
days: indefinite
```

### A-9 · Who may read the platform?
`one` · seeds `PPNP` · traces `6a` §7, `5b` §11
options: operator only · named caller classes · all callers
```yaml
named caller classes
```

### A-10 · Does the platform record who made each read?
`one` · seeds `PPNP` · traces `6a` §7
options: yes · no
```yaml
yes
```

### A-11 · Without an interaction boundary, how does a reader reach the platform?
`one` · seeds `PPNP` · requires A-1 · when `"interaction boundary" in as_list(answer["A-1"]) || answer["A-11"] != "not applicable"` · traces `6a` §7, `5b` §2.1
options: not applicable · declared local port · declared inspection binding · a local read tool on the same host
```yaml
not applicable
```

### A-12 · Which conditions must hold before construction builds the platform?
`many` · seeds `PPNP` · traces `6a` §7, `4d`
options: every outcome routed · every workflow reaches a terminal state · every reference closed · every side effect names its state · every effect ordering declared
```yaml
- every outcome routed
- every workflow reaches a terminal state
- every reference closed
- every side effect names its state
- every effect ordering declared
```

### A-13 · Does the platform govern each interaction form as an artifact?
`one` · seeds `PPNP` · traces `6a` §7, `5a`
options: yes · no · not applicable
```yaml
yes
```

### A-14 · Does the platform govern each protocol binding as an artifact?
`one` · seeds `PPNP` · traces `6a` §7, `5a`
options: yes · no · not applicable
```yaml
yes
```

### A-15 · What proves the genesis claim?
`many` · seeds `PPNP` · traces `6a` §7, `7b` §9
options: every node verifies a signed manifest · independent rebuild reproduces the identity · checker re-derives the closure · acceptance recomputes integrity from every artifact's bytes · composition conformance rules pass
```yaml
- every node verifies a signed manifest
- acceptance recomputes integrity from every artifact's bytes
- composition conformance rules pass
```

### A-16 · Which conformance claims does the profile make?
`many` · seeds `PPNP` · traces NP-8
options: SNAPSHOT_IMMUTABILITY · DETERMINISTIC_EXECUTION · COMPILED_INVOCATION_RESOLUTION
```yaml
- SNAPSHOT_IMMUTABILITY
- DETERMINISTIC_EXECUTION
- COMPILED_INVOCATION_RESOLUTION
```

### A-17 · Which profile does this profile derive from?
`value` · seeds `PPNP` · traces `6a` §10
fields: `profile`
```yaml
profile: none
```

### A-18 · Which domains does the platform require, and which does it rule out?
`many` · seeds `PPNP` · traces `6a` §8
options: required: platform · inspection · transformation · conformance; excluded: platform · inspection · transformation · conformance
```yaml
required:
  - platform
  - inspection
excluded: []
```

### A-19 · How does the platform classify record fields?
`one` · seeds `PPEC` · traces EV-5
options: the determination contract's default classification · extension
```yaml
the determination contract's default classification
```

### A-20 · Which sources may supply a value in each role?
`one` · seeds `PPAD` · traces Principle 5, AI-2
options: the default admissibility table · extension
```yaml
the default admissibility table
```

### A-21 · What does the platform do when a change fails partway?
`one` · seeds `PPNP` · traces SM-7a
options: refuse the run, never resume · resume from a declared state
```yaml
refuse the run, never resume
```

### A-23 · Does the platform need a rule beyond the standard?
`open` · seeds `PPCN` · traces `6a` §3, §5
fields: each need the template does not offer, in plain words
```yaml
[]
```

### A-24 · How does the platform identify a reader?
`one` · seeds `PBAC` · traces `6a` §7, SM-13, AI-18
options: a token only the operator can read · the name the caller gives
```yaml
a token only the operator can read
```

### A-25 · Who may propose a change to construction?
`one` · seeds `PPNP` · traces SM-13, `1b` §11, CA-13
options: the platform architect for the platform, a forward-deployed business architect for domains, a federation steward for federations · the platform architect or the owner for the platform, a forward-deployed business architect for domains, a federation steward for federations
```yaml
"the platform architect for the platform, a forward-deployed business architect for domains, a federation steward for federations"
```

### A-26 · Which caller classes may read the platform?
`many` · seeds `PPNP`, `PBAC` · requires A-9 · traces `5b` §11, CA-13
options: operator · client · checker · every caller
```yaml
- operator
- client
- checker
```

### A-27 · Which forms may a workflow's step take?
`many` · seeds `PPNP` · traces `3a` §3, CP-1
options: state operation · rule check · component contract · service request
```yaml
- state operation
- rule check
- component contract
- service request
```

## B. Platform policy — the environment

### B-1 · Which environment does the profile describe?
`one` · seeds `PPEP` · traces `6b` §9
options: single node · single node, multi-worker · multi-node federated · edge
```yaml
multi-node federated
```

### B-2 · What must the platform reach before it starts a run?
`many` · seeds `PPEP` · traces `6b` §3 availability
options: the snapshot · the evidence store · the coordinator
```yaml
- the snapshot
- the evidence store
```

### B-3 · What does the platform do when it loses a worker?
`one` · seeds `PPEP` · traces `6b` §3 availability, SM-7a
options: refuse the run · re-dispatch work not yet begun
```yaml
refuse the run
```

### B-4 · Which placement rules apply?
`many` · seeds `PPEP` · traces `6b` §3 placement
options: the worker role never reads the signing key · only the boundary role accepts connections from outside · the worker role adds evidence, and never changes or removes it
```yaml
- the worker role never reads the signing key
- only the boundary role accepts connections from outside
- the worker role adds evidence, and never changes or removes it
```

### B-5 · Which resource limits apply?
`value` · seeds `PPEP` · traces `6b` §3 resource
fields: `bounds`
```yaml
bounds: none
```

### B-6 · Which deadlines apply?
`value` · seeds `PPEP` · traces `6b` §3 timing
fields: `deadlines`
```yaml
deadlines: outside_calls_end_after_30_seconds
```

### B-7 · Which kinds of isolation does the environment require?
`many` · seeds `PPEP` · traces `6b` §3 isolation
options: roles on different nodes talk only over an encrypted link · isolation between tenants
```yaml
- roles on different nodes talk only over an encrypted link
```

### B-8 · Which failures must the platform survive?
`one` · seeds `PPEP` · traces `6b` §3 failure mode
options: crash-stop · crash-recovery · crash-recovery with partitions
```yaml
crash-stop
```

### B-9 · Which distribution rules apply?
`many` · seeds `PPEP` · traces `6b` §8.3
options: replication · reachability · bounded staleness · agreement on current snapshot
```yaml
- reachability
- agreement on current snapshot
```

### B-10 · Which facts about the environment may affect a result?
`many` · seeds `PBCS` · traces `6b` §6, EE-5
options: none · region · tier
```yaml
- none
```

### B-11 · Which systems does the environment rule out?
`open` · seeds `PPEP` · traces `6b` §9
fields: each need the template does not offer, in plain words
```yaml
[]
```

### B-12 · Which conformance claims does the environment profile make?
`many` · seeds `PPEP` · traces `6b` §9, NP-8, AI-12, SN-11
options: relocation changes no determination · equivalence across environments
```yaml
- relocation changes no determination
- equivalence across environments
```

### B-13 · Which node roles may the environment host?
`many` · seeds `PPEP` · traces `6b` §3 placement, `6b` §9
options: boundary · coordinator · worker · evidence store · signer
```yaml
- boundary
- worker
- evidence store
- signer
```

### B-14 · What does the platform take on trust about its environment?
`many` · seeds `PPEP` · traces `6b` §3, `1b` §8
options: the clock · whoever runs the machines
```yaml
- the clock
- whoever runs the machines
```

## C. Platform behavior

### C1. Placement and roles

#### C1-1 · Which node roles exist?
`many` · seeds `PBPL` · requires B-13 · when `answer["C1-1"].all(r, r in as_list(answer["B-13"]))` · traces `6b` §3 placement
options: boundary · coordinator · worker · evidence store · signer
```yaml
- boundary
- worker
- evidence store
- signer
```

#### C1-2 · Which nodes accept a snapshot?
`one` · seeds `PBPL` · requires C1-1 · traces SN-8
options: every node accepts · the coordinator accepts
```yaml
every node accepts
```

#### C1-3 · Which worker runs each execution?
`one` · seeds `PBPL` · requires C1-1 · traces industry
options: any worker · pinned by domain · pinned by conflict unit
```yaml
pinned by domain
```

#### C1-4 · What isolates one execution from another?
`one` · seeds `PBPL` · traces D7
options: process · container · Wasm instance per execution
```yaml
Wasm instance per execution
```

#### C1-5 · Which substrate runs the nodes?
`one` · configuration · traces `6b` §10
options: none · containers · orchestrated cluster
```yaml
none
```

#### C1-6 · How many nodes run each role?
`value` · configuration · traces Spine rule 7
fields: `boundary`, `coordinator`, `worker`
```yaml
boundary: 1
coordinator: 0
worker: 1
```

### C2. Scheduling and concurrency

#### C2-1 · How does the platform schedule executions?
`one` · seeds `PBSH` · requires C1-1 · traces EX-4
options: serial, one worker · serial in each domain, one worker for each domain · parallel, several workers
```yaml
serial in each domain, one worker for each domain
```

#### C2-2 · In what unit does the platform order writes to governed state?
`one` · seeds `PBST` · requires C2-1 · traces P18
options: whole store · conflict unit
```yaml
whole store
```

#### C2-3 · Does the platform run independent steps of one execution at the same time?
`one` · seeds `PBSH` · traces `3a`
options: never · where the workflow declares independence
```yaml
never
```

### C3. Storage

#### C3-1 · Which store classes does the platform offer?
`many` · seeds `PBST` · traces industry
options: mutable record · append only log · registry
```yaml
- mutable record
- append only log
- registry
```

#### C3-2 · How many writers may a store have?
`one` · seeds `PBST` · requires C2-2 · traces industry
options: one writer · one writer per partition · one writer per conflict unit
```yaml
"one writer"
```

#### C3-3 · How does one execution commit its writes?
`one` · seeds `PBST` · traces D8, SM-7a
options: step by step · one transaction per execution
```yaml
one transaction per execution
```

#### C3-4 · In which format does the platform keep each domain's store?
`one` · seeds `PBST` · requires C3-1 · traces industry
options: JSON files · SQLite databases
```yaml
JSON files
```

### C4. Recovery and durability

#### C4-1 · Does the platform record each execution as a durable attempt?
`one` · seeds `PBRC` · requires B-8 · traces D8
options: yes · no
```yaml
no
```

#### C4-2 · What does the platform do with an open attempt when it restarts?
`one` · seeds `PBRC` · requires C4-1 · when `(answer["C4-1"] == "yes") == (answer["C4-2"] != "not applicable")` · traces D8
options: resume · discard · not applicable
```yaml
"not applicable"
```

### C5. Capability hosting

#### C5-3 · Does the platform need a capability that no answer implies?
`open` · seeds `PBCS` · traces `6a` §5
fields: each need the template does not offer, in plain words
```yaml
[]
```

### C6. External effects

#### C6-1 · Which external effects does the platform allow?
`many` · seeds `PBEF` · requires A-1 · when `size(answer["C6-1"]) == 1 && answer["C6-1"][0] == "none" || size(answer["C6-1"]) > 0 && !("none" in answer["C6-1"])` · traces D8
options: none · observing · mutating
```yaml
- observing
- mutating
```

#### C6-2 · How does the platform govern an effect that changes the outside world?
`one` · seeds `PBEF` · requires C6-1, C3-1 · when `("mutating" in as_list(answer["C6-1"])) == (answer["C6-2"] == "intent, receipt and reconcile") && (answer["C6-2"] != "intent, receipt and reconcile" || "append only log" in as_list(answer["C3-1"]))` · traces P11
options: not allowed · intent, receipt and reconcile
```yaml
intent, receipt and reconcile
```

#### C6-3 · Which outside systems may an effect reach?
`many` · seeds `PPOS` · requires C6-1 · traces D8, `industry`
options: local places · mail servers
```yaml
- local places
- mail servers
```

#### C6-4 · Where does the platform keep the credentials an effect needs?
`one` · seeds `PBEF` · requires C6-3 · traces `industry`
options: no credentials · a local secrets file
```yaml
a local secrets file
```

#### C6-5 · What may evidence hold about an outside system's answer?
`one` · seeds `PBEF` · requires C6-1 · traces EV-5
options: the whole answer · identifiers and outcomes only
```yaml
identifiers and outcomes only
```

#### C6-6 · What do run cases reach in place of an outside system?
`one` · seeds `PBEF` · requires C6-3 · traces `industry`
options: the live system · a local stand-in · not applicable
```yaml
a local stand-in
```

#### C6-7 · What does the platform trust an outside system's answer for?
`one` · seeds `PPOS` · requires C6-3 · traces `3e` §8, EV-10
options: its own word about what it did and what it holds · nothing
```yaml
its own word about what it did and what it holds
```

### C7. Interaction boundary

#### C7-1 · Which protocols connect to the boundary?
`many` · seeds `PEIB` · requires A-1 · traces `5a`, P21
options: HTTP · CLI · MCP
```yaml
- HTTP
```

#### C7-2 · By which methods does the boundary establish who a caller is?
`many` · seeds `PEIB` · requires A-1 · when `("interaction boundary" in as_list(answer["A-1"])) == (size(as_list(answer["C7-2"])) > 0)` · traces `5a`
options: a link mailed to the caller's address · a key each member holds · a sign-in through a member · a name the caller gives
```yaml
- a link mailed to the caller's address
- a key each member holds
- a sign-in through a member
```

#### C7-3 · Who can reach the boundary?
`one` · seeds `PEIB` · requires A-1 · when `("interaction boundary" in as_list(answer["A-1"])) == (answer["C7-3"] != "not applicable")` · traces `5a`, `industry`
options: this host only · the local network · anyone · not applicable
```yaml
"the local network"
```

### C8. Inspection

#### C8-2 · Does each read declare its class?
`one` · seeds `PBRO` · requires A-9 · traces IN-4
options: read or query, declared per operation
```yaml
read or query, declared per operation
```

### C9. Evidence mechanics

#### C9-1 · Where does evidence live?
`one` · seeds `PBED` · requires B-4 · traces `6b` §3 placement
options: per node · a shared store that no executing node holds
```yaml
per node
```

#### C9-2 · What protects the evidence log from changes?
`one` · seeds `PBED` · requires A-7 · traces P19
options: none · hash chain · hash chain with signed checkpoints
```yaml
hash chain
```

### C10. Budgets

#### C10-1 · Does each capability carry a deterministic budget?
`one` · seeds `PBBG` · requires C1-4 · traces P13
options: no · yes, with a routable BUDGET_EXHAUSTED outcome
```yaml
yes, with a routable BUDGET_EXHAUSTED outcome
```

### C11. Change and versioning

#### C11-1 · How does a platform move to a new snapshot?
`one` · seeds `PBCV` · requires C1-2 · traces industry
options: stop and switch · each node accepts and switches on its own
```yaml
"stop and switch"
```

#### C11-2 · What happens to stored state when a store's schema changes?
`one` · seeds `PBCV` · requires C3-1 · traces industry
options: no schema changes allowed · the platform makes the safe changes, and refuses any other · the transformation declares a migration
```yaml
the platform makes the safe changes, and refuses any other
```

### C12. Debug log

#### C12-1 · Does the platform keep a debug log?
`one` · seeds `PBDL` · traces D18
options: yes, a line when each run starts and one when it ends · no
```yaml
"yes, a line when each run starts and one when it ends"
```

#### C12-2 · How many lines does the debug log keep?
`value` · seeds `PBDL` · requires C12-1 · traces D18
fields: `lines`
```yaml
lines: 10000
```

#### C12-3 · How does each line show its time?
`one` · seeds `PBDL` · requires C12-1 · traces D18
options: UTC, ISO 8601, to the millisecond
```yaml
"UTC, ISO 8601, to the millisecond"
```

#### C12-4 · Who may read the debug log?
`one` · seeds `PBDL` · requires A-9 · traces D18, `5b` §11
options: the operator only · the callers the platform admits as readers (A-9)
```yaml
"the operator only"
```

### C13. Request log

#### C13-1 · Does the platform keep a request log for a domain that asks for one?
`one` · seeds `PBST` · requires C3-1 · traces SM-7a, `6c` §5
options: yes · no
```yaml
yes
```

#### C13-2 · How does a log entry commit?
`one` · seeds `PBST` · requires C13-1, C3-3, C3-1 · when `"append only log" in as_list(answer["C3-1"])` · traces SM-7a, D8
options: with the run's changes, in one transaction · on its own
```yaml
"with the run's changes, in one transaction"
```

### C14. Keyed hashing

#### C14-1 · Does the platform hash a value with a secret that only the domain's service holds?
`one` · seeds `PBCS` · traces `industry`
options: yes · no
```yaml
yes
```

#### C14-2 · Where does the platform keep each domain's secret?
`one` · seeds `PBCS` · requires C14-1 · when `(answer["C14-1"] == "yes") == (answer["C14-2"] != "not applicable")` · traces `industry`
options: a local secrets file for each domain · not applicable
```yaml
a local secrets file for each domain
```

### C15. Event delivery

When one operation's event starts another, the platform delivers the event. It reads the
domain's activity trail with one cursor per listening workflow and partition. A run started by an
event commits its records, its own event, its delivery record and its cursor together. A delivery
that stops is tried again, up to a bound, and then parked: the events about the same record wait
behind it, and the others flow on.

#### C15-1 · Into how many partitions does the platform divide each domain's events?
`one` · seeds `PBDY` · traces `3a` §8
options: one
```yaml
one
```

#### C15-2 · How many times does the platform attempt a delivery before it parks it?
`one` · seeds `PBDY` · traces `3a` §8
options: once · three times · five times
```yaml
once
```

#### C15-3 · Who releases a parked delivery?
`one` · seeds `PBDY` · traces `3a` §8
options: the operator
```yaml
the operator
```

#### C15-4 · How long does a request identity stay good?
`one` · seeds `PBDY` · traces `3a` §8
options: one day · seven days · thirty days
```yaml
thirty days
```

## X. Open, parked and unplaced

### X-1 · open · Which questions wait on someone?
`many` · seeds nothing, and refuses what it blocks · traces `industry`
fields: `asks`, `waits_on`, `blocks`, `undecided`. `undecided` lists the options still undecided when a `many` answer chooses only some of them
```yaml
[]
```

### X-2 · parked · What did the designer say that belongs to a later question?
`many` · seeds nothing · traces `industry`
fields: `said`, the designer's own words; `for`, the question it waits for. The worker tells the designer when it parks an item, and brings it back when that question comes up.
```yaml
[]
```

### X-3 · unplaced · What did the designer say that no question can hold?
`many` · seeds nothing, and keeps the ledger incomplete · traces `industry`
fields: `said`, the designer's own words; `nearest`, the closest question; `why`, why it fits none. The template steward resolves each item: it moves to an existing question, the template changes to ask it, or the designer closes it with a reason.
```yaml
[]
```
