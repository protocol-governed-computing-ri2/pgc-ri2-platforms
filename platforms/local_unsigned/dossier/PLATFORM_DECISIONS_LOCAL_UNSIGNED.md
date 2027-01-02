# PLATFORM_DECISIONS_LOCAL_UNSIGNED

identity: `platform::PLATFORM_DECISIONS_LOCAL_UNSIGNED` · ledger `platform::PLATFORM_LEDGER_LOCAL_UNSIGNED`

Each entry records one answer the designer confirmed. `carried` entries came from the platform's
checklist, which the entry names with its commit, and hold the designer's notes beside each choice.
The machine refuses a ledger answer whose digest has no entry here.

```yaml
- question: P-1
  cr: 0
  answer_digest: 46f0e61d8904971ed5f74cbd2f694b6075c5c28c21ab94acab67da0dd08d92a8
  designer_said: "This checklist defines a local unsigned platform: one machine, no signing key, evidence kept on the machine."
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-1
  cr: 0
  answer_digest: f1013c77fc5fd7cb3c7f2faf8adc2f43666f8ecdc2ab4bf20f658c781794030f
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 0
  answer_digest: 5a1e71582f77b0e0651d395515b8a4c21b68b3ff74f31b5f1f8292028be6ab90
  designer_said: The owner approved slice 2's service request design, which adds the service contract, DBSC.
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-3
  cr: 0
  answer_digest: fcf8f093e792d2e7a71947e02cddb124a26bf78de1c190c14d865e8cf5702cc4
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-4
  cr: 0
  answer_digest: 2160952aaeff3f9fca653b901b3d353b20b8fdfb6b576f7929f424c683be18e8
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-5
  cr: 0
  answer_digest: a3d4a642d3259b4998fc16bd7e3ef833560609c98aebcdf9538e8b7beb0d3e1a
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-6
  cr: 0
  answer_digest: a5cca7a46e7b0bd554b0ead84ec66adc3a0a75ef46ef2172caaa21b8b2a50bf0
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-7
  cr: 0
  answer_digest: c3000371aa6e6a03e9a1b1e0a4bff75d8247ad8226da1c7be7a69df3d8264bec
  designer_said: Acceptance recomputes integrity from every artifact's bytes. A checker that needs a third party's signature must use another platform.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-8
  cr: 0
  answer_digest: b095630059fb923ad22dc4cff6cc853e08be86f181d2c04db5deeeed81537248
  designer_said: The platform writes evidence into the sealed snapshot and into each run's trace, and deletes neither.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-9
  cr: 0
  answer_digest: 0bf6ebff92370655b787bb7615da45d6339faf115cc800b555f4bc98918d2a46
  designer_said: The operator reads with a tool on the same machine. No other caller exists to admit.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-10
  cr: 0
  answer_digest: 04a06452677210a3cdaec376fd5ebbca1714cb7af9e62bf5cce1644310a9086a
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-11
  cr: 0
  answer_digest: 61cbef03d9fe932bf99992b4ab1a54b4205ec095b3010181743758344e349e56
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-12
  cr: 0
  answer_digest: 8ea4ef4442c03d832e5afc33e2b5211046f867d754763db44d3e683352e210bc
  designer_said: "One rule covers all five: a declaration supplies every fact construction needs. Nothing arrives at build time."
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-13
  cr: 0
  answer_digest: 6c76a9331e7f5ff9db2754d119a61395717be0c0877d0d8bd462197dff961e4c
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-14
  cr: 0
  answer_digest: 6c76a9331e7f5ff9db2754d119a61395717be0c0877d0d8bd462197dff961e4c
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-15
  cr: 0
  answer_digest: 2ccd34373efdffdae3c168330fc65a5b55a258a9340973c4caaab6229ce81e6f
  designer_said: A second person still has to accept profile changes. A profile change needs the platform architect and a domain-side party, and today one person holds both roles.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-16
  cr: 0
  answer_digest: 47934de79024353c10188910f122297cb9fffed84247bd6b773430349ea9b1d1
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-17
  cr: 0
  answer_digest: 959d02a983907050ad7d3452a9543743947fdea0caac658c9ee3202a34a78da5
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-18
  cr: 0
  answer_digest: 78c46a84f73e3ca6a49c2bdeef95e5697b8c3bd392bd04435456b50ae5ad18b2
  designer_said: The platform supports transformation without requiring it. Other domains, such as `collatz_conjecture`, are neither required nor excluded.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-19
  cr: 0
  answer_digest: d2c53d81ba1991d4c138e8c2b38189f3f8fd4b82dcf60a889939ab816cb41fea
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-20
  cr: 0
  answer_digest: c766c0a4e6b29cb9b02cb13177292c3d3520833362cf6ee0f36c0a5ca6457e3e
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-21
  cr: 0
  answer_digest: 78255af6312f76b752c0504b0b7e7b205c913302390bc987110616dce0e0ded6
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-23
  cr: 0
  answer_digest: 4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-1
  cr: 0
  answer_digest: c6b0b0a1b8bd6f376e1f505aabaa608b62776b9efabf4fb234f54805f90c9a7d
  designer_said: One machine, no signing key, evidence kept on the machine.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-2
  cr: 0
  answer_digest: b57592e2402dd49052e5bd715203496bd848fc8997031c0eec8f1b265c4723a5
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-3
  cr: 0
  answer_digest: 035f42dc38b6a8dfab8735288d2f7830f8fd7894148302cfa4db9ce8aec023c3
  designer_said: One worker has no partner to take over its work.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-4
  cr: 0
  answer_digest: 4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945
  designer_said: The platform holds no signing key, and nothing outside the machine can reach it.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-5
  cr: 0
  answer_digest: 178f16ca62971fcdb80abc3f88e283261b33b29525e92e632820a4311aee1100
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-6
  cr: 0
  answer_digest: 465cda2ea924ab8bf0604ea2370c0d2b75608b0f1539e7d1d395a1713c71fde5
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-7
  cr: 0
  answer_digest: 4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-8
  cr: 0
  answer_digest: 298531387d82f88a620a260c0fe7473e37ff150a116651684486a1f9eb4a4db3
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-9
  cr: 0
  answer_digest: 4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945
  designer_said: One machine has nothing to distribute.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-10
  cr: 0
  answer_digest: 5acef923ee71bc5e25db9887343298cd16c035a802923db872c03dbf8a417caf
  designer_said: Only the platform declares such a fact. Each capability that reads one declares it as a capture. A clock or a random value comes from the answers that need one.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-11
  cr: 0
  answer_digest: 4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-12
  cr: 0
  answer_digest: cd5317dca2a114f1bce624cbdf00f6c60ced3b5880e7fdf00e9fceee791e1de5
  designer_said: This profile describes one environment, so it cannot claim equivalence with another.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: B-13
  cr: 0
  answer_digest: 8c96d95bf8bc11435163ac32ab87f3ee0a50889c0f3f39775e2d173148fc597b
  designer_said: One machine hosts a worker and the evidence store, and nothing else.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C1-1
  cr: 0
  answer_digest: 8c96d95bf8bc11435163ac32ab87f3ee0a50889c0f3f39775e2d173148fc597b
  designer_said: Both roles run on the one machine.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C1-2
  cr: 0
  answer_digest: 7b6dfcece4330e8ab78e1dbec6374eae5cebd7a16190248f52877cfca1fca357
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C1-3
  cr: 0
  answer_digest: e55ce78094931646313850d13da35bdc1df9569070d5bf781438e5e3375adf79
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C1-4
  cr: 0
  answer_digest: 8135558935c9e58da015a843ac63a74761c6d6643b7427b8cfcf09d9509ca376
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C1-5
  cr: 0
  answer_digest: 30a0924a3360be687d1df9fcbbfdff62c01bc0fd14036ab9076cf7f451568666
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C1-6
  cr: 0
  answer_digest: 0db043b50c6500be2837c2d2ecf099f4f4e9c6c09fc2482f1c9c03180f63ffd1
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C2-1
  cr: 0
  answer_digest: c0ccabb2293552f3b5e810fbb3c6e8678ed45e6cce2660218d2231c575137304
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C2-2
  cr: 0
  answer_digest: 69f343ff557a4fafca105fc5047e1d3f702e8a4be69d8320c9d08e97b48c63db
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C2-3
  cr: 0
  answer_digest: 48c4ee8f1739566a5ab22826f6409654a11b3e7b014f0ec17fc8bef69ac2fba4
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C3-1
  cr: 0
  answer_digest: 25e5670bff1f2000980ab5e7bda2766b440617cbd2611d8e24f8ec6c3bf382ff
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C3-2
  cr: 0
  answer_digest: aebddffc7835416ae4bedd6d0cda9df7d240274971425f9d15657d3592b87364
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C3-3
  cr: 0
  answer_digest: e9ffbcd5179a4ecb1c4a278b1ccba517b56340c59b885601d4de1d3db1a1de6a
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C4-1
  cr: 0
  answer_digest: 04a06452677210a3cdaec376fd5ebbca1714cb7af9e62bf5cce1644310a9086a
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C4-2
  cr: 0
  answer_digest: fde4fd7ed41ceaca0bb4dd992689be31fbb02f2252738d0212604a2a0400fec4
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C5-3
  cr: 0
  answer_digest: 4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C6-1
  cr: 0
  answer_digest: 7daf5f43df21c570ea453369aa809d9d1528b9c0e0036a3c8f22fe8f7a8da0c7
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C6-2
  cr: 0
  answer_digest: 2b989a6417d0eb8e1ebe12d0226b9dec8764c64707232bac3a3409a4d34af10b
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C7-1
  cr: 0
  answer_digest: 4d42ec262417ac368af05e1194681b023573309623a143416790e138438961c3
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C7-2
  cr: 0
  answer_digest: b8cfa6e7dab53fe51f0e23921337ec92cd5a7aef5cd9b082a1f0539f0fbc6417
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C7-3
  cr: 0
  answer_digest: 238a08572425dd1422c6f43bc5a9a7ef0b75c6c7d64469225b603968fd195344
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C8-2
  cr: 0
  answer_digest: e2a64036d27c3fc9b54d216f660dea22ea53eb66475c37316abe12553c4c3d49
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C9-1
  cr: 0
  answer_digest: 8ebe95b622c2bd2103009aaafa7f56a4f22c23462e58f6c5112dc1bba5a0aaf0
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C9-2
  cr: 0
  answer_digest: 3ef90cd3cb21bf495a15e2dd850cced17d43d28477e03ed166428d825e2e2321
  designer_said: Each evidence record carries the digest of the one before it, so any edit to the log shows. A hash chain needs no key, so it fits a platform with no trust root (A-7).
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C10-1
  cr: 0
  answer_digest: 04a06452677210a3cdaec376fd5ebbca1714cb7af9e62bf5cce1644310a9086a
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C11-1
  cr: 0
  answer_digest: 68adff97c286dc5be3c2aa45488794aab60f022e4d268b6a79dd160d0d12e63e
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C11-2
  cr: 0
  answer_digest: 425e95ca46c3952f4e58f6e7951d42a78f57de51cf7b43e96c752b103d7ef604
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C12-1
  cr: 0
  answer_digest: 4df6b6a3ebae7739fc3c6b7dd2157d6569dd132f02ab069ea41eedd23b3b13ee
  designer_said: The start line names the public operation. The end line adds the outcome and its result class, and marks an error when the run ends in a failure outcome or the platform cannot finish it. No line holds a run's inputs, its results or the caller's name.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C12-2
  cr: 0
  answer_digest: cb53f8be69b74cb4d014516cf63dab62c6573ad588f640e0eabb02c9439a5be2
  designer_said: The log keeps the newest lines and drops the oldest, like `dmesg`, so it needs no cleanup.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C12-3
  cr: 0
  answer_digest: d2e29702a84905377238523e9db95612905b145211033737266bfcc5e0559b8a
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: C12-4
  cr: 0
  answer_digest: 404cd5b671519bef63fa48677fdc54d78667103432005d22600828dbd11bc9b0
  designer_said: Ticked in the checklist, with no words beside the choice.
  confirmed_by: the platform designer
  confirmation: carried
  carried_from: "pgc-ri2-platforms 4625580, local_unsigned/dossier/CHECKLIST_LOCAL_UNSIGNED_V0.md"
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 1
  answer_digest: bbdfe8a36265ad04a94db63fd7f0cece041e076630c5c848d74f70ae8d4b4447
  designer_said: >-
    Build the change request tools first, then make this change as platform CR_1; only
    local_unsigned admits object types and link types. Confirmed the worker's proposal to add DPOT
    object type and DPLT link type to the kinds the platform admits, for the webmail semantic model.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C13-1
  cr: 2
  answer_digest: 6c76a9331e7f5ff9db2754d119a61395717be0c0877d0d8bd462197dff961e4c
  designer_said: >-
    Approved the request log plan: the runtime appends one content-free entry per request that reaches the domain, committed in the same transaction as the run's changes. Requests refused before the domain runs stay in platform evidence only.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C13-2
  cr: 2
  answer_digest: 05592f1cccacaaa5515c40046a947036743d1be8844e728f8277db32209249a8
  designer_said: >-
    Approved the request log plan: the runtime appends one content-free entry per request that reaches the domain, committed in the same transaction as the run's changes. Requests refused before the domain runs stay in platform evidence only.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C6-1
  cr: 0
  answer_digest: c86f44ef1c4da704391e9facfb69e05f4719bbf1e44edb73a5fe7045af11d445
  designer_said: >-
    Step 2, approved with "go, proceed with steps 2 to 4": the platform may read the outside world as well as change it, so webmail can read a Gmail inbox.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: B-6
  cr: 0
  answer_digest: 6a91a0641b5538c49ce44669a3b13dad0f91191a278711fdec1cc1f9961eb273
  designer_said: >-
    Step 2, approved with "go, proceed with steps 2 to 4": a call to an outside system ends after 30 seconds, and the run records its outcome as unknown.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C6-3
  cr: 0
  answer_digest: fce5e238002fdc3b237a96d6cc95f7d5b24dafb927cfed3c522964675e6b8a18
  designer_said: >-
    Step 2, approved with "go, proceed with steps 2 to 4": an effect may reach local places and mail servers. A mail server is one mailbox, read over IMAP and sent from over SMTP, both under TLS.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C6-4
  cr: 0
  answer_digest: 8b55a1b185bdb32c0cfdce3de216f9f029b40772a70994aa2abe04e5a3431331
  designer_said: >-
    Step 2, approved with "go, proceed with steps 2 to 4": the app password lives in a local secrets file the first-start page writes. It never enters the snapshot, the ledger, the evidence or any request.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C6-5
  cr: 0
  answer_digest: a6a90c65ee12d888406f1648d4562dd45eaf089cf01321cc09793f0ac6648902
  designer_said: >-
    Step 2, approved with "go, proceed with steps 2 to 4": records hold message ids, counts and outcome codes, never message content.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C6-6
  cr: 0
  answer_digest: d7d1e9ef2165eb80d68775050a161705c99b10ae395f4f49d7182e76b324fbdb
  designer_said: >-
    Step 2, approved with "go, proceed with steps 2 to 4": run cases use a local stand-in mail server, so they stay deterministic. Live Gmail is a manual smoke test.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 0
  answer_digest: e85b8f97152b6c90a8289e4d821a21263d50e97ba4bcd10b2d3b7357662f9225
  designer_said: >-
    D41, approved with "I agree introducing DExx (there is one artifact RB) and PERB" and "go ahead with step 1, three proposals": the runtime binding leaves domain behavior. DBRB becomes DERB, the domain execution runtime binding, and the platform gains PERB, the platform execution runtime binding.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-24
  cr: 0
  answer_digest: 26ace4e48321c9f084a82a621ec3e698a93e2de0a988f752f7072773b44565fc
  designer_said: >-
    Chosen in session for the authorization leak: "Operator token". The operator reads with a token that only the operator's account can read, and the inspector refuses any reader without it.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-25
  cr: 0
  answer_digest: 8b7fb7df5c030b937df3bf19cf5e033d9d4dc2e4821852d743e738978391b436
  designer_said: >-
    Chosen in session: "Architect platform, designer domain". The platform architect proposes platform changes, and a domain designer proposes domain changes. Construction refuses any other proposer.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-25
  cr: 0
  answer_digest: a77f66f76bf3314dd89ff3f053030725c74bce14711ccfde32ac2e5dd5afbb67
  designer_said: >-
    "map old role names to new roles, unify owner spelling" and "go ahead" (design 2c). A
    forward-deployed business architect proposes domain changes in place of the domain designer.
    The platform architect still proposes platform changes, and a federation steward federation changes.
  origin: designer_supplied
  confirmed_by: the owner
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-26
  cr: 0
  answer_digest: b9ae2502eb39bceb2002f6bc3eb67556ad45bc0da7841055ddad15bd3eee3877
  designer_said: >-
    The operator alone reads, as A-9 says. Declared in session so that standing names a stated set (CA-13).
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 0
  answer_digest: 232c8b07faae70ac19996ee36d83ec07d48b71859f85f5474121e364297182aa
  designer_said: >-
    D46, chosen in session for idea P25: "B: actors only". The platform admits PBAC, the platform actor. Each reader class A-26 names becomes a declared platform actor, and the profile's readers name those actors.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C14-1
  cr: 0
  answer_digest: 6c76a9331e7f5ff9db2754d119a61395717be0c0877d0d8bd462197dff961e4c
  designer_said: >-
    PGSpec-RI1 take-2 D-45, R-1, approved with "accept Q-20 and implement R-1": the platform offers a third door, PBCS_KEYED_HASH, which hashes a value with HMAC-SHA-256 under a secret only the domain's service holds, kept in a local secrets file for each domain, state/platform/secrets/<domain>.secret, outside every snapshot, ledger, request, record and evidence. Only a domain side effect that names the door reaches it; a transform never sees the secret.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C14-2
  cr: 0
  answer_digest: ca1cd7af2a2b0ebd6e19a3a30951500617e7610773da1036405934f6875a42cb
  designer_said: >-
    PGSpec-RI1 take-2 D-45, R-1, approved with "accept Q-20 and implement R-1": the platform offers a third door, PBCS_KEYED_HASH, which hashes a value with HMAC-SHA-256 under a secret only the domain's service holds, kept in a local secrets file for each domain, state/platform/secrets/<domain>.secret, outside every snapshot, ledger, request, record and evidence. Only a domain side effect that names the door reaches it; a transform never sees the secret.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 0
  answer_digest: 364d0a8923f24579fd6c3ce51f21418bbd64b49fe9b15fba95db50e4de6e0e37
  designer_said: >-
    Merge IN_ into WF_: "Since we always have 1:1 correspondence between WF_ and IN_ I plan to consolidate them both as WF_ and blow away IN_." The platform no longer admits DBIN, the intent. Each workflow carries its intent as a section (design 02_design_domain_atom.md §15).
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 0
  answer_digest: 6e7bdf8373cabf6da2a80943c29fa0fe5b751105f4c2a5935e7d428efc7cde29
  designer_said: >-
    Slice 1, agreed D1 to D5 and "go ahead with steps 1 to 3 as one batch": the platform admits DPSD, the subdomain. A subdomain owns a domain's record types; each object type, link type and workflow names its one subdomain (paper 03_spec_subdomain_and_state_atom.md, laws M1 to M6). The designer renamed module to subdomain: "rename to subdomain with DPSD, keep M1 to M6".
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C10-1
  cr: 0
  answer_digest: 38adf7432947cfc9cf6818ad865090dc79a889545308506435da0fab56dad9ef
  designer_said: >-
    Slice 2a feature 3: "yes, margin 4, go with the two-pass build". Each domain binding declares its component's fuel budget. The machine sets it to the most fuel the component check measures across its runs, times the margin the platform's BUDGET declares, and the run cases then run under those budgets.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C15-1
  cr: 0
  answer_digest: 49e9fcfb5617aad332d56d58ffd0c7020d29ec1d0d0a03b7d7c47f268820acf3
  designer_said: >-
    Slice 2b plan, decision 2b-3, approved with "go with A, web_wallet, start step 1": C15-1 asks for the partition count, with one option for now: one. One partition runs every event in commit order on one worker, and slice 4 raises the number.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C15-2
  cr: 0
  answer_digest: 6688889cb7c04bc82356b104bba40412e5d90a25a0c2367432f4f0495889c3ea
  designer_said: >-
    "Once". The listener parks a delivery on its first stop, such as a closure failure or a spent budget. A refusal is a declared outcome, so it completes the delivery and never counts.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: C15-3
  cr: 0
  answer_digest: 3d36e78dcd746b8d588c00eaf1b93a4d6bd589fb1f221549b51ba83b47f9eb1c
  designer_said: >-
    Slice 2b plan, decision 2b-3, approved with "go with A, web_wallet, start step 1": C15-3 asks who releases a parked event: the operator. The release delivers the parked event, and the events about the same record that wait behind it follow in order.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 0
  answer_digest: c72a4a9726a7b7ab8980c729859aa336b602d28afdec94c9dad31c7d48124c65
  designer_said: >-
    Slice 2b plan, decision 2b-3, approved with "go with A, web_wallet, start step 1": the C15 answers seed a new platform behavior kind, PBLS, the listener. The platform admits it beside the budget.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 0
  answer_digest: 2f8902fa5faf5fb3a6e3233cc7f1b58130a5e04c227e9027c086724d7ded9955
  designer_said: >-
    Slice 3 step 3a, approved with "Go for it in one sweep" on the plan: a fifth lane, federation policy (FP), whose manifest kind reads FPMF. The platform admits FPNP federation profile and FPMF federation manifest.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-25
  cr: 0
  answer_digest: d61807076ddfdb4c62339391f9fb5f70e23d36946064f9d81550b08882337370
  designer_said: >-
    Slice 3 step 3a, approved with "Go for it in one sweep" on the plan, whose federation steward proposes each manifest version. A federation steward gains standing to propose a federation change.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 0
  answer_digest: 0cdcb2177b071097aa05250317b5b8d6a723285f39be0f2add7bc8abb0b89097
  designer_said: >-
    Slice 1 sweep 1, approved with "approve PBSW shape, go ahead": the platform admits the state workflow, PBSW, the eight workflows that alone read and change records and record types (D104).
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 0
  answer_digest: 4b557fd157482d71b3dc78ffb48037677f64686a3edaa58c30d72f86f37f7feb
  designer_said: >-
    Slice 2 step 3.3, approved with "yes, write the design patch for the security binding" and "start stages A to E for the security binding": the platform admits DESB, the domain security binding, which holds the grants that let each workflow start.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 0
  answer_digest: 2140b455489c027b5c2784e47a6e85e30eb5d03b2dd0ecaf276c7cc237e731d0
  designer_said: >-
    Approved with "yes, do the interaction binding move next" and "I would prefer PEIB": the interaction binding moves to the platform binding lane, with the code PEIB, since it ties the boundary to the protocols that reach it.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-5
- question: A-2
  cr: 0
  answer_digest: 613c44997d60378447aee0e1073aa5ff3936328f6e17d5e8a4586033476ea8f1
  designer_said: >-
    Approved with "I accept all recommendation in rebaseline plan", whose step 2 says the federation states the duty to forget in a constitution of its own, "which is a new kind": the platform admits the kind federation constitution, with the code FPCN.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: A-2
  cr: 0
  answer_digest: a7b4f0b0b15d60b799f62ee86d4f52ea5495d3b5537a380ba248dd0425cdd3f5
  designer_said: >-
    Approved with "I accept all recommendation in rebaseline plan" and "proceed with group 5.1 once regression passes". Group 5.1 takes the names and codes of the canonical vocabulary (R28), and adds the kinds it lists (R29): the outside system, the identification, the evidence obligation. The pure door joins the door.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: A-27
  cr: 0
  answer_digest: cde41f6f13240d71446a169aca1c8e92fefbf43192ac837c5d7aec2564619f23
  designer_said: >-
    Approved with "I accept all recommendation in rebaseline plan" and "proceed with group 5.1 once regression passes". Group 5.1 lets a platform profile state the call forms it admits (R27): this platform admits all three, a state operation, a component contract and a service request.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: B-14
  cr: 0
  answer_digest: e676f47b919a18c96cc1be8131094a8d439bbf43e504b1fdd3cb5cd9093c8b74
  designer_said: >-
    Approved with "I accept all recommendation in rebaseline plan" and "proceed with group 5.1 once regression passes". Group 5.1 says what the platform takes on trust about its environment (R27): the clock, and whoever runs the machines.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: C6-7
  cr: 0
  answer_digest: c62049a28aacae9a366a9c5d6058fc0dc388859db79f8d332a8873e85ff9cceb
  designer_said: >-
    Approved with "I accept all recommendation in rebaseline plan" and "proceed with group 5.1 once regression passes". Group 5.1 says what each outside system's answers are trusted for (R12): its own word about what it did and what it holds, where the platform reaches one, and nothing where it reaches none.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: B-14
  cr: 0
  answer_digest: e676f47b919a18c96cc1be8131094a8d439bbf43e504b1fdd3cb5cd9093c8b74
  designer_said: >-
    Approved with "approved, inspector stopped, proceed with final regression", in answer to the question whether the platform's eight trust decisions stand as worded. This answer gives two of them: the clock of the machine, and the people who run the machines.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: C6-7
  cr: 0
  answer_digest: c62049a28aacae9a366a9c5d6058fc0dc388859db79f8d332a8873e85ff9cceb
  designer_said: >-
    Approved with "approved, inspector stopped, proceed with final regression", in answer to the question whether the platform's eight trust decisions stand as worded. This answer gives two of them: the mail server, and the local place that keeps a log.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: C7-2
  cr: 0
  answer_digest: c97b60f3ca4f9bd807cc754f7a831aca0ba6a4ae956da52ff186c26cb2993ada
  designer_said: >-
    Approved with "I accept all recommendation in rebaseline plan". Its group 5.2 asks each identification to state its real method (R1), and the boundary said that a caller declares who they are. This answer names the three methods the platform's own interfaces use: a link mailed to the caller's address, a key each member holds, and a sign-in through a member.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: C7-2
  cr: 0
  answer_digest: c97b60f3ca4f9bd807cc754f7a831aca0ba6a4ae956da52ff186c26cb2993ada
  designer_said: >-
    Approved with "approved, inspector stopped, proceed with final regression", in answer to the question whether callers are known by a mailed link, a member's key, or a sign-in through a member. The entry before this one rests on the acceptance of the rebaseline plan, and this one on the designer's own answer to this question.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: A-24
  cr: 0
  answer_digest: 26ace4e48321c9f084a82a621ec3e698a93e2de0a988f752f7072773b44565fc
  designer_said: >-
    Approved with "approved, inspector stopped, proceed with final regression", in answer to the question whether whoever reads the token file acts as the operator, with another look when a second person operates the platform. The answer stays as it was, and the operator's identification now states this trust.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: C15-4
  cr: 0
  answer_digest: c33e98c5dfb8425ac1af598bb91a13ad6e40bd10aefe84af317f23a1011ad391
  designer_said: >-
    "continue with group 5.3, 30 days ok", in answer to the proposal that a request identity stays good for 30 days. After that the platform refuses a repeat, and never runs it as a new request.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: C11-2
  cr: 0
  answer_digest: 3a99b10152cc5816b042cd8271afbb82f1a8b4fa556cf72136091426c147b0f6
  designer_said: >-
    "I accept all recommendation in rebaseline plan", whose change R14 corrects the earlier answer, "no schema changes allowed". The design and the runtime already allowed the safe changes.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: C11-2
  cr: 0
  answer_digest: 3a99b10152cc5816b042cd8271afbb82f1a8b4fa556cf72136091426c147b0f6
  designer_said: >-
    "C11-2 confirmed for both platforms"
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: A-2
  cr: 0
  answer_digest: 1124ebbefe4d22b14ae245b1f48e2548abce02a319a448197654abe9ffabce25
  designer_said: >-
    "like to rename Link -> Relation", "So DPLT -> DPRL since DPRT is takn by Record Type". The designer left it to do with other changes, and it comes with the change that makes RI-2 follow the standard's `v2`. The list of kinds is the same, under the new name and code.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: A-2
  cr: 0
  answer_digest: 90a9ddc586f0f10cd08cbc702409755792c04fbf6c62d5aaed8f76b265ed0c7b
  designer_said: >-
    Approved with "accept your plan and recomemndation" and "Procced with first subtask and complete in one sweep", in answer to the design for dev/13, whose first decision folds the start paths, the outcomes, the grants and the event into the workflow. The four kinds they had leave the vocabulary.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: A-27
  cr: 0
  answer_digest: b4f95fc19f4587d9ac2d125e380bd37e506b9e0917a5606b06e3e1282a81ca7b
  designer_said: >-
    Approved with "accept your plan and recomemndation", in answer to the design for dev/13, which folds the check contracts into the workflow. A check step then names the condition evaluator itself, so it takes a form of its own. The worker worked out this answer.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: C3-4
  cr: 0
  answer_digest: 40d7b015e923eb49ae72639b2abebb2e6e2c460cef1338a298716276c4f14cf6
  designer_said: >-
    Asked in session: "can we switch Sqlite storagwe to json storage to simply my inspection with ability to pick either one defaulting to json in a visible way to maintain a declaritive paradigm". The worker worked out the question, its two options and its default, JSON files.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: A-2
  cr: 0
  answer_digest: 4351c540f36179a7961e66059890673bfa3a1ae6264e3d86860a70161033928c
  designer_said: >-
    Approved with "Can you implement in one sweep", in answer to the design for dev/13 that names the fragments and folds the component contract into its transform or side effect. The kind it had leaves the vocabulary.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: A-2
  cr: 0
  answer_digest: f88981c43a00e941ccda91f420818db334fc61123ebf016d03a548dec6988251
  designer_said: >-
    "names approved, adopt the fold". The owner adopted the operating model, PBOM, in place of placement, scheduling, recovery, external effects, debug log, evidence store, budget, delivery, and change and versioning. Every other kind stays.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: C3-1
  cr: 0
  answer_digest: 91ab450746c3cc69501247219d744a2cea1cf8698d3047840c2e6bb14c307079
  designer_said: >-
    "field proposals accepted, add them in one reseal". The owner accepted the results for the 20 platform fields that nothing read. The class registry leaves this answer, because it serves no store. Eleven questions leave the template: C1-2, C1-3, C2-2, C2-3, C3-2, C3-3, C6-4, C6-6, C9-1, C11-1 and C11-2. Options without code leave C1-4, C2-1, C6-5, C9-2, C10-1 and C12-4. Every other answer stays.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: A-8
  cr: 0
  answer_digest: c48ac286948f80e0b33d314e2aa9e8c2221dad84cf348ae1875b40418890af7c
  designer_said: >-
    "pushed, plan approved, build the profile checks". The owner approved a plan that allows only what the code does. Nothing deletes evidence, so the question takes one option, and the answer keeps its meaning: indefinitely.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: A-10
  cr: 0
  answer_digest: 6c76a9331e7f5ff9db2754d119a61395717be0c0877d0d8bd462197dff961e4c
  designer_said: >-
    "A-10 yes confirmed, bring it in once regression passes". The answer was no, and the inspector records the reader of every read.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
- question: A-25
  cr: 0
  answer_digest: 7b12cbf20faac7f2a51b2ffb0e7044625774cafcfd947645967f4a8062929a1a
  designer_said: >-
    "all recommendations accepted". One recommendation named the role that proposes for a federation the system architect, in place of the federation steward. The same roles propose as before.
  origin: designer_confirmed_translation
  confirmed_by: the platform designer
  confirmation: explicit
  worker: Claude, model claude-opus-5-6
```
