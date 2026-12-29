# PPCN_INTERACTION — Constitution: interaction

identity: `platform::PPCN_INTERACTION`

This constitution sets how runs start, wait and tell others what happened. A person, a request, an event or
a deadline can start a run. The workflow that receives the trigger owns the interaction and decides.

| | |
|---|---|
| **Restates** | Interaction (`3g`) |
| **Obligations** | IA-1 to IA-13, every requirement of `3g` |

## What it holds

**A run starts only along a declared path, under its grant.** The platform proves each fact the grant needs
before the run starts. The path fills every input the workflow requires.

**A trigger, a path, a grant and a guard only test.** The workflow alone chooses a change.

**A committed run announces one event**, and it carries only declared fields of the records the run changed.

**Each event takes effect once at every path that takes it**, in commit order for each record. A delivery
that keeps failing is parked, and a named party answers for it.

**A wait names a state the record can reach and leave.** Every trigger gets an answer in every state, and
every circle of automatic starts passes through a deadline or a person.

## Machine block

```yaml
envelope:
  identity: platform::PPCN_INTERACTION
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 3g
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior, domain_binding]
  standard_revision: "v2"
  enforcement:
    - {requirement: IA-1, title: "each start path pairs with one grant of the same name and source", checked: construction.declaration, refuses_when: path_has_grant, evidence: observational, reason: "A workflow holds one grant for each start path, under the same name, and construction refuses either one alone (O2). It refuses a grant that does not fit its start path (T3), and a path that holds no trigger or two (T1)"}
    - {requirement: IA-2, title: "a grant stays within policy, on proved facts", checked: construction.declaration, refuses_when: grant_within_policy, evidence: observational, reason: "Construction refuses a grant whose condition the domain's constitution does not state (U3). IA-5 proves the facts"}
    - {requirement: IA-3, title: "each path fills every input its workflow requires", checked: construction.structure, refuses_when: path_fills_inputs, evidence: observational, reason: "Same as IB-6"}
    - {requirement: IA-4, title: "a trigger, a path, a grant or a guard only tests", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: undeclared declaration field", reason: "A start path holds no field that could change a record"}
    - {requirement: IA-5, title: "the platform proves the caller before any check that could tell them something", checked: execution, refuses_when: known_well_enough, evidence: observational, proof: "runtime: a caller who only states a name starts nothing; runtime: another accounts record is refused before any step", reason: "Construction refuses a grant whose actors no identification proves well enough (G5), and the runtime refuses a caller about whom a fact is missing (G6). Construction also refuses a workflow that checks a caller's entries before it asks whose record they name (G10)"}
    - {requirement: IA-6, title: "only a committed run announces its event", checked: execution, evidence: structural, gap: by_construction, proof: "regression: a run that stops halfway leaves nothing (K6)", reason: "The event commits in one transaction with the changes it reports"}
    - {requirement: IA-7, title: "an event carries only declared fields of records its run changed, and none that can be erased", checked: construction.declaration, refuses_when: lasting_event_fields, evidence: observational, reason: "Construction refuses an event that breaks V1 to V4"}
    - {requirement: IA-8, title: "each event reaches every path that takes it, takes effect there at most once, and is handled or parked", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a workflow with two paths takes every event in trail order; runtime: each attempt at a delivery leaves its own record; runtime: a parked event holds only its own record; regression: SF-15: a request delivered twice binds once and sends once", reason: "A delivery commits with its cursor. The operator releases a parked one. Construction refuses two paths of one workflow that take the same trigger (T1)"}
    - {requirement: IA-9, title: "events about one record reach each receiver in commit order", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a workflow with two paths takes every event in trail order; runtime: a parked event holds only its own record", reason: "Each listening workflow keeps one cursor for all its paths, and a parked event holds back the later ones about its record"}
    - {requirement: IA-10, title: "a join or a deadline waits in a state the record can reach and leave", checked: construction.declaration, refuses_when: coherent_wait, evidence: observational, reason: "Construction refuses a wait that breaks W1 or D1"}
    - {requirement: IA-11, title: "every trigger gets an answer in every state its record can be in", checked: construction.composition, refuses_when: no_lost_arrival, evidence: observational, reason: "Construction follows each lifecycle from the state in which the domain asked or announced, and holds each waiting path to an answer for every state it finds"}
    - {requirement: IA-12, title: "every circle of automatic starts passes through a deadline or a person", checked: construction.composition, refuses_when: circles_pause, evidence: observational, reason: "Construction follows each event, request and reply from workflow to workflow, inside one release and across a manifest"}
    - {requirement: IA-13, title: "each attempt reaches one ending, and the ending leaves evidence", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: every run leaves its record, a refused one included; runtime: each attempt at a delivery leaves its own record; runtime: a parked event holds only its own record", reason: "An attempt commits, is refused, is not taken or stops, and each leaves its record. A stopped delivery is tried again, and one that fails too often is parked"}
```
