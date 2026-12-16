# PPAU_FEDERATIONS — Authority: the federations

identity: `platform::PPAU_FEDERATIONS`

The federations authority decides what each federation composes: its profile and its manifest. The
owner constitutes it at genesis. It stands beside the domains authority. It decides which domain
releases compose, and it decides nothing inside a domain.

| | |
|---|---|
| **Authority** | The owner, `platform::PPAU_OWNER`, which constitutes it |
| **Proposed by** | The platform architect |
| **Accepted by** | The domain-side party: the owner, until a federation exists |

## The five answers

| Question (`2e` §3.2) | Answer |
|---|---|
| **Who** | The federations authority |
| **Constituted by** | The owner, `platform::PPAU_OWNER` |
| **Subjects** | Every federation policy kind |
| **Decisions only it may make** | Accepting a change to a federation's profile or manifest |
| **Relations** | The owner above it |

A federation's steward proposes each manifest version under this authority. Each member domain
keeps its own authority, so the manifest grants nothing inside a member.

## Machine block

```yaml
envelope:
  identity: platform::PPAU_FEDERATIONS
  kind: authority
  governance:
    authority: platform::PPAU_OWNER
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [domain_side_party]
declaration:
  who: federations
  constituted_by: platform::PPAU_OWNER
  jurisdiction:
    subjects:
      - federation_profile
      - federation_manifest
    decisions: [accept_federation_change]
  relations:
    above: [platform::PPAU_OWNER]
    beside: []
```
