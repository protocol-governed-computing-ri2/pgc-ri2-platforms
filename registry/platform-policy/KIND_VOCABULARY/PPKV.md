# PPKV — Kind vocabulary

identity: `platform::PPKV`

This artifact lists every kind of artifact the platform admits. Construction refuses any kind not on
the list. The artifact has two parts. The **vocabulary** lists the kinds. The **registry** names the
contract for each kind.

| | |
|---|---|
| **Restates** | Kind Vocabulary (`2d`) |

## What it holds

**Each kind has a full name and a code.** A machine block names its kind by the full name in the
first column below. The four-letter code starts the artifact's identity, so a reader sees the kind
at a glance. Construction may check that the name and the code agree. It never reads a kind from a
code.

**The list is closed.** Construction refuses any kind not on it. To add, remove or change a kind,
the platform architect accepts a change to this vocabulary, in a new snapshot.

**The vocabulary accepts no aliases.** Construction refuses a block that names its kind by a code,
an old name or a near spelling. It never corrects one.

**Each kind belongs to one lane.** The platform and each domain have three lanes: policy, behavior
and binding. Federation policy holds what a federation composes. A binding lane ties behavior to the
components that realize it, to the protocols that reach it, and to the grants that let a caller
start it. Each
entry names its `lane`.

**Each kind says whether its artifacts must name what governs them.** Platform policy kinds form the
platform at genesis, so they may write `governed_by: genesis` then, and only then. Every other kind
names the artifacts that govern it.

## The vocabulary

| Kind | Code | Lane | Category | What it covers | Names what governs it |
|---|---|---|---|---|---|
| `platform_profile` | `PPNP` | Platform policy | Normative | What the platform guarantees, including its trust root and read policy | Not at genesis |
| `environment_profile` | `PPEP` | Platform policy | Normative | What the platform needs from the environment it runs in | Not at genesis |
| `kind_vocabulary` | `PPKV` | Platform policy | Definitional | Which kinds exist, and the contract for each | Not at genesis |
| `kind_contract` | `PPKC` | Platform policy | Definitional | The full rules for one kind's declarations | Not at genesis |
| `record_field_classification` | `PPEC` | Platform policy | Definitional | How the platform classifies each field of a record | Not at genesis |
| `admissibility_table` | `PPAD` | Platform policy | Normative | Which sources may supply a value in each role | Not at genesis |
| `projection_contract` | `PPPJ` | Platform policy | Contractual | What one projection carries, from what source, and how | Not at genesis |
| `authority` | `PPAU` | Platform policy | Normative | One authority: who it is, what created it, and what it alone may decide | Not at genesis |
| `platform_constitution` | `PPCN` | Platform policy | Normative | A group of platform rules from one part of the standard | Not at genesis |
| `placement` | `PBPL` | Platform behavior | Operational | Where work runs and where evidence lives | Yes |
| `scheduling` | `PBSC` | Platform behavior | Operational | When and in what order work runs | Yes |
| `state_and_storage` | `PBST` | Platform behavior | Operational | How the platform holds and stores state | Yes |
| `recovery` | `PBRC` | Platform behavior | Operational | What the platform does after a failure | Yes |
| `platform_capability_transform` | `PBCT` | Platform behavior | Operational | A platform computation that changes nothing | Yes |
| `platform_capability_side_effect` | `PBCS` | Platform behavior | Operational | A platform computation that changes state | Yes |
| `state_workflow` | `PBSW` | Platform behavior | Operational | One of the eight workflows that alone read and change records and record types | Yes |
| `external_effects` | `PBEF` | Platform behavior | Operational | Effects that leave the platform | Yes |
| `debug_log` | `PBDL` | Platform behavior | Operational | The log support staff read to troubleshoot a run. Never evidence | Yes |
| `read_operation` | `PBRO` | Platform behavior | Contractual | One allowed way to read state or evidence | Yes |
| `platform_actor` | `PBAC` | Platform behavior | Participatory | Who may read the platform, and how the platform identifies them | Yes |
| `platform_evidence` | `PBEV` | Platform behavior | Operational | What evidence the platform writes, and how | Yes |
| `budget` | `PBBG` | Platform behavior | Normative | The fuel, memory and output limits on each execution | Yes |
| `listener` | `PBLS` | Platform behavior | Operational | How the platform delivers a domain's events to the operations they start | Yes |
| `change_and_versioning` | `PBUP` | Platform behavior | Operational | How the platform moves to a new version | Yes |
| `platform_execution_runtime_binding` | `PERB` | Platform binding | Operational | Which component realizes a platform capability | Yes |
| `interaction_binding` | `PEIB` | Platform binding | Contractual | How the interaction boundary connects to a protocol | Yes |
| `actor` | `DBAC` | Domain behavior | Participatory | Who may act, and under what identity | Yes |
| `workflow` | `DBWF` | Domain behavior | Operational | What an actor may ask for and the input it must supply, the order of capability contracts, and where each outcome goes | Yes |
| `capability_contract` | `DBCC` | Domain behavior | Contractual | One capability's inputs, steps and outcomes | Yes |
| `domain_capability_transform` | `DBCT` | Domain behavior | Operational | A domain computation that changes nothing, called by a contract | Yes |
| `domain_capability_side_effect` | `DBCS` | Domain behavior | Operational | A domain effect on its own state or the outside world | Yes |
| `domain_event` | `DBEV` | Domain behavior | Definitional | A governed fact a workflow announces | Yes |
| `service_contract` | `DBSC` | Domain behavior | Contractual | One request a domain serves for other members, and its replies | Yes |
| `transport_ingress` | `DBTI` | Domain behavior | Contractual | How a request comes in through the interaction boundary | Yes |
| `transport_egress` | `DBTE` | Domain behavior | Contractual | How a result goes out through the interaction boundary | Yes |
| `domain_profile` | `DPNP` | Domain policy | Normative | What a domain is, what it owns, and whether it claims authority | Yes |
| `domain_constitution` | `DPCN` | Domain policy | Normative | A domain's rules, one row per rule of its ledger | Yes |
| `domain_authority` | `DPAU` | Domain policy | Normative | A domain's own authority, when it claims one | Yes |
| `subdomain` | `DPSD` | Domain policy | Definitional | A bounded part of a domain that owns record types | Yes |
| `object_type` | `DPOT` | Domain policy | Definitional | A kind of record a domain keeps: its fields, identity, owner and lifecycle | Yes |
| `link_type` | `DPLT` | Domain policy | Definitional | How records of two object types link, and what happens when one goes | Yes |
| `domain_execution_runtime_binding` | `DERB` | Domain binding | Operational | Which component realizes a domain capability, and the place on this platform that serves it | Yes |
| `domain_security_binding` | `DESB` | Domain binding | Operational | The grants that let one workflow start: each trigger, and the authority behind it | Yes |
| `federation_profile` | `FPNP` | Federation policy | Normative | What a federation is, who stewards it, and which platform's policy judges it | Yes |
| `federation_manifest` | `FPMF` | Federation policy | Normative | Which domain releases a federation composes | Yes |
| `federation_constitution` | `FPCN` | Federation policy | Normative | The duties a federation's members owe together | Yes |

## The categories

**Each kind belongs to exactly one of six semantic categories** (`2b` §3). The category says what
the kind's artifacts are. Its contract says what they may refer to, whether they can carry
authority, and how they stand toward execution. Construction reads these contracts from the
machine block below.

| Category | What it is | May refer to | Carries authority | At run time |
|---|---|---|---|---|
| Definitional | What things are | Definitional | No | Never runs |
| Normative | What must hold, and who may decide | Definitional, normative | Yes, the only category that does | Never runs |
| Contractual | What is exposed | Definitional, normative, contractual | No | Never runs alone |
| Operational | What the platform does | Definitional, normative, contractual, operational | No | Runs |
| Participatory | Who acts | Definitional, normative | No | Takes part through an operational element |
| Evidential | What occurred | Definitional, operational, participatory, evidential | No | Produced by a run |

**Most kinds are authored: people write and accept each artifact.** Every domain kind is derived.
A tool generates each one from a domain's ledger, and nobody edits it. A rule is no kind of its
own: it is a row of its constitution. Produced elements, such as projections and records, are not artifact
kinds. They carry their own provenance.

**No kind is evidential.** A run produces what occurred, as the records in the evidence folder,
and nobody authors or seals it. The evidential category states what those records may refer to.
The kinds that declare evidence, `platform_evidence` and `debug_log`, say what the platform writes,
so they are operational.

## The registry

**Every kind in the vocabulary has a contract**, named `platform::PPKC_<KIND>` after the kind's
full name in capitals. The machine block below lists each one.

**A kind with a pending contract admits nothing.** The kind exists, but construction refuses every
artifact of that kind until someone accepts its contract. A missing contract never counts as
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
    - {kind: platform_profile, code: PPNP, lane: platform_policy, governance_assertion: genesis_may_omit, category: normative, provenance_values: [authored]}
    - {kind: environment_profile, code: PPEP, lane: platform_policy, governance_assertion: genesis_may_omit, category: normative, provenance_values: [authored]}
    - {kind: kind_vocabulary, code: PPKV, lane: platform_policy, governance_assertion: genesis_may_omit, category: definitional, provenance_values: [authored]}
    - {kind: kind_contract, code: PPKC, lane: platform_policy, governance_assertion: genesis_may_omit, category: definitional, provenance_values: [authored]}
    - {kind: record_field_classification, code: PPEC, lane: platform_policy, governance_assertion: genesis_may_omit, category: definitional, provenance_values: [authored]}
    - {kind: admissibility_table, code: PPAD, lane: platform_policy, governance_assertion: genesis_may_omit, category: normative, provenance_values: [authored]}
    - {kind: projection_contract, code: PPPJ, lane: platform_policy, governance_assertion: genesis_may_omit, category: contractual, provenance_values: [authored]}
    - {kind: authority, code: PPAU, lane: platform_policy, governance_assertion: genesis_may_omit, category: normative, provenance_values: [authored]}
    - {kind: platform_constitution, code: PPCN, lane: platform_policy, governance_assertion: genesis_may_omit, category: normative, provenance_values: [authored]}
    - {kind: placement, code: PBPL, lane: platform_behavior, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: scheduling, code: PBSC, lane: platform_behavior, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: state_and_storage, code: PBST, lane: platform_behavior, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: recovery, code: PBRC, lane: platform_behavior, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: platform_capability_transform, code: PBCT, lane: platform_behavior, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: platform_capability_side_effect, code: PBCS, lane: platform_behavior, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: state_workflow, code: PBSW, lane: platform_behavior, governance_assertion: genesis_may_omit, category: operational, provenance_values: [authored]}
    - {kind: external_effects, code: PBEF, lane: platform_behavior, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: debug_log, code: PBDL, lane: platform_behavior, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: interaction_binding, code: PEIB, lane: platform_binding, governance_assertion: required, category: contractual, provenance_values: [authored]}
    - {kind: read_operation, code: PBRO, lane: platform_behavior, governance_assertion: required, category: contractual, provenance_values: [authored]}
    - {kind: platform_actor, code: PBAC, lane: platform_behavior, governance_assertion: required, category: participatory, provenance_values: [authored]}
    - {kind: platform_evidence, code: PBEV, lane: platform_behavior, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: budget, code: PBBG, lane: platform_behavior, governance_assertion: required, category: normative, provenance_values: [authored]}
    - {kind: listener, code: PBLS, lane: platform_behavior, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: change_and_versioning, code: PBUP, lane: platform_behavior, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: platform_execution_runtime_binding, code: PERB, lane: platform_binding, governance_assertion: required, category: operational, provenance_values: [authored]}
    - {kind: actor, code: DBAC, lane: domain_behavior, governance_assertion: required, category: participatory, provenance_values: [derived]}
    - {kind: workflow, code: DBWF, lane: domain_behavior, governance_assertion: required, category: operational, provenance_values: [derived]}
    - {kind: capability_contract, code: DBCC, lane: domain_behavior, governance_assertion: required, category: contractual, provenance_values: [derived]}
    - {kind: domain_capability_transform, code: DBCT, lane: domain_behavior, governance_assertion: required, category: operational, provenance_values: [derived]}
    - {kind: domain_capability_side_effect, code: DBCS, lane: domain_behavior, governance_assertion: required, category: operational, provenance_values: [derived]}
    - {kind: domain_event, code: DBEV, lane: domain_behavior, governance_assertion: required, category: definitional, provenance_values: [derived]}
    - {kind: service_contract, code: DBSC, lane: domain_behavior, governance_assertion: required, category: contractual, provenance_values: [derived]}
    - {kind: transport_ingress, code: DBTI, lane: domain_behavior, governance_assertion: required, category: contractual, provenance_values: [derived]}
    - {kind: transport_egress, code: DBTE, lane: domain_behavior, governance_assertion: required, category: contractual, provenance_values: [derived]}
    - {kind: domain_profile, code: DPNP, lane: domain_policy, governance_assertion: required, category: normative, provenance_values: [derived]}
    - {kind: domain_constitution, code: DPCN, lane: domain_policy, governance_assertion: required, category: normative, provenance_values: [derived]}
    - {kind: domain_authority, code: DPAU, lane: domain_policy, governance_assertion: required, category: normative, provenance_values: [derived]}
    - {kind: subdomain, code: DPSD, lane: domain_policy, governance_assertion: required, category: definitional, provenance_values: [derived]}
    - {kind: object_type, code: DPOT, lane: domain_policy, governance_assertion: required, category: definitional, provenance_values: [derived]}
    - {kind: link_type, code: DPLT, lane: domain_policy, governance_assertion: required, category: definitional, provenance_values: [derived]}
    - {kind: domain_execution_runtime_binding, code: DERB, lane: domain_binding, governance_assertion: required, category: operational, provenance_values: [derived]}
    - {kind: domain_security_binding, code: DESB, lane: domain_binding, governance_assertion: required, category: operational, provenance_values: [derived]}
    - {kind: federation_profile, code: FPNP, lane: federation_policy, governance_assertion: required, category: normative, provenance_values: [derived]}
    - {kind: federation_manifest, code: FPMF, lane: federation_policy, governance_assertion: required, category: normative, provenance_values: [derived]}
    - {kind: federation_constitution, code: FPCN, lane: federation_policy, governance_assertion: required, category: normative, provenance_values: [derived]}
  categories:
    - {category: definitional, may_reference: [definitional], grants_authority: no_authority, runs: not_executable}
    - {category: normative, may_reference: [definitional, normative], grants_authority: grants_authority, runs: not_executable}
    - {category: contractual, may_reference: [definitional, normative, contractual], grants_authority: no_authority, runs: not_independently_executable}
    - {category: operational, may_reference: [definitional, normative, contractual, operational], grants_authority: no_authority, runs: executable}
    - {category: participatory, may_reference: [definitional, normative], grants_authority: no_authority, runs: through_an_operational_element}
    - {category: evidential, may_reference: [definitional, operational, participatory, evidential], grants_authority: no_authority, runs: produced_by_execution}
  registry:
    - {kind: platform_profile, contract: platform::PPKC_PLATFORM_PROFILE}
    - {kind: environment_profile, contract: platform::PPKC_ENVIRONMENT_PROFILE}
    - {kind: kind_vocabulary, contract: platform::PPKC_KIND_VOCABULARY}
    - {kind: kind_contract, contract: platform::PPKC_KIND_CONTRACT}
    - {kind: record_field_classification, contract: platform::PPKC_RECORD_FIELD_CLASSIFICATION}
    - {kind: admissibility_table, contract: platform::PPKC_ADMISSIBILITY_TABLE}
    - {kind: projection_contract, contract: platform::PPKC_PROJECTION_CONTRACT}
    - {kind: authority, contract: platform::PPKC_AUTHORITY}
    - {kind: platform_constitution, contract: platform::PPKC_PLATFORM_CONSTITUTION}
    - {kind: placement, contract: platform::PPKC_PLACEMENT}
    - {kind: scheduling, contract: platform::PPKC_SCHEDULING}
    - {kind: state_and_storage, contract: platform::PPKC_STATE_AND_STORAGE}
    - {kind: recovery, contract: platform::PPKC_RECOVERY}
    - {kind: platform_capability_transform, contract: platform::PPKC_PLATFORM_CAPABILITY_TRANSFORM}
    - {kind: platform_capability_side_effect, contract: platform::PPKC_PLATFORM_CAPABILITY_SIDE_EFFECT}
    - {kind: state_workflow, contract: platform::PPKC_STATE_WORKFLOW}
    - {kind: external_effects, contract: platform::PPKC_EXTERNAL_EFFECTS}
    - {kind: debug_log, contract: platform::PPKC_DEBUG_LOG}
    - {kind: interaction_binding, contract: platform::PPKC_INTERACTION_BINDING}
    - {kind: read_operation, contract: platform::PPKC_READ_OPERATION}
    - {kind: platform_actor, contract: platform::PPKC_PLATFORM_ACTOR}
    - {kind: platform_evidence, contract: platform::PPKC_PLATFORM_EVIDENCE}
    - {kind: budget, contract: platform::PPKC_BUDGET}
    - {kind: listener, contract: platform::PPKC_LISTENER}
    - {kind: change_and_versioning, contract: platform::PPKC_CHANGE_AND_VERSIONING}
    - {kind: platform_execution_runtime_binding, contract: platform::PPKC_PLATFORM_EXECUTION_RUNTIME_BINDING}
    - {kind: actor, contract: platform::PPKC_ACTOR}
    - {kind: workflow, contract: platform::PPKC_WORKFLOW}
    - {kind: capability_contract, contract: platform::PPKC_CAPABILITY_CONTRACT}
    - {kind: domain_capability_transform, contract: platform::PPKC_DOMAIN_CAPABILITY_TRANSFORM}
    - {kind: domain_event, contract: platform::PPKC_DOMAIN_EVENT}
    - {kind: service_contract, contract: platform::PPKC_SERVICE_CONTRACT}
    - {kind: transport_ingress, contract: platform::PPKC_TRANSPORT_INGRESS}
    - {kind: transport_egress, contract: platform::PPKC_TRANSPORT_EGRESS}
    - {kind: domain_capability_side_effect, contract: platform::PPKC_DOMAIN_CAPABILITY_SIDE_EFFECT}
    - {kind: domain_profile, contract: platform::PPKC_DOMAIN_PROFILE}
    - {kind: domain_constitution, contract: platform::PPKC_DOMAIN_CONSTITUTION}
    - {kind: domain_authority, contract: platform::PPKC_DOMAIN_AUTHORITY}
    - {kind: subdomain, contract: platform::PPKC_SUBDOMAIN}
    - {kind: object_type, contract: platform::PPKC_OBJECT_TYPE}
    - {kind: link_type, contract: platform::PPKC_LINK_TYPE}
    - {kind: domain_execution_runtime_binding, contract: platform::PPKC_DOMAIN_EXECUTION_RUNTIME_BINDING}
    - {kind: domain_security_binding, contract: platform::PPKC_DOMAIN_SECURITY_BINDING}
    - {kind: federation_profile, contract: platform::PPKC_FEDERATION_PROFILE}
    - {kind: federation_manifest, contract: platform::PPKC_FEDERATION_MANIFEST}
    - {kind: federation_constitution, contract: platform::PPKC_FEDERATION_CONSTITUTION}
  pending_contract_admits: nothing
  provenance:
    seed: platform::SEED_POLICY_LOCAL_UNSIGNED
    items: [A-2]
```
