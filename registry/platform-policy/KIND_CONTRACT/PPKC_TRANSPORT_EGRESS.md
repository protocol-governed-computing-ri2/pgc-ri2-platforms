# PPKC_TRANSPORT_EGRESS — Kind contract: transport egress

identity: `platform::PPKC_TRANSPORT_EGRESS`

This contract sets the full rules for every `transport_egress` artifact: how a result leaves the domain through the interaction boundary: the result class of each outcome, and what each outcome carries. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Governed Interaction Boundary (`5a`) §7 and §9 |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `operation_identity` | Yes | The public name it answers for (B-6) |
| `result_classes` | Yes | Each outcome, its result class, and for an outcome that carries one, the sentence a person sees (`says`) (B-6) |
| `normalization` | Yes | How each output becomes what the caller receives (P-3) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**N1: an egress carries its workflow's name.** The workflow `DBWF_<NAME>` names its egress `DBTE_<NAME>`, and the workflow contract refuses a name that does not mirror it.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_TRANSPORT_EGRESS
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: transport_egress
  identity_rules:
    namespace: domain
    pattern: DBTE_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    operation_identity: {position: 1, required: true, holds: word}
    result_classes:
      position: 2
      required: true
      holds: list
      min_items: 1
      of: mapping
      fields:
        outcome: {position: 1, required: true, holds: word}
        result_class: {position: 2, required: true, holds: one_of, values: [accepted, refused, invalid, unavailable]}
        says: {position: 3, required: false, holds: text}
        adds:
          position: 4
          required: false
          holds: mapping
          fields:
            when: {position: 1, required: true, holds: text}
            words: {position: 2, required: true, holds: text}
    normalization:
      position: 3
      required: true
      holds: list
      of: mapping
      fields:
        output: {position: 1, required: true, holds: word}
        to: {position: 2, required: true, holds: text}
    provenance:
      position: 4
      required: true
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
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
