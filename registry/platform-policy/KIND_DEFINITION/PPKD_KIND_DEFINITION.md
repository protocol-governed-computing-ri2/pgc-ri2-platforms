# PPKD_KIND_DEFINITION — Kind definition: kind definition

identity: `platform::PPKD_KIND_DEFINITION`

A kind definition tells construction what an artifact of one kind may hold. This definition sets the
rules every kind definition follows, including this one. It also holds the language they share: the
value types, the seven categories, what each track admits, and the shape of a trust decision.
Construction checks this definition against itself, and refuses it if it breaks its own rules.

| | |
|---|---|
| **Restates** | Machine Block §9 to §12 (`2c`), Kind Vocabulary §3 and §5.1 (`2d`), and Governance Semantic Ontology §3 and §4 (`2b`) |
| **Level** | 3. Every other kind definition is an instance of this one |

## Identity

**Each kind definition's identity takes the form `platform::PPKD_<NAME>`.** `<NAME>` is the name in
capitals of the concept it defines, such as `ATOMIC_WORKFLOW`.

## Governance

**At genesis, a kind definition may write `governed_by: genesis`.** After genesis, every new
definition names the kind vocabulary in `governed_by`.

## One concept, one definition

**A definition serves each kind of its concept.** The platform and each domain have an authority. The
kinds `platform_authority` and `domain_authority` keep their own codes, and share one definition.
`defines` lists both, each with its namespace, its identity pattern and what governs it.

**A field with `roads` belongs to those roads alone.** Construction treats it as undefined on every
other road. An option of an `either` may name `roads` too, so one field can hold a different value on
each road.

## The declaration

A definition's declaration holds exactly these fields. Construction refuses any other field.

| Field | Required | What it holds |
|---|---|---|
| `defines` | Yes | Each kind it defines. An authored or derived kind names its namespace, its identity pattern, whether its artifacts must name what governs them, and what they name after genesis |
| `fields` | Yes | Every field the kind's declaration may hold, each with its definition |
| `closed` | Yes | Always `true`. A declaration holds only the fields listed |
| `trace_fields` | Yes | The fields that point at things outside the snapshot, such as a seed. Construction records them and never resolves them. The list may be empty |
| `semantic_constraints` | No | Named rules that need more than the field definitions |
| `produced` | No | For a kind that runs produce: what produces it, and where its fields come from |
| `changes` | Yes | Which changes change the meaning, and which keep it |
| `projection` | Yes | The kind's own projection, or `none` |
| `conditions` | No | The rules of the kind, in the condition language |
| `field_language` | No | Each value type, with what it needs beside `holds`. Only this definition declares it |
| `categories` | No | What each of the seven categories may refer to, whether it carries authority and how it runs. Only this definition declares them |
| `tracks` | No | The categories each track admits. Only this definition declares them |
| `trust_decision` | No | The one shape of a trust decision. Only this definition declares it |
| `fragments` | No | Each fragment an artifact of the kind holds, by its code: whether it is required or optional, and the field that names what stands in it |

## How a field is defined

Each entry under `fields` names one field and says what it may hold. Every definition has
`required` and `holds`. A definition inside the `fields` of a kind or of a mapping also has
`position`. Some kinds of value need one more entry:

| `holds` | Means | Also needs |
|---|---|---|
| `word` | One word or phrase, joined by underscores | — |
| `text` | A short phrase on one line, which may hold spaces. Only people read it | — |
| `number` | A whole number | — |
| `yes_no` | `true` or `false` | — |
| `identity` | An artifact's own identity, in the form `<namespace>::<IDENTITY>` | — |
| `kind` | The full name of a kind the vocabulary lists | — |
| `requirement_id` | A requirement of the standard, such as `ID-14`, or a rule of the model, such as `one_owner_per_transition` | — |
| `reference` | The identity of an admitted artifact | `to_kind` and `reached_by`, as below |
| `fragment` | The address of a fragment of an admitted artifact: the artifact's identity, `#`, the fragment's code, `/` and its name, such as `web_shop::DBWF_PAY_ORDER#EV/order_paid` | `to_kind`, the kind of that artifact, and `fragment`, the code |
| `digest` | A SHA-256 digest of some bytes, written as 64 lowercase hex characters | — |
| `either` | A value that matches exactly one of several definitions | `options`: those definitions |
| `kind_declaration` | A declaration, as the artifact's own kind definition defines it | — |
| `one_of` | One value from a fixed list | `values`: the list |
| `fixed` | Exactly one allowed value | `value`: that value |
| `list` | A list of values | `of`: what each item holds, plus whatever that kind of value needs, such as `fields` for a mapping. Optional `min_items` |
| `mapping` | Named fields of its own | `fields`: their definitions, written the same way |
| `field_definitions` | A set of field definitions like this one | — |
| `trust_decision` | What the artifact relies on that nobody has proved, in the shape below | — |

**Construction refuses a definition that leaves out what its value type needs.**

Every mapping is closed too. A field nested inside a mapping must appear in that mapping's `fields`.

Three optional entries add a check to a definition:

- **`unique`** goes on a list of mappings and names one of their fields. Construction refuses the
  list when two items hold the same value in that field.
- **`listed_in`** names another field of the same declaration, by its path from the declaration's
  top. Construction refuses a value that field does not hold. When that field is a mapping, the
  value must be one of its field names. On a list, the check applies to each item.
- **`positioned`** goes on a `field_definitions` definition. It says that the definitions it holds,
  and every definition in a `fields` mapping nested inside them, carry positions (law O1). This
  definition puts it on `fields`, so every kind definition numbers its fields.

**Each field has a position among its siblings (law O1).** Every definition inside a `fields`
mapping of a kind definition holds `position`: a whole number from 1 to the number of fields there,
each number once. A writer lays the fields out in that order. Sealing sorts a mapping's keys, so a
position is the only order that survives sealing. Construction refuses a position that is missing,
repeated, or out of that range, at every level.

## Relations

**A reference field is a relation.** The artifact that holds the field owns the relation. The field's
name says its role. The definition says the rest:

| Entry | Says |
|---|---|
| `to_kind` | The kind it points at, a list of kinds it may point at, or `any` |
| `required`, `list` and `min_items` | How many targets one source takes |
| `reached_by` | How many sources may reach one target: `any`, `at_most_one`, `exactly_one` or `one_or_more` |
| `crosses` | `true` when another member may hold the target. The federation's manifest then resolves it. A `fragment` may say so too |

**Construction counts the sources of each target,** and refuses a composition that breaks a count, under
`relation_count_wrong`. It works out the inverse, and nobody writes it down.

**A count waits for its source's part.** Policy seals first, then behavior, then binding. Construction
asks what realizes a transform when the binding part arrives.

## Fragments

**A fragment is a part of one artifact, under a reserved code.** What serves one artifact alone stands in a fragment
of it, and has no life of its own. The code is two capital letters. It names the field that holds the fragment, and it
stands in the address of everything inside. `fragments` gives each code a row:

| Entry | Says |
|---|---|
| `fragment` | The code, which is a field of the definition |
| `count` | `exactly_one` when every artifact holds the fragment, and `at_most_one` when it is optional |
| `named_by` | The field that names what stands in the fragment, such as `path` for a start path. A fragment with nothing to name in it has none, and its code alone is then its address |
| `for_each` | The fragment whose entries this one's stand beside, under the same names. The count then holds for each of those entries: a workflow holds exactly one grant for each start path, and at most one guard for each step |

**Construction counts the fragments, and what stands beside what (law O2),** as it counts the sources of a relation. It
refuses a wrong count under `relation_count_wrong`: a start path without its grant, a grant without its start path, or
a guard of no step.

**The table and the fields say the same.** The field of a fragment is required when the count is `exactly_one`. A
fragment that can hold several entries is a list of one or more, unique by the name of its entries. The third
condition below checks this.

**An address states its code.** So a start path, its grant and an event may share a name. When others name a part of
an artifact, as they name a workflow's event, they use its address. Construction resolves the address to the
artifact, the fragment and the name, and refuses one that leads to nothing. A reader can say in which parts two
releases of one artifact differ, and a changed grant never hides behind a changed step.

The field definitions name every relation, so a definition keeps no separate list that could disagree
with them.

## Categories and tracks

**Each kind belongs to exactly one of seven categories** (`2b` §3). The category says what the kind's
artifacts are. The table says what they may refer to, whether they carry authority, and how they
stand toward execution. The seventh, binding, ties a name to a real thing (`GO-13`).

| Category | What it is | May refer to | Carries authority | At run time |
|---|---|---|---|---|
| Definitional | What things are | Definitional | No | Never runs |
| Normative | What must hold, and who may decide | Definitional, normative, contractual, participatory | Yes, the only category that does | Never runs |
| Contractual | What is exposed | Definitional, normative, contractual | No | Never runs alone |
| Operational | What the platform does | Definitional, normative, contractual, operational, participatory | No | Runs |
| Participatory | Who acts | Definitional, normative | No | Takes part through an operational element |
| Binding | What connects a name to a real thing | Definitional, normative, contractual, operational, participatory | No. A grant confers permission to start, within policy | Gives meaning to what runs |
| Evidential | What occurred | Definitional, operational, participatory, evidential | No | Produced by a run |

**A rule names what it constrains, and never an implementation.** So a normative artifact may name an
interface or a participant, and changing a component never changes what a rule covers.

**Each track admits certain categories.** Policy admits definitional and normative kinds. Behavior
admits contractual, operational and participatory kinds. Binding admits binding kinds. Construction
refuses a vocabulary that places a kind on another track, under `category_outside_its_track`.

## A trust decision

**Every chain of reasons ends in something nobody proves, and a trust decision says where.** It names
what it covers, what its maker looked at, and when to look again. The envelope says who decided and
under which authority: the artifact's `accepted_by` and its `authority`.

## Rules that span artifacts

Construction checks six rules that reach beyond one field:

1. **The vocabulary lists each kind.** The field definition of `defines` checks it.
2. **Both ends agree.** The vocabulary's registry names this definition for each kind it defines, and
   this definition names each of those kinds. `platform::PPCN_GOVERNANCE_STANDARD#GS-2` checks it.
3. **The governance answers match.** Each `governance_assertion` equals the vocabulary's answer for
   that kind. `platform::PPCN_GOVERNANCE_STANDARD#GS-2` checks it.
4. **Trace fields exist.** Each name in `trace_fields` is a field in `fields`.
5. **Only this definition holds the language.** The first condition below checks it.
6. **The count of each fragment matches its field.** The third condition below checks it.

**A kind that runs produce says so.** Its definition holds `produced`, and gives no namespace, no
pattern and no governance answer, because nobody authors an instance. The second condition checks it.

A kind without an accepted definition admits nothing. Construction never treats a missing definition
as permission (`2d` §3).

## Changes

**A change to any rule changes the definition's meaning.** The definition keeps its identity, and the
change arrives in a new snapshot. Construction then checks every artifact of the kind again.
Rewording the prose changes no meaning.

## Machine block

```yaml
envelope:
  identity: platform::PPKD_KIND_DEFINITION
  kind: kind_definition
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  defines:
    - {kind: kind_definition, namespace: platform, pattern: PPKD_<NAME>, governance_assertion: genesis_may_omit, after_genesis_governed_by: kind_vocabulary}
  fields:
    defines:
      position: 1
      required: true
      holds: list
      min_items: 1
      unique: kind
      of: mapping
      fields:
        kind: {position: 1, required: true, holds: kind}
        namespace: {position: 2, required: false, holds: one_of, values: [platform, domain, federation]}
        pattern: {position: 3, required: false, holds: word}
        governance_assertion: {position: 4, required: false, holds: one_of, values: [genesis_may_omit, required]}
        after_genesis_governed_by: {position: 5, required: false, holds: word}
    fields:
      position: 2
      required: true
      holds: field_definitions
      positioned: true
    closed:
      position: 3
      required: true
      holds: fixed
      value: true
    trace_fields:
      position: 4
      required: true
      holds: list
      of: word
      listed_in: fields
    semantic_constraints:
      position: 5
      required: false
      holds: list
      of: word
    produced:
      position: 6
      required: false
      holds: mapping
      fields:
        by: {position: 1, required: true, holds: list, min_items: 1, of: one_of, values: [state_operation, run, construction, acceptance, component_check, inspector, platform]}
        fields_from: {position: 2, required: true, holds: one_of, values: [record_type, atomic_workflow, evidence_content_rule, delivery_log]}
    changes:
      position: 7
      required: true
      holds: mapping
      fields:
        meaning_changes_when: {position: 1, required: true, holds: list, of: word}
        meaning_kept_when: {position: 2, required: true, holds: list, of: word}
    projection:
      position: 8
      required: true
      holds: word
    field_language:
      position: 9
      required: false
      holds: list
      min_items: 1
      unique: holds
      of: mapping
      fields:
        holds: {position: 1, required: true, holds: word}
        needs: {position: 2, required: true, holds: list, of: word}
    categories:
      position: 10
      required: false
      holds: list
      min_items: 7
      unique: category
      of: mapping
      fields:
        category: {position: 1, required: true, holds: one_of, values: [definitional, normative, contractual, operational, participatory, binding, evidential]}
        may_reference: {position: 2, required: true, holds: list, of: one_of, values: [definitional, normative, contractual, operational, participatory, binding, evidential]}
        grants_authority: {position: 3, required: true, holds: one_of, values: [grants_authority, no_authority]}
        runs: {position: 4, required: true, holds: one_of, values: [not_executable, not_independently_executable, executable, through_an_operational_element, gives_meaning_to_what_runs, produced_by_execution]}
    tracks:
      position: 11
      required: false
      holds: list
      min_items: 3
      unique: track
      of: mapping
      fields:
        track: {position: 1, required: true, holds: one_of, values: [policy, behavior, binding]}
        admits: {position: 2, required: true, holds: list, min_items: 1, of: one_of, values: [definitional, normative, contractual, operational, participatory, binding, evidential]}
    trust_decision:
      position: 12
      required: false
      holds: field_definitions
    conditions:
      position: 13
      required: false
      holds: list
      min_items: 1
      of: mapping
      fields:
        condition: {position: 1, required: true, holds: word}
        over: {position: 2, required: true, holds: one_of, values: [block]}
        let:
          position: 3
          required: false
          holds: list
          min_items: 1
          of: mapping
          fields:
            name: {position: 1, required: true, holds: word}
            value: {position: 2, required: true, holds: text}
        when: {position: 4, required: false, holds: text}
        each: {position: 5, required: false, holds: text}
        check: {position: 6, required: true, holds: text}
        blame: {position: 7, required: false, holds: text}
        at: {position: 8, required: true, holds: word}
        says: {position: 9, required: true, holds: text}
    fragments:
      position: 14
      required: false
      holds: list
      min_items: 1
      unique: fragment
      of: mapping
      fields:
        fragment: {position: 1, required: true, holds: word, listed_in: fields}
        named_by: {position: 2, required: false, holds: word}
        count: {position: 3, required: true, holds: one_of, values: [exactly_one, at_most_one]}
        for_each: {position: 4, required: false, holds: word}
  field_language:
    - {holds: word, needs: []}
    - {holds: text, needs: []}
    - {holds: number, needs: []}
    - {holds: yes_no, needs: []}
    - {holds: identity, needs: []}
    - {holds: kind, needs: []}
    - {holds: requirement_id, needs: []}
    - {holds: reference, needs: [to_kind, reached_by]}
    - {holds: fragment, needs: [to_kind, fragment]}
    - {holds: digest, needs: []}
    - {holds: either, needs: [options]}
    - {holds: kind_declaration, needs: []}
    - {holds: one_of, needs: [values]}
    - {holds: fixed, needs: [value]}
    - {holds: list, needs: [of]}
    - {holds: mapping, needs: [fields]}
    - {holds: field_definitions, needs: []}
    - {holds: trust_decision, needs: []}
  categories:
    - {category: definitional, may_reference: [definitional], grants_authority: no_authority, runs: not_executable}
    - {category: normative, may_reference: [definitional, normative, contractual, participatory], grants_authority: grants_authority, runs: not_executable}
    - {category: contractual, may_reference: [definitional, normative, contractual], grants_authority: no_authority, runs: not_independently_executable}
    - {category: operational, may_reference: [definitional, normative, contractual, operational, participatory], grants_authority: no_authority, runs: executable}
    - {category: participatory, may_reference: [definitional, normative], grants_authority: no_authority, runs: through_an_operational_element}
    - {category: binding, may_reference: [definitional, normative, contractual, operational, participatory], grants_authority: no_authority, runs: gives_meaning_to_what_runs}
    - {category: evidential, may_reference: [definitional, operational, participatory, evidential], grants_authority: no_authority, runs: produced_by_execution}
  tracks:
    - {track: policy, admits: [definitional, normative]}
    - {track: behavior, admits: [contractual, operational, participatory]}
    - {track: binding, admits: [binding]}
  trust_decision:
    covers: {position: 1, required: true, holds: text}
    looked_at: {position: 2, required: true, holds: text}
    look_again: {position: 3, required: true, holds: text}
  closed: true
  trace_fields: []
  conditions:
    - condition: declaration_value_misfits_contract
      over: block
      check: '["field_language", "categories", "tracks", "trust_decision"].all(k, (get(x, "declaration." + k) != null) == ("kind_definition" in as_list(get(x, "declaration.defines")).map(d, d.kind)))'
      at: declaration
      says: '"language_in_one_place: " + x.envelope.identity + " holds part of the definition language, or lacks part of it, and only the definition of kind definitions holds the whole of it"'
    - condition: declaration_value_misfits_contract
      over: block
      each: 'as_list(get(x, "declaration.defines"))'
      check: '(lookup(vocab.vocabulary, "kind", it.kind, "level") == 0) == (get(x, "declaration.produced") != null) && ["namespace", "pattern", "governance_assertion"].all(k, (get(it, k) == null) == (get(x, "declaration.produced") != null))'
      at: declaration.defines
      says: '"produced_or_authored: " + it.kind + " is produced by runs, and then its definition says what produces it, or people author it, and then the definition gives its namespace, its pattern and its governance answer"'
    - condition: declaration_value_misfits_contract
      over: block
      let:
        - name: table
          value: 'as_list(get(x, "declaration.fragments"))'
      each: 'table.map(f, {"code": string(get(f, "fragment")), "name": get(f, "named_by"), "count": get(f, "count"), "beside": get(f, "for_each"), "field": get(x, "declaration.fields." + string(get(f, "fragment")))})'
      check: 'matches(it.code, "^[A-Z][A-Z]$") && (get(it.field, "required") == true) == (it.count == "exactly_one") && (get(it.field, "holds") == "list" ? get(it.field, "min_items") == 1 && it.name != null && get(it.field, "unique") == it.name : get(it.field, "holds") == "mapping" && it.beside == null) && (it.name == null || get(it.field, "fields." + it.name) != null) && (it.beside == null || table.exists(f, get(f, "fragment") == it.beside && get(f, "for_each") == null && get(x, "declaration.fields." + it.beside + ".holds") == "list"))'
      at: declaration.fragments
      says: '"counts_match_fields: " + x.envelope.identity + " counts " + string(it.count) + " " + it.code + (it.beside == null ? "" : " for each entry of " + it.beside) + ", and its fields hold " + it.code + " in another way"'
  changes:
    meaning_changes_when: [any_declaration_field]
    meaning_kept_when: [prose]
  projection: none
```
