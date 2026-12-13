//! Validation only: production sequence calls and allocation-failure/reentry observations.
use std::io::{Read, Write};
use std::sync::atomic::Ordering::SeqCst;
use urc_driver::compat::probe_allocator::ProbeAllocator;
use urc_driver::string_concatenation_h::StringLiteralSequence;

mod allocations;
use allocations::{ACTIVE, COUNT, FAIL, ProbePolicy, SIZES};
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy<true>> = ProbeAllocator::new();

fn main() -> std::io::Result<()> {
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input)?;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut sequence = StringLiteralSequence::new();
    let mut pos = 0;
    while pos < input.len() {
        let row = &input[pos..pos + 14];
        let mode = row[0];
        let arg = row[1];
        let fail = i32::from_le_bytes(row[2..6].try_into().unwrap());
        let length = u32::from_le_bytes(row[6..10].try_into().unwrap());
        let size = u32::from_le_bytes(row[10..14].try_into().unwrap()) as usize;
        pos += 14;
        let text = &input[pos..pos + size];
        pos += size;
        COUNT.store(0, SeqCst);
        FAIL.store(fail as isize, SeqCst);
        ACTIVE.store(true, SeqCst);
        let code = match mode {
            0 => {
                sequence = StringLiteralSequence::new();
                1
            }
            1 => {
                sequence.clear();
                1
            }
            6 => {
                sequence.set_short_wchar(arg != 0);
                1
            }
            5 => {
                sequence.set_conditional_escapes(arg != 0);
                1
            }
            2 => {
                sequence.set_reserved_suffixes(arg != 0);
                1
            }
            3 => match sequence.add(text, length) {
                Ok(()) => 1,
                Err(_) => 2,
            },
            4 => match sequence.concatenate() {
                Ok(ok) => u8::from(ok),
                Err(_) => 2,
            },
            _ => 1,
        };
        ACTIVE.store(false, SeqCst);
        FAIL.store(-1, SeqCst);
        if mode == 6 {
            out.write_all(&[u8::from(sequence.numeric_escapes())])?;
        }
        if mode == 5 {
            out.write_all(&[sequence.encoding_prefix().0])?;
        }
        let source = sequence.source();
        let suffix = sequence.ud_suffix();
        out.write_all(&[code, sequence.element_type().0])?;
        out.write_all(&sequence.size().to_le_bytes())?;
        out.write_all(&sequence.element_count().to_le_bytes())?;
        out.write_all(&source.length.to_le_bytes())?;
        out.write_all(&[
            u8::from(source.text.is_null()),
            u8::from(sequence.data().is_null()),
        ])?;
        // The source.length bytes source() points to.
        let spelling = sequence.source_bytes();
        assert!(
            std::ptr::eq(spelling.as_ptr(), source.text)
                && spelling.len() == source.length as usize
        );
        out.write_all(spelling)?;
        // The size() bytes data() points to, including partial output on failure.
        let units = sequence.bytes();
        assert!(
            std::ptr::eq(units.as_ptr(), sequence.data())
                && units.len() == sequence.size() as usize
        );
        out.write_all(units)?;
        out.write_all(&[u8::from(suffix.text.is_null())])?;
        out.write_all(&suffix.length.to_le_bytes())?;
        if mode == 4 && suffix.length != 0 {
            // The suffix.length bytes ud_suffix() points to, inside the spelling.
            let bytes = sequence.suffix_bytes();
            assert!(
                std::ptr::eq(bytes.as_ptr(), suffix.text) && bytes.len() == suffix.length as usize
            );
            out.write_all(bytes)?;
        }
        let count = COUNT.load(SeqCst) as usize;
        out.write_all(&(count as u64).to_le_bytes())?;
        for n in &SIZES[..count] {
            out.write_all(&n.load(SeqCst).to_le_bytes())?;
        }
    }
    out.flush()
}
