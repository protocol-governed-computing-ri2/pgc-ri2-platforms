# PPPJ_ADDRESSES_V0 — Projection contract: addresses

identity: `platform::PPPJ_ADDRESSES_V0`

The addresses projection gives every name the execution plan uses an integer address. Execution
dispatches by address, and the interaction boundary, the evidence and the debug log translate
through it (D21).

| | |
|---|---|
| **Kind** | `projection_contract`, code `PPPJ` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Projection** | `addresses` |
| **Seeded from** | Checklist item A-5 |

## What it governs

| | |
|---|---|
| **Use** | Translating between names and the integer addresses execution dispatches by |
| **Source** | The identity of each admitted artifact, and the words the execution plan uses |
| **Carries** | `address`, `name`, `range` |
| **Leaves out** | `declaration`, `prose` |

## How it is derived

1. Give each admitted identity that nothing supersedes an address from 1, in sorted order, in the
   range `identity`.
2. Give each word the execution plan uses an address from 100001, in sorted order, in the range
   `word`: an operation's public name, an outcome, an input or field name, a result class, a place
   and a condition's name.
3. List every address with its name and range, sorted by address.

The derivation reads only its source. It reads no clock, no environment and no earlier projection.
The same snapshot always gives the same addresses.

## When the derivation refuses

More than 100000 identities, which would run into the word range.

## Machine block

```yaml
envelope:
  identity: platform::PPPJ_ADDRESSES_V0
  version: 0
  kind: projection_contract
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  projection: addresses
  use: dispatch_by_integer_address
  source: identity_of_each_admitted_artifact_and_the_words_of_the_execution_plan
  carries: [address, name, range]
  omits: [declaration, prose]
  derivation:
    - address_each_identity_from_1_in_sorted_order
    - address_each_word_of_the_plan_from_100001_in_sorted_order
    - list_every_address_sorted
  refuses_when: [identities_reach_the_word_range]
  provenance:
    seed: platform::SEED_POLICY_LOCAL_UNSIGNED_V0
    items: [A-5]
```
