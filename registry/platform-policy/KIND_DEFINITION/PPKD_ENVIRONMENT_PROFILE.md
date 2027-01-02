# PPKD_ENVIRONMENT_PROFILE — Kind definition: environment profile

identity: `platform::PPKD_ENVIRONMENT_PROFILE`

This definition sets the full rules for every environment profile: what an environment
profile must decide, and the answers each decision allows. The allowed answers match the answers in
the platform checklists. Construction checks every environment profile against this definition, and
refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Execution Environment Profiles (`6b`) |

## Identity

**Each environment profile's identity takes the form `platform::PPEP_<NAME>`.** `<NAME>` names the
platform it was written for, such as `LOCAL_UNSIGNED`.

## Governance

**An environment profile helps constitute the platform, so it may write `governed_by: genesis`.**
After genesis, it names the platform profile in `governed_by`.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `environment` | Yes | The environment it describes (B-1) |
| `availability` | Yes | What the platform must reach before a run, and what it does when it loses a worker (B-2, B-3) |
| `placement` | Yes | What the platform promises about each node role: which keys it reads, what it does to evidence, and who may connect to it. One machine or many can keep a role's promise. The runtime checks each promise when a process starts. May be empty (B-4) |
| `allows_roles` | Yes | The node roles the environment may host. A placement uses only these (B-13) |
| `resource` | Yes | The resource limits, or `none` (B-5) |
| `timing` | Yes | The deadlines, or `none` (B-6) |
| `isolation` | Yes | The kinds of isolation required. May be empty (B-7) |
| `failure_model` | Yes | The failures the platform must survive (B-8) |
| `distribution` | Yes | The distribution rules. May be empty (B-9) |
| `excludes` | Yes | The systems the environment rules out. May be empty (B-11) |
| `claims` | Yes | The conformance claims it makes (B-12) |
| `trusts` | Yes | What the platform takes on trust about its environment, such as the clock and whoever runs the machines (B-14). Each entry is a trust decision |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

## References

**An environment profile names no platform profile.** Each platform profile names the environment
profile it relies on, in `refers_to`, so one environment may serve several platforms.
`provenance` is a trace field. Construction records it without resolving it.

## Changes

**A change to any declaration field changes the artifact's meaning**, and it needs two
acceptances: the owner's, and the proposer's (`platform::PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY#CA-14`). The artifact keeps its identity, and the change arrives in a new
snapshot. Rewording the prose changes no meaning.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_ENVIRONMENT_PROFILE
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [stakeholder]
declaration:
  defines:
    - {kind: environment_profile, namespace: platform, pattern: PPEP_<NAME>, governance_assertion: genesis_may_omit, after_genesis_governed_by: platform_profile}
  fields:
    environment:
      position: 1
      required: true
      holds: one_of
      values: [single_node, single_node_multi_worker, multi_node_federated, edge]
    availability:
      position: 2
      required: true
      holds: mapping
      fields:
        reachable_before_execution: {position: 1, required: true, holds: list, of: one_of, values: [snapshot, evidence_store, coordinator]}
        on_worker_lost: {position: 2, required: true, holds: one_of, values: [refuse_the_run, redispatch_work_not_yet_begun]}
    placement:
      position: 3
      required: true
      holds: list
      of: one_of
      values: [worker_role_never_reads_signing_key, only_boundary_role_accepts_connections_from_outside, worker_role_adds_evidence_and_never_changes_or_removes_it]
    allows_roles:
      position: 4
      required: true
      holds: list
      min_items: 1
      of: one_of
      values: [boundary, coordinator, worker, evidence_store, signer]
    resource:
      position: 5
      required: true
      holds: word
    timing:
      position: 6
      required: true
      holds: word
    isolation:
      position: 7
      required: true
      holds: list
      of: one_of
      values: [roles_on_different_nodes_talk_only_over_encrypted_link, isolation_between_tenants]
    failure_model:
      position: 8
      required: true
      holds: one_of
      values: [crash_stop, crash_recovery, crash_recovery_with_partitions]
    distribution:
      position: 9
      required: true
      holds: list
      of: one_of
      values: [replication, reachability, bounded_staleness, agreement_on_current_snapshot]
    excludes:
      position: 10
      required: true
      holds: list
      of: word
    claims:
      position: 11
      required: true
      holds: list
      of: one_of
      values: [relocation_changes_no_determination, equivalence_across_environments]
    trusts:
      position: 12
      required: true
      holds: list
      min_items: 1
      of: trust_decision
    provenance:
      position: 13
      required: true
      holds: mapping
      fields:
        seed: {position: 1, required: true, holds: identity}
        items: {position: 2, required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
