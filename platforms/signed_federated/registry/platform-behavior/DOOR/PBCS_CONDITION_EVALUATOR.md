# PBCS_CONDITION_EVALUATOR — Door: judge a request by a domain's rules

identity: `platform::PBCS_CONDITION_EVALUATOR`

This artifact describes how every check step runs on the signed_federated platform. It describes behavior. The
platform profile judges it.

| | |
|---|---|
| **Kind** | `door`, code `PBCS` |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_SIGNED_FEDERATED` |
| **Seeded from** | `platform::SEED_POLICY_SIGNED_FEDERATED`, item A-27 |

## What it does

**The evaluator realizes every check step.** A workflow's check step names it, and runs the
request rules that the domain's constitution states for the workflow's operation. Each rule is a
condition in the condition language (`pgc-ri2-snapshot/SPECIFICATION.md` §6). The evaluator reads the request's inputs, and nothing
else.

**It gives one of two outcomes.** `passed` lets the run go on, and the next steps read the request themselves. `refused` ends the check,
and the run names the constitution's row behind the refusal. A condition the evaluator cannot work out
stops the run, because an error never passes a rule.

**No component calls it.** It `serves` no host function. The runtime provides it, so its binding names the
machine in place of a component.

## Machine block

```yaml
envelope:
  identity: platform::PBCS_CONDITION_EVALUATOR
  kind: door
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by:
      - platform::PPNP_SIGNED_FEDERATED
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  form: pure
  realizes:
    definition: platform::PPKD_ATOMIC_WORKFLOW
    form: check
  inputs:
    request: {required: true, holds: mapping}
  outcomes:
    - outcome: passed
      failure: false
      outputs: {}
    - outcome: refused
      failure: true
      outputs: {}
  determinism: deterministic
  reaches: []
  touches: []
  calls: []
  provenance:
    seed: platform::SEED_POLICY_SIGNED_FEDERATED
    items: [A-27]
```
