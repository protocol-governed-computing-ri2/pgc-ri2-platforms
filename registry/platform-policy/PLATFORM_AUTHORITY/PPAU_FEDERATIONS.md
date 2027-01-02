# PPAU_FEDERATIONS — Authority: the federations

identity: `platform::PPAU_FEDERATIONS`

The federations authority decides what each federation composes, and the duties its members owe
together: its profile, its manifest and its constitution. The
owner constitutes it at genesis. It stands beside the domains authority. It decides which domain
releases compose, and it decides nothing inside a domain.

| | |
|---|---|
| **Authority** | The owner, `platform::PPAU_OWNER`, which constitutes it |
| **Proposed by** | The platform architect |
| **Accepted by** | The owner |

## The answers

| Question (`2e` §3.2) | Answer |
|---|---|
| **Who** | The federations authority |
| **Constituted by** | The owner, `platform::PPAU_OWNER` |
| **Accepts by** | The federation's stakeholder |
| **Subjects** | Every federation policy kind |
| **Decisions only it may make** | Accepting a change to a federation's profile, manifest or constitution |
| **Relations** | The owner above it |

A federation's system architect proposes each manifest version under this authority, and its stakeholder
accepts it. Each member domain
keeps its own authority, so the manifest grants nothing inside a member, and a duty binds only a
member that serves it.

## Machine block

```yaml
envelope:
  identity: platform::PPAU_FEDERATIONS
  kind: platform_authority
  governance:
    authority: platform::PPAU_OWNER
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [owner]
declaration:
  who: federations
  constituted_by: platform::PPAU_OWNER
  accepts_by: stakeholder
  jurisdiction:
    subjects:
      - federation_profile
      - manifest
      - federation_constitution
    decisions: [accept_federation_change]
  relations:
    above: [platform::PPAU_OWNER]
    beside: []
```
