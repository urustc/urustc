//! Frozen-source comparison only; compiler tools never call this executable.
use std::io::{self, Read, Write};
use std::mem::{align_of, offset_of, size_of};
use urc_driver::gnu_builtins_h::*;

fn string(p: StaticCStr) -> &'static str {
    p.as_c_str().to_str().unwrap()
}
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut out = io::BufWriter::new(io::stdout().lock());
    macro_rules! layout {
        ($t:ty $(, $field:ident)*) => {{
            write!(out, "L {} {} {}", stringify!($t), size_of::<$t>(), align_of::<$t>()).unwrap();
            $(write!(out, " {}", offset_of!($t, $field)).unwrap();)*
            writeln!(out).unwrap();
        }};
    }
    layout!(GnuBuiltin);
    layout!(GnuTrait);
    layout!(GnuBuiltinEntry, builtin, variant, signature, floating);
    layout!(GnuAtomicOperation, suffix, roles, result);
    layout!(GnuVectorLaneOperation, kind, lanes, lane);
    layout!(GnuSyncOperation, suffix, atomic, roles, result, order);
    layout!(
        GnuC11Operation,
        suffix,
        atomic,
        roles,
        result,
        implied,
        weak
    );
    layout!(GnuKeyword, spelling, kind, dropped);
    writeln!(
        out,
        "C {} {} {} {} {}",
        kGnuKeywordCount,
        kGnuAtomicOperationCount,
        kGnuSyncOperationCount,
        kGnuC11OperationCount,
        kGnuSyncCompareSwap
    )
    .unwrap();
    for o in &kGnuKeywords {
        writeln!(
            out,
            "K {} {} {}",
            string(o.spelling),
            o.kind.0,
            u8::from(o.dropped)
        )
        .unwrap();
    }
    for o in &kGnuVectorLaneOperations {
        writeln!(out, "V {} {} {}", o.kind, o.lanes, o.lane).unwrap();
    }
    for o in &kGnuAtomicOperations {
        writeln!(
            out,
            "A {} {} {}",
            string(o.suffix),
            string(o.roles),
            o.result
        )
        .unwrap();
    }
    for o in &kGnuSyncOperations {
        writeln!(
            out,
            "S {} {} {} {} {}",
            string(o.suffix),
            o.atomic,
            string(o.roles),
            o.result,
            o.order
        )
        .unwrap();
    }
    for o in &kGnuC11Operations {
        writeln!(
            out,
            "C {} {} {} {} {} {}",
            string(o.suffix),
            o.atomic,
            string(o.roles),
            o.result,
            o.implied,
            o.weak
        )
        .unwrap();
    }
    for line in input.lines() {
        let mut words = line.split_whitespace();
        let op = words.next().unwrap();
        let n: u32 = words.next().unwrap().parse().unwrap();
        let seed: u32 = words.next().unwrap().parse().unwrap();
        if op == "T" {
            let t = GnuTrait(n as u8);
            writeln!(
                out,
                "T {} {} {} {} {} {} {} {}",
                n,
                u8::from(IsGnuTypeTransform(t)),
                u8::from(GnuTraitNeedsComplete(t)),
                GnuTraitArity(t),
                if n <= GnuTrait::ImagPart.0 as u32 {
                    GnuTraitName(t).to_str().unwrap()
                } else {
                    "-"
                },
                u8::from(IsTypeofOperand(t)),
                u8::from(IsCoroutineBuiltin(GnuBuiltin(n as u8))),
                u8::from(IsCOnlyBuiltin(GnuBuiltin(n as u8))),
            )
            .unwrap();
            continue;
        }
        let hex = words.next().unwrap();
        let spelling: Vec<u8> = if hex == "-" {
            Vec::new()
        } else {
            (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect()
        };
        let mut entry = GnuBuiltinEntry {
            builtin: GnuBuiltin(seed as u8),
            variant: (seed >> 8) as u8,
            signature: Some(StaticCStr::new(c"sentinel")),
            floating: (seed >> 16) as i8,
        };
        let mut trait_ = GnuTrait((seed >> 24) as u8);
        let found = FindGnuBuiltin(&spelling, n, &mut entry);
        let found_trait = FindGnuTrait(&spelling, n, &mut trait_);
        let signature = entry.signature.map_or("-", string);
        write!(
            out,
            "B {} {} {} {} {} {} {} {} {}",
            u8::from(found),
            entry.builtin.0,
            entry.variant,
            signature,
            entry.floating,
            u8::from(found_trait),
            trait_.0,
            u8::from(IsGnuKeyword(&spelling, n)),
            u8::from(IsGnuBuiltinCandidate(&spelling, n))
        )
        .unwrap();
        for mode in 0..16 {
            write!(
                out,
                " {}",
                ProvidedBuiltinVersion(
                    &spelling,
                    n,
                    mode & 1 != 0,
                    mode & 2 != 0,
                    mode & 4 != 0,
                    mode & 8 != 0,
                ),
            )
            .unwrap();
        }
        writeln!(out).unwrap();
    }
}
