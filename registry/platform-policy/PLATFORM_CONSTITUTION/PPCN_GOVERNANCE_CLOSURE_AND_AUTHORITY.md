# PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY — Constitution: governance closure and authority

identity: `platform::PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY`

This constitution sets who may decide, and what governs each artifact. An authority exists only by
a declared act. Each artifact names the authority that governs it, and that authority must govern
its kind. Construction settles the whole closure before it judges anything.

| | |
|---|---|
| **Restates** | Governance Closure & Authority (`2e`) |
| **Obligations** | CA-1 to CA-18, every requirement of `2e` |

## What it holds

**An authority exists only by a declared act.** Each authority artifact, a platform's or a domain's,
answers the five questions of `2e` §3.2. At genesis, the owner is the one root authority. It constitutes the platform authority.

**Each authority has decisions of its own**, and governs only the kinds in its jurisdiction.

**The profile's authority is not the platform's.** The owner accepts the profiles. The platform
authority builds the platform the profiles judge.

**Each authority names the role that accepts for it**, and another role proposes. The owner accepts the
profiles together with the role that proposes them. Everything else has one acceptor.

**A scope is a stated set**, and governance moves only by declaration: never by folder, namespace
or lane.

**A closure is complete before anything is judged.** When it cannot be established, construction
refuses, and says so differently from a rule refusal.

## Conditions it defines

**This constitution states each rule below as a condition, in the condition language.**
The checker evaluates the condition, and refuses where it finds a violation.

| Condition | Refuses |
|---|---|
| `delegation_exceeds_its_source` | An authority hands on a decision it does not hold, or hands one to itself |
| `authority_lacks_jurisdiction_over_subject` | An artifact names an authority whose jurisdiction leaves out its kind |
| `authority_not_constituted` | An authority constitutes itself |
| `authority_not_constituted` | There is not exactly one genesis authority |
| `two_authorities_claim_one_decision` | Two authorities claim one decision |
| `profile_authority_governs_its_own_subjects` | The claimed profile's authority also governs a candidate |
| `principal_without_standing` | The claimed profile gives standing to read to a word that no reader declares |
| `authority_lacks_jurisdiction_over_subject` | A domain's artifact names an authority of another domain, or passes over its own |
| `acceptor_without_standing` | An artifact is accepted by anyone but the role that its authority names |
| `acceptor_without_standing` | The role that accepts for an authority also proposes to it |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [stakeholder]
declaration:
  restates: 2e
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  standard_revision: "v2"
  enforcement:
    - {requirement: CA-1, title: "authority, ownership, scope, concern and standing stay apart", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: authority comes only from the authority field", reason: "The envelope keeps authority, scope and the rest in separate fields. Construction reads each only from its own field. Standing has its own fields in the profile, `proposers` and `read_surface.readers`"}
    - {requirement: CA-2, title: "every authority comes from a declared act", checked: construction.composition, refuses_when: authority_not_constituted, evidence: observational, reason: "An authority is constituted by another authority, or by the one genesis authority"}
    - {requirement: CA-3, title: "every authority comes from a declared act", checked: construction.composition, refuses_when: two_authorities_claim_one_decision, evidence: observational, reason: "Each decision belongs to one authority"}
    - {requirement: CA-4, title: "the profile's authority is not the platform's", checked: construction.composition, refuses_when: profile_authority_governs_its_own_subjects, evidence: observational}
    - {requirement: CA-5, title: "no delegation exceeds its source", checked: construction.composition, refuses_when: delegation_exceeds_its_source, evidence: observational, reason: "An authority hands on only a decision it holds. The act sits in the delegating authority's own artifact, so that authority stays answerable"}
    - {requirement: CA-6, title: "authority, ownership, scope and concern stay apart", checked: construction.throughout, refuses_when: authority_not_constituted, evidence: observational, reason: "Every authority is constituted by a declared act. A concern never is"}
    - {requirement: CA-7, title: "a scope is a stated set", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: authority without jurisdiction", reason: "An authority lists the kinds it governs, and at least one. No value stands for everything"}
    - {requirement: CA-8, title: "governance moves only by declaration", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: moved files give the same snapshot", reason: "Construction ignores folders, and takes each artifact's governance from its own envelope"}
    - {requirement: CA-9, title: "governance moves only by declaration", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "regression: F4: a manifest over release 1, which takes web_wallet's event, and no subscription; regression: F8: a member asks a service the manifest does not permit", reason: "A domain takes from another only an event or a service, by identity. The federation's manifest lists each one, and grants the other side no more authority"}
    - {requirement: CA-10, title: "a closure is complete before anything is judged", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: unresolved reference", reason: "Construction builds the whole closure before it applies any rule"}
    - {requirement: CA-11, title: "an artifact's authority governs its kind", checked: construction.classification, refuses_when: authority_lacks_jurisdiction_over_subject, evidence: observational, reason: "A domain's authority governs that domain alone. The platform's domains authority governs each domain's authority, and a domain that has none"}
    - {requirement: CA-12, title: "a rule refusal and a closure failure look different", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: a closure failure and a rule refusal leave different consequences", reason: "The record marks a closure failure apart from a rule violation"}
    - {requirement: CA-13, title: "standing comes only from jurisdiction, to a stated set", checked: construction.declaration, refuses_when: principal_without_standing, evidence: observational}
    - {requirement: CA-14, title: "an authority names the role that accepts for it", checked: construction.admission, refuses_when: acceptor_without_standing, evidence: observational, reason: "Construction compares the declared roles: the one the authority names, and the one the artifact says accepted it. A signature over a domain's rules shows which key approved them, and nothing yet ties that key to the person who holds the role. The platform's and a federation's changes carry no such signature. The profiles that judge the platform need the proposer's acceptance too"}
    - {requirement: CA-15, title: "a role begins and ends by a declared act, and policy keeps some roles apart", checked: execution, refuses_when: roles_kept_apart, evidence: observational, proof: "regression: the owner cannot give Isha the warehouse role, which web_shop keeps apart from the shopkeeper; regression: an ended appointment assigns nothing; runtime: a role kept apart from another starts nothing while its holder holds both", reason: "Whoever accepts for an authority appoints the role that accepts for each one it constituted, and the operator names the first owner. The platform refuses the second of two roles kept apart when the stakeholder assigns it, and again when a run starts. Construction refuses a separation of a role the domain does not declare (G9)"}
    - {requirement: CA-16, title: "policy says who may act on their own record, and which acts need two principals", checked: execution, refuses_when: acts_kept_apart, evidence: observational, proof: "runtime: a role never acts on its holder's own record where the constitution refuses it", reason: "Construction asks for an answer for each workflow that a role may start and that changes a record about a person (G7). The runtime refuses what the answer rules out (G8). No domain separates two steps on one record yet"}
    - {requirement: CA-17, title: "a use tied to consent goes ahead only while that consent holds", checked: execution, evidence: structural, gap: pending, reason: "No domain keeps a consent record. The consent domain comes later"}
    - {requirement: CA-18, title: "a new owner of a domain takes over by a declared, signed act", checked: construction.admission, evidence: structural, gap: pending, reason: "The owner can end one appointment of a domain's stakeholder and make another, and evidence records both. No signature of either stakeholder, or of the system architect, stands with the act yet"}
  conditions:
    - condition: delegation_exceeds_its_source
      over: block
      when: 'get(x, "envelope.kind") in ["platform_authority", "domain_authority"]'
      each: 'as_list(get(x, "declaration.delegates"))'
      check: 'it.decision in as_list(get(x, "declaration.jurisdiction.decisions")) && it.to != x.envelope.identity'
      at: declaration.delegates
      says: 'x.envelope.identity + " hands " + it.decision + " to " + it.to + ", and an authority hands another one only a decision it holds"'
    - condition: authority_lacks_jurisdiction_over_subject
      over: block
      let:
        - name: a
          value: 'get(x, "envelope.governance.authority")'
      when: 'a in admitted && admitted[a].envelope.kind in ["platform_authority", "domain_authority"]'
      check: 'get(x, "envelope.kind") in admitted[a].declaration.jurisdiction.subjects'
      at: block.envelope.governance.authority
      says: 'a + " does not govern " + string(get(x, "envelope.kind"))'
    - condition: authority_lacks_jurisdiction_over_subject
      over: block
      let:
        - name: id
          value: 'string(get(x, "envelope.identity"))'
        - name: a
          value: 'string(get(x, "envelope.governance.authority"))'
        - name: kind
          value: 'get(x, "envelope.kind")'
        - name: own
          value: 'artifacts("domain_authority").filter(d, d.envelope.identity.matches("^[a-z][a-z0-9_]*::") && starts_with(id, identity_namespace(d.envelope.identity) + "::")).map(d, d.envelope.identity)'
      when: 'a in admitted && id.matches("^[a-z][a-z0-9_]*::") && !starts_with(id, "platform::") && !(kind in ["federation_profile", "manifest", "federation_constitution"])'
      check: 'kind == "domain_authority" || size(own) == 0 ? starts_with(a, "platform::") : a in own'
      at: block.envelope.governance.authority
      says: 'id + " names " + a + ", and its own domain answers to " + (kind == "domain_authority" || size(own) == 0 ? "the platform" : join(own, ", "))'
    - condition: authority_not_constituted
      over: closure
      kind: platform_authority
      check: 'x.declaration.constituted_by != x.envelope.identity'
      at: declaration.constituted_by
      says: 'x.envelope.identity + " constitutes itself"'
    - condition: authority_not_constituted
      over: closure
      kind: platform_authority
      let:
        - name: roots
          value: 'artifacts("platform_authority").filter(r, r.declaration.constituted_by == "genesis").map(r, r.envelope.identity)'
      when: 'x.declaration.constituted_by == "genesis"'
      check: 'size(roots) == 1'
      at: declaration.constituted_by
      says: 'string(size(roots)) + " genesis roots: " + join(roots, ", ")'
    - condition: two_authorities_claim_one_decision
      over: closure
      kind: platform_authority
      each: 'artifacts("platform_authority").filter(r, r.envelope.identity != x.envelope.identity)'
      check: '!x.declaration.jurisdiction.decisions.exists(d, d in it.declaration.jurisdiction.decisions)'
      at: declaration.jurisdiction.decisions
      says: 'join(sorted(distinct(x.declaration.jurisdiction.decisions.filter(d, d in it.declaration.jurisdiction.decisions))), ", ") + " also claimed by " + it.envelope.identity'
    - condition: principal_without_standing
      over: candidates
      kind: platform_profile
      let:
        - name: actors
          value: 'artifacts("reader").map(a, a.declaration.actor)'
        - name: missing
          value: 'x.declaration.read_surface.readers.filter(r, !(r in actors))'
        - name: pa
          value: 'proposed.filter(c, get(c, "envelope.kind") == "reader").map(c, get(c, "envelope.identity"))'
      when: 'x.envelope.identity == profile_id'
      check: 'size(missing) == 0'
      blame: 'size(pa) > 0 ? pa : proposed.map(c, get(c, "envelope.identity"))'
      at: declaration.actor
      says: 'x.envelope.identity + " gives standing to read to " + join(missing, ", ") + ", and no reader declares it"'
    - condition: acceptor_without_standing
      over: block
      let:
        - name: a
          value: 'string(get(x, "envelope.governance.authority"))'
        - name: role
          value: 'get(admitted, a + ".declaration.accepts_by")'
        - name: acceptors
          value: 'as_list(get(x, "envelope.governance.accepted_by"))'
        - name: needed
          value: 'get(x, "envelope.kind") in ["platform_profile", "environment_profile"] ? [role, get(x, "envelope.governance.proposed_by")] : [role]'
      when: 'role != null'
      check: 'sorted(acceptors) == sorted(needed)'
      at: envelope.governance.accepted_by
      says: 'string(get(x, "envelope.identity")) + " answers to " + a + ", which needs acceptance by " + join(needed, " and ") + ", and it names " + join(acceptors, ", ")'
    - condition: acceptor_without_standing
      over: block
      let:
        - name: a
          value: 'string(get(x, "envelope.governance.authority"))'
        - name: role
          value: 'get(admitted, a + ".declaration.accepts_by")'
      when: 'role != null'
      check: 'get(x, "envelope.governance.proposed_by") != role'
      at: envelope.governance.proposed_by
      says: 'string(get(x, "envelope.identity")) + " is proposed by " + role + ", the role that accepts for " + a'
    - condition: profile_authority_governs_its_own_subjects
      over: closure
      kind: platform_profile
      let:
        - name: under
          value: 'proposed.filter(c, get(c, "envelope.governance.authority") == x.envelope.governance.authority).map(c, get(c, "envelope.identity"))'
      when: 'x.envelope.identity == profile_id'
      check: 'size(under) == 0'
      at: block.envelope.governance.authority
      says: 'x.envelope.governance.authority + " also governs " + join(under, ", ")'
```
