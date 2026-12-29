# PPKD_EVIDENCE_OBLIGATION — Kind definition: evidence obligation

identity: `platform::PPKD_EVIDENCE_OBLIGATION`

This definition sets the full rules for every evidence obligation, on the platform road and on the
domain road. An evidence obligation makes one claim, and names the observations that let a verifier
check it. Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Defines** | `platform_evidence_obligation`, code `PEEO`, and `domain_evidence_obligation`, code `DEEO` |
| **Restates** | Evidence, Attestation & Provenance (`3e`) |

## Identity

**A platform obligation's identity takes the form `platform::PEEO_<NAME>`, and a domain's
`<domain>::DEEO_<NAME>`.** `<NAME>` names the claim.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field.

| Field | Required | What it holds |
|---|---|---|
| `subject` | Yes | What the claim speaks about: an outcome, a refused start, a determination, a governed read, a role change, an act of the operator, or a condition that spans several runs. On the domain road it names the workflow. `applies` says when the obligation holds |
| `claim` | Yes | What must hold, in one sentence. It says only what its records can settle |
| `alternatives` | Yes | For each verifier, the observations that verifier needs together. Two entries for one verifier are two ways to settle the claim |
| `observations` | Yes | Each observation, as below |
| `availability` | Yes | Where the evidence is, by when, and for how long |
| `missing_proof` | Yes | Who answers when evidence is absent, late or in conflict, and what follows |
| `basis` | Yes | Why the observations settle the claim: a complete list of paths, a proof, or a review |
| `provenance` | Yes | Where it came from. A trace field |

## An observation

| Entry | What it holds |
|---|---|
| `observation` | Its name, which `alternatives` uses |
| `record` | The kind of record that holds it, one of the seven kinds that runs produce |
| `fields` | The fields of that record the verifier reads |
| `joined_by` | The identity that joins these fields with the other observations, such as `run` |
| `seen_through` | What shows it: a disclosure view, a workflow or a service contract |
| `support` | How strong it is: `worked_out_again`, `observed` or `vouched_for` |

**A claim is as strong as its weakest necessary observation.** A party's word about its own work counts as
vouched for, and so does an outside system's receipt.

**Construction checks the selectors, and a verifier checks the records.** An obligation names the kind of a
record, so construction can admit it before any run.

**Missing proof leaves a claim open, and the committed outcome stands.**

## Rules within the declaration

**An alternative names only observations the obligation lists.**

**An observation reads only fields its record can hold.** The evidence content rule lists the fields of the
evidence records, and the platform writes no other. Construction refuses an observation of such a record
that names any other field.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_EVIDENCE_OBLIGATION
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: platform_evidence_obligation, namespace: platform, pattern: PEEO_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
    - {kind: domain_evidence_obligation, namespace: domain, pattern: DEEO_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    subject:
      position: 1
      required: true
      holds: mapping
      fields:
        about: {position: 1, required: true, holds: one_of, values: [outcome, refused_start, determination, governed_read, role_change, operator_act, condition_across_runs]}
        of: {position: 2, roads: [domain], required: false, holds: reference, to_kind: atomic_workflow, reached_by: any}
        applies: {position: 3, required: true, holds: text}
    claim: {position: 2, required: true, holds: text}
    alternatives:
      position: 3
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        verifier: {position: 1, required: true, holds: one_of, values: [caller, member, person_concerned, operator_or_auditor, stranger]}
        needs: {position: 2, required: true, holds: list, min_items: 1, of: word}
    observations:
      position: 4
      required: true
      holds: list
      min_items: 1
      unique: observation
      of: mapping
      fields:
        observation: {position: 1, required: true, holds: word}
        record: {position: 2, required: true, holds: one_of, values: [record, event_occurrence, execution_record, determination_record, read_record, role_change_record, operator_record]}
        fields: {position: 3, required: true, holds: list, min_items: 1, of: word}
        joined_by: {position: 4, required: false, holds: word}
        seen_through: {position: 5, required: true, holds: reference, to_kind: [disclosure_view, atomic_workflow, service_contract], reached_by: any}
        support: {position: 6, required: true, holds: one_of, values: [worked_out_again, observed, vouched_for]}
    availability:
      position: 5
      required: true
      holds: mapping
      fields:
        where: {position: 1, required: true, holds: text}
        by_when: {position: 2, required: true, holds: text}
        how_long: {position: 3, required: true, holds: text}
    missing_proof:
      position: 6
      required: true
      holds: mapping
      fields:
        answers: {position: 1, required: true, holds: word}
        follows: {position: 2, required: true, holds: text}
    basis:
      position: 7
      required: true
      holds: either
      options:
        - holds: mapping
          fields:
            paths: {position: 1, required: true, holds: fixed, value: every_path_listed}
        - holds: mapping
          fields:
            proof: {position: 1, required: true, holds: text}
        - holds: mapping
          fields:
            review: {position: 1, required: true, holds: trust_decision}
    provenance:
      position: 8
      required: true
      holds: either
      options:
        - roads: [platform]
          holds: mapping
          fields:
            seed: {position: 1, required: true, holds: identity}
            items: {position: 2, required: true, holds: list, min_items: 1, of: word}
        - roads: [domain]
          holds: mapping
          fields:
            ledger: {position: 1, required: true, holds: identity}
            answers:
              position: 2
              required: true
              holds: list
              min_items: 1
              of: mapping
              fields:
                question: {position: 1, required: true, holds: word}
                digest: {position: 2, required: true, holds: digest}
  closed: true
  trace_fields: [provenance]
  conditions:
    - condition: claim_can_be_settled
      over: block
      each: 'flatten(as_list(get(x, "declaration.alternatives")).map(a, as_list(get(a, "needs"))))'
      check: 'as_list(get(x, "declaration.observations")).exists(o, get(o, "observation") == it)'
      at: declaration.alternatives
      says: '"needed_observation_is_listed: " + x.envelope.identity + " needs " + it + ", which is none of its observations"'
    - condition: claim_can_be_settled
      over: block
      each: 'flatten(as_list(get(x, "declaration.observations")).filter(o, get(o, "record") in ["execution_record", "determination_record", "read_record", "role_change_record"]).map(o, as_list(get(o, "fields"))))'
      check: 'artifacts("evidence_content_rule").exists(r, as_list(get(r, "declaration.fields")).exists(f, f.field == it))'
      at: declaration.observations
      says: '"observed_field_is_written: " + x.envelope.identity + " reads " + it + ", which the evidence content rule leaves out, so no evidence record holds it"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
