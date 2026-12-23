//! The exact text view of the macro records.

use std::io::{self, Write};

use super::{Macros, Origin, Piece, Pos, Spelling};
use crate::records::Records;
use crate::tokens;

/// Writes every record: the definitions, then each invocation with its
/// captures and transcription.
pub fn write_records<W: Write>(macros: &Macros, records: &mut Records<'_, W>) -> io::Result<()> {
    records.push(b"macro-matching 1");
    records.end()?;
    for (id, def) in macros.defs.iter().enumerate() {
        records.push(b"definition");
        records.field_u32(id as u32);
        records.field_u32(def.span.lo);
        records.field_u32(def.span.hi);
        records.field_quoted(macros.names.get(def.name).as_bytes())?;
        records.push(b" rules");
        records.field_u32(def.rules.1 - def.rules.0);
        records.end()?;
    }
    for (id, invocation) in macros.invocations.iter().enumerate() {
        records.push(b"invocation");
        records.field_u32(id as u32);
        records.field_u32(invocation.span.lo);
        records.field_u32(invocation.span.hi);
        records.push(b" definition");
        records.field_u32(invocation.def);
        records.push(b" rule");
        records.field_u32(invocation.rule);
        records.end()?;
        let (lo, hi) = invocation.captures;
        for (local, capture) in macros.captures[lo as usize..hi as usize].iter().enumerate() {
            records.push(b"capture");
            records.field_u32(local as u32);
            records.push(b" ");
            records.push(capture.frag.name().as_bytes());
            position(records, capture.start);
            position(records, capture.end);
            let spelling = match capture.spelling {
                Spelling::Source(lo, hi) => &macros.text.as_bytes()[lo as usize..hi as usize],
                Spelling::Image(lo, hi) => &macros.images.as_bytes()[lo as usize..hi as usize],
            };
            records.field_quoted(spelling)?;
            records.push(b" nodes");
            records.field_u32(capture.nodes);
            records.end()?;
        }
        for piece in &macros.pieces[invocation.pieces.0 as usize..invocation.pieces.1 as usize] {
            match *piece {
                Piece::Token { origin, kind, span } => {
                    records.push(match origin {
                        Origin::Definition => b"token definition ",
                        Origin::Invocation => b"token invocation ",
                    });
                    records.push(tokens::label(kind).as_bytes());
                    records.field_quoted(&macros.text.as_bytes()[span.range()])?;
                }
                Piece::Opaque(capture) => {
                    records.push(b"opaque");
                    records.field_u32(capture);
                }
                Piece::Crate(_) => {
                    records.push(b"crate definition");
                    records.field_u32(invocation.def);
                }
                Piece::Generated { kind, token } => {
                    let image = macros.generated[token as usize].image;
                    records.push(b"token generated ");
                    records.push(tokens::label(kind).as_bytes());
                    records.field_quoted(
                        &macros.images.as_bytes()[image.0 as usize..image.1 as usize],
                    )?;
                }
                Piece::Doc { inner, body } => {
                    records.push(if inner {
                        b"doc definition inner=true"
                    } else {
                        b"doc definition inner=false"
                    });
                    records.field_quoted(&macros.text.as_bytes()[body.range()])?;
                }
            }
            records.end()?;
        }
        records.push(b"end-invocation parser-calls");
        records.field_u32(invocation.parser_calls);
        records.end()?;
    }
    records.push(b"end-macro-matching definitions");
    records.field_u32(macros.defs.len() as u32);
    records.push(b" invocations");
    records.field_u32(macros.invocations.len() as u32);
    records.end()?;
    records.flush()
}

fn position<W: Write>(records: &mut Records<'_, W>, pos: Pos) {
    records.push(b" ");
    records.push_u32(pos.index);
    records.push(b":");
    records.push_u32(pos.offset);
}
