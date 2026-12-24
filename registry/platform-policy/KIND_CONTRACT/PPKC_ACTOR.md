# PPKC_ACTOR — Kind contract: actor

identity: `platform::PPKC_ACTOR`

This contract sets the full rules for every `actor` artifact: who may call one of the domain's operations, and how the platform knows them. The machine
generates each one from a domain's ledger, and nobody edits it. Construction checks every such
artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Restates** | Domain Profiles (`6c`) §5, its boundary exposure |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `actor` | Yes | The actor's name, as a word (B-4) |
| `identified_by` | Yes | `declared_name` or `verified_credential` (B-4) |
| `declared_as` | No | The exact name a caller declares, for `declared_name` (B-4) |
| `signs_in_through` | No | Another member's service contract, by identity, through which the platform signs this actor in: the actor reaches the domain only under the reference that service gives for them (B-4, D138) |
| `kind` | No | `person`, any signed-in principal acting as themselves; `role`, which a principal acts in only while they hold it; or `member`, a federation member the manifest proves (B-4). An actor without a kind is matched by its declared name alone |
| `apart_from` | No | For a `role`: the other roles of the domain that one principal never holds together with it (B-4) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Machine block

```yaml
envelope:
  identity: platform::PPKC_ACTOR
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: actor
  identity_rules:
    namespace: domain
    pattern: DBAC_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: domain_profile
  fields:
    actor: {position: 1, required: true, holds: word}
    identified_by: {position: 2, required: true, holds: one_of, values: [declared_name, verified_credential]}
    declared_as: {position: 3, required: false, holds: text}
    signs_in_through: {position: 4, required: false, holds: text}
    kind: {position: 5, required: false, holds: one_of, values: [person, role, member]}
    apart_from: {position: 6, required: false, holds: list, of: word}
    provenance:
      position: 7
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
