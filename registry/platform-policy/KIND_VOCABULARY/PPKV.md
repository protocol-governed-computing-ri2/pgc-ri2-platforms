# PPKV — Kind vocabulary

identity: `platform::PPKV`

This artifact lists every kind the platform knows. Construction refuses any kind not on the list. The
artifact has three parts. The **vocabulary** gives each kind its coordinates. The **registry** names
the definition of each kind. The **aggregates** say which declarations form a whole, and how many of
each it takes.

| | |
|---|---|
| **Restates** | Kind Vocabulary (`2d`) |
| **Level** | 2. Its entries are the kinds that every declaration belongs to |

## What it holds

**Each kind has a full name and a code.** A machine block names its kind by the full name in the
first column below. The four-letter code starts the artifact's identity, so a reader sees the kind
at a glance. Construction may check that the name and the code agree. It never reads a kind from a
code.

**A kind's name is the name of its concept.** Some concepts are declared on several roads, such as the
authority of a platform and of a domain. Each of those kinds puts its road first, as in
`platform_authority` and `domain_authority`. The two kinds share one definition.

**The list is closed.** Construction refuses any kind not on it. To add, remove or change a kind,
the platform architect accepts a change to this vocabulary, in a new snapshot.

**The vocabulary accepts no aliases.** Construction refuses a block that names its kind by a code,
an old name or a near spelling. It never corrects one.

**Each kind has six coordinates.**

| Coordinate | Question it answers | Values |
|---|---|---|
| `level` | How far is an instance from a running system? | 2, the kinds. 1, the declarations of one governed unit. 0, what runs produce |
| `road` | Who owns it? | Platform, domain or federation |
| `track` | Which role does it play on that road? | Policy, behavior or binding. A kind that runs produce has none |
| `facet` | Which part of the binding track? | Security, runtime or evidence. The other tracks have none |
| `concept` | What does it mean? | One name, on every road |
| `category` | What may it refer to, and what may it do? | One of the seven that `platform::PPKD_KIND_DEFINITION` defines |

**Each track admits certain categories.** Policy admits definitional and normative kinds, behavior
admits contractual, operational and participatory kinds, and binding admits binding kinds.
Construction refuses a kind on a track that does not admit its category.

**Each kind says whether its artifacts must name what governs them.** Platform policy kinds form the
platform at genesis, so they may write `governed_by: genesis` then, and only then. The eight state
operations may too. Every other kind names the artifacts that govern it.

## The vocabulary

| Kind | Code | Road and track | Category | What it covers |
|---|---|---|---|---|
| `platform_profile` | `PPNP` | Platform policy | Normative | What the platform guarantees, the call forms it admits, its trust root and its read policy |
| `environment_profile` | `PPEP` | Platform policy | Normative | What the platform needs from the environment it runs in, and what it takes on trust there |
| `kind_vocabulary` | `PPKV` | Platform policy | Definitional | Which kinds exist, their coordinates, and the definition of each |
| `kind_definition` | `PPKD` | Platform policy | Definitional | One kind's fields, relations, rules and changes of meaning |
| `evidence_content_rule` | `PPEC` | Platform policy | Normative | Which fields each kind of evidence record may hold, and the class of each |
| `admissibility_table` | `PPAD` | Platform policy | Normative | Which sources may supply a value in each role |
| `disclosure_view` | `PPDV` | Platform policy | Normative | What a reader of the governance sees, what the view leaves out, and how it is worked out |
| `platform_authority` | `PPAU` | Platform policy | Normative | One authority: who it is, what created it, and what it alone may decide |
| `platform_constitution` | `PPCN` | Platform policy | Normative | A group of platform rules, one row per rule |
| `outside_system` | `PPOS` | Platform policy | Definitional | A system outside the platform that holds state, and what its answers are trusted for |
| `placement` | `PBPL` | Platform behavior | Operational | Where work runs and where evidence lives |
| `scheduling` | `PBSH` | Platform behavior | Operational | When and in what order work runs |
| `storage` | `PBST` | Platform behavior | Operational | How the platform holds and stores state, and how it orders writes |
| `recovery` | `PBRC` | Platform behavior | Operational | What the platform does after a failure |
| `door` | `PBCS` | Platform behavior | Operational | An operation the platform offers to components. It is pure, or it observes or changes an outside system |
| `state_operation` | `PBSW` | Platform behavior | Operational | One of the eight operations that alone read and change records and record types |
| `external_effects` | `PBEF` | Platform behavior | Operational | How the platform makes a change to an outside system safe |
| `debug_log` | `PBDL` | Platform behavior | Operational | The log support staff read to troubleshoot a run. Never evidence |
| `read_operation` | `PBRO` | Platform behavior | Contractual | One declared question about the governance, and the shape of its answer |
| `reader` | `PBAC` | Platform behavior | Participatory | Who may read the governance |
| `evidence_store` | `PBED` | Platform behavior | Operational | Where evidence lives, what protects it, and the envelope of every event |
| `budget` | `PBBG` | Platform behavior | Operational | How the platform enforces the fuel, memory and output limits of each execution |
| `delivery` | `PBDY` | Platform behavior | Operational | How the platform delivers events and queued requests to the workflows they start |
| `change_and_versioning` | `PBCV` | Platform behavior | Operational | How the platform moves to a new snapshot |
| `boundary` | `PEIB` | Platform binding | Binding | The protocols that reach the platform, the methods by which it knows a caller, and who can reach it |
| `platform_identification` | `PEID` | Platform binding | Binding | How the platform establishes who a reader is, and which facts that proves |
| `platform_realization_binding` | `PERB` | Platform binding | Binding | Which component realizes a door, and why it is believed fit |
| `platform_evidence_obligation` | `PEEO` | Platform binding | Binding | A claim about the platform, and the observations that settle it |
| `actor` | `DBAC` | Domain behavior | Participatory | Who may call: a person, a role or a member |
| `atomic_workflow` | `DBWF` | Domain behavior | Operational | One business decision: its intent, its steps and its outcomes |
| `component_contract` | `DBCC` | Domain behavior | Contractual | One step's inputs, blocks and outcomes, and its form: a check, a transform or a side effect |
| `transform` | `DBCT` | Domain behavior | Operational | A pure computation that realizes a component contract |
| `side_effect` | `DBCS` | Domain behavior | Operational | An action outside the run that realizes a component contract |
| `event` | `DBEV` | Domain behavior | Contractual | The fact a committed run announces, and what it carries |
| `service_contract` | `DBSC` | Domain behavior | Contractual | One request a domain serves for other members, and its replies |
| `ingress` | `DBTI` | Domain behavior | Contractual | Each start path of a workflow: its trigger, how its inputs are filled, and its guard |
| `egress` | `DBTE` | Domain behavior | Contractual | What each outcome returns to the caller |
| `domain_profile` | `DPNP` | Domain policy | Normative | What a domain is, what it owns, and which federations it accepts |
| `domain_constitution` | `DPCN` | Domain policy | Normative | A domain's rules, one row per rule of its ledger |
| `domain_authority` | `DPAU` | Domain policy | Normative | A domain's own authority, when it claims one |
| `subdomain` | `DPSD` | Domain policy | Definitional | A bounded part of a domain that owns record types, and bounds a transaction |
| `record_type` | `DPRT` | Domain policy | Definitional | A kind of record a domain keeps: its fields, identity, owner and lifecycle |
| `relation_type` | `DPRL` | Domain policy | Definitional | How records of two record types connect, and what happens when one goes |
| `domain_realization_binding` | `DERB` | Domain binding | Binding | Which component realizes a transform or a side effect, its cost, and why it is believed fit |
| `grant_set` | `DEGS` | Domain binding | Binding | The grants that let one workflow start, one per start path |
| `domain_identification` | `DEID` | Domain binding | Binding | How the platform establishes who an actor is, and which facts that proves |
| `domain_evidence_obligation` | `DEEO` | Domain binding | Binding | A claim about a domain, and the observations that settle it |
| `federation_profile` | `FPNP` | Federation policy | Normative | What a federation is, who stewards it, and which platform's policy judges it |
| `manifest` | `FPMF` | Federation policy | Normative | Which domain releases a federation composes, and every crossing it permits |
| `federation_constitution` | `FPCN` | Federation policy | Normative | The duties a federation's members owe together |

**Most kinds are authored: people write and accept each artifact.** Every domain kind and every
federation kind is derived. A tool generates each one from a ledger, and nobody edits it. A rule is no
kind of its own: it is a row of its constitution.

### What runs produce

**These seven kinds sit at level 0.** Runs and checks produce them, so they have no code and no track.
Construction refuses an artifact that claims one.

| Kind | What it is | Produced by |
|---|---|---|
| `record` | One stored instance of a record type. It is business state, and it can change later | A state operation |
| `event_occurrence` | One announcement of an event, with its envelope | A committed run |
| `execution_record` | What one run did: its trigger, path, authority, components, outcome and resulting state | A run, a refused start included |
| `determination_record` | What a checker decided about one proposal, release or component | Construction, acceptance or a component check |
| `read_record` | One answer to a read operation, and who asked | The inspector |
| `role_change_record` | One assignment or revocation of a role | The platform |
| `operator_record` | One act of the operator, such as the release of a parked delivery | The platform |

## The aggregates

**Several declarations can form one whole.** Each aggregate has a root, the declaration that stands for
it, and members with their counts. Construction counts the members and refuses a whole that breaks a
count, under `relation_count_wrong`. A member with `through` joins its root by that relation. The
other members belong to the same governed unit.

| Aggregate | What it is | Members |
|---|---|---|
| Atomic workflow | One business decision with its ports and components | Ingress: one. Egress: one. Event: one. Service contract: any number. Component contract: any number. Transform: any number. Side effect: any number |
| Interaction atom | One way a trigger reaches a workflow. The receiver owns it | Ingress: one. Grant set: one. Manifest: at most one |
| Subdomain | The boundary of a local transaction | Record type: any number. Relation type: any number. Atomic workflow: one or more |
| Domain release | One approved state of a domain | Domain constitution: one. Domain authority: at most one. Subdomain: one or more. Actor: one or more. Atomic workflow: one or more. Grant set: one or more. Domain realization binding: any number. Domain identification: any number. Domain evidence obligation: any number |
| Platform release | One approved state of a platform | Environment profile: one. Kind vocabulary: one. Evidence content rule: one. Admissibility table: one. Platform authority: one or more. Platform constitution: one or more. State operation: one or more. Door: one or more. Boundary: at most one. Platform realization binding: one or more |
| Federation composition | Domains that act together, each under its own authority | Manifest: one. Federation constitution: at most one |

**A workflow's grant set, its realization bindings and the actors that call it stay outside its
membership.** Each one can change while the workflow stays as it was.

**A federation also takes two or more members.** Its manifest lists them, and the manifest's definition
sets that count.

## The registry

**Every kind in the vocabulary has a definition**, named `platform::PPKD_<CONCEPT>` after its concept
in capitals. A profile and a federation's constitution share no field with their namesakes on another
road, so each keeps a definition of its own, named after the kind.

**A kind with a pending definition admits nothing.** The kind exists, but construction refuses every
artifact of that kind until someone accepts its definition. A missing definition never counts as
permission.

## Machine block

```yaml
envelope:
  identity: platform::PPKV
  kind: kind_vocabulary
  governance:
    authority: platform::PPAU_PLATFORM
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  restates: 2d
  aliases: none
  naming_convention: identity_starts_with_code
  vocabulary:
    - {kind: platform_profile, code: PPNP, concept: profile, level: 1, road: platform, track: policy, category: normative, governance_assertion: genesis_may_omit, provenance_values: [authored]}
    - {kind: environment_profile, code: PPEP, concept: environment_profile, level: 1, road: platform, track: policy, category: normative, governance_assertion: genesis_may_omit, provenance_values: [authored]}
    - {kind: kind_vocabulary, code: PPKV, concept: kind_vocabulary, level: 2, road: platform, track: policy, category: definitional, governance_assertion: genesis_may_omit, provenance_values: [authored]}
    - {kind: kind_definition, code: PPKD, concept: kind_definition, level: 2, road: platform, track: policy, category: definitional, governance_assertion: genesis_may_omit, provenance_values: [authored]}
    - {kind: evidence_content_rule, code: PPEC, concept: evidence_content_rule, level: 1, road: platform, track: policy, category: normative, governance_assertion: genesis_may_omit, provenance_values: [authored]}
    - {kind: admissibility_table, code: PPAD, concept: admissibility_table, level: 1, road: platform, track: policy, category: normative, governance_assertion: genesis_may_omit, provenance_values: [authored]}
    - {kind: disclosure_view, code: PPDV, concept: disclosure_view, level: 1, road: platform, track: policy, category: normative, governance_assertion: genesis_may_omit, provenance_values: [authored]}
    - {kind: platform_authority, code: PPAU, concept: authority, level: 1, road: platform, track: policy, category: normative, governance_assertion: genesis_may_omit, provenance_values: [authored]}
    - {kind: platform_constitution, code: PPCN, concept: constitution, level: 1, road: platform, track: policy, category: normative, governance_assertion: genesis_may_omit, provenance_values: [authored]}
    - {kind: outside_system, code: PPOS, concept: outside_system, level: 1, road: platform, track: policy, category: definitional, governance_assertion: genesis_may_omit, provenance_values: [authored]}
    - {kind: placement, code: PBPL, concept: placement, level: 1, road: platform, track: behavior, category: operational, governance_assertion: required, provenance_values: [authored]}
    - {kind: scheduling, code: PBSH, concept: scheduling, level: 1, road: platform, track: behavior, category: operational, governance_assertion: required, provenance_values: [authored]}
    - {kind: storage, code: PBST, concept: storage, level: 1, road: platform, track: behavior, category: operational, governance_assertion: required, provenance_values: [authored]}
    - {kind: recovery, code: PBRC, concept: recovery, level: 1, road: platform, track: behavior, category: operational, governance_assertion: required, provenance_values: [authored]}
    - {kind: door, code: PBCS, concept: door, level: 1, road: platform, track: behavior, category: operational, governance_assertion: required, provenance_values: [authored]}
    - {kind: state_operation, code: PBSW, concept: state_operation, level: 1, road: platform, track: behavior, category: operational, governance_assertion: genesis_may_omit, provenance_values: [authored]}
    - {kind: external_effects, code: PBEF, concept: external_effects, level: 1, road: platform, track: behavior, category: operational, governance_assertion: required, provenance_values: [authored]}
    - {kind: debug_log, code: PBDL, concept: debug_log, level: 1, road: platform, track: behavior, category: operational, governance_assertion: required, provenance_values: [authored]}
    - {kind: read_operation, code: PBRO, concept: read_operation, level: 1, road: platform, track: behavior, category: contractual, governance_assertion: required, provenance_values: [authored]}
    - {kind: reader, code: PBAC, concept: reader, level: 1, road: platform, track: behavior, category: participatory, governance_assertion: required, provenance_values: [authored]}
    - {kind: evidence_store, code: PBED, concept: evidence_store, level: 1, road: platform, track: behavior, category: operational, governance_assertion: required, provenance_values: [authored]}
    - {kind: budget, code: PBBG, concept: budget, level: 1, road: platform, track: behavior, category: operational, governance_assertion: required, provenance_values: [authored]}
    - {kind: delivery, code: PBDY, concept: delivery, level: 1, road: platform, track: behavior, category: operational, governance_assertion: required, provenance_values: [authored]}
    - {kind: change_and_versioning, code: PBCV, concept: change_and_versioning, level: 1, road: platform, track: behavior, category: operational, governance_assertion: required, provenance_values: [authored]}
    - {kind: boundary, code: PEIB, concept: boundary, level: 1, road: platform, track: binding, facet: security, category: binding, governance_assertion: required, provenance_values: [authored]}
    - {kind: platform_identification, code: PEID, concept: identification, level: 1, road: platform, track: binding, facet: security, category: binding, governance_assertion: required, provenance_values: [authored]}
    - {kind: platform_realization_binding, code: PERB, concept: realization_binding, level: 1, road: platform, track: binding, facet: runtime, category: binding, governance_assertion: required, provenance_values: [authored]}
    - {kind: platform_evidence_obligation, code: PEEO, concept: evidence_obligation, level: 1, road: platform, track: binding, facet: evidence, category: binding, governance_assertion: required, provenance_values: [authored]}
    - {kind: actor, code: DBAC, concept: actor, level: 1, road: domain, track: behavior, category: participatory, governance_assertion: required, provenance_values: [derived]}
    - {kind: atomic_workflow, code: DBWF, concept: atomic_workflow, level: 1, road: domain, track: behavior, category: operational, governance_assertion: required, provenance_values: [derived]}
    - {kind: component_contract, code: DBCC, concept: component_contract, level: 1, road: domain, track: behavior, category: contractual, governance_assertion: required, provenance_values: [derived]}
    - {kind: transform, code: DBCT, concept: transform, level: 1, road: domain, track: behavior, category: operational, governance_assertion: required, provenance_values: [derived]}
    - {kind: side_effect, code: DBCS, concept: side_effect, level: 1, road: domain, track: behavior, category: operational, governance_assertion: required, provenance_values: [derived]}
    - {kind: event, code: DBEV, concept: event, level: 1, road: domain, track: behavior, category: contractual, governance_assertion: required, provenance_values: [derived]}
    - {kind: service_contract, code: DBSC, concept: service_contract, level: 1, road: domain, track: behavior, category: contractual, governance_assertion: required, provenance_values: [derived]}
    - {kind: ingress, code: DBTI, concept: ingress, level: 1, road: domain, track: behavior, category: contractual, governance_assertion: required, provenance_values: [derived]}
    - {kind: egress, code: DBTE, concept: egress, level: 1, road: domain, track: behavior, category: contractual, governance_assertion: required, provenance_values: [derived]}
    - {kind: domain_profile, code: DPNP, concept: profile, level: 1, road: domain, track: policy, category: normative, governance_assertion: required, provenance_values: [derived]}
    - {kind: domain_constitution, code: DPCN, concept: constitution, level: 1, road: domain, track: policy, category: normative, governance_assertion: required, provenance_values: [derived]}
    - {kind: domain_authority, code: DPAU, concept: authority, level: 1, road: domain, track: policy, category: normative, governance_assertion: required, provenance_values: [derived]}
    - {kind: subdomain, code: DPSD, concept: subdomain, level: 1, road: domain, track: policy, category: definitional, governance_assertion: required, provenance_values: [derived]}
    - {kind: record_type, code: DPRT, concept: record_type, level: 1, road: domain, track: policy, category: definitional, governance_assertion: required, provenance_values: [derived]}
    - {kind: relation_type, code: DPRL, concept: relation_type, level: 1, road: domain, track: policy, category: definitional, governance_assertion: required, provenance_values: [derived]}
    - {kind: domain_realization_binding, code: DERB, concept: realization_binding, level: 1, road: domain, track: binding, facet: runtime, category: binding, governance_assertion: required, provenance_values: [derived]}
    - {kind: grant_set, code: DEGS, concept: grant_set, level: 1, road: domain, track: binding, facet: security, category: binding, governance_assertion: required, provenance_values: [derived]}
    - {kind: domain_identification, code: DEID, concept: identification, level: 1, road: domain, track: binding, facet: security, category: binding, governance_assertion: required, provenance_values: [derived]}
    - {kind: domain_evidence_obligation, code: DEEO, concept: evidence_obligation, level: 1, road: domain, track: binding, facet: evidence, category: binding, governance_assertion: required, provenance_values: [derived]}
    - {kind: federation_profile, code: FPNP, concept: profile, level: 1, road: federation, track: policy, category: normative, governance_assertion: required, provenance_values: [derived]}
    - {kind: manifest, code: FPMF, concept: manifest, level: 1, road: federation, track: policy, category: normative, governance_assertion: required, provenance_values: [derived]}
    - {kind: federation_constitution, code: FPCN, concept: constitution, level: 1, road: federation, track: policy, category: normative, governance_assertion: required, provenance_values: [derived]}
    - {kind: record, concept: record, level: 0, road: domain, category: evidential, provenance_values: [produced]}
    - {kind: event_occurrence, concept: event_occurrence, level: 0, road: domain, category: evidential, provenance_values: [produced]}
    - {kind: execution_record, concept: execution_record, level: 0, road: platform, category: evidential, provenance_values: [produced]}
    - {kind: determination_record, concept: determination_record, level: 0, road: platform, category: evidential, provenance_values: [produced]}
    - {kind: read_record, concept: read_record, level: 0, road: platform, category: evidential, provenance_values: [produced]}
    - {kind: role_change_record, concept: role_change_record, level: 0, road: platform, category: evidential, provenance_values: [produced]}
    - {kind: operator_record, concept: operator_record, level: 0, road: platform, category: evidential, provenance_values: [produced]}
  registry:
    - {kind: platform_profile, definition: platform::PPKD_PLATFORM_PROFILE}
    - {kind: environment_profile, definition: platform::PPKD_ENVIRONMENT_PROFILE}
    - {kind: kind_vocabulary, definition: platform::PPKD_KIND_VOCABULARY}
    - {kind: kind_definition, definition: platform::PPKD_KIND_DEFINITION}
    - {kind: evidence_content_rule, definition: platform::PPKD_EVIDENCE_CONTENT_RULE}
    - {kind: admissibility_table, definition: platform::PPKD_ADMISSIBILITY_TABLE}
    - {kind: disclosure_view, definition: platform::PPKD_DISCLOSURE_VIEW}
    - {kind: platform_authority, definition: platform::PPKD_AUTHORITY}
    - {kind: platform_constitution, definition: platform::PPKD_CONSTITUTION}
    - {kind: outside_system, definition: platform::PPKD_OUTSIDE_SYSTEM}
    - {kind: placement, definition: platform::PPKD_PLACEMENT}
    - {kind: scheduling, definition: platform::PPKD_SCHEDULING}
    - {kind: storage, definition: platform::PPKD_STORAGE}
    - {kind: recovery, definition: platform::PPKD_RECOVERY}
    - {kind: door, definition: platform::PPKD_DOOR}
    - {kind: state_operation, definition: platform::PPKD_STATE_OPERATION}
    - {kind: external_effects, definition: platform::PPKD_EXTERNAL_EFFECTS}
    - {kind: debug_log, definition: platform::PPKD_DEBUG_LOG}
    - {kind: read_operation, definition: platform::PPKD_READ_OPERATION}
    - {kind: reader, definition: platform::PPKD_READER}
    - {kind: evidence_store, definition: platform::PPKD_EVIDENCE_STORE}
    - {kind: budget, definition: platform::PPKD_BUDGET}
    - {kind: delivery, definition: platform::PPKD_DELIVERY}
    - {kind: change_and_versioning, definition: platform::PPKD_CHANGE_AND_VERSIONING}
    - {kind: boundary, definition: platform::PPKD_BOUNDARY}
    - {kind: platform_identification, definition: platform::PPKD_IDENTIFICATION}
    - {kind: platform_realization_binding, definition: platform::PPKD_REALIZATION_BINDING}
    - {kind: platform_evidence_obligation, definition: platform::PPKD_EVIDENCE_OBLIGATION}
    - {kind: actor, definition: platform::PPKD_ACTOR}
    - {kind: atomic_workflow, definition: platform::PPKD_ATOMIC_WORKFLOW}
    - {kind: component_contract, definition: platform::PPKD_COMPONENT_CONTRACT}
    - {kind: transform, definition: platform::PPKD_TRANSFORM}
    - {kind: side_effect, definition: platform::PPKD_SIDE_EFFECT}
    - {kind: event, definition: platform::PPKD_EVENT}
    - {kind: service_contract, definition: platform::PPKD_SERVICE_CONTRACT}
    - {kind: ingress, definition: platform::PPKD_INGRESS}
    - {kind: egress, definition: platform::PPKD_EGRESS}
    - {kind: domain_profile, definition: platform::PPKD_DOMAIN_PROFILE}
    - {kind: domain_constitution, definition: platform::PPKD_CONSTITUTION}
    - {kind: domain_authority, definition: platform::PPKD_AUTHORITY}
    - {kind: subdomain, definition: platform::PPKD_SUBDOMAIN}
    - {kind: record_type, definition: platform::PPKD_RECORD_TYPE}
    - {kind: relation_type, definition: platform::PPKD_RELATION_TYPE}
    - {kind: domain_realization_binding, definition: platform::PPKD_REALIZATION_BINDING}
    - {kind: grant_set, definition: platform::PPKD_GRANT_SET}
    - {kind: domain_identification, definition: platform::PPKD_IDENTIFICATION}
    - {kind: domain_evidence_obligation, definition: platform::PPKD_EVIDENCE_OBLIGATION}
    - {kind: federation_profile, definition: platform::PPKD_FEDERATION_PROFILE}
    - {kind: manifest, definition: platform::PPKD_MANIFEST}
    - {kind: federation_constitution, definition: platform::PPKD_FEDERATION_CONSTITUTION}
    - {kind: record, definition: platform::PPKD_RECORD}
    - {kind: event_occurrence, definition: platform::PPKD_EVENT_OCCURRENCE}
    - {kind: execution_record, definition: platform::PPKD_EXECUTION_RECORD}
    - {kind: determination_record, definition: platform::PPKD_DETERMINATION_RECORD}
    - {kind: read_record, definition: platform::PPKD_READ_RECORD}
    - {kind: role_change_record, definition: platform::PPKD_ROLE_CHANGE_RECORD}
    - {kind: operator_record, definition: platform::PPKD_OPERATOR_RECORD}
  aggregates:
    - aggregate: atomic_workflow
      root: atomic_workflow
      members:
        - {kind: ingress, count: one, through: atomic_workflow.ingress}
        - {kind: egress, count: one, through: atomic_workflow.egress}
        - {kind: event, count: one, through: atomic_workflow.announces}
        - {kind: service_contract, count: any, through: ingress.paths.service.contract}
        - {kind: component_contract, count: any, through: atomic_workflow.steps.contract}
        - {kind: transform, count: any, through: transform.realizes}
        - {kind: side_effect, count: any, through: side_effect.realizes}
    - aggregate: interaction_atom
      root: ingress
      members:
        - {kind: ingress, count: one, through: ingress.paths}
        - {kind: grant_set, count: one, through: grant_set.grants}
        - {kind: manifest, count: at_most_one, through: manifest.subscriptions}
    - aggregate: subdomain
      root: subdomain
      members:
        - {kind: record_type, count: any, through: record_type.subdomain}
        - {kind: relation_type, count: any, through: relation_type.subdomain}
        - {kind: atomic_workflow, count: one_or_more, through: atomic_workflow.subdomain}
    - aggregate: domain_release
      root: domain_profile
      members:
        - {kind: domain_constitution, count: one}
        - {kind: domain_authority, count: at_most_one}
        - {kind: subdomain, count: one_or_more}
        - {kind: actor, count: one_or_more}
        - {kind: atomic_workflow, count: one_or_more}
        - {kind: grant_set, count: one_or_more}
        - {kind: domain_realization_binding, count: any}
        - {kind: domain_identification, count: any}
        - {kind: domain_evidence_obligation, count: any}
    - aggregate: platform_release
      root: platform_profile
      members:
        - {kind: environment_profile, count: one}
        - {kind: kind_vocabulary, count: one}
        - {kind: evidence_content_rule, count: one}
        - {kind: admissibility_table, count: one}
        - {kind: platform_authority, count: one_or_more}
        - {kind: platform_constitution, count: one_or_more}
        - {kind: state_operation, count: one_or_more}
        - {kind: door, count: one_or_more}
        - {kind: boundary, count: at_most_one}
        - {kind: platform_realization_binding, count: one_or_more}
    - aggregate: federation_composition
      root: federation_profile
      members:
        - {kind: manifest, count: one}
        - {kind: federation_constitution, count: at_most_one}
  pending_definition_admits: nothing
  provenance:
    seed: platform::SEED_POLICY_LOCAL_UNSIGNED
    items: [A-2]
```
