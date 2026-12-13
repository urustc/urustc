//! Validation only: frozen writer buffering, streams and allocation failures.
use std::{
    cell::RefCell,
    io::{Read, Write},
    sync::atomic::Ordering::SeqCst,
};
use urc_driver::compat::byte_string::ByteString;
use urc_driver::compat::output_stream::{ClassicOutputStream, OutputStreamBuffer};
use urc_driver::compat::probe_allocator::ProbeAllocator;
use urc_driver::{
    fundamental_type_h::FundamentalType, post_token_h::*, post_token_writer_h::PostTokenWriter,
    token_kind_h::TokenKind, token_spelling_h::TokenSpelling,
};
mod allocations;
use allocations::{ACTIVE, COUNT, FAIL, ProbePolicy, SIZES};
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy<true>> = ProbeAllocator::new();

fn number(v: &mut Vec<u8>, x: u64) {
    v.extend_from_slice(&x.to_le_bytes());
}
struct Buffer<'a> {
    events: &'a RefCell<Vec<u8>>,
    limit: usize,
    sync_fail: i32,
    syncs: i32,
}
impl OutputStreamBuffer for Buffer<'_> {
    fn sputn(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let n = bytes.len().min(self.limit);
        let mut events = self.events.borrow_mut();
        events.push(b'W');
        number(&mut events, bytes.len() as u64);
        number(&mut events, n as u64);
        events.extend_from_slice(&bytes[..n]);
        Ok(n)
    }
    fn sputc(&mut self, _: u8) -> std::io::Result<()> {
        panic!("writer never uses sputc")
    }
    fn pubsync(&mut self) -> std::io::Result<()> {
        let fail = self.syncs == self.sync_fail;
        self.syncs += 1;
        self.events
            .borrow_mut()
            .extend_from_slice(&[b'S', u8::from(fail)]);
        if fail {
            Err(std::io::Error::from(std::io::ErrorKind::Other))
        } else {
            Ok(())
        }
    }
}
fn get(input: &[u8], pos: &mut usize, n: usize) -> u64 {
    let mut b = [0; 8];
    b[..n].copy_from_slice(&input[*pos..*pos + n]);
    *pos += n;
    u64::from_le_bytes(b)
}
fn dump(out: &mut Vec<u8>, code: u8, state: u8, io: &RefCell<Vec<u8>>) {
    out.extend_from_slice(&[code, state]);
    let n = COUNT.load(SeqCst);
    number(out, n);
    for size_entry in SIZES[..n as usize].iter() {
        number(out, size_entry.load(SeqCst));
    }
    let mut events = io.borrow_mut();
    number(out, events.len() as u64);
    out.extend_from_slice(&events);
    events.clear();
}
fn main() {
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input).unwrap();
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < input.len() {
        let calls = get(&input, &mut pos, 4);
        let limit = get(&input, &mut pos, 4) as usize;
        let sync_fail = get(&input, &mut pos, 4) as i32;
        let io = RefCell::new(Vec::with_capacity(4 * 1024 * 1024));
        let mut buffer = Buffer {
            events: &io,
            limit,
            sync_fail,
            syncs: 0,
        };
        let mut stream = ClassicOutputStream::new(&mut buffer);
        let mut writer = PostTokenWriter::borrow(&mut stream);
        for _ in 0..calls {
            let op = get(&input, &mut pos, 1);
            let fail = get(&input, &mut pos, 4) as i32;
            let kind = PostTokenKind(get(&input, &mut pos, 1) as u8);
            let simple = TokenKind(get(&input, &mut pos, 1) as u8);
            let form = LiteralForm(get(&input, &mut pos, 1) as u8);
            let ty = FundamentalType(get(&input, &mut pos, 1) as u8);
            let multicharacter = get(&input, &mut pos, 1) != 0;
            let elements = get(&input, &mut pos, 4) as u32;
            let slen = get(&input, &mut pos, 4) as u32;
            let ulen = get(&input, &mut pos, 4) as u32;
            let size = get(&input, &mut pos, 4) as u32;
            let nulls = get(&input, &mut pos, 1);
            let source = &input[pos..pos + slen as usize];
            pos += slen as usize;
            let suffix = &input[pos..pos + ulen as usize];
            pos += ulen as usize;
            let data = &input[pos..pos + size as usize];
            pos += size as usize;
            let line = ByteString::from_bytes(source).unwrap();
            let token = PostToken {
                kind,
                simple,
                form,
                r#type: ty,
                multicharacter,
                elements,
                source: TokenSpelling {
                    text: if nulls & 1 != 0 {
                        std::ptr::null()
                    } else {
                        source.as_ptr()
                    },
                    length: slen,
                },
                ud_suffix: TokenSpelling {
                    text: if nulls & 2 != 0 {
                        std::ptr::null()
                    } else {
                        suffix.as_ptr()
                    },
                    length: ulen,
                },
                data: if nulls & 4 != 0 {
                    std::ptr::null()
                } else {
                    data.as_ptr()
                },
                size,
                begin: 0,
                end: 0,
                value: PostTokenValue {
                    identifier: std::ptr::null(),
                },
                quiet_system_macro: false,
                numeric_string_escapes: false,
            };
            COUNT.store(0, SeqCst);
            FAIL.store(fail as isize, SeqCst);
            ACTIVE.store(true, SeqCst);
            let result = match op {
                // Every view covers input bytes; null is only used at zero length.
                0 => writer.write_produced(
                    urc_driver::token_input::WriterToken::certify(
                        &token,
                        &[source, suffix, data],
                        None,
                    )
                    .unwrap(),
                ),
                1 => writer.write_line(&line),
                2 => {
                    writer.flush();
                    Ok(())
                }
                3 => {
                    writer.stream().clear();
                    Ok(())
                }
                4 => {
                    writer.stream().write(b"external");
                    writer.stream().flush();
                    Ok(())
                }
                _ => panic!("invalid probe op"),
            };
            ACTIVE.store(false, SeqCst);
            FAIL.store(-1, SeqCst);
            let state = writer.stream().rdstate();
            dump(&mut out, u8::from(result.is_err()), state, &io);
        }
        COUNT.store(0, SeqCst);
        ACTIVE.store(true, SeqCst);
        drop(writer);
        ACTIVE.store(false, SeqCst);
        let state = stream.rdstate();
        dump(&mut out, 0, state, &io);
    }
    std::io::stdout().write_all(&out).unwrap();
}
