# PPAU_DOMAINS — Authority: the domains

identity: `platform::PPAU_DOMAINS`

The domains authority decides each domain's policy and behavior: its profile and constitution, and
every artifact its rules give. The owner constitutes it at genesis. It stands
beside the platform authority and governs nothing on the platform side, so platform rules and
domain rules each have one authority.

| | |
|---|---|
| **Authority** | The owner, `platform::PPAU_OWNER`, which constitutes it |
| **Proposed by** | The platform architect |
| **Accepted by** | The owner |

## The answers

| Question (`2e` §3.2) | Answer |
|---|---|
| **Who** | The domains authority |
| **Constituted by** | The owner, `platform::PPAU_OWNER` |
| **Accepts by** | The owner, who accepts each domain's own authority |
| **Subjects** | Every domain policy kind, and every domain behavior kind |
| **Decisions only it may make** | Accepting a change to a domain's policy, and accepting a change to a domain's behavior |
| **Relations** | The owner above it |

A domain that is a concern names this authority in its profile. A domain that claims authority of
its own constitutes a domain authority (`DPAU`) under it. The owner accepts that authority, and the
authority then names the role that accepts the domain's other artifacts.

## Machine block

```yaml
envelope:
  identity: platform::PPAU_DOMAINS
  kind: platform_authority
  governance:
    authority: platform::PPAU_OWNER
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [owner]
declaration:
  who: domains
  constituted_by: platform::PPAU_OWNER
  accepts_by: owner
  jurisdiction:
    subjects:
      - domain_profile
      - domain_constitution
      - domain_authority
      - actor
      - atomic_workflow
      - transform
      - side_effect
      - service_contract
      - domain_realization_binding
      - domain_identification
      - domain_evidence_obligation
      - subdomain
      - record_type
      - relation_type
    decisions: [accept_domain_policy_change, accept_domain_behavior_change]
  relations:
    above: [platform::PPAU_OWNER]
    beside: []
```
