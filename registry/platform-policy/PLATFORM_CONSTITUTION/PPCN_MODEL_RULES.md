# PPCN_MODEL_RULES — Constitution: the rules of the model

identity: `platform::PPCN_MODEL_RULES`

This constitution holds the two rules that RI-2 adds to the standard, and the conditions that join
artifacts of a whole release. The rule each condition serves is a row of the constitution that restates
its part of the standard.

| | |
|---|---|
| **Restates** | The model of RI-2, where the standard states no such rule |
| **Rules** | Two rules of RI-2's own |

## What it holds

**A name mirrors its reference.** A workflow's ingress, egress and check carry the workflow's name.

**Every premise of a proof holds in the release that relies on it.** Construction refuses a release that
breaks a premise about its declarations, and a test establishes each other premise.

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
  standard_revision: "v2"
  enforcement:
    - {requirement: proof_premises_hold, title: "every premise of a proof the release relies on holds in that release", checked: construction.composition, evidence: structural, gap: by_construction, proof: "regression: each premise of the uniqueness proof stands on a law or a test, and Lean checked the proof as it is", reason: "Construction refuses a release that breaks a premise about its declarations (S11 and K2). Tests of the state operations establish the others. One list names each premise with its law or test"}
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
