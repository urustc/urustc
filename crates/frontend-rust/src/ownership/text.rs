//! The `--emit-ownership` view (PA14).
//!
//! Each checked body in program order renders its retained facts: paths,
//! selected reads in value order, then every block's reachability. A
//! tuple struct's or tuple variant's constructor follows as a body of its
//! own, after every function and initializer, in declaration order: its
//! parameters are its locals, and each is read once, copied or moved by
//! its field type.

use std::io::{self, Write};

use super::paths::TEMP;
use super::{CopyTable, Inspection, MOVE, PathRec, Step};
use crate::bodies::Bodies;
use crate::names::NONE;
use crate::records::Records;
use crate::syntax::Shape;
use crate::types::Typed;

#[derive(Default)]
struct Totals {
    bodies: u32,
    paths: u32,
    copies: u32,
    moves: u32,
}

/// Writes the view of the checked `bodies`.
pub fn write_view(
    typed: &Typed,
    bodies: &Bodies,
    facts: &Inspection,
    out: &mut impl Write,
) -> io::Result<()> {
    let mut records = Records::new(out);
    records.push(b"ownership-crate 1");
    records.end()?;
    let mut totals = Totals::default();
    for (at, body) in facts.bodies.iter().enumerate() {
        // A discriminant without regions is checked, not listed.
        if !bodies.listed(at) {
            continue;
        }
        header(&mut records, &mut totals, bodies.bodies[at].source)?;
        let paths = &facts.paths[body.paths.0 as usize..body.paths.1 as usize];
        for (id, path) in paths.iter().enumerate() {
            write_path(&mut records, id as u32, path)?;
        }
        totals.paths += body.paths.1 - body.paths.0;
        for &used in &facts.uses[body.uses.0 as usize..body.uses.1 as usize] {
            write_use(&mut records, &mut totals, used & !MOVE, used & MOVE != 0)?;
        }
        let reached = &facts.reached[body.blocks.0 as usize..body.blocks.1 as usize];
        for (block, &reached) in reached.iter().enumerate() {
            records.push(b"  block b");
            records.push_u32(block as u32);
            records.push(if reached {
                b" reachable=true"
            } else {
                b" reachable=false"
            });
            records.end()?;
        }
        records.push(b"end-body");
        records.end()?;
    }
    constructors(&mut records, &mut totals, typed)?;
    records.push(b"eof bodies=");
    records.push_u32(totals.bodies);
    records.push(b" paths=");
    records.push_u32(totals.paths);
    records.push(b" copies=");
    records.push_u32(totals.copies);
    records.push(b" moves=");
    records.push_u32(totals.moves);
    records.end()?;
    records.flush()
}

fn header(
    records: &mut Records<'_, impl Write>,
    totals: &mut Totals,
    (file, node): (u32, u32),
) -> io::Result<()> {
    records.push(b"body ");
    records.push_u32(totals.bodies);
    records.push(b" source=");
    records.push_u32(file);
    records.push(b":");
    records.push_u32(node);
    totals.bodies += 1;
    records.end()
}

fn write_path(records: &mut Records<'_, impl Write>, id: u32, path: &PathRec) -> io::Result<()> {
    records.push(b"  path m");
    records.push_u32(id);
    records.push(b" type=");
    records.push_u32(path.ty);
    records.push(if path.root & TEMP != 0 {
        b" root=v"
    } else {
        b" root=l"
    });
    records.push_u32(path.root & !TEMP);
    if path.parent != NONE {
        records.push(b" parent=m");
        records.push_u32(path.parent);
        match path.step {
            Step::Root => {}
            Step::TupleField(at) => {
                records.push(b" tuple-field=");
                records.push_u32(at);
            }
            Step::NominalField(at) => {
                records.push(b" nominal-field=");
                records.push_u32(at);
            }
            Step::ArrayIndex(at) => {
                records.push(b" array-index=");
                records.push(at.to_string().as_bytes());
            }
            Step::Subarray(start, end) => {
                records.push(b" subarray=");
                records.push(format!("{start}..{end}").as_bytes());
            }
        }
    }
    records.push(b" subtree=");
    records.push_u32(path.lo);
    records.push(b"..");
    records.push_u32(path.hi);
    records.end()
}

fn write_use(
    records: &mut Records<'_, impl Write>,
    totals: &mut Totals,
    value: u32,
    moved: bool,
) -> io::Result<()> {
    records.push(b"  use v");
    records.push_u32(value);
    if moved {
        totals.moves += 1;
        records.push(b" move");
    } else {
        totals.copies += 1;
        records.push(b" copy");
    }
    records.end()
}

/// The constructor bodies: one parameter local and one read per field.
fn constructors(
    records: &mut Records<'_, impl Write>,
    totals: &mut Totals,
    typed: &Typed,
) -> io::Result<()> {
    let adts = &typed.adts;
    let copy = CopyTable::new(typed);
    for (at, v) in adts.variants.iter().enumerate() {
        if v.shape != Shape::Tuple || v.ctor == NONE {
            continue;
        }
        let file = adts.adts[v.adt as usize].file;
        // A library ADT's constructor (no source file) is not listed, as
        // the reference omits library bodies.
        if file == NONE {
            continue;
        }
        header(records, totals, (file, v.node))?;
        let fields = adts.variant_fields(at as u32);
        for (local, field) in fields.iter().enumerate() {
            let local = local as u32;
            let path = PathRec {
                ty: field.ty,
                root: local,
                parent: NONE,
                step: Step::Root,
                lo: local,
                hi: local + 1,
            };
            write_path(records, local, &path)?;
        }
        totals.paths += fields.len() as u32;
        for (local, field) in fields.iter().enumerate() {
            write_use(
                records,
                totals,
                local as u32,
                !copy.is_copy(typed, field.ty),
            )?;
        }
        records.push(b"  block b0 reachable=true");
        records.end()?;
        records.push(b"end-body");
        records.end()?;
    }
    Ok(())
}
