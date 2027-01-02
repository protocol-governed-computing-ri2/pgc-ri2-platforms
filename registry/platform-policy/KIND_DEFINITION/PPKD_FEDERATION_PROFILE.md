# PPKD_FEDERATION_PROFILE — Kind definition: federation profile

identity: `platform::PPKD_FEDERATION_PROFILE`

This definition sets the full rules for every federation profile. A federation profile says
what a federation is, who stewards it, and which platform's policy judges its manifest. The machine
generates each profile from a federation's ledger, and nobody edits it. Construction checks every
such artifact against this definition, and refuses anything it does not allow.

| | |
|---|---|
| **Restates** | Domain Profiles (`6c`) |

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The ledger
question that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `federation` | Yes | The federation's name, as a word (F-1) |
| `purpose` | Yes | One sentence: what the federation composes, and why (F-1) |
| `steward` | Yes | The role that proposes each manifest version, such as `system_architect` (F-1) |
| `platform` | Yes | The platform profile whose policy judges the manifest. A reference to a `platform_profile` (F-1) |
| `provenance` | Yes | The ledger and the confirmed answers it came from, each by question and digest. A trace field |

## Rules within the declaration

**A federation profile is normative.** It names what governs the federation's manifest. It holds no
rule about any member.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_FEDERATION_PROFILE
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [stakeholder]
declaration:
  defines:
    - {kind: federation_profile, namespace: federation, pattern: FPNP_<NAME>, governance_assertion: required, after_genesis_governed_by: platform_profile}
  fields:
    federation: {position: 1, required: true, holds: word}
    purpose: {position: 2, required: true, holds: text}
    steward: {position: 3, required: true, holds: word}
    platform: {position: 4, required: true, holds: reference, to_kind: platform_profile, reached_by: any}
    provenance:
      position: 5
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
