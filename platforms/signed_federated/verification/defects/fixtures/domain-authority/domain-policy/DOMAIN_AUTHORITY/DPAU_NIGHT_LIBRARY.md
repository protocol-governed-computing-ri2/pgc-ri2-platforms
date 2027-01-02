# DPAU_NIGHT_LIBRARY — Domain authority: night_library

identity: `night_library::DPAU_NIGHT_LIBRARY`

This authority governs the domain `night_library`. The owner accepts it, and from then on the domain's stakeholder accepts the domain's artifacts. It stands here for the platform's planted cases.

```yaml
envelope:
  identity: night_library::DPAU_NIGHT_LIBRARY
  kind: domain_authority
  governance:
    authority: platform::PPAU_DOMAINS
    governed_by:
      - platform::PPNP_SIGNED_FEDERATED
    proposed_by: forward_deployed_business_architect
    accepted_by: [owner]
declaration:
  who: night_library
  constituted_by: platform::PPAU_DOMAINS
  accepts_by: stakeholder
  jurisdiction:
    subjects: [domain_profile, domain_constitution, actor, atomic_workflow, subdomain]
    decisions: [accept_domain_policy_change]
  provenance:
    rules: night_library::RULES_NIGHT_LIBRARY
    from:
      - {rule: front, digest: abababababababababababababababababababababababababababababababab}
```
