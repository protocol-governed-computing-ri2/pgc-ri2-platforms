//! `platform::PBCS_KEYED_HASH`: the one way a domain side effect hashes a value with the secret that
//! only the domain's service holds (C14-1, C14-2).
//!
//! The module receives one request, as canonical JSON, from a domain side effect through the host:
//! `{"values":{"<name>":"<text>",…}}`. For each value it asks the host's one primitive for the hash
//! of the value's UTF-8 bytes, and replies `{"outcome":"hashed","outputs":{"<name>":"<hash>",…}}`,
//! with the names in the order the request gives them. The host keeps the secret and computes the
//! hash, so the secret never enters this module's memory or the side effect's. The module reads no
//! clock. A request of any other shape stops the module with a trap.
//!
//! It follows RI-2's core-module interface: `memory`, `alloc(len)` and `run(ptr, len)`.

#[link(wasm_import_module = "pgc")]
unsafe extern "C" {
    /// Hash the bytes at `at` with the domain's secret. Gives the hash, 64 lowercase hex characters,
    /// packed as `run` packs a reply.
    fn secret_hash(at: u32, len: u32) -> u64;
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
    let request = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    let reply = answer(request);
    let n = reply.len() as u64;
    let at = reply.as_ptr() as u64;
    std::mem::forget(reply);
    (at << 32) | n
}

/// The reply to one request.
fn answer(request: &[u8]) -> Vec<u8> {
    let mut p = Parser { bytes: request, at: 0 };
    p.expect(b"{\"values\":{");
    let mut out = b"{\"outcome\":\"hashed\",\"outputs\":{".to_vec();
    let mut first = true;
    if !p.eat(b'}') {
        loop {
            let (key_start, key_end) = p.string_token();
            p.expect(b":");
            let value = p.string_value();
            if !first {
                out.push(b',');
            }
            first = false;
            out.extend_from_slice(&request[key_start..key_end]);
            out.extend_from_slice(b":\"");
            out.extend_from_slice(&hash(&value));
            out.push(b'"');
            if p.eat(b'}') {
                break;
            }
            p.expect(b",");
        }
    }
    p.expect(b"}");
    assert!(p.at == request.len(), "the request is one object with one field, values");
    out.extend_from_slice(b"}}");
    out
}

/// The hash of `value`, from the host.
fn hash(value: &[u8]) -> Vec<u8> {
    let packed = unsafe { secret_hash(value.as_ptr() as u32, value.len() as u32) };
    let (at, n) = ((packed >> 32) as usize, (packed & 0xffff_ffff) as usize);
    let hex = unsafe { std::slice::from_raw_parts(at as *const u8, n) }.to_vec();
    assert!(hex.len() == 64 && hex.iter().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c)), "the host gives 64 lowercase hex characters");
    hex
}

struct Parser<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Parser<'_> {
    fn expect(&mut self, token: &[u8]) {
        assert!(self.bytes[self.at..].starts_with(token), "the request is not the shape this door takes");
        self.at += token.len();
    }

    fn eat(&mut self, c: u8) -> bool {
        let hit = self.bytes.get(self.at) == Some(&c);
        self.at += usize::from(hit);
        hit
    }

    /// The bounds of a string token, its quote marks included.
    fn string_token(&mut self) -> (usize, usize) {
        let start = self.at;
        self.string_value();
        (start, self.at)
    }

    /// One JSON string, decoded to its UTF-8 bytes.
    fn string_value(&mut self) -> Vec<u8> {
        self.expect(b"\"");
        let mut out = Vec::new();
        loop {
            let c = *self.bytes.get(self.at).expect("the string ends");
            self.at += 1;
            match c {
                b'"' => return out,
                b'\\' => {
                    let e = *self.bytes.get(self.at).expect("the escape ends");
                    self.at += 1;
                    match e {
                        b'"' | b'\\' | b'/' => out.push(e),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'u' => {
                            let mut code = self.hex4();
                            if (0xd800..0xdc00).contains(&code) {
                                self.expect(b"\\u");
                                let low = self.hex4();
                                assert!((0xdc00..0xe000).contains(&low), "a high surrogate needs a low one");
                                code = 0x10000 + ((code - 0xd800) << 10) + (low - 0xdc00);
                            }
                            let ch = char::from_u32(code).expect("a scalar value");
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        }
                        _ => panic!("an unknown escape"),
                    }
                }
                c if c < 0x20 => panic!("a control character in a string"),
                c => out.push(c),
            }
        }
    }

    fn hex4(&mut self) -> u32 {
        let digits = self.bytes.get(self.at..self.at + 4).expect("four hex digits");
        self.at += 4;
        u32::from_str_radix(std::str::from_utf8(digits).expect("hex digits"), 16).expect("hex digits")
    }
}
