# The platform's conditions, in plain words

Construction refuses an artifact that breaks a condition of the platform. This page says each condition in one
sentence, and gives one example that it refuses. Most examples come from an imagined library that lends books.

**This page explains, and the conditions decide.** Each condition stands sealed in the constitution or the kind
definition that its heading names. The page stands outside every seal. A heading carries the first digits of its
condition's digest, and the inspector shows an explanation only beside that exact condition.

**When a condition changes,** read its sentence and its example again, correct them, and run
`tools/lanes/check_explained.py` of `pgc-ri2-transformation` with `--stamp`. The regression refuses a condition that
nobody explained.

## PPKD_ATOMIC_WORKFLOW

### PPKD_ATOMIC_WORKFLOW · 1 · resolved_step · `03d361635a40`

Each step does exactly one thing: it runs a component, checks the request, calls a state operation or asks another member.

Refuses: A step that both checks the request and stores a loan.

### PPKD_ATOMIC_WORKFLOW · 2 · resolved_step · `6724429de939`

Each step takes a form that the platform's profile admits.

Refuses: A step that asks another member, on a platform whose profile admits no service requests.

### PPKD_ATOMIC_WORKFLOW · 3 · resolved_step · `7b07f4dd7348`

A step that asks another member names the fields it uses from the reply, and says what happens when no reply comes.

Refuses: A step that asks the post office for an address and has no route for "no reply".

### PPKD_ATOMIC_WORKFLOW · 4 · resolved_step · `046f6732af6a`

A state step names a record type and calls a state operation that a run may call.

Refuses: A step that calls "create" and leaves out which record type it creates.

### PPKD_ATOMIC_WORKFLOW · 5 · resolved_step · `28f49b7eb2bd`

A check step names the platform's door for checks and lists no inputs, because a check reads the whole request.

Refuses: A check step that passes only the loan's length to the check.

### PPKD_ATOMIC_WORKFLOW · 6 · declared_transition · `5db24ea250ab`

A workflow changes only the record types that its intent says it affects.

Refuses: "Lend a book" also updates a member's record, and its intent lists only the loan.

### PPKD_ATOMIC_WORKFLOW · 7 · declared_reads · `2316e3e03582`

A workflow reads only the record types that its intent says it reads or affects.

Refuses: "Lend a book" reads the list of fines, and its intent never mentions fines.

### PPKD_ATOMIC_WORKFLOW · 8 · erasable_fields · `ec99072b2994`

A workflow erases only the fields that its intent says it erases.

Refuses: "Close a membership" erases the phone number, and its intent lists only the postal address.

### PPKD_ATOMIC_WORKFLOW · 9 · closed_contract · `7b26b20b6f8f`

A guard on a record stands on a step that acts on one, and tests only who calls, a field against the caller, or the record's state.

Refuses: A guard on "return a book" that tests a field the loan does not have.

### PPKD_ATOMIC_WORKFLOW · 10 · owner_checked · `0b282a7ce3e0`

A guard compares the caller only with a field that names a person or awaits a person's proof.

Refuses: A guard that compares the caller with the loan's shelf number.

### PPKD_ATOMIC_WORKFLOW · 11 · resolved_step · `803a69ca3356`

No step is called "request", because that word means the request itself.

Refuses: A workflow whose first step is named "request".

### PPKD_ATOMIC_WORKFLOW · 12 · routed_outcome · `81d55c709b43`

Each outcome of a step leads to another step of the workflow or to an end.

Refuses: "Not found" leads to a step "apologize" that the workflow does not have.

### PPKD_ATOMIC_WORKFLOW · 13 · routed_outcome · `52dbb89805a8`

A step routes each outcome that its operation gives, once, and no other.

Refuses: A step that creates a loan and says nothing about the outcome "duplicate".

### PPKD_ATOMIC_WORKFLOW · 14 · declared_transition · `c0d2258f55d0`

A new record comes from "create", and an existing record changes by another operation.

Refuses: A step that calls "create" to move a loan from "open" to "returned".

### PPKD_ATOMIC_WORKFLOW · 15 · closed_contract · `42a9f9e20251`

Each input of a state step fills a field of the record type, from the request or from an earlier step that shows it.

Refuses: A step that stores a "color", and a loan has no such field.

### PPKD_ATOMIC_WORKFLOW · 16 · closed_contract · `a55c31799d15`

A read says which fields it shows, and only a read does.

Refuses: A step that creates a loan and also lists fields to show.

### PPKD_ATOMIC_WORKFLOW · 17 · closed_contract · `fd82d1f9b3d3`

A read shows only fields that its record type has.

Refuses: A step that shows the "nickname" of a member, and a member record has none.

### PPKD_ATOMIC_WORKFLOW · 18 · closed_contract · `1c1bf82dcc91`

A guard with no stored record to look at tests only the caller, or a value that the step is about to store.

Refuses: A guard on "create a loan" that tests whether the loan is open.

### PPKD_ATOMIC_WORKFLOW · 19 · one_subdomain · `1087ebb869dc`

A workflow belongs to a subdomain of its own domain.

Refuses: A library workflow that names the shop's subdomain "orders".

### PPKD_ATOMIC_WORKFLOW · 20 · changes_stay_home · `345cd345c815`

A workflow changes only records of its own subdomain.

Refuses: A lending workflow that changes a record of the subdomain "purchasing".

### PPKD_ATOMIC_WORKFLOW · 21 · declared_reads · `982f3c197907`

A workflow reads only records of its own domain.

Refuses: A library workflow that reads the shop's order records directly.

### PPKD_ATOMIC_WORKFLOW · 22 · lasting_event_fields · `5d3acfb7faf5`

An event that carries nothing takes the name of one of the workflow's outcomes.

Refuses: An event "book lost", and the workflow has no outcome of that name, so nobody would ever hear it.

### PPKD_ATOMIC_WORKFLOW · 23 · lasting_event_fields · `31ab2ebc1c08`

An event that carries records names the one it is about.

Refuses: An event that carries a loan and a member, and names neither as its subject.

### PPKD_ATOMIC_WORKFLOW · 24 · lasting_event_fields · `7d5e56175b5f`

An event carries only references to records of types that its workflow changes.

Refuses: "Loan opened" carries a reference to a fine, and the workflow changes no fine.

### PPKD_ATOMIC_WORKFLOW · 25 · lasting_event_fields · `a0124899b9e0`

An event carries only fields that the carried record type has.

Refuses: "Loan opened" carries the loan's "price", and a loan has no price.

### PPKD_ATOMIC_WORKFLOW · 26 · lasting_event_fields · `0e56f0081d46`

No event carries a field that some workflow erases.

Refuses: "Member joined" carries the phone number, which "Close a membership" erases.

### PPKD_ATOMIC_WORKFLOW · 27 · check_has_rules · `5a7536566219`

A check step has at least one test, and only a check step tests the request.

Refuses: A check step with no test, which would let every request through.

### PPKD_ATOMIC_WORKFLOW · 28 · check_has_rules · `e48eee064edc`

A test states its own check and its refusal words, or it names a test that its domain's constitution shares.

Refuses: A test that has a check and no words, so the caller would not learn why it refused.

### PPKD_ATOMIC_WORKFLOW · 29 · check_has_rules · `e3f84bda6043`

When the domain tests a word, each workflow that takes an entry with that word runs that test on it, and on no other entry.

Refuses: The domain tests "due date", and "Lend a book" takes a due date and never tests it.

### PPKD_ATOMIC_WORKFLOW · 30 · declared_transition · `64382ad84591`

A link has no states. A workflow adds it or ends it.

Refuses: A workflow that moves the link "is a friend of" from "open" to "closed".

### PPKD_ATOMIC_WORKFLOW · 31 · declared_transition · `0adabac380ea`

A record changes by a move between states, never by adding or ending it as a link.

Refuses: A workflow that "ends" a loan as if the loan were a link.

### PPKD_ATOMIC_WORKFLOW · 32 · declared_transition · `c177a533a044`

A workflow makes only the moves that the record type lists.

Refuses: A workflow that moves a loan from "returned" back to "open", and the loan lists no such move.

### PPKD_ATOMIC_WORKFLOW · 33 · erasable_fields · `50a9d73ea7ef`

A workflow erases only optional fields that describe a record, never its identity or a required field.

Refuses: A workflow that erases the member's card number, which each member record needs.

### PPKD_ATOMIC_WORKFLOW · 34 · inputs_serve_decision · `c3ede8d62836`

A workflow takes only entries that its decision uses: a field of what it changes, one of those records, or a value that its computation starts from.

Refuses: "Lend a book" asks for the caller's favorite color and uses it nowhere.

### PPKD_ATOMIC_WORKFLOW · 35 · inputs_serve_decision · `8a4625ed4469`

A computation gives only values that the affected records have a field for.

Refuses: A computation gives a "fine", and the loan that the workflow changes has no field for it.

### PPKD_ATOMIC_WORKFLOW · 36 · declaration_value_misfits_contract · `5ddd11b86766`

An entry that refers to a record says which record type it means.

Refuses: An entry "book" that is a reference and names no record type.

### PPKD_ATOMIC_WORKFLOW · 37 · named_key · `7130bde84628`

A caller finds a record by a field only when that field is unique in the whole service and in every state.

Refuses: "Return a book" finds the loan by its title, and two loans can share a title.

### PPKD_ATOMIC_WORKFLOW · 38 · named_key · `94bd7880aba8`

A workflow that changes an existing record takes a reference to that record as its key.

Refuses: "Return a book" changes a loan, and no entry says which one.

### PPKD_ATOMIC_WORKFLOW · 39 · named_key · `7580b0c65cc0`

A workflow that changes all records of one owner names the owner in its key, and those records hold that owner in a required field.

Refuses: "Close all loans of a member", and a loan may leave its member empty.

### PPKD_ATOMIC_WORKFLOW · 40 · named_key · `c7e94c5584e2`

A workflow that changes all records of one owner carries none of them in an event, and sends no request about one of them.

Refuses: "Close all loans of a member" announces an event that carries one of the loans.

### PPKD_ATOMIC_WORKFLOW · 41 · path_has_grant · `0b1ea1588364`

Each start path starts on exactly one thing: a command, an event, a deadline, a request or a reply.

Refuses: A path that starts both on a command and on a deadline.

### PPKD_ATOMIC_WORKFLOW · 42 · path_has_grant · `f1d7da52fd32`

A grant fits its path. For a command it names people or roles and the facts it needs. For a request it names the one member that may ask. For any other path it names nobody.

Refuses: A grant for a deadline that names the librarian.

### PPKD_ATOMIC_WORKFLOW · 43 · path_fills_inputs · `b3fa29fee661`

No two paths of a workflow start on the same thing.

Refuses: Two paths that both start on "book returned", when only one could ever hear it.

### PPKD_ATOMIC_WORKFLOW · 44 · path_fills_inputs · `f8c5a4ade9d4`

Each start path fills each required entry of the workflow, and no entry that the workflow lacks.

Refuses: A deadline that starts "Send a reminder" and leaves the loan empty.

### PPKD_ATOMIC_WORKFLOW · 45 · path_fills_inputs · `58f568b9c748`

An entry that a path takes from an event is a carried record, one of its fields, or a fixed value. A path waits on a record's state only for an event of its own domain.

Refuses: A path that takes a loan from the event and also fixes its value.

### PPKD_ATOMIC_WORKFLOW · 46 · path_fills_inputs · `c9694f3ed757`

An entry that a path takes from another member's request is either one of its fields or a fixed value.

Refuses: An entry of a service path that names no field and no value.

### PPKD_ATOMIC_WORKFLOW · 47 · path_fills_inputs · `7d13f5f9ad22`

An event path takes only what the event carries.

Refuses: A path that takes the due date from "book returned", which carries only the loan.

### PPKD_ATOMIC_WORKFLOW · 48 · one_operation_name · `c306c005189e`

The name that callers use for a workflow belongs to that workflow alone, and looks like no artifact's identity.

Refuses: Two workflows that both offer the operation "loans.close".

### PPKD_ATOMIC_WORKFLOW · 49 · path_fills_inputs · `1d77d067b9fd`

An event path into a workflow with a key takes the key from a carried record of the right type.

Refuses: "Close a loan" starts on an event that carries a member and no loan.

### PPKD_ATOMIC_WORKFLOW · 50 · coherent_wait · `0dcd097cfdf9`

A path that waits on a record's state waits on a record that the event carries, in states that it has, and of a type that the workflow reads or changes.

Refuses: A path that waits until the loan is "burned", a state that a loan does not have.

### PPKD_ATOMIC_WORKFLOW · 51 · coherent_wait · `623e45115f84`

A deadline waits a positive time, in a state that the record can still leave, and its key takes that record.

Refuses: A reminder that waits 14 days in the state "returned", which is final.

### PPKD_ATOMIC_WORKFLOW · 52 · grant_within_policy · `8a24939f1dce`

A grant that refuses under a condition names one that its own constitution states over the event, for that workflow.

Refuses: A grant that names a condition that only the shop's constitution states.

### PPKD_ATOMIC_WORKFLOW · 53 · declared_interaction · `84cba855e002`

People and roles start a workflow by command. Another member starts one only by a request, a reply or an event.

Refuses: A command grant that lists the member "shop" among its people.

### PPKD_ATOMIC_WORKFLOW · 54 · acts_kept_apart · `b6776a2309f7`

When a role may change a record about a person, the constitution says once whether its holder may act on their own record.

Refuses: A librarian may cancel fines, and nothing says whether they may cancel their own.

### PPKD_ATOMIC_WORKFLOW · 55 · owner_checked · `43db33eac800`

A grant finds the caller's account by a field that names a person.

Refuses: A grant that finds the caller's account by the member's postal code.

### PPKD_ATOMIC_WORKFLOW · 56 · inputs_serve_decision · `b80cef68c7b0`

An optional entry says what an empty one means.

Refuses: An optional "loan length" that says nothing about what happens when it is empty.

### PPKD_ATOMIC_WORKFLOW · 57 · path_fills_inputs · `7cf1cb95c747`

A request to another member rests on an outcome, a record type and entries that the workflow has.

Refuses: A workflow that asks the post office on "parcel ready", an outcome it never gives.

### PPKD_ATOMIC_WORKFLOW · 58 · routed_outcome · `497a3197ce65`

No step of a workflow leads back to a step that ran, so every run reaches an end.

Refuses: A workflow that looks for the book, and on "not found" goes back to look again.

## PPKD_CONSTITUTION

### PPKD_CONSTITUTION · 1 · acts_kept_apart · `392791f4839a`

A separation either keeps two roles apart, or says for named workflows whether a role's holder may act on their own record. It rests on a row and capabilities of its constitution.

Refuses: A separation that names the roles "librarian" and "auditor" and a workflow at the same time.

## PPKD_DOMAIN_PROFILE

### PPKD_DOMAIN_PROFILE · 1 · authority_on_its_road · `75e4bf425c44`

The role that accepts for a domain never proposes a change to the platform.

Refuses: A domain profile that the platform architect accepts.

## PPKD_DOOR

### PPKD_DOOR · 1 · declared_effects · `bbfc7f6f0707`

A door touches only stores that the storage it names declares.

Refuses: A door that writes to a store "archive", which the platform's storage does not list.

### PPKD_DOOR · 2 · declared_effects · `913020c1be61`

A pure door reaches no outside system and touches no store. Any other door reaches or touches at least one.

Refuses: A door marked "pure" that touches the store of intents.

## PPKD_EVIDENCE_CONTENT_RULE

### PPKD_EVIDENCE_CONTENT_RULE · 1 · listed_evidence_fields · `6923537562a8`

Each recorded activity leaves exactly one kind of evidence record.

Refuses: An activity "construction" that two kinds of record both claim.

### PPKD_EVIDENCE_CONTENT_RULE · 2 · listed_evidence_fields · `0c3b2649a8a0`

The evidence content rule lists each kind of record that takes its fields from it, and no other.

Refuses: A kind of record that says its fields stand in the rule, and the rule leaves it out.

## PPKD_EVIDENCE_OBLIGATION

### PPKD_EVIDENCE_OBLIGATION · 1 · claim_can_be_settled · `1eb2236bdd53`

An evidence obligation observes everything that its claim needs.

Refuses: A claim that needs the observation "seal matches", which its list of observations leaves out.

### PPKD_EVIDENCE_OBLIGATION · 2 · claim_can_be_settled · `1219f2619488`

An evidence obligation reads only fields that evidence records hold.

Refuses: An observation of the field "mood", which no evidence record holds.

## PPKD_FEDERATION_CONSTITUTION

### PPKD_FEDERATION_CONSTITUTION · 1 · duties_hold_together · `37ad737e4410`

When two duties ask one member for opposite acts about the same thing, one of them names the other as its exception.

Refuses: One duty tells the library to erase loan histories, another tells it to keep them, and neither gives way.

### PPKD_FEDERATION_CONSTITUTION · 2 · duties_hold_together · `7a8d0ff3dd16`

Duties about one thing cover it the same way. Each duty gives a time, names only known exceptions, and says who learns something when somebody does.

Refuses: A duty to notify that leaves out who hears it.

## PPKD_IDENTIFICATION

### PPKD_IDENTIFICATION · 1 · declaration_value_misfits_contract · `79744f9f84f4`

An identification names a service contract exactly when a person signs in through another member.

Refuses: A sign-in through a member that leaves out the contract it uses.

### PPKD_IDENTIFICATION · 2 · declaration_value_misfits_contract · `302282bddae0`

An identification names a credential exactly when its method verifies one.

Refuses: "Verified credential", with no word on which credential.

### PPKD_IDENTIFICATION · 3 · declaration_value_misfits_contract · `ed53d913d86b`

A name that a caller merely gives proves nothing. Every other method lists the facts it proves.

Refuses: A declared name that claims to prove a role.

## PPKD_KIND_DEFINITION

### PPKD_KIND_DEFINITION · 1 · declaration_value_misfits_contract · `4bf83db39fca`

Only the definition of kind definitions holds the definition language, and it holds the whole of it.

Refuses: The definition of an actor that lists value types of its own.

### PPKD_KIND_DEFINITION · 2 · declaration_value_misfits_contract · `0e22d231886a`

A definition says what produces a kind that runs produce. For a kind that people write, it gives the namespace, the name pattern and the governance answer.

Refuses: A kind of evidence record whose definition gives no producer.

### PPKD_KIND_DEFINITION · 3 · declaration_value_misfits_contract · `3b2a8dd25907`

The fields of a kind agree with its fragment table on each fragment's two-letter code, how many there are and what names each one.

Refuses: A table that says "exactly one" for a fragment that the fields leave optional.

## PPKD_REALIZATION_BINDING

### PPKD_REALIZATION_BINDING · 1 · name_mirrors_its_reference · `2413e695e1a8`

A binding ends in the name of the thing that it binds.

Refuses: A binding named PERB_STAMP that binds the door PBCS_KEYED_HASH.

### PPKD_REALIZATION_BINDING · 2 · stated_fitness · `c41fe2bc32b0`

A binding gives its component a base of at least one unit of fuel, and never a negative rate.

Refuses: A binding with a base of 0, so its component could not take one step.

## PPKD_RECORD_TYPE

### PPKD_RECORD_TYPE · 1 · one_subdomain · `1087ebb869dc`

A record type belongs to a subdomain of its own domain.

Refuses: A library record type that names the shop's subdomain "orders".

### PPKD_RECORD_TYPE · 2 · declaration_value_misfits_contract · `5735e671b159`

A field names a record type exactly when it refers to a record.

Refuses: A text field "title" that names the record type "book".

### PPKD_RECORD_TYPE · 3 · owner_checked · `feb7fe015eca`

A field that names a person holds text.

Refuses: A field "borrower" that names a person and holds a whole number.

### PPKD_RECORD_TYPE · 4 · owner_checked · `ebc5ea45ce70`

A field that awaits a person's proof holds text, names nobody yet, and is unique within nothing.

Refuses: A new email address that awaits proof, and that the service already keeps unique.

### PPKD_RECORD_TYPE · 5 · stable_identity · `858669a29e3a`

A record is identified by fields that have the role of identity.

Refuses: A loan identified by its "note", which is an ordinary field.

### PPKD_RECORD_TYPE · 6 · stable_identity · `bdb368fd07a6`

The key of a record type is a field that is unique in the service in every state.

Refuses: A member's phone number as the key, when closing a membership frees that number.

### PPKD_RECORD_TYPE · 7 · invariants_hold · `fb7905d10604`

Only fields that are unique in the service share a reservation.

Refuses: A reservation over "shelf", a value that many books share.

### PPKD_RECORD_TYPE · 8 · invariants_hold · `d3cf04ee2fbb`

A field that is held only in some states is unique, and names states that the record has.

Refuses: A card number held in the state "asleep", which a member does not have.

### PPKD_RECORD_TYPE · 9 · invariants_hold · `c57e8b7f3ee6`

A new record holds its unique value from its first state on.

Refuses: A member starts as "invited", and the card number is held only from "active" on.

### PPKD_RECORD_TYPE · 10 · invariants_hold · `03971fe1184c`

A record holds its unique value in every state that is not final.

Refuses: A suspended member loses the card number, and can still become active again.

### PPKD_RECORD_TYPE · 11 · invariants_hold · `f134c3323f73`

No move brings a unique value back after a state gave it up.

Refuses: A move from "closed", where the card number is free, back to "active".

### PPKD_RECORD_TYPE · 12 · invariants_hold · `845e0518a8b0`

A field in a shared reservation is held in every state.

Refuses: A reserved name that a closed member gives up.

### PPKD_RECORD_TYPE · 13 · declaration_value_misfits_contract · `e338daf4e33a`

A numbered field holds a whole number, counted within other fields of the same record type.

Refuses: A copy number that is counted within itself.

### PPKD_RECORD_TYPE · 14 · live_lifecycle · `c8febeed9c13`

Each first and each final state is one of the states that the record type lists.

Refuses: A final state "destroyed" that the list of states leaves out.

### PPKD_RECORD_TYPE · 15 · live_lifecycle · `d655a74d2325`

Each move joins two listed states.

Refuses: A move to "in repair", which the list of states leaves out.

### PPKD_RECORD_TYPE · 16 · live_lifecycle · `35405dec872e`

A new record starts in a state marked as a first state.

Refuses: A move that creates a loan as "returned", and only "open" is a first state.

### PPKD_RECORD_TYPE · 17 · live_lifecycle · `bbd554777a14`

A record can reach each of its states from a first state.

Refuses: A state "in repair" that no move leads to.

### PPKD_RECORD_TYPE · 18 · live_lifecycle · `c1caa5cd0bb0`

A record can leave each state that is not final.

Refuses: A loan that can become "lost" and has no way on, and "lost" is not final.

### PPKD_RECORD_TYPE · 19 · owner_checked · `49a55078fdfa`

The field that names a record's owner is one of its fields.

Refuses: A loan owned through "borrower", and a loan has no such field.

### PPKD_RECORD_TYPE · 20 · live_lifecycle · `124b6823443c`

A record type lists each move once.

Refuses: Two rows that both move a loan from "open" to "returned".

## PPKD_RELATION_TYPE

### PPKD_RELATION_TYPE · 1 · one_subdomain · `1087ebb869dc`

A link belongs to a subdomain of its own domain.

Refuses: A library link that names the shop's subdomain "orders".

### PPKD_RELATION_TYPE · 2 · changes_stay_home · `a40c98f51dbf`

A link joins only record types of its own subdomain.

Refuses: A link between a loan and a purchase order of another subdomain.

## PPKD_SERVICE_CONTRACT

### PPKD_SERVICE_CONTRACT · 1 · declaration_value_misfits_contract · `4b98cd84b58d`

A service contract gives its caller a positive time to wait for a reply.

Refuses: A contract with a waiting time of 0 seconds.

### PPKD_SERVICE_CONTRACT · 2 · closed_contract · `575880109ce9`

Each reply of a service contract has an outcome of its own.

Refuses: Two replies that are both called "accepted".

## PPKD_SIDE_EFFECT

### PPKD_SIDE_EFFECT · 1 · declared_effects · `46bc83ca5c9d`

A side effect asks an outside system only a question that one of its doors answers.

Refuses: A side effect that asks for "delivery status" through a door that only sends.

### PPKD_SIDE_EFFECT · 2 · declared_effects · `67e10649f807`

A side effect observes or changes an outside system only as the platform permits.

Refuses: A side effect that changes the public calendar, which domains may only observe.

### PPKD_SIDE_EFFECT · 3 · declared_effects · `e52555c4674d`

A side effect uses a door that reaches its outside system in the way it needs.

Refuses: A side effect that sends letters through a door that only looks at the mail server.

### PPKD_SIDE_EFFECT · 4 · safe_outside_effect · `94c6c04dd76a`

A side effect that is unsafe to repeat names a failing outcome for a change that nobody can confirm.

Refuses: A side effect that sends a payment and has no outcome for "nobody knows whether it arrived".

### PPKD_SIDE_EFFECT · 5 · declared_effects · `efd867224219`

A side effect that reads the domain's secret uses only the keyed hash door, and always gives the same result for the same input.

Refuses: A side effect that reads the secret and also reaches the mail server.

### PPKD_SIDE_EFFECT · 6 · declared_effects · `a3132d26c3f9`

A side effect that uses the keyed hash door says that it reads the domain's secret.

Refuses: A side effect that uses the keyed hash door and says it reads nothing.

## PPKD_STATE_OPERATION

### PPKD_STATE_OPERATION · 1 · declaration_value_misfits_contract · `23764adf9865`

A run calls a state operation that acts on a record, and only such a one.

Refuses: A state operation on the whole store that a run may call.

## PPCN_COMPONENT

### PPCN_COMPONENT · 1 · transform_reaches_an_effecting_capability · `f6d31f6714aa`

A pure door calls only pure doors.

Refuses: A pure door that calls the door to the mail server.

## PPCN_ENFORCEMENT_AND_REFUSAL

### PPCN_ENFORCEMENT_AND_REFUSAL · 1 · condition_has_no_home · `5070d72ff87d`

Each condition that a row names is one that somebody evaluates.

Refuses: A row that refuses under "too_late", a condition that stands nowhere.

### PPCN_ENFORCEMENT_AND_REFUSAL · 2 · condition_has_no_home · `d3974f0fc0d4`

Each condition name has one home.

Refuses: Two constitutions that both define "step_input_unresolved".

### PPCN_ENFORCEMENT_AND_REFUSAL · 3 · condition_has_no_home · `791bc3daff78`

The engine can evaluate each condition that a domain's constitution states: it reads as an expression and names only the value or the event.

Refuses: A shared test that reads "today", a name that the engine does not give it.

### PPCN_ENFORCEMENT_AND_REFUSAL · 4 · condition_has_no_home · `13a0c737c0e1`

The engine can evaluate each test that a workflow states: it reads as an expression and names only the workflow's entries.

Refuses: A test on "due date" in a workflow that takes no due date.

### PPCN_ENFORCEMENT_AND_REFUSAL · 5 · row_form_and_evidence_disagree · `4599a4b3d686`

A row that names a condition counts on observed evidence and declares no gap. Every other row counts on another kind of evidence.

Refuses: A row that names a condition and is also marked "pending".

### PPCN_ENFORCEMENT_AND_REFUSAL · 6 · obligation_without_assertion · `b0db2bb6befe`

Each row names a condition that refuses, or declares its gap.

Refuses: A row that states a requirement and says nothing about how it holds.

### PPCN_ENFORCEMENT_AND_REFUSAL · 7 · row_form_and_evidence_disagree · `c91dd6d50c61`

A pending row gives its reason, and a row that holds by construction names its proof.

Refuses: A row that is "pending" and does not say what it waits for.

### PPCN_ENFORCEMENT_AND_REFUSAL · 8 · row_form_and_evidence_disagree · `04f9786fa3dd`

A row that runs ahead of the standard names the change that the standard needs.

Refuses: A row marked "ahead" that names no change.

### PPCN_ENFORCEMENT_AND_REFUSAL · 9 · condition_no_row_names · `f2a1f6b212b6`

A row names each condition that a platform constitution states.

Refuses: A constitution with a condition "one_font" that no row mentions.

### PPCN_ENFORCEMENT_AND_REFUSAL · 10 · condition_no_row_names · `33ee856dc9df`

A row names each condition that a kind definition states.

Refuses: A kind definition with a condition that no row mentions, so a refusal would cite no requirement.

### PPCN_ENFORCEMENT_AND_REFUSAL · 11 · condition_no_row_names · `e211d856477c`

A row names each condition that construction itself reports.

Refuses: Construction refuses a duplicate identity, and no row says which requirement that breaks.

## PPCN_EVIDENCE_ATTESTATION_PROVENANCE

### PPCN_EVIDENCE_ATTESTATION_PROVENANCE · 1 · classification_misses_the_evidence_floor · `dea1a2bdcd28`

The evidence content rule keeps every field that the platform requires of a record, and keeps those that decide as deciding fields.

Refuses: A rule that lists "consequence" as a mere observation.

## PPCN_EXECUTION_ENVIRONMENT_PROFILES

### PPCN_EXECUTION_ENVIRONMENT_PROFILES · 1 · placement_role_outside_environment · `5d458a6b31d7`

A placement uses only node roles that its environment allows.

Refuses: A placement with a coordinator in an environment that allows none.

## PPCN_EXECUTION_MODEL

### PPCN_EXECUTION_MODEL · 1 · step_input_unresolved · `16c31304cea8`

Each input of a component resolves to a request entry or an earlier step's result of the same type, on every route that leads there.

Refuses: A step that takes "fee" from an earlier step, and one route reaches it without that fee.

## PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY

### PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY · 1 · delegation_exceeds_its_source · `d64997c6d2c6`

An authority hands on only a decision that it holds, and never to itself.

Refuses: A domain authority that hands on "accept a platform", which was never its decision.

### PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY · 2 · authority_lacks_jurisdiction_over_subject · `4015b8355c09`

An authority governs only the kinds that its jurisdiction lists.

Refuses: A record type under an authority that decides only about placements.

### PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY · 3 · authority_lacks_jurisdiction_over_subject · `38f17b2cbccd`

A domain's artifacts answer to that domain's own authority.

Refuses: A library workflow that names the shop's authority.

### PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY · 4 · authority_not_constituted · `609a459fcfc4`

No authority creates itself.

Refuses: An authority that names itself as the one that constitutes it.

### PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY · 5 · authority_not_constituted · `271d4036be96`

Genesis constitutes exactly one authority.

Refuses: Two authorities that both say they come from genesis.

### PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY · 6 · two_authorities_claim_one_decision · `af954c3af93b`

Each decision belongs to one authority.

Refuses: Two authorities that both decide who may accept a profile.

### PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY · 7 · principal_without_standing · `11f646a9fbcd`

The profile lets only declared readers read.

Refuses: A profile that gives the "night watch" standing to read, and nobody declares that reader.

### PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY · 8 · acceptor_without_standing · `0c76dbaded86`

The role that an authority names accepts each artifact under that authority, and nobody else does. A profile that judges the platform also needs its proposer's acceptance.

Refuses: A library workflow that the library's business architect accepted, in place of its stakeholder.

### PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY · 9 · acceptor_without_standing · `b3bdb1f23e15`

One role proposes and another role accepts.

Refuses: A library whose authority names the business architect, who also proposes its changes, as the role that accepts.

### PPCN_GOVERNANCE_CLOSURE_AND_AUTHORITY · 10 · profile_authority_governs_its_own_subjects · `f79ba96108b5`

The authority over the platform's profile governs nothing else in the same proposal.

Refuses: A placement in a proposal under the same authority as the profile that judges it.

## PPCN_GOVERNANCE_ONTOLOGY

### PPCN_GOVERNANCE_ONTOLOGY · 1 · category_outside_its_track · `df19f83fb4ba`

Each kind has a category that its track admits, and a kind that runs produce is evidence.

Refuses: A kind of the behavior track that calls itself normative.

### PPCN_GOVERNANCE_ONTOLOGY · 2 · reference_outside_category_contract · `ca766fdf2433`

An artifact refers only to categories that its own category may refer to.

Refuses: A read that refers to a behavior artifact where only policy may stand.

### PPCN_GOVERNANCE_ONTOLOGY · 3 · governed_by_names_an_element_without_authority · `5827b6de7efe`

Only artifacts that carry authority govern others.

Refuses: A placement that says a storage artifact governs it.

## PPCN_GOVERNANCE_STANDARD

### PPCN_GOVERNANCE_STANDARD · 1 · governing_relation_ends_disagree · `2e5c11621c63`

The definition of a kind and the registry name each other.

Refuses: A definition of "actor", when the registry points to another definition.

### PPCN_GOVERNANCE_STANDARD · 2 · governing_relation_ends_disagree · `701a062c8b73`

The definition of a kind and the vocabulary agree on whether the kind must name what governs it.

Refuses: A definition that says "required" where the vocabulary says "optional".

## PPCN_GOVERNED_INSPECTION

### PPCN_GOVERNED_INSPECTION · 1 · read_surface_reach_unstated · `b8853ea3f7ee`

A platform without an interaction boundary says how far its read surface reaches.

Refuses: A profile with no boundary that calls the reach "not applicable".

### PPCN_GOVERNED_INSPECTION · 2 · read_surface_leaves_a_question_unanswered · `cd5180d41c31`

The platform's reads tell what it holds, what governs what, what it decided and what it is, and one of them answers about a named artifact.

Refuses: A platform with no read that tells what governs what.

## PPCN_KIND_VOCABULARY

### PPCN_KIND_VOCABULARY · 1 · vocabulary_and_registry_disagree · `431b9fc525d4`

The vocabulary lists each kind once.

Refuses: Two rows for the kind "actor".

### PPCN_KIND_VOCABULARY · 2 · vocabulary_and_registry_disagree · `0a48edc418e6`

Each code belongs to one kind.

Refuses: Two kinds that both have the code DBWF.

### PPCN_KIND_VOCABULARY · 3 · vocabulary_and_registry_disagree · `983951a3e525`

A kind that people write has a code, a track and a governance answer. A kind that runs produce has none of them.

Refuses: A kind that people write, with no code.

### PPCN_KIND_VOCABULARY · 4 · vocabulary_and_registry_disagree · `0a9632bd1f25`

A code starts with the two letters of its lane.

Refuses: A domain behavior kind with the code PPWF.

### PPCN_KIND_VOCABULARY · 5 · vocabulary_and_registry_disagree · `a9348655f8a1`

A binding kind names its facet, and no other kind has one.

Refuses: An actor that names a facet.

### PPCN_KIND_VOCABULARY · 6 · vocabulary_and_registry_disagree · `a5dcdd684994`

A kind takes the name of its concept, with its road in front when several roads have that concept.

Refuses: A kind "profile", when the platform and the domain each have one.

### PPCN_KIND_VOCABULARY · 7 · vocabulary_and_registry_disagree · `99bb098307cf`

The registry lists only kinds that the vocabulary has.

Refuses: A registry row for "poem", a kind that the vocabulary lacks.

### PPCN_KIND_VOCABULARY · 8 · vocabulary_and_registry_disagree · `a463bae95e8b`

The registry lists each kind of the vocabulary exactly once.

Refuses: A kind in the vocabulary with no row in the registry.

### PPCN_KIND_VOCABULARY · 9 · vocabulary_and_registry_disagree · `92a5eb470d36`

The definition that the registry names for a kind defines that kind.

Refuses: A registry row for "actor" that points to the definition of "placement".

## PPCN_MACHINE_BLOCK

### PPCN_MACHINE_BLOCK · 1 · governance_assertion_missing_where_kind_requires · `7928b88e054a`

Each artifact whose kind requires it names what governs it, and only a root may write "genesis".

Refuses: A storage artifact that says it is governed by genesis.

## PPCN_MODEL_RULES

### PPCN_MODEL_RULES · 1 · platform_left_unchanged · `9e52b279f16d`

Only the platform's own proposal changes the platform.

Refuses: A library's proposal that also edits the platform's storage.

### PPCN_MODEL_RULES · 2 · disclosed_by_rule · `6eb3397e7574`

A protection class covers each field that names a person, awaits their proof or can be erased.

Refuses: A field "borrower" that names a person, with no class.

### PPCN_MODEL_RULES · 3 · disclosed_by_rule · `9f126b4e4f86`

A protected value moves only into a field that the same class protects.

Refuses: A workflow that copies the protected email into an open "note".

### PPCN_MODEL_RULES · 4 · disclosed_by_rule · `7d2f825a9562`

A workflow shows a protected field to an actor only when a disclosure lets that actor learn it.

Refuses: "List loans" shows the borrower's address to the shop, and no disclosure says that the shop may learn it.

### PPCN_MODEL_RULES · 5 · disclosed_by_rule · `4ace684d8cc2`

A workflow tells an actor that a protected value is in use only when a disclosure names that outcome.

Refuses: "Join" answers "this email is taken", and no disclosure lets a stranger learn that.

### PPCN_MODEL_RULES · 6 · disclosed_by_rule · `2be6c8332cc8`

Each disclosure opens something that a workflow shows to that actor.

Refuses: A disclosure of addresses to the auditor, and no workflow shows an auditor any address.

### PPCN_MODEL_RULES · 7 · disclosed_by_rule · `0dce10c3cf30`

A disclosure names either classes or one outcome of one workflow, and rests on a row of its constitution.

Refuses: A disclosure that names an outcome and leaves out the workflow.

### PPCN_MODEL_RULES · 8 · no_lost_arrival · `792e1944bad4`

A path that waits for an event or a reply answers for every state in which it can find its record.

Refuses: "Close the loan" waits for "book returned" while the loan is open, and nothing says what happens when the loan is already lost.

### PPCN_MODEL_RULES · 9 · circles_pause · `297a4b8f1392`

No workflow starts itself again through events, requests and replies alone. A deadline or a person stands in every circle.

Refuses: "Remind" announces an event that starts "Escalate", which announces an event that starts "Remind".

### PPCN_MODEL_RULES · 10 · outside_change_accounted · `e295c023324d`

A workflow that changes an outside system reads and changes no record. Another run decides, and its event starts this one.

Refuses: A workflow that reads the loan and sends the letter in the same run.

### PPCN_MODEL_RULES · 11 · one_owner_per_transition · `2745704fb0df`

A workflow makes each move that a record type lists.

Refuses: A loan that can move to "lost", and no workflow ever makes that move.

### PPCN_MODEL_RULES · 12 · behavior_within_policy · `fda43fe92189`

The domain has a workflow for each capability that its constitution requires.

Refuses: A constitution that requires "return a book", with no workflow for it.

### PPCN_MODEL_RULES · 13 · behavior_within_policy · `7e9a9be98262`

A workflow serves only a capability that its constitution requires or permits.

Refuses: A workflow "sell a book" in a library whose constitution never mentions selling.

### PPCN_MODEL_RULES · 14 · one_effective_realization · `530ca26a3961`

A door either serves a function of the host or carries out a form of step, never both and never neither.

Refuses: A door that says it does neither.

### PPCN_MODEL_RULES · 15 · known_well_enough · `eb9273fee2d1`

A constitution sets the facts about a caller only for capabilities that it lists.

Refuses: Facts for "sell a book", which the constitution does not list.

### PPCN_MODEL_RULES · 16 · known_well_enough · `962f0aaac432`

A workflow asks whose record it is before any step that could tell a stranger something.

Refuses: "Return a book" checks the entries first, so a stranger learns whether they were right.

### PPCN_MODEL_RULES · 17 · known_well_enough · `affa1294aa78`

A command grant needs exactly the facts about its caller that the constitution sets for that workflow.

Refuses: The constitution asks for proof of a role, and the grant needs only a name.

### PPCN_MODEL_RULES · 18 · known_well_enough · `83680ca77902`

Each actor that a command grant admits has an identification that proves the facts it needs.

Refuses: A grant for a librarian who must prove the role, and nothing at the door proves it.

### PPCN_MODEL_RULES · 19 · identification_within_boundary · `bd7c1b174c59`

A domain identifies people only by a method that the platform's boundary supports, and claims only facts that the method proves.

Refuses: A domain that knows people by fingerprint, on a boundary that takes only sign-in links.

### PPCN_MODEL_RULES · 20 · identification_within_boundary · `b350ca79514f`

The platform identifies its readers only by a method that its boundary supports, and claims only facts that the method proves.

Refuses: A token that claims to prove a person's name, when it proves only a role.

### PPCN_MODEL_RULES · 21 · roles_kept_apart · `0848c868d8e7`

A separation of roles names different roles, and the domain declares each of them.

Refuses: A separation between "librarian" and "auditor", and the domain has no auditor.

### PPCN_MODEL_RULES · 22 · one_workflow_per_capability · `36c153269bbb`

Each capability belongs to one workflow.

Refuses: Two workflows that both serve "return a book".

## PPCN_NORMATIVE_PLATFORM_PROFILE

### PPCN_NORMATIVE_PLATFORM_PROFILE · 1 · profile_answers_disagree · `4a8b644f7440`

The platform trusts one operator key exactly where every node verifies a signed manifest.

Refuses: A profile that trusts nobody's key and asks every node to verify a signature.

### PPCN_NORMATIVE_PLATFORM_PROFILE · 2 · profile_answers_disagree · `1d73dc142362`

The profile's openness matches the readers it lists.

Refuses: A profile open to the operator only that also lets clients read.

### PPCN_NORMATIVE_PLATFORM_PROFILE · 3 · profile_answers_disagree · `657c6261d74f`

A platform with an interaction boundary returns accepted, refused and unavailable.

Refuses: A profile with a boundary that leaves out unavailable, the answer to a run that stops.

### PPCN_NORMATIVE_PLATFORM_PROFILE · 4 · profile_answers_disagree · `9f2ab6c9dacd`

A platform governs its interaction forms and protocol bindings exactly where it has an interaction boundary.

Refuses: A profile with a boundary that calls its interaction forms "not applicable".

### PPCN_NORMATIVE_PLATFORM_PROFILE · 5 · profile_answers_disagree · `2b93ad788867`

A profile names all five conditions that construction requires before it builds.

Refuses: A profile that leaves out "every reference closed".

## PPCN_PGC_MODEL

### PPCN_PGC_MODEL · 1 · proposer_without_standing · `a3334def70b7`

Each artifact in a proposal names the same proposer as the proposal.

Refuses: A library workflow that names the shop's architect, in a proposal from the library's architect.

### PPCN_PGC_MODEL · 2 · proposer_without_standing · `56af39d6c5f1`

Only somebody whom the profile lists as a proposer for that side may propose a change.

Refuses: A reader of the platform who proposes a change to a domain.

## PPCN_PROJECTION

### PPCN_PROJECTION · 1 · selected_projection_has_no_contract · `1df00a8af4ce`

Each projection that the profile selects has a disclosure view.

Refuses: A profile that selects a "map of kinds", and no view describes it.

### PPCN_PROJECTION · 2 · projection_contract_misnamed_or_shared · `6db530ad6f83`

A disclosure view takes the name of the projection that it describes.

Refuses: A view PPDV_KIND_INDEX that describes another projection.

### PPCN_PROJECTION · 3 · projection_contract_misnamed_or_shared · `f59ae5dbec88`

Each projection has one disclosure view.

Refuses: Two views that both describe the index of kinds.

## Construction itself

Construction's own code reports these, so no constitution holds an expression for them.

### reference_has_no_exact_match_in_index

Each reference names an artifact that exists, letter for letter.

Refuses: A workflow that names the record type DPRT_LOANS, when the domain has DPRT_LOAN.

### kind_absent_or_unregistered

Each artifact states a kind that the vocabulary lists and the registry defines.

Refuses: An artifact of the kind "poem".

### candidate_differs_from_proposal

Construction judges exactly the bytes that the proposal lists.

Refuses: A file that somebody edited after the proposal recorded its digest.

### permitted_crossing

Members reach each other only by the events and requests that the federation's manifest lists.

Refuses: The library takes an event of the post office, and the manifest lists no such subscription.

### pinned_members

A manifest names the exact sealed release of each member, and the manifest that it replaces.

Refuses: A manifest that names a release that the store does not hold.

### accepted_membership

Each member's own profile accepts the federation that composes it.

Refuses: A manifest that lists the library, whose profile never accepts that federation.

### duty_discharged

A member that a federation duty binds has a workflow that meets it.

Refuses: A duty to erase a member's data, bound to the library, which has no workflow that erases it.

### proposal_carries_policy_artifact

A proposal of behavior or binding carries no policy, because policy judges it.

Refuses: A behavior proposal that also brings a new disclosure view.

### envelope_field_missing_or_unlisted

Each artifact's envelope has every required field and no unknown one.

Refuses: An envelope with an extra field "mood".

### two_candidates_declare_one_identity

One identity belongs to one artifact.

Refuses: Two files that both call themselves DBWF_LEND_BOOK.

### compatible_change

A new release changes a record type only in ways that every stored record already meets.

Refuses: A new required field "genre", when stored books have none.

### candidate_declares_no_identity

Each artifact states its own identity.

Refuses: A file with a kind and no identity.

### vocabulary_not_named_by_profile

The platform has the one kind vocabulary that its profile names.

Refuses: A second kind vocabulary beside the first.

### candidate_has_no_block_or_more_than_one

Each file holds exactly one machine block.

Refuses: A document with two machine blocks.

### block_part_missing_or_unlisted

A machine block has an envelope and a declaration, and nothing else.

Refuses: A block with a third part "notes".

### envelope_value_misfits_definition

Each value in an envelope has the form that its field asks for.

Refuses: An authority field that names a profile.

### declaration_field_not_defined_by_kind

A declaration uses only fields that its kind defines.

Refuses: A storage artifact with a field "color".

### relation_count_wrong

Each artifact has as many partners as its kind asks for.

Refuses: A door that no binding realizes.

### reference_to_superseded_identity

Nothing refers to an artifact that another one has replaced.

Refuses: A workflow that still names an authority that a newer one replaced.

### declaration_value_misfits_contract

Each value in a declaration has the form that its kind asks for.

Refuses: A loan length of "two weeks", when the field holds a whole number.
