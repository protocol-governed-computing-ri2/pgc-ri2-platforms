//! `platform::PBCS_MUTATE_EXTERNAL`: the one way a domain side effect changes the outside world on
//! this platform (C6-2: intent, receipt and reconcile; D23).
//!
//! The module receives one entry, as canonical JSON, from a domain side effect through the host. It
//! writes the intent to the `intents_and_receipts` log, appends the entry to the place the side
//! effect is bound to, and writes the receipt. The intent's line number in the log is its id, and
//! the entry carries it, so the runtime can reconcile an intent that has no receipt. The module
//! reads no clock, so the same entry on the same log gives the same lines.
//!
//! It follows RI-2's core-module interface: `memory`, `alloc(len)` and `run(ptr, len)`. It replies
//! with the place's answer:
//!
//! - `mutated` when the place took the entry;
//! - `unchanged` when the place already held what the entry asks;
//! - `not_mutated` when the place refused it;
//! - `unknown` when the place's answer does not say. The module writes no receipt for it, so the
//!   runtime reconciles the intent when it next starts, and nobody repeats the entry blindly.

#[link(wasm_import_module = "pgc")]
unsafe extern "C" {
    /// Append one line to the `intents_and_receipts` log. Gives its line number, or -1.
    fn log_append(at: u32, len: u32) -> i64;
    /// Hand one entry to the bound place. Gives 0 when it changed, 1 when it refused, 2 when its
    /// answer does not say, and 3 when it already held what the entry asks.
    fn target_append(at: u32, len: u32) -> u32;
}

#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: u32) -> u32 {
    let mut buf = Vec::<u8>::with_capacity(len as usize);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn run(ptr: u32, len: u32) -> u64 {
    let entry = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    let reply = mutate(std::str::from_utf8(entry).expect("the entry is UTF-8")).into_bytes();
    let (at, n) = (reply.as_ptr() as u64, reply.len() as u64);
    std::mem::forget(reply);
    (at << 32) | n
}

fn mutate(entry: &str) -> String {
    assert!(entry.starts_with('{') && entry.ends_with('}') && !entry.contains('\n'), "the entry is one JSON object");
    let intent = append_log(&format!(r#"{{"entry":{entry},"record":"intent"}}"#));
    if intent < 1 {
        return reply("not_mutated");
    }
    let line = format!(r#"{{"entry":{entry},"intent":{intent}}}"#);
    let outcome = match unsafe { target_append(line.as_ptr() as u32, line.len() as u32) } {
        0 => "mutated",
        2 => return reply("unknown"),
        3 => "unchanged",
        _ => "not_mutated",
    };
    append_log(&format!(r#"{{"intent":{intent},"outcome":"{outcome}","record":"receipt"}}"#));
    reply(outcome)
}

fn append_log(line: &str) -> i64 {
    unsafe { log_append(line.as_ptr() as u32, line.len() as u32) }
}

fn reply(outcome: &str) -> String {
    format!(r#"{{"outcome":"{outcome}","outputs":{{}}}}"#)
}
