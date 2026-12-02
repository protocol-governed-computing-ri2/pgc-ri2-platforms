# PPKC_PLATFORM_ACTOR — Kind contract: platform actor

identity: `platform::PPKC_PLATFORM_ACTOR`

This contract sets the full rules for every `platform_actor` artifact: one principal that may read
the platform, and how the platform identifies it. The machine generates one for each reader class
the platform ledger chose (A-26), and nobody edits it. Construction checks every such artifact
against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `platform_actor`, code `PBAC`, lane platform behavior |
| **Restates** | Governed Inspection (`5b`) §11 and Platform Profiles (`6a`) §7, who may read |

## Identity

**Each artifact's identity takes the form `platform::PBAC_<NAME>`.** `<NAME>` is the actor's name in
capitals, such as `OPERATOR`.

## Governance

**Each artifact always names what governs it:** the platform profile that judges it. It may never
write `governed_by: genesis`, even at genesis.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `actor` | Yes | The actor's name, as a word. The profile's `read_surface.readers` names actors by this word (A-26) |
| `identified_by` | Yes | How the inspector identifies the actor: `operator_token`, `declared_name`, `verified_credential` or `not_identified` (A-24) |
| `provenance` | Yes | The seed and checklist items the actor came from. A trace field |

**`identified_by` says what a reader must show.**

| Value | The reader shows |
|---|---|
| `operator_token` | The operator token, a file only the account that owns the snapshot can read |
| `declared_name` | Its name, which the inspector takes as given |
| `verified_credential` | A credential the inspector verifies. This inspector verifies none yet, so it identifies no such reader |
| `not_identified` | Nothing. The actor stands for every caller |

## Standing

**An actor holds no standing of its own.** It says who a principal is and how the inspector knows
it. The profile gives standing: `read_surface.readers` names the actors that may read. The row
`platform::PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY#CA-13` refuses a profile whose readers name a word
that no platform actor declares.

## References

**`provenance` is a trace field.** Construction records it without resolving it. The actor refers
to nothing else. A participatory artifact never refers to a contract, and the profile names an actor
by its word, never by reference.

## Changes

**A change to any declaration field changes the artifact's meaning.** The artifact keeps its
identity, and the change arrives in a new snapshot. Rewording the prose changes no meaning.

## Projection

This kind has no projection of its own. Each artifact appears in the snapshot's kind index and
identity index.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_PLATFORM_ACTOR
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: platform_actor
  identity_rules:
    namespace: platform
    pattern: PBAC_<NAME>
    name_characters: capitals_digits_underscores
  governance_assertion: required
  after_genesis_governed_by: platform_profile
  fields:
    actor: {required: true, holds: word}
    identified_by: {required: true, holds: one_of, values: [operator_token, declared_name, verified_credential, not_identified]}
    provenance:
      required: true
      holds: mapping
      fields:
        seed: {required: true, holds: identity}
        items: {required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
