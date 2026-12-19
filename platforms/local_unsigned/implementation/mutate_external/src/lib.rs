//! `platform::PBCS_MUTATE_EXTERNAL`: the one way a domain side effect changes the outside world on
//! this platform (C6-2: intent, receipt and reconcile; D23, D131).
//!
//! The module receives one entry from a domain side effect through the host, wrapped with the
//! entry's digest and its key: `{"digest":<64 hex>,"entry":<entry>,"key":<64 hex>}`. The run's
//! cause fixes the key, so a run that runs again after a stop hands the same entry under the same key.
//!
//! - **A key whose intent has a receipt of `mutated` or `unchanged`** replays that outcome. The
//!   module writes nothing and hands nothing to the place, so a run that restarts after its side
//!   effect sends once.
//! - **A key whose intent has no receipt** hands the entry to the place again under that intent.
//!   The place checks the key first, and keeps an entry it already holds.
//! - **Any other key** gets a new intent.
//!
//! The intent keeps the entry's digest and key, and the entry's `asks` when it has one. It never keeps
//! the entry itself, so an address or a text in the entry stays out of the log (SF-06). The module
//! hands the place `{"entry":<entry>,"intent":<id>,"key":<key>}`, and writes the receipt with the
//! intent's id and key. The intent's line number in the log is its id. The module reads no clock, so
//! the same entry on the same log gives the same lines.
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
    /// What the log holds for one key, as `{}`, `{"intent":<n>}` or `{"intent":<n>,"outcome":"<o>"}`,
    /// written into this module's memory through `alloc` and packed as `run` packs a reply.
    fn log_find(at: u32, len: u32) -> u64;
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
    let wrapped = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    let reply = mutate(std::str::from_utf8(wrapped).expect("the entry is UTF-8")).into_bytes();
    let (at, n) = (reply.as_ptr() as u64, reply.len() as u64);
    std::mem::forget(reply);
    (at << 32) | n
}

const HEAD: &str = r#"{"digest":""#;
const MIDDLE: &str = r#"","entry":"#;
const KEY: &str = r#","key":""#;

fn mutate(wrapped: &str) -> String {
    let n = wrapped.len();
    assert!(n > HEAD.len() + 64 + MIDDLE.len() + KEY.len() + 66 && !wrapped.contains('\n'), "the entry is one wrapped JSON object");
    let (digest, rest) = wrapped[HEAD.len()..].split_at(64);
    assert!(wrapped.starts_with(HEAD) && rest.starts_with(MIDDLE) && wrapped.ends_with("\"}"), "the host wraps the entry with its digest and key");
    let key = &wrapped[n - 66..n - 2];
    let entry = &rest[MIDDLE.len()..rest.len() - KEY.len() - 66];
    assert!(rest[rest.len() - KEY.len() - 66..].starts_with(KEY) && entry.starts_with('{') && entry.ends_with('}'), "the entry is one JSON object");

    let found = find(key);
    for done in ["mutated", "unchanged"] {
        if found.contains(&format!(r#""outcome":"{done}""#)) {
            return reply(done);
        }
    }
    let open = found.strip_prefix(r#"{"intent":"#).and_then(|r| r.strip_suffix('}')).and_then(|r| r.parse::<i64>().ok());
    let intent = match open {
        Some(id) => id,
        None => {
            let asks = entry.strip_prefix(r#"{"asks":""#).and_then(|r| r.split('"').next())
                .map(|a| format!(r#""asks":"{a}","#)).unwrap_or_default();
            append_log(&format!(r#"{{{asks}"digest":"{digest}","key":"{key}","record":"intent"}}"#))
        }
    };
    if intent < 1 {
        return reply("not_mutated");
    }
    let line = format!(r#"{{"entry":{entry},"intent":{intent},"key":"{key}"}}"#);
    let outcome = match unsafe { target_append(line.as_ptr() as u32, line.len() as u32) } {
        0 => "mutated",
        2 => return reply("unknown"),
        3 => "unchanged",
        _ => "not_mutated",
    };
    append_log(&format!(r#"{{"intent":{intent},"key":"{key}","outcome":"{outcome}","record":"receipt"}}"#));
    reply(outcome)
}

fn find(key: &str) -> String {
    let packed = unsafe { log_find(key.as_ptr() as u32, key.len() as u32) };
    let (at, n) = ((packed >> 32) as usize, (packed & 0xffff_ffff) as usize);
    let bytes = unsafe { std::slice::from_raw_parts(at as *const u8, n) };
    String::from_utf8_lossy(bytes).into_owned()
}

fn append_log(line: &str) -> i64 {
    unsafe { log_append(line.as_ptr() as u32, line.len() as u32) }
}

fn reply(outcome: &str) -> String {
    format!(r#"{{"outcome":"{outcome}","outputs":{{}}}}"#)
}
