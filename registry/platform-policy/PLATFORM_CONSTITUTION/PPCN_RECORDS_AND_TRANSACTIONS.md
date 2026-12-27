# PPCN_RECORDS_AND_TRANSACTIONS — Constitution: records and transactions

identity: `platform::PPCN_RECORDS_AND_TRANSACTIONS`

This constitution sets how a run reads and changes records. The platform's state operations do all of it.
A run commits everything or nothing, inside one subdomain, on the state it judged.

| | |
|---|---|
| **Restates** | Records & Transactions (`3f`) |
| **Obligations** | RC-1 to RC-12, every requirement of `3f` |

## What it holds

**Only the platform's state operations read and change records.** A workflow declares each record type it
reads or changes, and each transition belongs to one workflow.

**A run's changes, outcome and event commit together**, inside one subdomain. Every rule over records holds
after each commit.

**A repeated request gets the first outcome**, and changes nothing more.

**The platform accounts for every outside change.** It finds out what happened before it tries again. A
change nobody can confirm ends in an outcome that says so.

**A workflow erases only what its record type lets it erase.** A stored record type changes only in a later
release that the stored records meet.

## Machine block

```yaml
envelope:
  identity: platform::PPCN_RECORDS_AND_TRANSACTIONS
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 3f
  applies_to: [platform_behavior, domain_policy, domain_behavior, domain_binding]
  standard_revision: "v2"
  enforcement:
    - {requirement: RC-1, title: "only the platform's state operations change records", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a module that reaches a record is refused", reason: "The host links no component to a record store"}
    - {requirement: RC-2, title: "each transition belongs to one atomic workflow", checked: construction.declaration, refuses_when: one_owner_per_transition, evidence: observational, reason: "A workflow claims its own transitions, on record types of its own subdomain (K2 and M2). Construction refuses a move that no workflow takes (K11)"}
    - {requirement: RC-3, title: "a workflow declares each record type it reads or changes", checked: construction.declaration, refuses_when: declared_reads, evidence: observational, reason: "Construction refuses a read of another domain (M5), and the runtime refuses any read the workflow leaves out"}
    - {requirement: RC-4, title: "changes, outcome and event commit together, inside one subdomain", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a commit is whole; runtime: a run writes only its subdomain's database; regression: a run that stops halfway leaves nothing (K6)", reason: "One database transaction holds them all, and each subdomain has a database of its own"}
    - {requirement: RC-5, title: "committed runs give the result of some order, one at a time", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a commit after another runs commit writes nothing", reason: "One worker serves a domain. A run whose facts changed before its commit writes nothing, what it found absent included"}
    - {requirement: RC-6, title: "every rule over records holds after each commit", checked: execution, refuses_when: invariants_hold, evidence: observational, proof: "runtime: the database refuses two records that share a unique value; runtime: two records with one identity never commit", reason: "A record holds its unique value in every state that needs it (S11), and the store refuses a commit that breaks the rule. RI-2's constitutions state no other rule over several records yet"}
    - {requirement: RC-7, title: "a repeated request finds the first outcome, and an expired one is refused", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a request identity expires and its repeat is refused; regression: the game's failed append, second request and request identity cases pass on the sealed binding", reason: "The platform binds each request identity to its first outcome, and keeps it. The delivery declaration says how long a repeat is safe"}
    - {requirement: RC-8, title: "after an outside change may have happened, nobody repeats it blindly", checked: construction.declaration, refuses_when: safe_outside_effect, evidence: observational, reason: "The platform notes each outside change before it makes it, and looks for it before it tries again. A change that is unsafe to repeat names the outcome for the case that nobody can confirm it"}
    - {requirement: RC-9, title: "every outside change reaches an outcome that names it, or stays an open item with a named party", checked: construction.composition, refuses_when: outside_change_accounted, evidence: observational, proof: "runtime: every attempt of a run shares one effect key", reason: "A run that changes the outside world decides on no record, so no lost commit changes its decision. RI-2 commits a decision first and acts on it in a second run"}
    - {requirement: RC-10, title: "a workflow erases only a field no record needs", checked: construction.declaration, refuses_when: erasable_fields, evidence: observational, reason: "Construction refuses an erasure of a field that is required, or that is no attribute (P1)"}
    - {requirement: RC-11, title: "a system reports an erasure only where it has evidence of it", checked: execution, evidence: structural, gap: by_construction, proof: "regression: SF-22: a wallet holder is forgotten; regression: SF-26: no member answers a forget request within a day", reason: "Each member reports its own erasure, and a member that stays silent leaves the duty open"}
    - {requirement: RC-12, title: "a stored record type changes only in a later release that its records meet", checked: construction.composition, refuses_when: compatible_change, evidence: observational, reason: "Construction compares each record type with the release before it, and refuses a change that a stored record does not meet. It judges everything else in the release again as a whole, and holds each member of a manifest to the contracts it uses"}
```
