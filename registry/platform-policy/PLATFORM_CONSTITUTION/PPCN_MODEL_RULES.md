# PPCN_MODEL_RULES — Constitution: the rules of the model

identity: `platform::PPCN_MODEL_RULES`

This constitution sets the rules that the model of RI-2 adds to the standard. The model says what a
domain, a federation and their runs must keep. Most of its rules restate a requirement of the standard,
and sit in the constitution that restates that part. The rules here restate none, so each row names the
change that proposes it.

| | |
|---|---|
| **Restates** | The model (design 1c), where the standard's published revision states no such rule |
| **Rules** | 50 rules of the model, each `added_in_v2`, and one convention of RI-2 |

## What it holds

**A domain's behavior stays within its policy.** The constitution lists the business capabilities, and
each one belongs to one atomic workflow. Every move of a record has a workflow that takes it.

**A step resolves to one operation**, with inputs its decision uses, on records its workflow declares.

**An event tells only what lasts.** It carries declared fields of the records its run changed, and none
that anyone may erase.

**A run starts along a declared path, under a grant that the domain's policy states.** The grant names the
facts about the caller that the platform must have proved, and the identification of each actor says
which facts it proves.

**A constitution keeps acts apart.** It says which roles nobody holds together, and whether a role's
holder may act on their own record.

**Each realization says why it is believed fit.** A check passed, or somebody named decided to trust it.

**A federation pins its members' sealed releases**, and its duties can all hold at once.

**A row that waits says what it waits for.** The reason names the work that will settle it.

## Conditions it defines

**These rules join artifacts of a whole release.** A rule that compares policy with behavior waits until
the behavior arrives. A change that only drops a workflow, or adds a second realization, meets them too.

| Condition | Refuses |
|---|---|
| `one_owner_per_transition` | K11: a record type lists a move that no workflow takes |
| `platform_left_unchanged` | P6: a change of a domain or a federation also changes a declaration of the platform |
| `compatible_change` | S14: a release changes a record type in a way its stored records do not meet. Construction's own code compares the two releases |
| `disclosed_by_rule` | P2 to P5: a field that needs protection has none, a workflow shows or reveals a protected value to somebody no disclosure names, or a disclosure opens nothing |
| `no_lost_arrival` | W2: a path leaves out a state its record can be in, and gives no answer |
| `circles_pause` | W3: a workflow starts itself again without a deadline or a person |
| `outside_change_accounted` | X2: a workflow changes an outside system and rests on records |
| `behavior_within_policy` | K12: a constitution requires a capability that no workflow serves |
| `behavior_within_policy` | K12: a workflow serves a capability its constitution leaves out |
| `one_workflow_per_capability` | K13: two workflows serve one capability |
| `identification_within_boundary` | G4: an actor or a reader is identified by a method the platform's boundary does not support, or by one that does not prove a fact it claims |
| `roles_kept_apart` | G9: a separation names a role the domain does not declare, or the same role twice |
| `one_effective_realization` | A component contract has no realization, has several, or has one of another form |
| `one_effective_realization` | A door serves a host function and also realizes a form of component contract, or it does neither |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_MODEL_RULES
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: model
  applies_to: [platform_policy, platform_behavior, platform_binding, domain_policy, domain_behavior, domain_binding, federation_policy]
  standard_revision: "06749db"
  enforcement:
    - {requirement: typed_value, title: "every field holds a value of its declared type", checked: construction.declaration, refuses_when: declaration_value_misfits_contract, evidence: observational, ahead: added_in_v2, change: 22, reason: "The field language checks each value, and a reference names the kind it points at"}
    - {requirement: whole_aggregate, title: "every aggregate holds exactly its declared members", checked: construction.composition, refuses_when: relation_count_wrong, evidence: observational, ahead: added_in_v2, change: 22, reason: "The vocabulary lists each aggregate with its members and their counts. Construction counts them, and every relation a definition limits"}
    - {requirement: one_meaning, title: "a term has one meaning within its subdomain", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "regression: M6: a subdomain lists one term twice", ahead: added_in_v2, change: 22, reason: "Construction refuses a term listed twice (M6). Whether two words share a meaning is for a person to judge"}
    - {requirement: proof_premises_hold, title: "every premise of a proof the release relies on holds in that release", checked: construction.composition, evidence: structural, gap: by_construction, proof: "regression: each premise of the uniqueness proof stands on a law or a test, and Lean checked the proof as it is", ahead: added_in_v2, change: 22, reason: "Construction refuses a release that breaks a premise about its declarations (S11 and K2). Tests of the state operations establish the others. One list names each premise with its law or test"}
    - {requirement: platform_left_unchanged, title: "a domain or a federation leaves every platform declaration as it was", checked: construction.composition, refuses_when: platform_left_unchanged, evidence: observational, ahead: added_in_v2, change: 22, reason: "A child narrows its parent and never edits it. The platform changes only through a proposal of its own"}
    - {requirement: behavior_within_policy, title: "a domain specifies every capability its constitution requires, and no other", checked: construction.composition, refuses_when: behavior_within_policy, evidence: observational, ahead: added_in_v2, change: 22, reason: "The constitution lists the business capabilities by name, and construction compares the list with the workflows (K12)"}
    - {requirement: complete_release, title: "a release runs only when it has all its parts", checked: construction.composition, evidence: structural, gap: by_construction, proof: "runtime: a whole plan holds; runtime: a component the snapshot lacks stops the run", ahead: added_in_v2, change: 22, reason: "The runtime runs only a snapshot whose every member holds its policy, its behavior and each binding it needs"}
    - {requirement: one_workflow_per_capability, title: "each business capability belongs to one atomic workflow", checked: construction.composition, refuses_when: one_workflow_per_capability, evidence: observational, ahead: added_in_v2, change: 22, reason: "Construction refuses two workflows that serve one capability (K13)"}
    - {requirement: one_subdomain, title: "each record type, link type and workflow belongs to one subdomain of its own domain", checked: construction.declaration, refuses_when: one_subdomain, evidence: observational, ahead: added_in_v2, change: 22, reason: "Construction refuses a subdomain of another domain (M1)"}
    - {requirement: one_owner_per_transition, title: "each transition belongs to one atomic workflow", checked: construction.declaration, refuses_when: one_owner_per_transition, evidence: observational, ahead: added_in_v2, change: 22, reason: "A workflow claims its own transitions, on record types of its own subdomain (K2 and M2). Construction refuses a move that no workflow takes (K11)"}
    - {requirement: state_operations_only, title: "only the platform's state operations change records", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a module that reaches a record is refused", ahead: added_in_v2, change: 22, reason: "The host links no component to a record store"}
    - {requirement: erasable_fields, title: "a workflow erases only a field no record needs", checked: construction.declaration, refuses_when: erasable_fields, evidence: observational, ahead: added_in_v2, change: 17, reason: "Construction refuses an erasure of a field that is required, or that is no attribute (P1)"}
    - {requirement: invariants_hold, title: "every rule over records holds after each commit", checked: execution, refuses_when: invariants_hold, evidence: observational, proof: "runtime: the database refuses two records that share a unique value; runtime: two records with one identity never commit", ahead: added_in_v2, change: 22, reason: "A record holds its unique value in every state that needs it (S11), and the store refuses a commit that breaks the rule. RI-2's constitutions state no other rule over several records yet"}
    - {requirement: resolved_step, title: "each step resolves to one operation, in a call form the profile admits", checked: construction.declaration, refuses_when: resolved_step, evidence: observational, ahead: added_in_v2, change: 22, reason: "Construction refuses a step of no form or of two, and a form the platform profile leaves out (S1)"}
    - {requirement: check_has_rules, title: "each check step has a rule behind it", checked: construction.declaration, refuses_when: check_has_rules, evidence: observational, ahead: added_in_v2, change: 22, reason: "Construction refuses a check with no request rule for its operation (K9)"}
    - {requirement: inputs_serve_decision, title: "a workflow takes only the inputs its decision uses", checked: construction.declaration, refuses_when: inputs_serve_decision, evidence: observational, ahead: added_in_v2, change: 22, reason: "Construction refuses an input that no change, record or computation uses (K1), and an optional input without its value when empty (K4)"}
    - {requirement: named_key, title: "a workflow that changes an existing record names it in its key", checked: construction.declaration, refuses_when: named_key, evidence: observational, ahead: added_in_v2, change: 22, reason: "Construction refuses a change of an existing record without its key (K10)"}
    - {requirement: declared_reads, title: "a workflow reads only what it declares", checked: construction.declaration, refuses_when: declared_reads, evidence: observational, ahead: added_in_v2, change: 22, reason: "Construction refuses a read of another domain (M5), and the runtime refuses any read the workflow leaves out"}
    - {requirement: retry_once, title: "a repeated request finds the first outcome, and an expired one is refused", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a request identity expires and its repeat is refused", ahead: added_in_v2, change: 22, reason: "The platform binds each request identity to its first outcome, and keeps it. The delivery declaration says how long a repeat is safe"}
    - {requirement: safe_outside_effect, title: "after an outside change may have happened, nobody repeats it blindly", checked: construction.declaration, evidence: observational, refuses_when: safe_outside_effect, ahead: added_in_v2, change: 22, reason: "The platform notes each outside change before it makes it, and looks for it before it tries again. A change that is unsafe to repeat names the outcome for the case that nobody can confirm it"}
    - {requirement: path_has_grant, title: "each start path pairs with one grant of the same name and source", checked: construction.declaration, refuses_when: path_has_grant, evidence: observational, ahead: added_in_v2, change: 21, reason: "Construction refuses a path without its grant, and a grant without its path (T3)"}
    - {requirement: event_after_commit, title: "only a committed run announces its event", checked: execution, evidence: structural, gap: by_construction, proof: "regression: a run that stops halfway leaves nothing (K6)", ahead: added_in_v2, change: 22, reason: "The event commits in one transaction with the changes it reports"}
    - {requirement: lasting_event_fields, title: "an event carries only declared fields of records its run changed, and none that can be erased", checked: construction.declaration, refuses_when: lasting_event_fields, evidence: observational, ahead: added_in_v2, change: 17, reason: "Construction refuses an event that breaks V1 to V4"}
    - {requirement: coherent_wait, title: "a join or a deadline waits in a state the record can reach and leave", checked: construction.declaration, refuses_when: coherent_wait, evidence: observational, ahead: added_in_v2, change: 22, reason: "Construction refuses a wait that breaks W1 or D1"}
    - {requirement: interaction_decides_nothing, title: "guards and grants only test", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "parity: undeclared declaration field", ahead: added_in_v2, change: 21, reason: "The definitions of ingress and grant set hold no field that could change a record"}
    - {requirement: grant_within_policy, title: "each grant stays within its domain's policy", checked: construction.declaration, refuses_when: grant_within_policy, evidence: observational, ahead: added_in_v2, change: 21, reason: "Construction refuses a grant whose condition the domain's constitution does not state (U3)"}
    - {requirement: identification_within_boundary, title: "each identification is one the platform's boundary supports", checked: construction.declaration, refuses_when: identification_within_boundary, evidence: observational, ahead: added_in_v2, change: 20, reason: "The boundary lists each method it supports and the facts it proves, and construction holds every identification to it (G4)"}
    - {requirement: declared_interaction, title: "one member reaches another only by a service request, a reply or a published event", checked: construction.declaration, refuses_when: declared_interaction, evidence: observational, ahead: added_in_v2, change: 21, reason: "Construction refuses a command grant that admits a member (U2). The manifest judges every crossing"}
    - {requirement: roles_kept_apart, title: "no principal holds two roles the constitution separates", checked: execution, refuses_when: roles_kept_apart, evidence: observational, proof: "regression: the owner cannot give Isha the warehouse role, which web_shop keeps apart from the shopkeeper; runtime: a role kept apart from another starts nothing while its holder holds both", ahead: added_in_v2, change: 22, reason: "The platform refuses the second role when the owner assigns it, and again when a run starts. Construction refuses a separation of a role the domain does not declare (G9)"}
    - {requirement: one_effective_realization, title: "each required call has one effective realization", checked: construction.composition, refuses_when: one_effective_realization, evidence: observational, ahead: added_in_v2, change: 20, reason: "Construction refuses a component contract that nothing realizes, or that several do"}
    - {requirement: stated_fitness, title: "each realization binding states its cost and why it is believed fit", checked: construction.declaration, refuses_when: stated_fitness, evidence: observational, ahead: added_in_v2, change: 20, reason: "Each realization binding states a basis: a passing check, or a trust decision. Construction refuses one that states no cost (B1)"}
    - {requirement: claim_can_be_settled, title: "what a verifier sees tells apart the cases its claim needs", checked: construction.composition, refuses_when: claim_can_be_settled, evidence: observational, ahead: added_in_v2, change: 20, reason: "Construction refuses an obligation that needs an observation it does not list, or a field no record holds. No release holds an obligation yet. Its records wait until RI-2 is public (R35)"}
    - {requirement: protected_input_hidden, title: "changing only a protected input changes nothing a verifier sees", checked: construction.composition, evidence: structural, gap: pending, ahead: added_in_v2, change: 22, reason: "Each protected field carries its mark, and construction holds every workflow to the stated disclosures (R4). Comparing two histories that differ only in a protected value comes with the mechanism"}
    - {requirement: pinned_members, title: "each manifest pins one sealed release per member, and builds on the version before it", checked: construction.composition, refuses_when: pinned_members, evidence: observational, ahead: added_in_v2, change: 18, reason: "Construction looks each member up in the store it seals into, and holds each version to the one before it (F1, F2 and F5)"}
    - {requirement: accepted_membership, title: "each member's profile accepts the federation", checked: construction.composition, refuses_when: accepted_membership, evidence: observational, ahead: added_in_v2, change: 14, reason: "Construction reads the acceptance from the member's own sealed profile (F6)"}
    - {requirement: duties_hold_together, title: "the duties a member accepts can all hold at once", checked: construction.composition, refuses_when: duties_hold_together, evidence: observational, ahead: added_in_v2, change: 22, reason: "Construction refuses two opposed duties of one federation (F10). No member belongs to two federations yet"}
    - {requirement: duty_discharged, title: "each bound member reports what it owes in time, or the duty stays open with a named party", checked: execution, refuses_when: duty_discharged, evidence: observational, proof: "regression: SF-22: a wallet holder is forgotten; regression: SF-26: no member answers a forget request within a day", ahead: added_in_v2, change: 22, reason: "Construction refuses a duty that a member has no way to discharge (F9). At a run, the starting domain keeps one request for each bound member until that member answers"}
    - {requirement: compatible_change, title: "a change keeps everything its dependents use", checked: construction.composition, refuses_when: compatible_change, evidence: observational, ahead: added_in_v2, change: 22, reason: "Construction compares each record type with the release before it, and refuses a change that a stored record does not meet. It judges everything else in the release again as a whole, and holds each member of a manifest to the contracts it uses"}
    - {requirement: governed_exit, title: "a member leaves only when the manifest answers for everything it held", checked: construction.composition, evidence: structural, gap: pending, ahead: added_in_v2, change: 22, reason: "No member has left the federation. The freeze keeps this out until RI-2 is public"}
    - {requirement: fresh_copy, title: "a decision uses a local copy only within its stated limit", checked: execution, evidence: structural, gap: pending, ahead: added_in_v2, change: 22, reason: "No domain keeps a local copy of another domain's facts"}
    - {requirement: outside_change_accounted, title: "every outside change reaches an outcome that names it, or stays an open item with a named party", checked: construction.composition, evidence: observational, refuses_when: outside_change_accounted, proof: "runtime: every attempt of a run shares one effect key", ahead: added_in_v2, change: 22, reason: "A run that changes the outside world decides on no record, so no lost commit changes its decision. RI-2 commits a decision first and acts on it in a second run"}
    - {requirement: no_lost_arrival, title: "every trigger gets an answer in every state its record can be in", checked: construction.composition, evidence: observational, refuses_when: no_lost_arrival, ahead: added_in_v2, change: 22, reason: "Construction follows each lifecycle from the state in which the domain asked or announced, and holds each waiting path to an answer for every state it finds"}
    - {requirement: circles_pause, title: "every circle of automatic starts passes through a deadline or a person", checked: construction.composition, evidence: observational, refuses_when: circles_pause, ahead: added_in_v2, change: 22, reason: "Construction follows each event, request and reply from workflow to workflow, inside one release and across a manifest"}
    - {requirement: delivery_settles, title: "each event takes effect once at every path that takes it, or is parked", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a workflow with two paths takes every event in trail order; runtime: a parked event holds only its own record; regression: SF-15: a request delivered twice binds once and sends once", ahead: added_in_v2, change: 22, reason: "A delivery commits with its cursor. The operator releases a parked one"}
    - {requirement: order_per_record, title: "events about one record reach each receiver in commit order", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a workflow with two paths takes every event in trail order; runtime: a parked event holds only its own record", ahead: added_in_v2, change: 22, reason: "Each listening workflow keeps one cursor for all its paths, and a parked event holds back the later ones about its record"}
    - {requirement: acknowledged_is_durable, title: "the runtime tells a caller only what a restart cannot take back", checked: execution, evidence: structural, gap: by_construction, proof: "runtime: a commit interrupted before the rename leaves the store as it was", ahead: added_in_v2, change: 22, reason: "The runtime answers after the commit, never before it"}
    - {requirement: known_well_enough, title: "the platform has proved every fact a grant needs about its caller", checked: execution, refuses_when: known_well_enough, evidence: observational, proof: "runtime: a caller who only states a name starts nothing", ahead: added_in_v2, change: 21, reason: "Construction refuses a grant whose actors no identification proves well enough (G5), and the runtime refuses a caller about whom a fact is missing (G6)"}
    - {requirement: acts_kept_apart, title: "the constitution says whether people may act on their own record", checked: execution, refuses_when: acts_kept_apart, evidence: observational, proof: "runtime: a role never acts on its holder's own record where the constitution refuses it", ahead: added_in_v2, change: 22, reason: "Construction asks for an answer for each workflow that a role may start and that changes a record about a person (G7). The runtime refuses what the answer rules out (G8). No domain separates two steps on one record yet"}
    - {requirement: consent_checked, title: "a use tied to consent goes ahead only while the consent holds", checked: execution, evidence: structural, gap: pending, ahead: added_in_v2, change: 22, reason: "No domain keeps a consent record. The consent domain comes later"}
    - {requirement: disclosed_by_rule, title: "a protected value reaches a party only through a stated disclosure", checked: construction.composition, evidence: observational, refuses_when: disclosed_by_rule, ahead: added_in_v2, change: 22, reason: "Construction follows each protected field to every party a step shows it to, and each outcome that reveals a value in use. Following a value into logs, queues and kept answers comes later (R4)"}
    - {requirement: stop_only_narrows, title: "an operator can stop a workflow at once, and a stop starts nothing", checked: execution, evidence: structural, gap: pending, ahead: added_in_v2, change: 22, reason: "The operator has no stop yet. It waits until RI-2 is public (R8)"}
    - {requirement: name_mirrors_its_reference, title: "a name mirrors the reference it rests on", checked: construction.declaration, refuses_when: name_mirrors_its_reference, evidence: observational, reason: "RI-2's own convention (N1): a workflow's ingress, egress and check carry its name. Another implementation may choose otherwise"}
  conditions:
    - condition: platform_left_unchanged
      over: candidates
      let:
        - name: changed
          value: 'proposed.filter(p, get(p, "envelope.identity") != null).map(p, p.envelope.identity)'
      when: 'proposer != null && identity_namespace(x.envelope.identity) == "platform" && x.envelope.identity in changed'
      check: 'proposer == x.envelope.governance.proposed_by && changed.all(i, identity_namespace(i) == "platform")'
      at: envelope.identity
      says: '"P6: " + x.envelope.identity + " is a declaration of the platform, and " + (proposer == x.envelope.governance.proposed_by ? "this change also proposes declarations of a domain or a federation" : proposer + " proposes this change") + ". A platform changes only by its own proposal"'
    - condition: disclosed_by_rule
      over: candidates
      kind: record_type
      when: 'judged >= 1'
      let:
        - name: all
          value: 'values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))'
        - name: flows
          value: 'all.filter(w, get(w, "envelope.kind") == "atomic_workflow")'
      each: 'x.declaration.fields.filter(f, get(f, "names_principal") == true || flows.exists(w, as_list(get(w, "declaration.intent.affects")).exists(a, get(a, "target") == x.envelope.identity && f.name in as_list(get(a, "erases")))))'
      check: 'get(it, "protected") != null'
      at: declaration.fields
      says: '"P2: " + it.name + " of " + x.envelope.identity + " names a person or can be erased, and the record type marks no class that protects it"'
    - condition: disclosed_by_rule
      over: candidates
      kind: grant_set
      let:
        - name: all
          value: 'values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))'
        - name: roles
          value: 'all.filter(a, get(a, "envelope.kind") == "actor" && get(a, "declaration.kind") == "role")'
        - name: said
          value: 'flatten(all.filter(c, get(c, "envelope.kind") == "domain_constitution").map(c, as_list(get(c, "declaration.disclosures"))))'
        - name: parties
          value: 'flatten(as_list(get(x, "declaration.grants")).map(g, (as_list(get(g, "command.actors")) + (get(g, "service") == null ? [] : [g.service.from])).map(a, {"actor": a, "to": a in admitted ? admitted[a].declaration.actor : a, "account": get(g, "command.account")})))'
        - name: steps
          value: 'flatten(all.filter(w, get(w, "envelope.identity") == get(x, "declaration.workflow")).map(w, as_list(get(w, "declaration.steps")))).filter(s, get(s, "record_type") in admitted)'
        - name: shown
          value: 'flatten(steps.map(s, admitted[s.record_type].declaration.fields.filter(f, f.name in as_list(get(s, "visible")) && get(f, "protected") != null).map(f, {"field": f.name, "marks": f.protected, "guard": as_list(get(s, "guard"))})))'
      each: 'flatten(flatten(parties.map(p, shown.map(w, w.marks.map(m, {"to": p.to, "field": w.field, "mark": m, "own": size(w.guard) > 0 && w.guard.all(g, get(g, "field") != null || roles.exists(r, r.declaration.declared_as == get(g, "caller_is") && r.envelope.identity != p.actor))})))))'
      check: 'said.exists(d, d.to == it.to && it.mark in as_list(get(d, "classes")) && (d.about == "anyone" || it.own))'
      at: declaration.grants
      says: '"P3: " + x.declaration.workflow + " shows " + it.field + " to " + it.to + ", and no disclosure lets " + it.to + " learn " + it.mark + " about " + (it.own ? "themselves" : "anyone")'
    - condition: disclosed_by_rule
      over: candidates
      kind: grant_set
      let:
        - name: all
          value: 'values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))'
        - name: roles
          value: 'all.filter(a, get(a, "envelope.kind") == "actor" && get(a, "declaration.kind") == "role")'
        - name: said
          value: 'flatten(all.filter(c, get(c, "envelope.kind") == "domain_constitution").map(c, as_list(get(c, "declaration.disclosures"))))'
        - name: parties
          value: 'flatten(as_list(get(x, "declaration.grants")).map(g, (as_list(get(g, "command.actors")) + (get(g, "service") == null ? [] : [g.service.from])).map(a, {"actor": a, "to": a in admitted ? admitted[a].declaration.actor : a, "account": get(g, "command.account")})))'
        - name: steps
          value: 'flatten(all.filter(w, get(w, "envelope.identity") == get(x, "declaration.workflow")).map(w, as_list(get(w, "declaration.steps")))).filter(s, get(s, "record_type") in admitted)'
        - name: operation
          value: 'all.filter(w, get(w, "envelope.identity") == get(x, "declaration.workflow")).map(w, get(w, "declaration.intent.operation"))'
        - name: told
          value: 'flatten(flatten(steps.map(s, as_list(get(s, "on")).filter(o, o.outcome == "duplicate").map(o, admitted[s.record_type].declaration.fields.filter(f, get(f, "protected") != null && get(f, "unique_within") != null).map(f, {"type": s.record_type, "field": f.name, "outcome": string(get(o, "next.end")), "guard": as_list(get(s, "guard")), "inputs": as_list(get(s, "inputs")), "creates": admitted[s.state].declaration.verb == "create"})))))'
      each: 'flatten(parties.map(p, told.filter(w, w.inputs.exists(i, i.input == w.field) || (get(p, "account.record_type") == w.type && get(p, "account.field") == w.field)).map(w, {"to": p.to, "field": w.field, "outcome": w.outcome, "own": w.creates && ((get(p, "account.record_type") == w.type && get(p, "account.field") == w.field) || w.inputs.exists(i, i.input == w.field && size(w.guard) > 0 && w.guard.all(g, roles.exists(r, r.declaration.declared_as == get(g, "caller_is") && r.envelope.identity != p.actor) || w.inputs.exists(j, j.input == get(g, "field") && get(j, "from") == get(i, "from") && get(j, "field") == get(i, "field")))))})))'
      check: 'said.exists(d, d.to == it.to && get(d, "operation") in operation && get(d, "outcome") == it.outcome && (d.about == "anyone" || it.own))'
      at: declaration.grants
      says: '"P4: " + x.declaration.workflow + " tells " + it.to + " by " + it.outcome + " that " + it.field + " is in use, and no disclosure lets " + it.to + " learn that about " + (it.own ? "themselves" : "anyone")'
    - condition: disclosed_by_rule
      over: candidates
      kind: domain_constitution
      when: 'judged >= 2'
      let:
        - name: all
          value: 'values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))'
        - name: flows
          value: 'all.filter(w, get(w, "envelope.kind") == "atomic_workflow")'
        - name: sets
          value: 'all.filter(g, get(g, "envelope.kind") == "grant_set")'
      each: 'flatten(as_list(get(x, "declaration.disclosures")).map(d, get(d, "classes") == null ? [{"row": d.requirement, "to": d.to, "mark": null, "operation": get(d, "operation"), "outcome": get(d, "outcome")}] : d.classes.map(m, {"row": d.requirement, "to": d.to, "mark": m})))'
      check: 'sets.exists(g, as_list(get(g, "declaration.grants")).exists(h, (as_list(get(h, "command.actors")) + (get(h, "service") == null ? [] : [h.service.from])).exists(a, a in admitted && admitted[a].declaration.actor == it.to)) && flows.exists(w, w.envelope.identity == g.declaration.workflow && (it.mark != null || w.declaration.intent.operation == it.operation) && as_list(w.declaration.steps).exists(s, it.mark != null ? get(s, "record_type") in admitted && admitted[s.record_type].declaration.fields.exists(f, f.name in as_list(get(s, "visible")) && it.mark in as_list(get(f, "protected"))) : as_list(get(s, "on")).exists(o, o.outcome == "duplicate" && get(o, "next.end") == it.outcome))))'
      at: declaration.disclosures
      says: '"P5: the disclosure " + it.row + " of " + x.envelope.identity + " lets " + it.to + " learn " + (it.mark == null ? string(it.outcome) + " of " + string(it.operation) : it.mark) + ", and no workflow shows " + it.to + " any such thing"'
    - condition: disclosed_by_rule
      over: candidates
      kind: domain_constitution
      each: 'as_list(get(x, "declaration.disclosures"))'
      check: '(get(it, "classes") != null) != (get(it, "outcome") != null) && (get(it, "outcome") != null) == (get(it, "operation") != null) && x.declaration.enforcement.exists(r, r.requirement == it.requirement)'
      at: declaration.disclosures
      says: '"P5: the disclosure " + it.requirement + " of " + x.envelope.identity + " names neither protected classes nor one outcome of one operation, or it names no row of its constitution"'
    - condition: no_lost_arrival
      over: candidates
      kind: ingress
      let:
        - name: flows
          value: '(values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))).filter(w, get(w, "envelope.kind") == "atomic_workflow")'
        - name: ways
          value: '(values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))).filter(w, get(w, "envelope.kind") == "ingress")'
        - name: waits
          value: 'x.declaration.paths.filter(p, get(p, "event.when") != null || get(p, "reply.when") != null).map(p, {"path": p.path, "when": get(p, "event.when") != null ? p.event.when : p.reply.when, "event": get(p, "event.event"), "contract": get(p, "reply.contract"), "outcome": get(p, "reply.outcome")})'
        - name: records
          value: 'waits.map(v, {"path": v.path, "types": v.event != null ? [get(admitted, v.event) == null ? "" : get(admitted[v.event], "declaration.carries." + v.when.carried + ".of")] : artifacts("record_type").filter(r, flows.exists(w, as_list(get(w, "declaration.requests")).exists(q, q.contract == v.contract && q.about == get(r, "declaration.object")))).map(r, r.envelope.identity)})'
        - name: found
          value: 'waits.map(v, {"path": v.path, "states": reachable(flatten(flatten(flows.filter(w, v.event != null || !(as_list(get(w, "declaration.requests")).exists(q, q.contract == v.contract) || ways.exists(i, i.envelope.identity == w.declaration.ingress && i.declaration.paths.all(q, get(q, "reply.contract") == v.contract)))).map(w, as_list(get(w, "declaration.intent.affects")).filter(a, a.target in lookup(records, "path", v.path, "types") && get(a, "from") != null && get(a, "to") != null).map(a, (size(as_list(a.from)) > 0 ? a.from : [a.from]).map(f, [f, a.to]))))), distinct(flatten(flows.filter(w, v.event != null ? v.event in as_list(get(w, "declaration.announces")) : as_list(get(w, "declaration.requests")).exists(q, q.contract == v.contract)).map(w, as_list(get(w, "declaration.intent.affects")).filter(a, a.target in lookup(records, "path", v.path, "types") && get(a, "to") != null).map(a, a.to)))))})'
        - name: taken
          value: 'waits.map(v, {"path": v.path, "all": ways.exists(i, i.declaration.paths.exists(q, (v.event != null ? get(q, "event.event") == v.event : get(q, "reply.contract") == v.contract && get(q, "reply.outcome") == v.outcome) && get(q, "event.when") == null && get(q, "reply.when") == null)), "states": flatten(flatten(ways.map(i, i.declaration.paths.filter(q, (v.event != null ? get(q, "event.event") == v.event : get(q, "reply.contract") == v.contract && get(q, "reply.outcome") == v.outcome) && (get(q, "event.when") != null || get(q, "reply.when") != null)).map(q, get(q, "event.when") != null ? q.event.when.in : q.reply.when.in))))})'
        - name: answers
          value: 'waits.map(v, {"path": v.path, "left": lookup(taken, "path", v.path, "all") ? [] : sorted(lookup(found, "path", v.path, "states").filter(z, !(z in lookup(taken, "path", v.path, "states")))), "said": sorted(flatten(as_list(get(v.when, "otherwise")).map(o, o.in))), "later": as_list(get(v.when, "otherwise")).exists(o, o.answer == "later_path")})'
      each: 'answers'
      check: 'it.left == it.said && (!it.later || x.declaration.paths.exists(p, p.path != it.path && get(p, "command") == null))'
      at: declaration.paths
      says: '"W2: " + it.path + " of " + x.envelope.identity + " can find its record in " + (size(it.left) == 0 ? "no state it leaves out" : join(it.left, ", ")) + ", and answers for " + (size(it.said) == 0 ? "none" : join(it.said, ", ")) + (it.later && it.left == it.said ? ", and no other path starts the workflow later" : "")'
    - condition: circles_pause
      over: candidates
      kind: domain_constitution
      when: 'judged >= 1'
      let:
        - name: flows
          value: '(values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))).filter(w, get(w, "envelope.kind") == "atomic_workflow")'
        - name: ways
          value: '(values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))).filter(w, get(w, "envelope.kind") == "ingress")'
        - name: edges
          value: 'flatten(flows.map(w, flows.filter(g, ways.exists(i, i.envelope.identity == g.declaration.ingress && i.declaration.paths.exists(p, get(p, "event.event") in as_list(get(w, "declaration.announces")) || (get(p, "reply.contract") != null && as_list(get(w, "declaration.requests")).exists(q, q.contract == p.reply.contract))))).map(g, [w.envelope.identity, g.envelope.identity])))'
      each: 'distinct(edges.map(e, e[0]))'
      check: '!(it in reachable(edges, edges.filter(e, e[0] == it).map(e, e[1])))'
      at: declaration.capabilities
      says: '"W3: " + it + " starts itself again through events and replies alone, and every circle passes through a deadline or a person"'
    - condition: outside_change_accounted
      over: candidates
      kind: atomic_workflow
      let:
        - name: changes
          value: '(values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))).filter(s, get(s, "envelope.kind") == "side_effect" && get(s, "declaration.effect.external") == "mutating").map(s, s.declaration.realizes)'
      when: 'as_list(get(x, "declaration.steps")).exists(s, get(s, "contract") in changes)'
      check: 'size(as_list(get(x, "declaration.intent.affects"))) == 0 && size(as_list(get(x, "declaration.intent.reads"))) == 0'
      at: declaration.steps
      says: '"X2: " + x.envelope.identity + " changes an outside system and rests on records, so a second attempt could decide otherwise after the change. One run commits the decision, and its event starts the run that acts"'
    - condition: one_owner_per_transition
      over: candidates
      kind: record_type
      when: 'judged >= 1'
      each: 'x.declaration.lifecycle.moves'
      check: '(artifacts("atomic_workflow") + proposed).exists(w, as_list(get(w, "declaration.intent.affects")).exists(a, get(a, "target") == x.envelope.identity && get(it, "from") in (size(as_list(get(a, "from"))) > 0 ? as_list(get(a, "from")) : [get(a, "from")]) && get(a, "to") == it.to))'
      at: declaration.lifecycle.moves
      says: '"K11: no workflow takes the move of " + x.envelope.identity + " from " + (get(it, "from") == null ? "nothing" : string(it.from)) + " to " + it.to'
    - condition: behavior_within_policy
      over: candidates
      kind: domain_constitution
      when: 'judged >= 1'
      each: 'x.declaration.capabilities.required'
      check: '(artifacts("atomic_workflow") + proposed).exists(w, get(w, "declaration.intent.operation") == it)'
      at: declaration.capabilities
      says: '"K12: " + x.envelope.identity + " requires the capability " + it + ", and no workflow serves it"'
    - condition: behavior_within_policy
      over: candidates
      kind: atomic_workflow
      check: 'artifacts("domain_constitution").exists(c, get(x, "declaration.intent.operation") in c.declaration.capabilities.required + c.declaration.capabilities.permitted)'
      at: declaration.intent
      says: '"K12: " + x.envelope.identity + " serves the capability " + string(get(x, "declaration.intent.operation")) + ", which its constitution leaves out"'
    - condition: one_effective_realization
      over: block
      kind: door
      check: '(get(x, "declaration.serves") != null) != (get(x, "declaration.realizes") != null)'
      at: declaration.serves
      says: '"serves_or_realizes: " + x.envelope.identity + " serves a host function or realizes a form of component contract, and exactly one of the two"'
    - condition: one_effective_realization
      over: candidates
      kind: component_contract
      let:
        - name: realized
          value: '(values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))).filter(r, get(r, "envelope.kind") in ["transform", "side_effect"] && get(r, "declaration.realizes") == x.envelope.identity)'
      check: 'get(x, "declaration.form") == "check" ? size(realized) == 0 && artifacts("door").exists(d, get(d, "declaration.realizes.form") == "check") : size(realized) == 1 && get(realized[0], "envelope.kind") == get(x, "declaration.form")'
      at: declaration.form
      says: '"one_realization: " + x.envelope.identity + " has the form " + string(get(x, "declaration.form")) + ", and " + (size(realized) == 0 ? "nothing realizes it" : join(realized.map(r, string(get(r, "envelope.identity"))), " and ") + " realizes it")'
    - condition: identification_within_boundary
      over: candidates
      kind: domain_identification
      check: 'artifacts("boundary").exists(b, as_list(get(b, "declaration.identifies_by")).exists(m, m.method == x.declaration.method && get(m, "credential") == get(x, "declaration.credential") && as_list(get(x, "declaration.proves")).all(p, p in m.proves)))'
      at: declaration.method
      says: '"G4: " + x.envelope.identity + " identifies " + string(get(x, "declaration.identifies")) + " by " + string(get(x, "declaration.credential") == null ? get(x, "declaration.method") : get(x, "declaration.credential")) + ", and the platform boundary supports no such method that proves " + (size(as_list(get(x, "declaration.proves"))) == 0 ? "nothing" : join(x.declaration.proves, " and "))'
    - condition: identification_within_boundary
      over: candidates
      kind: platform_identification
      check: 'artifacts("boundary").exists(b, as_list(get(b, "declaration.identifies_by")).exists(m, m.method == x.declaration.method && get(m, "credential") == get(x, "declaration.credential") && as_list(get(x, "declaration.proves")).all(p, p in m.proves)))'
      at: declaration.method
      says: '"G4: " + x.envelope.identity + " identifies " + string(get(x, "declaration.identifies")) + " by " + string(get(x, "declaration.credential") == null ? get(x, "declaration.method") : get(x, "declaration.credential")) + ", and the platform boundary supports no such method that proves " + (size(as_list(get(x, "declaration.proves"))) == 0 ? "nothing" : join(x.declaration.proves, " and "))'
    - condition: roles_kept_apart
      over: candidates
      kind: domain_constitution
      when: 'judged >= 1'
      each: 'as_list(get(x, "declaration.separations")).filter(s, get(s, "roles") != null)'
      check: 'size(duplicates(it.roles)) == 0 && it.roles.all(r, (artifacts("actor") + proposed).exists(a, get(a, "envelope.kind") == "actor" && get(a, "declaration.actor") == r && get(a, "declaration.kind") == "role"))'
      at: declaration.separations
      says: '"G9: the separation " + it.requirement + " of " + x.envelope.identity + " names " + join(it.roles, " and ") + ", and each must be a role the domain declares, named once"'
    - condition: one_workflow_per_capability
      over: candidates
      kind: atomic_workflow
      check: 'size(artifacts("atomic_workflow").filter(w, get(w, "declaration.intent.operation") == get(x, "declaration.intent.operation"))) == 1'
      at: declaration.intent
      says: '"K13: " + x.envelope.identity + " serves the capability " + string(get(x, "declaration.intent.operation")) + ", and so does another workflow"'
```
