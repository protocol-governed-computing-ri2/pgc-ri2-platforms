# PPEC — Evidence content rule

identity: `platform::PPEC`

Every activity that decides something returns a determination record. This artifact lists every
field such a record holds and gives each field one class. A **determinative** field must come out
the same every time the same decision runs again. An **observational** field may differ between
runs, and no decision may ever read it. The platform writes no field this artifact leaves out.

The evidence constitution, `platform::PPCN_EVIDENCE_ATTESTATION_PROVENANCE`, defines the record's fields and the floor
this rule must meet. This artifact lists exactly those fields. It keeps every field the floor calls
determinative as determinative.

| | |
|---|---|
| **Requirement** | EV-5, EV-6, EV-7, EV-18 |
| **Checklist answer** | A-19: the determination contract's default classification |

## Why it is declared

A checker that replays a decision compares the determinative fields and ignores the rest. If the
platform let the checker guess which fields to compare, the checker would decide for itself what
governance meant. So the platform declares the split here, and the checker reads it (`3e` §5.2).

## Determinative fields

These fields must be identical whenever the same state, proposal and closure meet again (EV-6).

| Field | Records | In which records |
|---|---|---|
| `record_type` | Which activity decided | Every record |
| `consequence` | Admitted, refused under a rule, or refused because no closure applied | Every record |
| `governing_ref` | Where the closure came from | Every record |
| `subject_ref` | What the activity decided about | Every record |
| `input_ref` | What was proposed | Every record |
| `closure` | Each governing element that applied, and its authority | Every record |
| `rules_supplied` | Each rule the closure supplied | Every record |
| `results` | What each rule found, and any violations | Every record |
| `resulting_state` | What the consequence allowed, and that nothing else went ahead | Every record |
| `missing` | The prerequisite a closure failure lacked, and the basis for finding it missing (EN-8) | Every record of a closure failure |
| `captured_inputs` | Each captured input the decision used. Each one lives in its own record (EV-18) | Every record |
| `principal` | For a read: the reader the inspector identified the reader as, by identity, or `unidentified` (SM-13). For a run a command started: the domain's own reference for who acted | Read records, and execution records of runs a command started |
| `standing_ref` | The profile field that gave the reader standing, as `<identity>#<field>`, or `none` when nothing did | Read records only |
| `path` | The steps execution took | Execution records only |
| `announced` | The events a run announced, and the records each carries | Execution records only |
| `trigger` | The path that started the run | Execution records only |
| `cause` | The event that started the run, by its `event_id` | Execution records of runs an event started |
| `role` | The role the principal acted in, or the role a role change assigned or revoked | Execution records of runs a command started, and role change records |
| `run` | The run's identity | Execution records |
| `replay_of` | The run whose outcome a retry under a bound request identity returns | Execution records of retries |

## Observational fields

These fields may differ between runs. No decision reads them (EV-7). They still count as evidence,
and the platform keeps them.

| Field | Records |
|---|---|
| `occurred_at` | When the decision happened |
| `duration` | How long it took |
| `node` | Which node ran it |
| `environment_readings` | What the environment measured at the time |
| `recorder` | What the platform noted about writing the record |
| `previous` | In an execution record: the digest of the domain's execution record before it, left out of the domain's first, so the records form a chain and a removed one shows |
| `restored` | In an execution record: `true` when the platform wrote it at a later start, because the process stopped between the run's commit and its record |

**A value that can change a consequence is a captured input, never an observational field.** If a
time or a node identity must affect a result, the platform captures it as an input first (`3e`
§5.3).

## The kinds of record

**Each activity writes one kind of evidence record.** The kinds are of level 0: runs produce them, and nobody
authors one.

| Kind | Written by |
|---|---|
| `execution_record` | A run, a refused start included |
| `determination_record` | The proposal's drafting, construction, acceptance, the derivation check, the component check and the run cases |
| `read_record` | The inspector, for each governed read |
| `role_change_record` | The platform, for each role it assigns or revokes |

## Machine block

```yaml
envelope:
  identity: platform::PPEC
  kind: evidence_content_rule
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  requirement: [EV-5, EV-6, EV-7, EV-18]
  record_types: [transformation, construction, acceptance, execution, derivation, component_check, run_cases, read, role_change]
  classifies:
    - {kind: execution_record, written_by: [execution]}
    - {kind: determination_record, written_by: [transformation, construction, acceptance, derivation, component_check, run_cases]}
    - {kind: read_record, written_by: [read]}
    - {kind: role_change_record, written_by: [role_change]}
  fields:
    - {field: record_type, class: determinative, in: every_record}
    - {field: consequence, class: determinative, in: every_record}
    - {field: governing_ref, class: determinative, in: every_record}
    - {field: subject_ref, class: determinative, in: every_record}
    - {field: input_ref, class: determinative, in: every_record}
    - {field: closure, class: determinative, in: every_record}
    - {field: rules_supplied, class: determinative, in: every_record}
    - {field: results, class: determinative, in: every_record}
    - {field: resulting_state, class: determinative, in: every_record}
    - {field: captured_inputs, class: determinative, in: every_record}
    - {field: missing, class: determinative, in: [construction, execution, read]}
    - {field: principal, class: determinative, in: [read, execution, role_change]}
    - {field: standing_ref, class: determinative, in: [read]}
    - {field: path, class: determinative, in: [execution]}
    - {field: announced, class: determinative, in: [execution]}
    - {field: trigger, class: determinative, in: [execution]}
    - {field: cause, class: determinative, in: [execution]}
    - {field: role, class: determinative, in: [execution, role_change]}
    - {field: run, class: determinative, in: [execution]}
    - {field: replay_of, class: determinative, in: [execution]}
    - {field: occurred_at, class: observational, in: every_record}
    - {field: duration, class: observational, in: every_record}
    - {field: node, class: observational, in: every_record}
    - {field: environment_readings, class: observational, in: every_record}
    - {field: recorder, class: observational, in: every_record}
    - {field: previous, class: observational, in: [execution]}
    - {field: restored, class: observational, in: [execution]}
  unlisted_field: never_written
  observational_read_by: nothing
  provenance:
    seed: platform::SEED_POLICY_LOCAL_UNSIGNED
    items: [A-19]
```
