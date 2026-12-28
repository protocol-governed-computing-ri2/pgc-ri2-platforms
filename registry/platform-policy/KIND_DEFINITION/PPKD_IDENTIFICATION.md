# PPKD_IDENTIFICATION — Kind definition: identification

identity: `platform::PPKD_IDENTIFICATION`

This definition sets the full rules for every identification, on the platform road and on the domain
road. An identification says how the platform establishes who a reader or an actor is, and which facts
the method proves. Construction checks every such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Defines** | `platform_identification`, code `PEID`, and `domain_identification`, code `DEID` |
| **Restates** | Governed Interaction Boundary (`5a`) and Domain Profiles (`6c`) |

## Identity

**A platform identification's identity takes the form `platform::PEID_<NAME>`, and a domain's
`<domain>::DEID_<NAME>`.** `<NAME>` is the name of the reader or the actor it identifies.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. A field with a road
belongs to that road alone.

| Field | Required | Road | What it holds |
|---|---|---|---|
| `identifies` | Yes | Both | Whom it identifies: a reader on the platform road, an actor on the domain road |
| `method` | Yes | Both | How: a declared name, a verified credential, or a sign-in through another member |
| `credential` | No | Both | For a verified credential, which one: a link mailed to an address, a member's key, or the operator token |
| `signs_in_through` | No | Domain | The service contract of the member that signs the actor in |
| `proves` | Yes | Both | The facts the method proves. A declared name proves none |
| `lasts` | Yes | Both | How long one identification lasts, and what ends it |
| `trusts` | Yes | Both | The trust decision: what the method takes on trust |
| `provenance` | Yes | Both | Where it came from. A trace field |

## The methods, and the facts they prove

| Method | May prove |
|---|---|
| `declared_name` | Nothing. The caller states a name |
| `verified_credential`, a `mailed_link` | The caller controls the address |
| `verified_credential`, a `member_key` or the `operator_token` | The caller holds the key |
| `sign_in_through_member` | What the other member proved, and never more |

**No order ranks the methods.** A mailed link proves control of an address, and one person may have two.
So a person with two addresses is two principals. No credential here proves one principal per person, so
construction refuses a grant that needs that fact.

**The boundary lists the methods its platform supports,** each with the facts it proves. Construction
refuses an identification by any other method, or one that claims a fact its method does not prove.

**An identification never permits a start.** It says who asks. Only a grant permits.

## Rules within the declaration

**Each actor has one identification,** and each reader at most one. The platform cannot identify a reader
that has none, so that reader never reads.

**A sign-in names the contract it uses,** and no other method names one.

**A verified credential names which credential,** and no other method names one.

**A declared name proves nothing,** and every other method proves at least one fact.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_IDENTIFICATION
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: platform_identification, namespace: platform, pattern: PEID_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
    - {kind: domain_identification, namespace: domain, pattern: DEID_<NAME>, governance_assertion: required, after_genesis_governed_by: domain_profile}
  fields:
    identifies:
      position: 1
      required: true
      holds: either
      options:
        - {roads: [platform], holds: reference, to_kind: reader, reached_by: at_most_one}
        - {roads: [domain], holds: reference, to_kind: actor, reached_by: exactly_one}
    method: {position: 2, required: true, holds: one_of, values: [declared_name, verified_credential, sign_in_through_member]}
    credential: {position: 3, required: false, holds: one_of, values: [mailed_link, member_key, operator_token]}
    signs_in_through: {position: 4, roads: [domain], required: false, holds: reference, to_kind: service_contract, reached_by: any, crosses: true}
    proves: {position: 5, required: true, holds: list, of: one_of, values: [controls_the_address, holds_the_key, one_principal_per_person]}
    lasts: {position: 6, required: true, holds: text}
    trusts: {position: 7, required: true, holds: trust_decision}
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
    - condition: declaration_value_misfits_contract
      over: block
      check: '(get(x, "declaration.method") == "sign_in_through_member") == (get(x, "declaration.signs_in_through") != null)'
      at: declaration.signs_in_through
      says: '"sign_in_names_its_contract: " + x.envelope.identity + " signs in through a member and then names its service contract, or it uses another method and names none"'
    - condition: declaration_value_misfits_contract
      over: block
      check: '(get(x, "declaration.method") == "verified_credential") == (get(x, "declaration.credential") != null)'
      at: declaration.credential
      says: '"a_credential_has_a_name: " + x.envelope.identity + " verifies a credential and then names it, or it uses another method and names none"'
    - condition: declaration_value_misfits_contract
      over: block
      check: '(get(x, "declaration.method") == "declared_name") == (size(as_list(get(x, "declaration.proves"))) == 0)'
      at: declaration.proves
      says: '"a_declared_name_proves_nothing: " + x.envelope.identity + " takes a declared name and then proves no fact, or it uses another method and names each fact it proves"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
