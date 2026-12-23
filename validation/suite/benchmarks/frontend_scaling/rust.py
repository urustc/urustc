"""Sized compile workloads for the Rust frontend.

Each case is the source of a library. The text between << and >> is repeated for every
unit, with @ for the zero-based unit and @+ for the next one. SIZE is the unit count.
"""

# Destructors that the optimizer cannot remove.
LOUD = """\
unsafe extern "C" { fn effect(n: u32); fn choose() -> bool; }
fn note(n: u32) { unsafe { effect(n) } }
fn pick() -> bool { unsafe { choose() } }
pub struct Loud(pub u32);
impl Drop for Loud { fn drop(&mut self) { note(self.0) } }
fn take(_: Loud) {}
"""

CASES = {
    # Tokens, macros and names.
    'macro-calls': """\
macro_rules! sum { ($first:expr $(, $rest:expr)*) => { $first $(+ $rest)* }; }
<<pub const N@: u64 = sum!(@, 1, 2, 3);
>>""",
    'macro-repetition': """\
macro_rules! consts { ($($name:ident = $value:expr;)*) => { $(pub const $name: u32 = $value;)* }; }
consts! { <<N@ = @;
>> }""",
    'macro-accumulator': """\
macro_rules! munch {
    (build [$($done:tt)*]) => { [$($done)*] };
    (build [$($done:tt)*] $next:literal $($rest:tt)*) => { munch!(build [$($done)* $next,] $($rest)*) };
}
<<pub fn f@() -> [u8; 8] { munch!(build [] 1 2 3 4 5 6 7 8) }
>>""",
    'derives': """\
<<#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Record@ { id: u32, name: String, tags: Vec<u8> }
>>""",
    'glob-imports': """\
<<pub mod m@ { pub struct S@; pub fn f@() {} }
pub use m@::*;
>>""",
    'documented-items': """\
<</// Item number @ of a long list, with an `example` in its text.
#[must_use]
pub fn item@(value: u32) -> u32 { value ^ @ }
>>""",

    # Types and traits.
    'implementations': """\
pub trait Shape { const SIDES: u32; fn area(&self) -> u64; }
<<pub struct Kind@(u64);
impl Shape for Kind@ { const SIDES: u32 = @; fn area(&self) -> u64 { self.0 * 2 } }
pub fn use@(kind: &Kind@) -> u64 { kind.area() + u64::from(Kind@::SIDES) }
>>""",
    'supertraits': """\
pub trait T0 { fn go(&self) -> u8 { 1 } }
<<pub trait T@+: T@ {}
>>pub fn call<X: TSIZE>(x: &X) -> u8 { x.go() }
""",
    'method-chains': """\
<<pub fn chain@(items: &[u32]) -> Vec<u32> {
    items.iter().copied().filter(|n| n % 2 == @ % 2).map(|n| n + 1).take(9).collect()
}
>>""",
    'inferred-locals': """\
pub fn f() -> u64 {
    let mut total = 0;
    <<let mut list@ = Vec::new(); list@.push(@); total += list@.len();
    >>total as u64
}""",
    'closures': """\
<<pub fn f@(n: u32) -> impl Fn(u32) -> u32 { let k = n + @; move |x| x.wrapping_mul(k) }
>>""",
    'generic-instances': """\
pub struct Tag<const N: usize>;
impl<const N: usize> Tag<N> { fn total(items: &[u8]) -> usize { items.iter().map(|&b| b as usize + N).sum() } }
pub fn all(items: &[u8]) -> usize { let mut sum = 0; <<sum += Tag::<@>::total(items);
    >>sum }""",
    'trait-objects': """\
pub trait Draw { fn draw(&self) -> u32; }
<<pub struct Part@(u32); impl Draw for Part@ { fn draw(&self) -> u32 { self.0 + @ } }
>>pub fn all() -> Vec<Box<dyn Draw>> { vec![<<Box::new(Part@(@)), >>] }""",

    # Patterns and constants.
    'enum-matches': """\
#[derive(Clone, Copy)] pub enum Code { <<C@, >> }
pub fn value(code: Code) -> u32 { match code { <<Code::C@ => @ * 3 + 1, >> } }
pub fn pairs(a: Code, b: Code) -> u32 { match (a, b) { <<(Code::C@, Code::C@) => @, >> _ => 0 } }""",
    'string-matches': """\
pub fn index(name: &str) -> u32 { match name { <<"name-@" => @, >> _ => 0 } }""",
    'constant-table': """\
pub static TABLE: [(u32, &str); SIZE] = [<<(@, "entry @"), >>];""",
    'constant-loop': """\
const fn fill() -> [u32; SIZE] {
    let mut out = [0; SIZE];
    let mut at = 0;
    while at < SIZE { out[at] = (at as u32).wrapping_mul(31) ^ 5; at += 1; }
    out
}
pub static TABLE: [u32; SIZE] = fill();""",

    # Ownership, borrows and destruction.
    'moved-fields': LOUD + """\
pub struct Wide { <<f@: Loud, >> }
pub fn f(x: Wide) { <<if pick() { take(x.f@); } >> }""",
    'borrowed-locals': """\
fn read(n: &u32) -> u32 { *n }
pub fn f(mut n: u32) -> u32 { <<let mut a@ = n; let r@ = &mut a@; *r@ += 1; n = read(r@); >> n }""",
    'live-references': """\
fn read(n: &u32) -> u32 { *n }
pub fn f(n: u32) -> u32 { <<let a@ = n + @; let r@ = &a@; >> let mut s = 0; <<s ^= read(r@); >> s }""",
    'live-destructors': LOUD + """\
pub fn f() { <<let d@ = Loud(@); if pick() { take(d@); } >> }""",
    'temporaries': LOUD + """\
pub fn f() { <<note(Loud(@).0); >> }""",
    'question-marks': """\
pub fn f(text: &str) -> Result<u32, std::num::ParseIntError> {
    let mut sum = 0u32;
    <<sum = sum.wrapping_add(text.parse::<u32>()?);
    >>Ok(sum)
}""",

    # Lowering, and the optimizer behind it.
    'arithmetic': """\
pub fn f(x: u32) -> u64 { let (mut a, mut b) = (x, 1u64);
    <<a = (a + @ % 7) % 1000; b = b.wrapping_mul(3) / 2 + u64::from(a);
    >>b }""",
    'branches': """\
pub fn f(x: i64) -> i64 { let (mut y, mut z) = (0i64, 0i64);
    <<if x > @ % 50 { y += 1; } else { z ^= @ % 13; } while y > 1000 + @ { y -= 1; }
    >>y + z }""",
    'call-chain': """\
<<pub fn f@(x: u64) -> u64 { f@+(x) + f@+(x / 2) % 3 }
>>#[inline(never)] pub fn fSIZE(x: u64) -> u64 { x / 2 }""",
    'formatting': """\
use std::fmt::Write;
pub fn f(out: &mut String, n: u32) { <<writeln!(out, "line @ {n} {:>4}", n + @).unwrap(); >> }""",
}

# Units at which a case takes a comparable time. The others start at 256.
FIRST = {'constant-loop': 4096, 'constant-table': 2048, 'documented-items': 1024, 'macro-repetition': 1024,
         'string-matches': 512, 'supertraits': 32}


def source(name, size):
    """The source of a case with `size` units."""
    parts = CASES[name].split('<<')
    out = [parts[0]]
    for part in parts[1:]:
        unit, rest = part.split('>>', 1)
        out.extend(unit.replace('@+', str(i + 1)).replace('@', str(i)) for i in range(size))
        out.append(rest)
    return ''.join(out).replace('SIZE', str(size))
