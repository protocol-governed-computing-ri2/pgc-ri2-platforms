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

**A name mirrors its reference.** A realization binding carries the name of what it binds.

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
| `disclosed_by_rule` | P2 to P5: a field that needs protection has none, a step puts a protected value into a field without its class, a workflow shows or reveals a protected value to somebody no disclosure names, or a disclosure opens nothing |
| `no_lost_arrival` | W2: a path leaves out a state its record can be in, and gives no answer |
| `circles_pause` | W3: a workflow starts itself again without a deadline or a person |
| `outside_change_accounted` | X2: a workflow changes an outside system and rests on records |
| `behavior_within_policy` | K12: a constitution requires a capability that no workflow serves |
| `behavior_within_policy` | K12: a workflow serves a capability its constitution leaves out |
| `one_workflow_per_capability` | K13: two workflows serve one capability |
| `identification_within_boundary` | G4: an actor or a reader is identified by a method the platform's boundary does not support, or by one that does not prove a fact it claims |
| `roles_kept_apart` | G9: a separation names a role the domain does not declare, or the same role twice |
| `one_effective_realization` | A door serves a host function and also realizes a form of step, or it does neither |
| `known_well_enough` | G5: a constitution sets facts for a capability it does not list |
| `known_well_enough` | G5: a command needs other facts about its caller than the constitution sets |
| `known_well_enough` | G10: a workflow checks a caller's entries, or calls anything else, before it asks whether the record they name is theirs |
| `known_well_enough` | G5: a command admits an actor, and no identification of the domain's binding proves each fact the command needs about them |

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
    - {requirement: name_mirrors_its_reference, title: "a name mirrors the reference it rests on", checked: construction.declaration, refuses_when: name_mirrors_its_reference, evidence: observational, reason: "RI-2's own convention (N1): a binding carries the name of the component it binds. Another implementation may choose otherwise"}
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
      each: 'x.declaration.fields.filter(f, get(f, "names_principal") == true || get(f, "awaits_proof") == true || flows.exists(w, as_list(get(w, "declaration.intent.affects")).exists(a, get(a, "target") == x.envelope.identity && f.name in as_list(get(a, "erases")))))'
      check: 'get(it, "protected") != null'
      at: declaration.fields
      says: '"P2: " + it.name + " of " + x.envelope.identity + " names a person, awaits their proof or can be erased, and the record type marks no class that protects it"'
    - condition: disclosed_by_rule
      over: candidates
      kind: atomic_workflow
      let:
        - name: steps
          value: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "record_type") in admitted)'
      each: 'flatten(flatten(flatten(steps.map(s, as_list(get(s, "inputs")).map(i, steps.filter(t, t.step == i.from).map(t, {"type": s.record_type, "input": i.input, "field": i.field, "marks": flatten(admitted[t.record_type].declaration.fields.filter(f, f.name == i.field).map(f, as_list(get(f, "protected"))))}))))).map(m, m.marks.map(c, {"type": m.type, "input": m.input, "field": m.field, "mark": c})))'
      check: 'admitted[it.type].declaration.fields.exists(f, f.name == it.input && it.mark in as_list(get(f, "protected")))'
      at: declaration.ST
      says: '"P3: " + x.envelope.identity + " puts " + it.field + ", which " + it.mark + " protects, into " + it.input + " of " + it.type + ", which that class does not protect"'
    - condition: disclosed_by_rule
      over: candidates
      kind: atomic_workflow
      let:
        - name: all
          value: 'values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))'
        - name: roles
          value: 'all.filter(a, get(a, "envelope.kind") == "actor" && get(a, "declaration.kind") == "role")'
        - name: said
          value: 'flatten(all.filter(c, get(c, "envelope.kind") == "domain_constitution").map(c, as_list(get(c, "declaration.disclosures"))))'
        - name: parties
          value: 'flatten(as_list(get(x, "declaration.GS")).map(g, (as_list(get(g, "actors")) + (get(g, "from") == null ? [] : [g.from])).map(a, {"actor": a, "to": a in admitted ? admitted[a].declaration.actor : a, "account": get(g, "account")})))'
        - name: steps
          value: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "record_type") in admitted)'
        - name: guards
          value: 'as_list(get(x, "declaration.GD"))'
        - name: shown
          value: 'flatten(steps.map(s, admitted[s.record_type].declaration.fields.filter(f, f.name in as_list(get(s, "visible")) && get(f, "protected") != null).map(f, {"field": f.name, "marks": f.protected, "guard": as_list(lookup(guards, "step", s.step, "any_of")), "names": admitted[s.record_type].declaration.fields.filter(n, get(n, "names_principal") == true).map(n, n.name)})))'
      each: 'flatten(flatten(parties.map(p, shown.map(w, w.marks.map(m, {"to": p.to, "field": w.field, "mark": m, "own": size(w.guard) > 0 && w.guard.all(g, get(g, "field") in w.names || get(g, "field") == w.field || roles.exists(r, r.declaration.declared_as == get(g, "caller_is") && r.envelope.identity != p.actor))})))))'
      check: 'said.exists(d, d.to == it.to && it.mark in as_list(get(d, "classes")) && (d.about == "anyone" || it.own))'
      at: declaration.GS
      says: '"P3: " + x.envelope.identity + " shows " + it.field + " to " + it.to + ", and no disclosure lets " + it.to + " learn " + it.mark + " about " + (it.own ? "themselves" : "anyone")'
    - condition: disclosed_by_rule
      over: candidates
      kind: atomic_workflow
      let:
        - name: all
          value: 'values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))'
        - name: roles
          value: 'all.filter(a, get(a, "envelope.kind") == "actor" && get(a, "declaration.kind") == "role")'
        - name: said
          value: 'flatten(all.filter(c, get(c, "envelope.kind") == "domain_constitution").map(c, as_list(get(c, "declaration.disclosures"))))'
        - name: parties
          value: 'flatten(as_list(get(x, "declaration.GS")).map(g, (as_list(get(g, "actors")) + (get(g, "from") == null ? [] : [g.from])).map(a, {"actor": a, "to": a in admitted ? admitted[a].declaration.actor : a, "account": get(g, "account")})))'
        - name: steps
          value: 'as_list(get(x, "declaration.ST")).filter(s, get(s, "record_type") in admitted)'
        - name: guards
          value: 'as_list(get(x, "declaration.GD"))'
        - name: told
          value: 'flatten(flatten(steps.map(s, as_list(get(s, "on")).filter(o, o.outcome == "duplicate" || "duplicate" in as_list(o.outcome)).map(o, admitted[s.record_type].declaration.fields.filter(f, get(f, "protected") != null && get(f, "unique_within") != null).map(f, {"type": s.record_type, "field": f.name, "outcome": string(get(o, "next.end")), "guard": as_list(lookup(guards, "step", s.step, "any_of")), "inputs": as_list(get(s, "inputs")), "creates": admitted[s.state].declaration.verb == "create"})))))'
      each: 'flatten(parties.map(p, told.filter(w, w.inputs.exists(i, i.input == w.field) || (get(p, "account.record_type") == w.type && get(p, "account.field") == w.field)).map(w, {"to": p.to, "field": w.field, "outcome": w.outcome, "own": w.creates ? (get(p, "account.record_type") == w.type && get(p, "account.field") == w.field) || w.inputs.exists(i, i.input == w.field && size(w.guard) > 0 && w.guard.all(g, roles.exists(r, r.declaration.declared_as == get(g, "caller_is") && r.envelope.identity != p.actor) || w.inputs.exists(j, j.input == get(g, "field") && get(j, "from") == get(i, "from") && get(j, "field") == get(i, "field")))) : w.inputs.exists(i, i.input == w.field && size(w.guard) > 0 && w.guard.all(g, roles.exists(r, r.declaration.declared_as == get(g, "caller_is") && r.envelope.identity != p.actor) || (get(g, "field") == get(i, "field") && steps.exists(s, s.step == get(i, "from") && s.record_type == w.type))))})))'
      check: 'said.exists(d, d.to == it.to && get(d, "operation") == get(x, "declaration.intent.operation") && get(d, "outcome") == it.outcome && (d.about == "anyone" || it.own))'
      at: declaration.GS
      says: '"P4: " + x.envelope.identity + " tells " + it.to + " by " + it.outcome + " that " + it.field + " is in use, and no disclosure lets " + it.to + " learn that about " + (it.own ? "themselves" : "anyone")'
    - condition: disclosed_by_rule
      over: candidates
      kind: domain_constitution
      when: 'judged >= 1'
      let:
        - name: all
          value: 'values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))'
        - name: flows
          value: 'all.filter(w, get(w, "envelope.kind") == "atomic_workflow")'
      each: 'flatten(as_list(get(x, "declaration.disclosures")).map(d, get(d, "classes") == null ? [{"row": d.requirement, "to": d.to, "mark": null, "operation": get(d, "operation"), "outcome": get(d, "outcome")}] : d.classes.map(m, {"row": d.requirement, "to": d.to, "mark": m})))'
      check: 'flows.exists(w, as_list(get(w, "declaration.GS")).exists(g, (as_list(get(g, "actors")) + (get(g, "from") == null ? [] : [g.from])).exists(a, a in admitted && admitted[a].declaration.actor == it.to)) && (it.mark != null || get(w, "declaration.intent.operation") == it.operation) && as_list(get(w, "declaration.ST")).exists(s, it.mark != null ? get(s, "record_type") in admitted && admitted[s.record_type].declaration.fields.exists(f, f.name in as_list(get(s, "visible")) && it.mark in as_list(get(f, "protected"))) : as_list(get(s, "on")).exists(o, (o.outcome == "duplicate" || "duplicate" in as_list(o.outcome)) && get(o, "next.end") == it.outcome)))'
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
      kind: atomic_workflow
      let:
        - name: flows
          value: '(values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))).filter(w, get(w, "envelope.kind") == "atomic_workflow")'
        - name: events
          value: 'flows.map(w, {"address": w.envelope.identity + "#EV/" + string(get(w, "declaration.EV.event")), "carries": get(w, "declaration.EV.carries")})'
        - name: waits
          value: 'as_list(get(x, "declaration.TI")).filter(p, get(p, "event.when") != null || get(p, "reply.when") != null).map(p, {"path": p.path, "when": get(p, "event.when") != null ? p.event.when : p.reply.when, "event": get(p, "event.event"), "contract": get(p, "reply.contract"), "outcome": get(p, "reply.outcome")})'
        - name: records
          value: 'waits.map(v, {"path": v.path, "types": v.event != null ? [events.exists(e, e.address == v.event) ? get(lookup(events, "address", v.event, "carries"), v.when.carried + ".of") : ""] : artifacts("record_type").filter(r, flows.exists(w, as_list(get(w, "declaration.RQ")).exists(q, q.contract == v.contract && q.about == get(r, "declaration.object")))).map(r, r.envelope.identity)})'
        - name: found
          value: 'waits.map(v, {"path": v.path, "states": reachable(flatten(flatten(flows.filter(w, v.event != null || !(as_list(get(w, "declaration.RQ")).exists(q, q.contract == v.contract) || as_list(get(w, "declaration.TI")).all(q, get(q, "reply.contract") == v.contract))).map(w, as_list(get(w, "declaration.intent.affects")).filter(a, a.target in lookup(records, "path", v.path, "types") && get(a, "from") != null && get(a, "to") != null).map(a, (size(as_list(a.from)) > 0 ? a.from : [a.from]).map(f, [f, a.to]))))), distinct(flatten(flows.filter(w, v.event != null ? v.event == w.envelope.identity + "#EV/" + string(get(w, "declaration.EV.event")) : as_list(get(w, "declaration.RQ")).exists(q, q.contract == v.contract)).map(w, as_list(get(w, "declaration.intent.affects")).filter(a, a.target in lookup(records, "path", v.path, "types") && get(a, "to") != null).map(a, a.to)))))})'
        - name: taken
          value: 'waits.map(v, {"path": v.path, "all": flows.exists(i, as_list(get(i, "declaration.TI")).exists(q, (v.event != null ? get(q, "event.event") == v.event : get(q, "reply.contract") == v.contract && get(q, "reply.outcome") == v.outcome) && get(q, "event.when") == null && get(q, "reply.when") == null)), "states": flatten(flatten(flows.map(i, as_list(get(i, "declaration.TI")).filter(q, (v.event != null ? get(q, "event.event") == v.event : get(q, "reply.contract") == v.contract && get(q, "reply.outcome") == v.outcome) && (get(q, "event.when") != null || get(q, "reply.when") != null)).map(q, get(q, "event.when") != null ? q.event.when.in : q.reply.when.in))))})'
        - name: answers
          value: 'waits.map(v, {"path": v.path, "left": lookup(taken, "path", v.path, "all") ? [] : sorted(lookup(found, "path", v.path, "states").filter(z, !(z in lookup(taken, "path", v.path, "states")))), "said": sorted(flatten(as_list(get(v.when, "otherwise")).map(o, o.in))), "later": as_list(get(v.when, "otherwise")).exists(o, o.answer == "later_path")})'
      each: 'answers'
      check: 'it.left == it.said && (!it.later || x.declaration.TI.exists(p, p.path != it.path && get(p, "command") == null))'
      at: declaration.TI
      says: '"W2: " + it.path + " of " + x.envelope.identity + " can find its record in " + (size(it.left) == 0 ? "no state it leaves out" : join(it.left, ", ")) + ", and answers for " + (size(it.said) == 0 ? "none" : join(it.said, ", ")) + (it.later && it.left == it.said ? ", and no other path starts the workflow later" : "")'
    - condition: circles_pause
      over: candidates
      kind: domain_constitution
      when: 'judged >= 1'
      let:
        - name: flows
          value: '(values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))).filter(w, get(w, "envelope.kind") == "atomic_workflow")'
        - name: edges
          value: 'flatten(flows.map(w, flows.filter(g, as_list(get(g, "declaration.TI")).exists(p, get(p, "event.event") == w.envelope.identity + "#EV/" + string(get(w, "declaration.EV.event")) || (get(p, "reply.contract") != null && as_list(get(w, "declaration.RQ")).exists(q, q.contract == p.reply.contract)))).map(g, [w.envelope.identity, g.envelope.identity])))'
      each: 'distinct(edges.map(e, e[0]))'
      check: '!(it in reachable(edges, edges.filter(e, e[0] == it).map(e, e[1])))'
      at: declaration.capabilities
      says: '"W3: " + it + " starts itself again through events and replies alone, and every circle passes through a deadline or a person"'
    - condition: outside_change_accounted
      over: candidates
      kind: atomic_workflow
      let:
        - name: changes
          value: '(values(admitted) + proposed.filter(p, !(get(p, "envelope.identity") in admitted))).filter(s, get(s, "envelope.kind") == "side_effect" && get(s, "declaration.BH.effect.external") == "mutating").map(s, s.envelope.identity)'
      when: 'as_list(get(x, "declaration.ST")).exists(s, get(s, "contract") in changes)'
      check: 'size(as_list(get(x, "declaration.intent.affects"))) == 0 && size(as_list(get(x, "declaration.intent.reads"))) == 0'
      at: declaration.ST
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
      says: '"serves_or_realizes: " + x.envelope.identity + " serves a host function or realizes a form of step, and exactly one of the two"'
    - condition: known_well_enough
      over: block
      kind: domain_constitution
      each: 'as_list(get(x, "declaration.facts_needed"))'
      check: 'it.operations.all(o, o in x.declaration.capabilities.required + x.declaration.capabilities.permitted)'
      at: declaration.facts_needed
      says: '"G5: " + x.envelope.identity + " sets facts for " + join(it.operations, ", ") + ", and lists not each of them as a capability"'
    - condition: known_well_enough
      over: block
      kind: atomic_workflow
      let:
        - name: steps
          value: 'as_list(get(x, "declaration.ST"))'
        - name: edges
          value: 'flatten(steps.map(s, as_list(get(s, "on")).map(o, [get(s, "step"), get(o, "next")])))'
        - name: asks
          value: 'steps.filter(s, get(s, "state") in admitted && admitted[s.state].declaration.verb != "create").map(s, {"step": get(s, "step"), "record_type": get(s, "record_type"), "guard": as_list(lookup(as_list(get(x, "declaration.GD")), "step", get(s, "step"), "any_of"))}).filter(a, a.guard.exists(g, get(g, "field") != null))'
      each: 'flatten(asks.map(a, steps.filter(s, get(s, "state") == null && a.step in reachable(edges, [get(s, "step")])).map(s, {"ahead": s.step, "step": a.step, "record_type": a.record_type, "guard": a.guard})))'
      check: 'asks.exists(a, a.record_type == it.record_type && a.guard == it.guard && a.step != it.step && it.ahead in reachable(edges, [a.step]))'
      at: declaration.ST
      says: '"G10: " + x.envelope.identity + " runs " + it.ahead + " before it asks whose record it is, so a stranger hears about the entries they sent"'
    - condition: known_well_enough
      over: candidates
      kind: atomic_workflow
      let:
        - name: operation
          value: 'get(x, "declaration.intent.operation")'
        - name: sets
          value: 'flatten(artifacts("domain_constitution").map(c, as_list(get(c, "declaration.facts_needed")))).filter(f, operation in f.operations)'
      each: 'as_list(get(x, "declaration.GS")).filter(g, get(g, "actors") != null).map(g, {"path": get(g, "path"), "needs": as_list(get(g, "needs"))})'
      check: 'size(sets) == 1 && sets[0].facts.all(f, f in it.needs) && it.needs.all(f, f in sets[0].facts)'
      at: declaration.GS
      says: '"G5: " + x.envelope.identity + "#GS/" + string(it.path) + " needs " + (size(it.needs) == 0 ? "no fact" : join(it.needs, " and ")) + " about its caller, and the constitution sets " + (size(sets) != 1 ? "no one answer for " + string(operation) : size(sets[0].facts) == 0 ? "no fact" : join(sets[0].facts, " and "))'
    - condition: known_well_enough
      over: candidates
      kind: atomic_workflow
      when: 'judged >= 2'
      each: 'flatten(as_list(get(x, "declaration.GS")).map(g, as_list(get(g, "actors")).map(a, {"path": g.path, "actor": a, "needs": as_list(get(g, "needs"))})))'
      check: 'artifacts("domain_identification").exists(i, get(i, "declaration.identifies") == it.actor && it.needs.all(f, f in as_list(get(i, "declaration.proves"))))'
      at: declaration.GS
      says: '"G5: " + x.envelope.identity + "#GS/" + it.path + " admits " + it.actor + ", and no identification of it proves " + (size(it.needs) == 0 ? "who it is" : join(it.needs, " and "))'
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
