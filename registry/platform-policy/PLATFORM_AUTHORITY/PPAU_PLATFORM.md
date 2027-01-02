# PPAU_PLATFORM — Authority: the platform

identity: `platform::PPAU_PLATFORM`

The platform authority decides the platform's rules and behavior: its constitutions,
contracts and vocabulary, and every platform behavior artifact. The owner constitutes it at genesis.
It governs everything on the platform side except the profiles that judge the platform, which belong
to the owner.

| | |
|---|---|
| **Authority** | The owner, `platform::PPAU_OWNER`, which constitutes it |
| **Proposed by** | The platform architect |
| **Accepted by** | The owner |

## The answers

| Question (`2e` §3.2) | Answer |
|---|---|
| **Who** | The platform authority |
| **Constituted by** | The owner, `platform::PPAU_OWNER` |
| **Accepts by** | The platform's stakeholder. The owner holds that role until they appoint somebody else |
| **Subjects** | Every platform policy kind except profiles and authorities, and every platform behavior kind |
| **Decisions only it may make** | Accepting a change to platform policy, and accepting a change to platform behavior |
| **Relations** | The owner above it. Nothing beside it at genesis |

## Machine block

```yaml
envelope:
  identity: platform::PPAU_PLATFORM
  kind: platform_authority
  governance:
    authority: platform::PPAU_OWNER
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [owner]
declaration:
  who: platform
  constituted_by: platform::PPAU_OWNER
  accepts_by: stakeholder
  jurisdiction:
    subjects:
      - kind_vocabulary
      - kind_definition
      - evidence_content_rule
      - admissibility_table
      - disclosure_view
      - platform_constitution
      - outside_system
      - operating_model
      - storage
      - door
      - state_operation
      - platform_realization_binding
      - platform_identification
      - platform_evidence_obligation
      - boundary
      - read_operation
      - reader
    decisions: [accept_platform_policy_change, accept_platform_behavior_change]
  relations:
    above: [platform::PPAU_OWNER]
    beside: []
```
