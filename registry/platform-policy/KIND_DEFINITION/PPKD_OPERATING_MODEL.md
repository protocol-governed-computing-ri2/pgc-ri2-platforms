# PPKD_OPERATING_MODEL — Kind definition: operating model

identity: `platform::PPKD_OPERATING_MODEL`

This definition sets the full rules for every operating model: how one platform runs. Each section holds one
subject, and each subject keeps its own fields. Construction checks every operating model against this
definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Execution Environment Profiles §3 (`6b`), Execution Model (`3a`), Evidence, Attestation & Provenance (`3e`) and Snapshot §7 (`3b`) |

## Identity

**Each operating model's identity takes the form `platform::PBOM_<NAME>`.** `<NAME>` names the platform it
serves, such as `LOCAL_UNSIGNED`.

## The declaration

The declaration holds exactly these sections and fields. Construction refuses any other. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `delivery.partitions` | Yes | The number of partitions the platform divides each domain's events into, by the subject of each event. It keeps one cursor per listening workflow and partition (C15-1) |
| `delivery.attempts` | Yes | How many times the platform attempts a delivery that stops, before it parks it. The limit covers events, queued requests and their replies (C15-2) |
| `delivery.released_by` | Yes | Who releases a parked delivery, and with it the deliveries about the same record that wait behind it (C15-3) |
| `delivery.identity_lasts` | Yes | How many seconds a request identity stays good after the platform first binds it. Within them a repeat gets the first outcome. After them the platform refuses it (C15-4) |
| `placement.roles` | Yes | The node roles the platform runs, at least one (C1-1) |
| `placement.isolation` | Yes | What keeps one execution apart from another: a WebAssembly instance for each (C1-4) |
| `scheduling.schedule` | Yes | How the platform schedules executions: `serial_one_worker`, or `serial_in_each_domain` with one worker for each domain (C2-1). See below |
| `budget.budgets` | Yes | Deterministic budgets with a routable `BUDGET_EXHAUSTED` outcome (C10-1) |
| `external_effects.answers_in_evidence` | Yes | How much of an outside answer the evidence keeps: identifiers and outcomes (C6-5) |
| `evidence_store.protection` | Yes | What protects the evidence log from changes: a hash chain (C9-2) |
| `evidence_store.event_envelope` | Yes | The fields the runtime adds to each event it announces in a domain's log, in the field language. Every platform declares the same envelope, from the lane map. A logged event holds exactly these fields and its `carries` |
| `debug_log.kept` | Yes | `not_kept`, or a mapping that says how the platform keeps the log (C12-1). See below |
| `provenance` | Yes | The seed, and the checklist items each section came from. A trace field |

## The sections

| Section | What it covers | Governed by |
|---|---|---|
| `delivery` | How the platform delivers events and queued requests to the workflows they start | The platform profile |
| `placement` | Which roles the platform runs, and what keeps executions apart | The platform profile and the environment profile |
| `scheduling` | When and in what order work runs | The platform profile and the environment profile |
| `budget` | How the platform enforces the fuel, memory and output limits of each execution | The platform profile |
| `external_effects` | What evidence keeps of an outside system's answer | The platform profile |
| `evidence_store` | What protects evidence, and the envelope of every event | The platform profile and the environment profile |
| `debug_log` | The log support staff read to troubleshoot a run. Never evidence | The platform profile |

## Rules of the sections

**A declared outcome completes a delivery.** A refusal is a declared outcome, so the platform moves on. Only a run
that stops, such as a closure failure or a spent budget, counts as a failed attempt.

**An expired identity never runs again.** The platform keeps every identity it binds, so it refuses a very late
repeat and never runs it as a new request.

**A parked delivery holds only its own record.** The deliveries with the same partition key wait behind it on that
cursor, and the others flow on.

**The environment profile allows every role.** The row `platform::PPCN_NORMATIVE_PLATFORM_PROFILE#NP-6` refuses an
operating model that uses a role its governing environment profile leaves out of `allows_roles`.

**A serial schedule promises the result of one run at a time.** The committed runs of a domain give the result of some
order, one after another (`3f` RC-5). Two programs on one node may overlap. The check at commit then makes the later
run decide again.

**Evidence holds the identifiers and outcomes of an outside answer, never its content.**

**The runtime keeps what five fields say.** They are `isolation`, `schedule`, `budgets`, `answers_in_evidence` and
`protection`. This definition allows only the values the runtime keeps. The runtime compares them again when it opens
a release, and refuses a release that declares anything else. A new value joins with its code and its test.

When the platform keeps a debug log, `kept` holds:

| Field | What it holds |
|---|---|
| `lines_at` | When the platform writes a line: `run_start` and `run_end` (C12-1) |
| `line_holds` | What each line holds: `time`, `public_operation`, `outcome`, `result_class` and `error`. A line never holds a run's inputs, its results or the caller's name (C12-1) |
| `keeps_lines` | How many of the newest lines the log keeps. It drops the oldest (C12-2) |
| `time` | How each line shows its time: `utc_iso8601_milliseconds` (C12-3) |
| `readers` | Who may read it: `operator_only` (C12-4) |
| `evidence` | Always `never`. The log's times differ on every run, so it stays outside snapshots, determination records and run cases |

## Machine block

```yaml
envelope:
  identity: platform::PPKD_OPERATING_MODEL
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: operating_model, namespace: platform, pattern: PBOM_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile_and_environment_profile}
  fields:
    delivery:
      position: 1
      required: true
      holds: mapping
      fields:
        partitions: {position: 1, required: true, holds: number}
        attempts: {position: 2, required: true, holds: number}
        released_by: {position: 3, required: true, holds: one_of, values: [operator]}
        identity_lasts: {position: 4, required: true, holds: number}
    placement:
      position: 2
      required: true
      holds: mapping
      fields:
        roles:
          position: 1
          required: true
          holds: list
          min_items: 1
          of: one_of
          values: [boundary, coordinator, worker, evidence_store, signer]
        isolation:
          position: 2
          required: true
          holds: one_of
          values: [wasm_instance_per_execution]
    scheduling:
      position: 3
      required: true
      holds: mapping
      fields:
        schedule: {position: 1, required: true, holds: one_of, values: [serial_one_worker, serial_in_each_domain]}
    budget:
      position: 4
      required: true
      holds: mapping
      fields:
        budgets: {position: 1, required: true, holds: one_of, values: [deterministic_with_routable_exhaustion]}
    external_effects:
      position: 5
      required: true
      holds: mapping
      fields:
        answers_in_evidence: {position: 1, required: true, holds: one_of, values: [identifiers_and_outcomes]}
    evidence_store:
      position: 6
      required: true
      holds: mapping
      fields:
        protection: {position: 1, required: true, holds: one_of, values: [hash_chain]}
        event_envelope: {position: 2, required: true, holds: field_definitions}
    debug_log:
      position: 7
      required: true
      holds: mapping
      fields:
        kept:
          position: 1
          required: true
          holds: either
          options:
            - {holds: fixed, value: not_kept}
            - holds: mapping
              fields:
                lines_at: {position: 1, required: true, holds: list, min_items: 1, of: one_of, values: [run_start, run_end]}
                line_holds: {position: 2, required: true, holds: list, min_items: 1, of: one_of, values: [time, public_operation, outcome, result_class, error]}
                keeps_lines: {position: 3, required: true, holds: number}
                time: {position: 4, required: true, holds: one_of, values: [utc_iso8601_milliseconds]}
                readers: {position: 5, required: true, holds: one_of, values: [operator_only]}
                evidence: {position: 6, required: true, holds: fixed, value: never}
    provenance:
      position: 8
      required: true
      holds: mapping
      fields:
        seed: {position: 1, required: true, holds: identity}
        items:
          position: 2
          required: true
          holds: mapping
          fields:
            delivery: {position: 1, required: true, holds: list, min_items: 1, of: word}
            placement: {position: 2, required: true, holds: list, min_items: 1, of: word}
            scheduling: {position: 3, required: true, holds: list, min_items: 1, of: word}
            budget: {position: 4, required: true, holds: list, min_items: 1, of: word}
            external_effects: {position: 5, required: true, holds: list, min_items: 1, of: word}
            evidence_store: {position: 6, required: true, holds: list, min_items: 1, of: word}
            debug_log: {position: 7, required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
