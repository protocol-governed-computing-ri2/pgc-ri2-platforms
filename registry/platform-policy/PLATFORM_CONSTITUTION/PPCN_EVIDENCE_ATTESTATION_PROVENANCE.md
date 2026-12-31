# PPCN_EVIDENCE_ATTESTATION_PROVENANCE — Constitution: evidence, attestation and provenance

identity: `platform::PPCN_EVIDENCE_ATTESTATION_PROVENANCE`

This constitution sets what the platform records about every decision, and what those records can
and cannot do. **Evidence** records a determination. An **attestation** is a party's claim about a
record or artifact. **Provenance** says where a produced element came from. None of the three grants
authority.

| | |
|---|---|
| **Restates** | Evidence, Attestation & Provenance (`3e`) |
| **Obligations** | EV-1 to EV-24, every requirement of `3e` |

## What it holds

**Every determination writes a record a stranger can check.** The record shows which closure applied
and by what authority, which rules it supplied, what each found, the consequence, and the resulting
state. It names the snapshot, the subject and every captured input. An execution record also shows
the path.

**The record's shape is fixed here, and the profile classifies its fields.** This constitution's
`defines` holds the `determination_record`, split into determinative and observational fields. The
evidence content rule, `platform::PPEC`, must list exactly these fields, and keep every
determinative field determinative. A profile may treat an observational field as determinative. It
may never do the reverse.

**Evidence is written as the decision is made**, and no decision ever reads it.

**An attestation is a claim, never a proof**, and its chain ends in the profile's trust root.

**Evidence, attestation and provenance grant no authority.**

## The determination record

| Field | Class | Holds |
|---|---|---|
| `record_type` | Determinative | Which activity decided |
| `consequence` | Determinative | Admitted, refused by a rule, or refused because no closure applied |
| `governing_ref` | Determinative | The snapshot or profile the closure came from (EV-17) |
| `subject_ref` | Determinative | What was decided about (EV-17) |
| `input_ref` | Determinative | What was proposed |
| `closure` | Determinative | Each governing element and its authority |
| `rules_supplied` | Determinative | Each row the closure supplied, by constitution and requirement |
| `results` | Determinative | What each row found |
| `resulting_state` | Determinative | What the consequence allowed |
| `missing` | Determinative | For a closure failure alone: `prerequisite`, what the closure lacked, and `basis`, why the activity found it missing (EN-8) |
| `captured_inputs` | Determinative | Each captured input record the decision read, named by its digest (EV-18). An execution record names each request entry, and the caller, by the digest of its name and value, and never holds the value (C-5) |
| `path` | Determinative | Execution only: each step by its identity, the contract or state operation it called, its outcome, and the continuation it chose: the next step, `end:<outcome>`, or `stopped` for a closure failure. A component step also names its component, the component it ran, the component of the door a side effect used, the fuel it used and the fuel it earned. A step the run stopped at says why (EV-1, EV-19) |
| `announced` | Determinative | Execution only: each event the run announced, by its address, and the identifier of each record it carries. A run that announces nothing leaves it out |
| `trigger` | Determinative | Execution only: the path that started the run: `command`, `event` or `deadline` |
| `cause` | Determinative | Execution only, for a run an event started: the `event_id` of that event. The grant that let the run start is among `rules_supplied`, with its result |
| `principal` | Determinative | For a read: the reader the inspector identified the reader as. For a run a command started: who acted, as the domain's own reference for them, a keyed hash of their name under the domain's secret, so the record holds no name or address |
| `role` | Determinative | For a run a command started: the role the principal acted in, as the domain declares it. For a role change: the role assigned or revoked, and `principal` names who changed it |
| `run` | Determinative | Execution only: the run's identity, from its interaction, the snapshot and the store's commit sequence, so a restart finds the record it owes |
| `replay_of` | Determinative | Execution only, for a retry under a bound request identity: the run whose outcome it returns |
| `occurred_at`, `duration`, `node`, `environment_readings`, `recorder` | Observational | When, how long, where, what the environment measured, and notes on the writing |
| `previous` | Observational | Execution only: the digest of the domain's execution record before it, left out of the domain's first. The records form a chain, so a removed one shows (D52) |
| `restored` | Observational | Execution only: `true` when the platform wrote the record at a later start, for a run that had committed (SF-19) |

## Conditions it defines

**This constitution states each rule below as a condition, in the condition language.**
The checker evaluates the condition, and refuses where it finds a violation.

| Condition | Refuses |
|---|---|
| `classification_misses_the_evidence_floor` | The evidence content rule misses the determination record's floor |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_EVIDENCE_ATTESTATION_PROVENANCE
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 3e
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior]
  defines:
    determination_record:
      required: true
      holds: mapping
      fields:
        determinative:
          required: true
          holds: mapping
          fields:
            record_type: {required: true, holds: one_of, values: [transformation, construction, acceptance, execution, component_check, run_cases, read, role_change]}
            consequence: {required: true, holds: one_of, values: [admitted, refused_by_rule, refused_closure_failure]}
            governing_ref: {required: true, holds: identity}
            subject_ref: {required: true, holds: word}
            input_ref: {required: true, holds: word}
            closure: {required: true, holds: list, of: mapping, fields: {element: {required: true, holds: identity}, authority: {required: true, holds: word}}}
            rules_supplied: {required: true, holds: list, of: word}
            results: {required: true, holds: list, of: mapping, fields: {rule: {required: true, holds: word}, result: {required: true, holds: one_of, values: [holds, violated]}, violations: {required: true, holds: list, of: word}}}
            resulting_state: {required: true, holds: word}
            captured_inputs: {required: true, holds: list, of: digest}
            missing: {required: false, holds: mapping, fields: {prerequisite: {required: true, holds: word}, basis: {required: true, holds: text}}}
            principal: {required: false, holds: word}
            standing_ref: {required: false, holds: word}
            path: {required: false, holds: list, of: mapping, fields: {step: {required: true, holds: word}, contract: {required: true, holds: identity}, outcome: {required: true, holds: word}, continuation: {required: true, holds: word}, component: {required: false, holds: identity}, module: {required: false, holds: text}, effect_module: {required: false, holds: digest}, fuel: {required: false, holds: number}, credit: {required: false, holds: number}, stopped: {required: false, holds: text}}}
            announced: {required: false, holds: list, of: mapping, fields: {event: {required: true, holds: word}, carries: {required: true, holds: list, of: mapping, fields: {state: {required: true, holds: word}, record: {required: true, holds: word}}}}}
            trigger: {required: false, holds: one_of, values: [command, event, deadline]}
            cause: {required: false, holds: digest}
            role: {required: false, holds: text}
            run: {required: false, holds: digest}
            replay_of: {required: false, holds: digest}
        observational:
          required: true
          holds: mapping
          fields:
            occurred_at: {required: true, holds: word}
            duration: {required: true, holds: word}
            node: {required: true, holds: word}
            environment_readings: {required: false, holds: list, of: word}
            recorder: {required: true, holds: word}
            previous: {required: false, holds: word}
            restored: {required: false, holds: yes_no}
  standard_revision: "v2"
  enforcement:
    - {requirement: EV-1, title: "the record classification meets the evidence floor", checked: construction.composition, refuses_when: classification_misses_the_evidence_floor, evidence: observational}
    - {requirement: EV-2, title: "evidence is written as the decision is made", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: record checks", reason: "Construction writes the record in the same run that decides"}
    - {requirement: EV-3, title: "refusals leave full evidence, and evidence decides nothing", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: record checks", reason: "Same as AI-14"}
    - {requirement: EV-4, title: "refusals leave full evidence, and evidence decides nothing", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: a full evidence folder", reason: "Same as AI-15"}
    - {requirement: EV-5, title: "the record classification meets the evidence floor", checked: construction.composition, refuses_when: classification_misses_the_evidence_floor, evidence: observational}
    - {requirement: EV-6, title: "only determinative content must repeat, and only it decides", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: determinative field made observational", reason: "The record's time is observational. Its other fields are the same on every run"}
    - {requirement: EV-7, title: "only determinative content must repeat, and only it decides", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: a record's observational part changes no answer", reason: "Same as EV-6, from the reading side"}
    - {requirement: EV-8, title: "an attestation names who, what and which property", checked: acceptance, evidence: structural, gap: by_construction, proof: "format: signs and verifies and refuses another key", reason: "RI-2's one attestation is the operator's signature. It names the operator's key and the snapshot, and it asserts one property: the operator sealed these bytes"}
    - {requirement: EV-9, title: "an attestation is a claim, never a proof", checked: acceptance, evidence: structural, gap: by_construction, proof: "construction: no input but a proposal and its declared flags", reason: "Construction reads no signature, so a signature never settles whether an artifact holds"}
    - {requirement: EV-10, title: "an attestation names who, what and which property", checked: acceptance, evidence: structural, gap: by_construction, proof: "format: signs and verifies and refuses another key", reason: "The chain ends at the operator's key, which each node is given. The profile names it as the trust root"}
    - {requirement: EV-11, title: "construction adds no meaning and no authority", checked: construction.throughout, evidence: derivational, gap: by_construction, proof: "construction: no input but a proposal and its declared flags", reason: "The operator signs a snapshot after construction admitted it. A signature adds no artifact and no authority"}
    - {requirement: EV-12, title: "every produced element names its source", checked: construction.throughout, evidence: derivational, gap: by_construction, proof: "parity: a required field left out; release: artifacts of the domain trace to rules that their owner approved", reason: "The definition of each derived kind requires provenance, which names each rule or each answer of a ledger that the artifact came from. A run's record names its run"}
    - {requirement: EV-13, title: "evidence, attestation and provenance grant nothing", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: authority comes only from the authority field", reason: "Provenance is a trace field. Construction records it and never resolves it"}
    - {requirement: EV-14, title: "evidence, attestation and provenance grant nothing", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: a full evidence folder", reason: "Construction reads authority from normative artifacts alone. It reads neither evidence, nor a signature, nor provenance"}
    - {requirement: EV-15, title: "four identities stay apart", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: snapshot, record, artifact and actor identities take different forms", reason: "Snapshot, record and principal identities take different forms"}
    - {requirement: EV-16, title: "a stranger can check every record", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "parity: record checks", reason: "Same as AI-16"}
    - {requirement: EV-17, title: "the record classification meets the evidence floor", checked: construction.composition, refuses_when: classification_misses_the_evidence_floor, evidence: observational}
    - {requirement: EV-18, title: "the record classification meets the evidence floor", checked: construction.composition, refuses_when: classification_misses_the_evidence_floor, evidence: observational}
    - {requirement: EV-19, title: "the record classification meets the evidence floor", checked: construction.composition, refuses_when: classification_misses_the_evidence_floor, evidence: observational}
    - {requirement: EV-20, title: "an evidence obligation states its claim, its verifier and what settles it", checked: construction.structure, evidence: structural, gap: by_construction, proof: "parity: a required field left out", reason: "The definition of the evidence obligation requires each of them. No release holds one yet (R35)"}
    - {requirement: EV-21, title: "what a verifier sees tells apart the cases its claim needs", checked: construction.composition, refuses_when: claim_can_be_settled, evidence: observational, reason: "Construction refuses an obligation that needs an observation it does not list, or a field no record holds. No release holds an obligation yet. Its records wait until RI-2 is public (R35)"}
    - {requirement: EV-22, title: "a protected value reaches a party only through a stated disclosure", checked: construction.composition, refuses_when: disclosed_by_rule, evidence: observational, reason: "Construction follows each protected field to every party a step shows it to, and each outcome that reveals a value in use. Following a value into logs, queues and kept answers comes later (R4)"}
    - {requirement: EV-23, title: "changing only a protected input changes nothing a verifier sees", checked: construction.composition, evidence: structural, gap: pending, reason: "Each protected field carries its mark, and construction holds every workflow to the stated disclosures (R4). Comparing two histories that differ only in a protected value comes with the mechanism"}
    - {requirement: EV-24, title: "a review counts only from a role that policy names, and never from the author", checked: construction.admission, evidence: structural, gap: pending, reason: "No binding of RI-2 rests on a review yet. RI-2 records no reviewer and ends no review when a declaration changes"}
  conditions:
    - condition: classification_misses_the_evidence_floor
      over: closure
      kind: evidence_content_rule
      let:
        - name: floors
          value: 'artifacts("platform_constitution").filter(c, "determination_record" in keys(get(c, "declaration.defines"))).map(c, c.declaration.defines.determination_record.fields)'
        - name: obs
          value: 'size(floors) > 0 ? keys(floors[0].observational.fields) : []'
        - name: names
          value: 'size(floors) > 0 ? distinct(keys(floors[0].determinative.fields) + obs) : []'
        - name: have
          value: 'x.declaration.fields.map(e, e.field)'
        - name: misses
          value: 'names.map(n, !(n in have) ? n + " left out" : (!(n in obs) && lookup(x.declaration.fields, "field", n, "class") != "determinative") ? n + " must stay determinative" : (get(floors[0], (n in obs ? "observational" : "determinative") + ".fields." + n + ".required") == true && lookup(x.declaration.fields, "field", n, "in") != "every_record") ? n + " belongs in every record" : "").filter(s, s != "") + distinct(have).filter(n, !(n in names)).map(n, n + " is not in the record")'
      when: 'size(floors) > 0'
      check: 'size(misses) == 0'
      at: declaration.fields
      says: 'join(misses, "; ")'
```
