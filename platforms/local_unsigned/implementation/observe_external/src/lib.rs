//! `platform::PBCS_OBSERVE_EXTERNAL`: the one way a domain side effect reads the outside world on
//! this platform (C6-1: observing).
//!
//! The module receives one query, as canonical JSON, from a domain side effect through the host. It
//! asks the place the side effect is bound to, and gives the place's answer back unchanged. Reading
//! changes nothing outside, so the module writes no intent and no receipt. It reads no clock.
//!
//! It follows RI-2's core-module interface: `memory`, `alloc(len)` and `run(ptr, len)`.

#[link(wasm_import_module = "pgc")]
unsafe extern "C" {
    /// Ask the bound place one query. Gives its answer, packed as `run` packs a reply.
    fn target_query(at: u32, len: u32) -> u64;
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
    let query = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    assert!(query.starts_with(b"{") && query.ends_with(b"}"), "the query is one JSON object");
    unsafe { target_query(ptr, len) }
}
