//! Validation only: production evaluator calls, transient tokens and failure recovery.
use std::cell::Cell;
use std::io::{Read, Write};
use std::sync::atomic::Ordering::SeqCst;
use urc_driver::compat::BadAlloc;
use urc_driver::compat::probe_allocator::ProbeAllocator;
use urc_driver::controlling_expression_h::*;
use urc_driver::number_literal_h::NumberDialect;
use urc_driver::pp_token_h::*;
use urc_driver::source_buffer_h::{SourceFailure, SourceFailureKind};

mod allocations;
use allocations::{ACTIVE, COUNT, FAIL, ProbePolicy, SIZES};
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy<false>> = ProbeAllocator::new();

fn mix(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(1099511628211)
}
struct Query<'a> {
    events: &'a Cell<u64>,
    calls: Cell<u32>,
    fail: Cell<i32>,
}
impl MacroDefinitionQuery for Query<'_> {
    fn is_defined(&self, s: &[u8], n: u32) -> Result<bool, SourceFailure> {
        let mut h = mix(mix(self.events.get(), 0x100), n as u64);
        for &b in &s[..n as usize] {
            h = mix(h, b as u64);
        }
        self.events.set(h);
        let call = self.calls.get();
        self.calls.set(call + 1);
        if call as i32 == self.fail.get() {
            return Err(SourceFailure::Allocation(BadAlloc));
        }
        Ok(n != 0 && s[0] & 1 != 0)
    }
}
struct Cursor<'a> {
    events: &'a Cell<u64>,
    tokens: Vec<StablePPToken<'a>>,
    pos: u32,
    pulls: u32,
    fail: i32,
    thrown: bool,
}
impl ExpressionTokenCursor<SourceFailure> for Cursor<'_> {
    fn next_expression_token(&mut self) -> Result<&ExpressionTokenRecord<'_>, SourceFailure> {
        self.events
            .set(mix(self.events.get(), 0x200 + self.pulls as u64));
        // Retain C++ short circuit: once thrown, pulls++ is not evaluated.
        if !self.thrown {
            let call = self.pulls;
            self.pulls += 1;
            if call as i32 == self.fail {
                self.thrown = true;
                return Err(SourceFailure::Allocation(BadAlloc));
            }
        }
        let i = if (self.pos as usize) < self.tokens.len() {
            let i = self.pos as usize;
            self.pos += 1;
            i
        } else {
            self.tokens.len() - 1
        };
        Ok(&self.tokens[i].record)
    }
}
fn u32at(s: &[u8], p: usize) -> u32 {
    u32::from_le_bytes(s[p..p + 4].try_into().unwrap())
}
fn main() -> std::io::Result<()> {
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input)?;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for n in [
        size_of::<ControllingExpressionStatus>(),
        align_of::<ControllingExpressionStatus>(),
        size_of::<ControllingExpressionResult>(),
        align_of::<ControllingExpressionResult>(),
        std::mem::offset_of!(ControllingExpressionResult, status),
        std::mem::offset_of!(ControllingExpressionResult, value),
        std::mem::offset_of!(ControllingExpressionResult, end_of_file),
    ] {
        out.write_all(&(n as u64).to_le_bytes())?;
    }
    let events = Cell::new(0);
    let query = Query {
        events: &events,
        calls: Cell::new(0),
        fail: Cell::new(-1),
    };
    let mut evaluator = None;
    let mut pos = 0;
    while pos < input.len() {
        let h = &input[pos..pos + 24];
        pos += 24;
        let reset = h[0] != 0;
        let dialect = h[1];
        let plain_char_unsigned = h[2] != 0;
        let fail = u32at(h, 4) as i32;
        let cursor_fail = u32at(h, 8) as i32;
        query.fail.set(u32at(h, 12) as i32);
        query.calls.set(0);
        let count = u32at(h, 16);
        let runs = u32at(h, 20);
        let mut tokens = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let t = &input[pos..pos + 8];
            pos += 8;
            let n = u32at(t, 4) as usize;
            let s = &input[pos..pos + n];
            pos += n;
            let pp = StablePPToken::new(
                PPTokenHead {
                    kind: PPTokenKind(t[0]),
                    flags: 0,
                    punctuator: t[1],
                    spelling_flags: 0,
                    begin: 0,
                    end: 0,
                },
                s,
                None,
                0,
                0,
            );
            tokens.push(pp);
        }
        let mut cursor = Cursor {
            events: &events,
            tokens,
            pos: 0,
            pulls: 0,
            fail: cursor_fail,
            thrown: false,
        };
        if reset || evaluator.is_none() {
            evaluator = Some(ControllingExpressionEvaluator::new(
                &query,
                NumberDialect(dialect),
                plain_char_unsigned,
            ));
        }
        evaluator
            .as_mut()
            .unwrap()
            .set_conditional_escapes(h[3] & 1 != 0);
        evaluator.as_mut().unwrap().set_cxx20(h[3] & 2 != 0);
        evaluator.as_mut().unwrap().set_short_wchar(h[3] & 4 != 0);
        evaluator.as_mut().unwrap().set_true_keyword(h[3] & 8 == 0);
        for k in 0..runs {
            COUNT.store(0, SeqCst);
            FAIL.store(if k == 0 { fail as isize } else { -1 }, SeqCst);
            events.set(14695981039346656037);
            ACTIVE.store(true, SeqCst);
            let mut result = ControllingExpressionResult {
                status: ControllingExpressionStatus::Empty,
                value: urc_driver::pp_arithmetic_h::PPValue {
                    bits: 0,
                    is_unsigned: false,
                },
                end_of_file: false,
            };
            let code = match if h[3] & 16 != 0 {
                evaluator
                    .as_ref()
                    .unwrap()
                    .evaluate_embed_limit_cursor(&mut cursor)
            } else {
                evaluator.as_mut().unwrap().evaluate_cursor(&mut cursor)
            }
            .map_err(SourceFailure::into_kind)
            {
                Ok(r) => {
                    result = r;
                    1
                }
                Err(SourceFailureKind::Allocation(_)) => 2,
                Err(SourceFailureKind::String(
                    urc_driver::compat::byte_string::StringError::Allocation(_),
                )) => 2,
                Err(e) => panic!("unexpected error: {e:?}"),
            };
            ACTIVE.store(false, SeqCst);
            FAIL.store(-1, SeqCst);
            out.write_all(&[code, result.status.0])?;
            out.write_all(&result.value.bits.to_le_bytes())?;
            out.write_all(&[result.value.is_unsigned as u8, result.end_of_file as u8])?;
            for n in [cursor.pos, cursor.pulls, query.calls.get()] {
                out.write_all(&n.to_le_bytes())?;
            }
            out.write_all(&events.get().to_le_bytes())?;
            let count = COUNT.load(SeqCst) as usize;
            out.write_all(&(count as u32).to_le_bytes())?;
            for n in &SIZES[..count] {
                out.write_all(&n.load(SeqCst).to_le_bytes())?;
            }
        }
    }
    out.flush()
}
