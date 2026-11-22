# PBDL_LOCAL_UNSIGNED_V0 — Debug log: local unsigned

identity: `platform::PBDL_LOCAL_UNSIGNED_V0`

This artifact describes the debug log support staff read to troubleshoot a run on the local
platform. It describes behavior. The platform profile judges it.

| | |
|---|---|
| **Kind** | `debug_log`, code `PBDL` |
| **Lane** | Platform behavior |
| **Authority** | The platform authority |
| **Proposed and accepted by** | The platform architect |
| **Governed by** | `platform::PPNP_LOCAL_UNSIGNED_V0` |
| **Seeded from** | `platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0`, items C12-1 to C12-4 |

## The log

**The platform writes a line when each run starts, and one when it ends.** The start line names the
public operation. The end line adds the outcome and its result class, and marks an error when the
run ends in a failure outcome or the platform cannot finish it. No line holds a run's inputs, its
results or the caller's name. (C12-1)

**The log keeps the newest 10,000 lines, and drops the oldest.** (C12-2)

**Each line shows its time in UTC, ISO 8601, to the millisecond.** (C12-3)

**Only the operator reads the log**, with a tool on the same machine. (C12-4, A-9)

**The log is never evidence.** Its times differ on every run, so it stays outside snapshots,
determination records and run cases.

## Machine block

```yaml
envelope:
  identity: platform::PBDL_LOCAL_UNSIGNED_V0
  version: 0
  kind: debug_log
  governance:
    authority: platform::PPAU_PLATFORM_V0
    governed_by:
      - platform::PPNP_LOCAL_UNSIGNED_V0
    proposed_by: platform_architect
    accepted_by: [platform_architect]
declaration:
  kept:
    lines_at: [run_start, run_end]
    line_holds: [time, public_operation, outcome, result_class, error]
    keeps_lines: 10000
    time: utc_iso8601_milliseconds
    readers: operator_only
    evidence: never
  provenance:
    seed: platform::SEED_BEHAVIOR_LOCAL_UNSIGNED_V0
    items: [C12-1, C12-2, C12-3, C12-4]
```
