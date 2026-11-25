//! The platform's record store capability: the one way a domain's workflow reads or changes the
//! records its domain keeps (M6).
//!
//! The module receives one store command, as canonical JSON, and hands it to the store through the
//! host's `pgc.record`, the one primitive the host links into this module alone. It replies with the
//! store's reply. The store stages every write, and the runtime commits a run's writes whole, or
//! none of them. The module reads no clock, so the same command on the same store gives the same
//! reply.
//!
//! It follows RI-2's core-module interface: `memory`, `alloc(len)` and `run(ptr, len)`.

#[link(wasm_import_module = "pgc")]
unsafe extern "C" {
    /// Answer one store command. Gives the reply's address in the high 32 bits, its length in the low.
    fn record(at: u32, len: u32) -> u64;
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
    let command = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    assert!(command.first() == Some(&b'{') && command.last() == Some(&b'}'), "the command is one JSON object");
    unsafe { record(ptr, len) }
}
