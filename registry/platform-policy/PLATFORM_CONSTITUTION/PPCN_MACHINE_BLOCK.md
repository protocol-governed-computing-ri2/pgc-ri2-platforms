# PPCN_MACHINE_BLOCK — Constitution: the machine block

identity: `platform::PPCN_MACHINE_BLOCK`

This constitution sets the rules for the one part of an artifact the platform reads. People read the
prose. The platform reads only the machine block. Every fact the platform uses comes from that
block, so the block must be complete, clear and closed.

| | |
|---|---|
| **Restates** | Machine Block (`2c`) |
| **Obligations** | MB-1 to MB-19, every requirement of `2c` |

## What it holds

**Each artifact has one machine block, and the platform reads only that block.** The platform ignores
the title, the prose, the tables, the file name and the folder. People can reword the prose freely,
and the platform does exactly the same thing.

**Each machine block has two parts: an envelope and a declaration.** The envelope looks the same in
every artifact. It carries the identity, the kind and the governance. The declaration
carries what this artifact says, in the shape its kind sets.

**The envelope holds a fixed list of fields.** No kind adds a field to it or gives a field a new
meaning. This constitution's `defines` field spells out the whole machine block, envelope included,
in the same field language that kind definitions use. Construction checks every block against it.

**The envelope names the kind once, and the kind vocabulary `platform::PPKV` must list it.** The
platform refuses an unlisted kind. It never works out a kind from a name, a prefix, a folder or the
shape of the declaration. The envelope writes the kind as its full name, such as
`platform_constitution`. The four-letter code that starts an identity, such as `PPCN`, is a naming
pattern, not the kind.

**The envelope carries no version.** An artifact keeps its identity when its meaning changes. The
snapshot that holds it fixes its meaning, and a change arrives in a new snapshot.

**Each field has one owner.** This constitution owns the envelope fields. Each kind owns its
declaration fields. The platform refuses a field without an owner. It never ignores the field or
passes it along.

## The shape of every machine block

```text
envelope:
  identity: <namespace>::<IDENTITY>       # written, never worked out
  kind: <canonical kind name>             # the only place the kind appears
  governance:
    authority: <identity>                 # the authority, or domain authority, that governs it
    governed_by: genesis | [<identity>, ...]
    proposed_by: <role>
    accepted_by: [<role>, ...]
    externality: <state>                  # only where an acceptance records one
    supersedes: <identity>                # only on a successor; names its predecessor
declaration:
  <fields the kind defines>
```

Only the kinds that form the platform at genesis may write `governed_by: genesis`. At genesis, no
earlier snapshot exists to govern them. Every other artifact names what governs it.

**A successor names its predecessor in `supersedes`.** Supersession is a governed relation, so it
sits in the governance part of the envelope, next to `governed_by`. Only the successor records it.
The supersession constitution, `platform::PPCN_SUPERSESSION`, holds its rules.

## Why the platform needs this

A rule governs only what the platform can see. If the platform read a heading, a file name or a
second block, someone could change a result by editing prose or moving a file, and nobody would have
accepted that change. With one closed block and an owner for every field, every result traces back
to a field someone accepted.

The identity constitution, `platform::PPCN_IDENTITY_AND_ADDRESSING`, holds the identity rules. This constitution
only places identity in the envelope.

## Conditions it defines

**This constitution states each rule below as a condition, in the condition language.**
The checker evaluates the condition, and refuses where it finds a violation.

| Condition | Refuses |
|---|---|
| `governance_assertion_missing_where_kind_requires` | A kind that needs a governance assertion writes genesis |

## Machine block

```yaml
envelope:
  identity: platform::PPCN_MACHINE_BLOCK
  kind: platform_constitution
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 2c
  applies_to: [platform_policy, platform_behavior, domain_policy, domain_behavior, federation_policy]
  defines:
    machine_block:
      required: true
      holds: mapping
      fields:
        envelope:
          position: 1
          required: true
          holds: mapping
          fields:
            identity: {position: 1, required: true, holds: identity}
            kind: {position: 2, required: true, holds: kind}
            governance:
              position: 3
              required: true
              holds: mapping
              fields:
                authority: {position: 1, required: true, holds: reference, to_kind: [platform_authority, domain_authority]}
                governed_by:
                  position: 2
                  required: true
                  holds: either
                  options:
                    - {holds: fixed, value: genesis}
                    - {holds: list, of: reference, to_kind: any, min_items: 1}
                proposed_by: {position: 3, required: true, holds: word}
                accepted_by: {position: 4, required: true, holds: list, of: word, min_items: 1}
                externality: {position: 5, required: false, holds: word}
                supersedes: {position: 6, required: false, holds: reference, to_kind: any}
        declaration:
          position: 2
          required: true
          holds: kind_declaration
  standard_revision: "v2"
  enforcement:
    - {requirement: MB-1, title: "each artifact has one machine block, and only the block counts", checked: construction.reading, refuses_when: candidate_has_no_block_or_more_than_one, evidence: observational}
    - {requirement: MB-2, title: "each artifact has one machine block, and only the block counts", checked: construction.reading, refuses_when: candidate_has_no_block_or_more_than_one, evidence: observational}
    - {requirement: MB-3, title: "identity and digests follow meaning, not form", checked: construction.normalization, evidence: structural, gap: by_construction, proof: "format: key order never changes the bytes; format: sorts keys and writes one form", reason: "Same as ID-3"}
    - {requirement: MB-4, title: "every part of a block has one owner", checked: construction.reading, refuses_when: block_part_missing_or_unlisted, evidence: observational, reason: "A block holds its envelope and its declaration, and the standard owns each. A part outside both has no owner. MB-11 refuses a declaration field its kind does not define"}
    - {requirement: MB-5, title: "the envelope holds exactly its listed fields", checked: construction.reading, refuses_when: envelope_field_missing_or_unlisted, evidence: observational}
    - {requirement: MB-6, title: "moving an artifact changes nothing about it", checked: construction.throughout, evidence: structural, gap: by_construction, proof: "construction: moved files", reason: "Same as ID-7"}
    - {requirement: MB-7, title: "a namespace names, and grants nothing", checked: construction.throughout, refuses_when: envelope_value_misfits_definition, evidence: observational, reason: "The envelope keeps identity, authority and concern each in its own field, and each field takes only values its definition allows. An authority field that names a profile is refused. A missing top-level field is MB-5"}
    - {requirement: MB-8, title: "the envelope names one listed kind", checked: construction.classification, refuses_when: kind_absent_or_unregistered, evidence: observational}
    - {requirement: MB-9, title: "the envelope names one listed kind", checked: construction.classification, refuses_when: kind_absent_or_unregistered, evidence: observational}
    - {requirement: MB-10, title: "a kind that must name its governance always does", checked: construction.classification, refuses_when: governance_assertion_missing_where_kind_requires, evidence: observational}
    - {requirement: MB-11, title: "the declaration fits its kind definition", checked: construction.declaration, refuses_when: declaration_field_not_defined_by_kind, evidence: observational, reason: "A kind's definition lists every field its declaration may hold"}
    - {requirement: MB-12, title: "every declaration field has a role and a disposition", checked: construction.declaration, evidence: structural, gap: pending, reason: "A field's definition says what construction does with it: check its type, resolve it, or only record it. It names no semantic role. No kind definition gives a field its role yet"}
    - {requirement: MB-13, title: "construction adds no meaning and no authority", checked: construction.throughout, evidence: derivational, gap: by_construction, proof: "acceptance: the sealed genesis", reason: "Sealing writes only leaves that come from admitted machine blocks"}
    - {requirement: MB-14, title: "adding a kind leaves the machine block alone", checked: construction.throughout, evidence: structural, gap: not_platform, reason: "the text binds the standard"}
    - {requirement: MB-15, title: "only artifacts carry a kind", checked: construction.declaration, refuses_when: declaration_field_not_defined_by_kind, evidence: observational, reason: "A kind field inside a declaration is refused unless its contract defines it"}
    - {requirement: MB-16, title: "every field holds a value of its declared type", checked: construction.declaration, refuses_when: declaration_value_misfits_contract, evidence: observational, reason: "The field language checks each value, and a reference names the kind it points at"}
    - {requirement: MB-17, title: "a relation takes its declared number of targets", checked: construction.composition, refuses_when: relation_count_wrong, evidence: observational, reason: "Construction counts every relation a definition limits, and its inverse where the far end must know of it"}
    - {requirement: MB-18, title: "every aggregate holds exactly its declared members", checked: construction.composition, refuses_when: relation_count_wrong, evidence: observational, reason: "The vocabulary lists each aggregate with its members and their counts. A kind definition counts the fragments of one artifact. Construction counts them all, and every relation a definition limits (O2)"}
    - {requirement: MB-19, title: "a term has one meaning within its subdomain", checked: construction.declaration, evidence: structural, gap: by_construction, proof: "regression: M6: a subdomain lists one term twice", reason: "Construction refuses a term listed twice (M6). Whether two words share a meaning is for a person to judge"}
  conditions:
    - condition: governance_assertion_missing_where_kind_requires
      over: block
      check: 'lookup(vocab.vocabulary, "kind", get(x, "envelope.kind"), "governance_assertion") != "required" || get(x, "envelope.governance.governed_by") != "genesis"'
      at: block.envelope.governance.governed_by
      says: 'string(get(x, "envelope.kind")) + " must name what governs it, and may not write genesis"'
```
