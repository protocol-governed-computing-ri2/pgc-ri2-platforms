# PPKC_DEBUG_LOG_V0 — Kind contract: debug log

identity: `platform::PPKC_DEBUG_LOG_V0`

This contract sets the full rules for every `debug_log` artifact: whether the platform keeps a log
for support staff, what each line holds, how many lines it keeps, and who may read it. Construction
checks every such artifact against this contract, and refuses anything the contract does not allow.

| | |
|---|---|
| **Kind** | `kind_contract`, code `PPKC` |
| **Lane** | Platform policy |
| **Authority** | The platform authority |
| **Accepted by** | The platform architect |
| **Contract for** | `debug_log`, code `PBDL` |
| **Restates** | Evidence, Attestation and Provenance §2, which keeps what merely occurred apart from evidence |

## Identity

**Each artifact's identity takes the form `platform::PBDL_<NAME>_V<version>`.** `<NAME>` names the
platform it serves, such as `LOCAL_UNSIGNED`. The number after `_V` equals the `version` in the
envelope.

## Governance

**Each artifact always names what governs it:** the platform profile that judges it. It may never
write `governed_by: genesis`, even at genesis.

## The declaration

The declaration holds exactly these fields. Construction refuses any other field. The checklist item
that answers each field is in brackets.

| Field | Required | What it holds |
|---|---|---|
| `kept` | Yes | `not_kept`, or a mapping that says how the platform keeps the log (C12-1). See below |
| `provenance` | Yes | The seed and checklist items it came from. A trace field |

When the platform keeps a log, `kept` holds:

| Field | What it holds |
|---|---|
| `lines_at` | When the platform writes a line: `run_start` and `run_end` (C12-1) |
| `line_holds` | What each line holds: `time`, `public_operation`, `outcome`, `result_class` and `error`. A line never holds a run's inputs, its results or the caller's name (C12-1) |
| `keeps_lines` | How many of the newest lines the log keeps. It drops the oldest (C12-2) |
| `time` | How each line shows its time: `utc_iso8601_milliseconds` (C12-3) |
| `readers` | Who may read it: `operator_only`, or `platform_readers`, the callers the profile admits (C12-4) |
| `evidence` | Always `never`. The log's times differ on every run, so it stays outside snapshots, determination records and run cases |

## References

**The declaration has no reference fields.** The envelope's `governed_by` carries the profile that
judges it. `provenance` is a trace field. Construction records it without resolving it.

## Versions

**A change to any declaration field makes a new version.** Rewording the prose keeps the same
version.

## Projection

This kind has no projection of its own. Each artifact appears in the snapshot's kind index and
identity index.

## Machine block

```yaml
envelope:
  identity: platform::PPKC_DEBUG_LOG_V0
  version: 0
  kind: kind_contract
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by: genesis
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  contract_for: debug_log
  identity_rules:
    namespace: platform
    pattern: PBDL_<NAME>_V<version>
    name_characters: capitals_digits_underscores
    version_suffix_matches_envelope: true
  governance_assertion: required
  after_genesis_governed_by: platform_profile
  fields:
    kept:
      required: true
      holds: either
      options:
        - {holds: fixed, value: not_kept}
        - holds: mapping
          fields:
            lines_at: {required: true, holds: list, min_items: 1, of: one_of, values: [run_start, run_end]}
            line_holds: {required: true, holds: list, min_items: 1, of: one_of, values: [time, public_operation, outcome, result_class, error]}
            keeps_lines: {required: true, holds: number}
            time: {required: true, holds: one_of, values: [utc_iso8601_milliseconds]}
            readers: {required: true, holds: one_of, values: [operator_only, platform_readers]}
            evidence: {required: true, holds: fixed, value: never}
    provenance:
      required: true
      holds: mapping
      fields:
        seed: {required: true, holds: identity}
        items: {required: true, holds: list, min_items: 1, of: word}
  closed: true
  trace_fields: [provenance]
  versions:
    new_version_when: [any_declaration_field]
    same_version_when: [prose]
  projection: none
```
