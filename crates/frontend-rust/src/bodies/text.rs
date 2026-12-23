//! The `--emit-body-ir` view.

use std::io::{self, Write};

use super::{Bodies, BodyKind, Place, Role, Rvalue, StmtKind, Term};
use crate::literal::FloatTy;
use crate::names::NONE;
use crate::records::Records;
use crate::types::{Scalar, Typed};

/// Writes the whole view: type checking's type table and region records,
/// then each body, then the footer of arena totals.
pub fn write_view(typed: &Typed, bodies: &Bodies, out: &mut impl Write) -> io::Result<()> {
    let mut records = Records::new(out);
    records.push(b"body-crate 1");
    records.end()?;
    let mut line = String::new();
    for ty in 0..typed.types.len() as u32 {
        line.clear();
        // A type record ends with its own LF.
        typed.types.write_record(ty, &typed.param_names, &mut line);
        records.push(line.as_bytes());
        if records.buf.len() >= crate::records::CHUNK {
            records.flush()?;
        }
    }
    for region in &typed.regions {
        crate::types::write_region(&mut records, region);
        records.end()?;
    }
    for at in 0..bodies.bodies.len() {
        write_body(&mut records, bodies, at)?;
    }
    records.push(b"eof bodies=");
    records.push_u32(bodies.bodies.len() as u32);
    records.push(b" locals=");
    records.push_u32(bodies.locals.len() as u32);
    records.push(b" values=");
    records.push_u32(bodies.values.len() as u32);
    records.push(b" statements=");
    records.push_u32(bodies.stmts.len() as u32);
    records.push(b" blocks=");
    records.push_u32(bodies.blocks.len() as u32);
    records.end()?;
    records.flush()
}

fn field(records: &mut Records<'_, impl Write>, label: &[u8], value: u32) {
    records.push(label);
    records.push_u32(value);
}

fn write_body(records: &mut Records<'_, impl Write>, bodies: &Bodies, at: usize) -> io::Result<()> {
    let body = &bodies.bodies[at];
    let [locals, _, _, blocks, projections] = bodies.ranges(at);
    let first_projection = projections.start;
    field(records, b"body ", at as u32);
    match body.kind {
        BodyKind::Function { signature } => {
            field(records, b" function def=", body.def);
            field(records, b" signature=", signature);
        }
        BodyKind::Initializer(kind) => {
            records.push(b" ");
            records.push(kind.name().as_bytes());
            field(records, b" def=", body.def);
        }
    }
    field(records, b" result=", body.result);
    field(records, b" source=", body.source.0);
    field(records, b":", body.source.1);
    records.end()?;
    for (id, local) in bodies.locals[locals].iter().enumerate() {
        field(records, b"  local l", id as u32);
        field(records, b" type=", local.ty);
        match local.role {
            Role::Parameter(index) => field(records, b" parameter=", index),
            Role::Binding => records.push(b" binding"),
            Role::Merge => records.push(b" merge"),
            Role::View => records.push(b" view"),
        }
        if local.def != NONE {
            field(records, b" def=", local.def);
        }
        records.push(if local.mutable {
            b" mutable=true"
        } else {
            b" mutable=false"
        });
        if local.parent == NONE {
            records.push(b" storage-parent=-");
        } else {
            field(records, b" storage-parent=l", local.parent);
        }
        field(records, b" source=", local.source);
        records.end()?;
    }
    for (id, projection) in bodies.projections[projections].iter().enumerate() {
        field(records, b"  projection p", id as u32);
        field(records, b" type=", projection.ty);
        records.push(b" base=");
        place(records, projection.base);
        match projection.kind {
            crate::bodies::ProjKind::Deref { region, mutable } => {
                field(records, b" dereference region=", region);
                records.push(if mutable {
                    b" mutable=true"
                } else {
                    b" mutable=false"
                });
            }
            crate::bodies::ProjKind::Field(at) => field(records, b" field=", at),
            crate::bodies::ProjKind::Index(v) => field(records, b" index=v", v),
            crate::bodies::ProjKind::Element(at) => field(records, b" element=", at),
            crate::bodies::ProjKind::FromEnd { offset, minimum } => {
                field(records, b" from-end=", offset);
                field(records, b" minimum=", minimum);
            }
            crate::bodies::ProjKind::Subslice { prefix, suffix } => {
                field(records, b" subslice prefix=", prefix);
                field(records, b" suffix=", suffix);
            }
            crate::bodies::ProjKind::Range { start, end } => {
                field(records, b" range=v", start);
                if end != NONE {
                    field(records, b" end=v", end);
                }
            }
        }
        records.end()?;
    }
    let base_value = body.values as usize;
    for (id, block) in bodies.blocks[blocks].iter().enumerate() {
        field(records, b"  block b", id as u32);
        records.push(b":");
        records.end()?;
        for stmt in &bodies.stmts[block.first as usize..block.end as usize] {
            write_stmt(records, bodies, [base_value, first_projection], stmt.kind);
            field(records, b" source=", stmt.source);
            records.end()?;
        }
        write_term(records, block.term);
        field(records, b" source=", block.source);
        records.end()?;
    }
    records.push(b"end-body");
    records.end()
}

fn place(records: &mut Records<'_, impl Write>, place: Place) {
    match place {
        Place::Local(local) => field(records, b"l", local),
        Place::Static(def) => field(records, b"static:", def),
        Place::Projection(projection) => field(records, b"p", projection),
        Place::Temporary(value) => field(records, b"temporary:v", value),
    }
}

fn write_stmt(
    records: &mut Records<'_, impl Write>,
    bodies: &Bodies,
    [base, projections]: [usize; 2],
    kind: StmtKind,
) {
    match kind {
        StmtKind::Mention(of) => {
            records.push(b"    mention ");
            place(records, of);
        }
        StmtKind::FakeRead(of) => {
            records.push(b"    fake-read ");
            place(records, of);
        }
        StmtKind::Live(local) => field(records, b"    live l", local),
        StmtKind::GuardStart => records.push(b"    guard-start"),
        StmtKind::Drop { place: of, replace } => {
            records.push(if replace {
                b"    drop-replace "
            } else {
                b"    drop "
            });
            place(records, of);
        }
        StmtKind::GuardSuccess { first, end } => {
            field(records, b"    guard-success views=", first);
            field(records, b"..", end);
        }
        StmtKind::Dead(local) => field(records, b"    dead l", local),
        StmtKind::EndStorage { first, last } => {
            field(records, b"    end-storage first=l", first);
            field(records, b" last=l", last);
        }
        StmtKind::Store { place: to, value } => {
            records.push(b"    store ");
            place(records, to);
            field(records, b" v", value);
        }
        StmtKind::Value(id) => {
            let value = bodies.values[base + id as usize];
            field(records, b"    v", id);
            field(records, b" type=", value.ty);
            records.push(b" = ");
            write_rvalue(records, bodies, value.rvalue);
        }
        StmtKind::Project(projection) => field(records, b"    project p", projection),
        StmtKind::Select { proj, steps } => {
            field(records, b"    select p", proj);
            let mut chain = Vec::new();
            bodies.select_chain(projections, proj, steps, &mut chain);
            let anchor = bodies.projections[projections + chain[0] as usize].base;
            records.push(b" anchor=");
            place(records, anchor);
        }
        StmtKind::BindView(at) => {
            let bind = bodies.view_binds[at as usize];
            field(records, b"    bind-view l", bind.view);
            records.push(b" ");
            place(records, bind.place);
        }
    }
}

fn write_rvalue(records: &mut Records<'_, impl Write>, bodies: &Bodies, rvalue: Rvalue) {
    match rvalue {
        Rvalue::Unit => records.push(b"unit"),
        Rvalue::Scalar(at) => write_scalar(records, bodies.scalars[at as usize]),
        Rvalue::Read(from) => {
            records.push(b"read ");
            place(records, from);
        }
        Rvalue::Validate(of) => {
            records.push(b"validate ");
            place(records, of);
        }
        Rvalue::Borrow(of) => {
            records.push(b"borrow ");
            place(records, of);
        }
        Rvalue::Function(def) => field(records, b"function def=", def),
        Rvalue::Constant(def) | Rvalue::Assoc { def, .. } => field(records, b"constant def=", def),
        Rvalue::Reify(v) => field(records, b"reify v", v),
        Rvalue::Asm(block) => field(records, b"asm block=", block),
        Rvalue::Resumed => records.push(b"resumed"),
        Rvalue::Constrain(v) => field(records, b"constrain v", v),
        Rvalue::Text(lit) => field(records, b"text literal=", lit),
        Rvalue::Unary {
            negate,
            literal,
            operand,
        } => {
            records.push(if negate {
                b"unary negate"
            } else {
                b"unary not"
            });
            field(records, b" v", operand);
            records.push(if literal {
                b" literal=true"
            } else {
                b" literal=false"
            });
        }
        Rvalue::Binary { op, left, right } => {
            records.push(b"binary ");
            records.push(crate::types::op_name(op).as_bytes());
            field(records, b" v", left);
            field(records, b" v", right);
        }
        Rvalue::Cast { kind, value } => {
            records.push(b"cast ");
            records.push(kind.name().as_bytes());
            field(records, b" v", value);
        }
        Rvalue::Aggregate { variant, args } => {
            records.push(b"aggregate");
            if variant != crate::names::NONE {
                field(records, b" variant=", variant);
            }
            records.push(b" [");
            let count = bodies.args[args as usize] as usize;
            let list = &bodies.args[args as usize + 1..args as usize + 1 + count];
            for (at, &arg) in list.iter().enumerate() {
                if at > 0 {
                    records.push(b",");
                }
                field(records, b"v", arg);
            }
            records.push(b"]");
        }
        Rvalue::Repeat(v) => field(records, b"repeat v", v),
        Rvalue::TextEq { place: of, text } => {
            field(records, b"text-eq text=", text);
            records.push(b" ");
            place(records, of);
        }
        Rvalue::Len(of) => {
            records.push(b"len ");
            place(records, of);
        }
        Rvalue::IsVariant { variant, place: of } => {
            field(records, b"is-variant variant=", variant);
            records.push(b" ");
            place(records, of);
        }
        Rvalue::Call {
            signature,
            callee,
            args,
        } => {
            field(records, b"call signature=", signature);
            field(records, b" v", callee);
            records.push(b" [");
            let count = bodies.args[args as usize] as usize;
            let list = &bodies.args[args as usize + 1..args as usize + 1 + count];
            for (at, &arg) in list.iter().enumerate() {
                if at > 0 {
                    records.push(b",");
                }
                field(records, b"v", arg);
            }
            records.push(b"]");
        }
    }
}

fn write_scalar(records: &mut Records<'_, impl Write>, scalar: Scalar) {
    match scalar {
        Scalar::Integer(bits) => {
            records.push(b"integer bits=0x");
            hex(records, bits.get(), 32);
        }
        Scalar::Float(ty, bits) => {
            records.push(ty.name().as_bytes());
            records.push(b" bits=0x");
            let digits = match ty {
                FloatTy::F16 => 4,
                FloatTy::F32 => 8,
                FloatTy::F64 => 16,
                FloatTy::F128 => 32,
            };
            hex(records, bits.get(), digits);
        }
        Scalar::Bool(value) => records.push(if value { b"bool true" } else { b"bool false" }),
        Scalar::Char(c) => records.push(format!("char U+{:06X}", u32::from(c)).as_bytes()),
    }
}

fn hex(records: &mut Records<'_, impl Write>, value: u128, digits: u32) {
    for shift in (0..digits).rev() {
        let digit = ((value >> (4 * shift)) & 0xF) as u8;
        records.push(&[if digit < 10 {
            b'0' + digit
        } else {
            b'a' + digit - 10
        }]);
    }
}

fn write_term(records: &mut Records<'_, impl Write>, term: Term) {
    match term {
        Term::Jump(target) => field(records, b"    jump b", target),
        Term::Branch { cond, then, els } => {
            field(records, b"    branch v", cond);
            field(records, b" b", then);
            field(records, b" b", els);
        }
        Term::Return(value) => field(records, b"    return v", value),
        Term::Unreachable => records.push(b"    unreachable"),
        Term::FalseEdge { real, imaginary } => {
            field(records, b"    false-edge real=b", real);
            field(records, b" imaginary=b", imaginary);
        }
        Term::Unwind { next, cleanup, .. } => {
            field(records, b"    unwind b", next);
            field(records, b" b", cleanup);
        }
        Term::Cleanup { next, cleanup, .. } => {
            field(records, b"    unwind-cleanup b", next);
            field(records, b" b", cleanup);
        }
        Term::Resume => records.push(b"    resume"),
        Term::Suspend { value, next, .. } => {
            records.push(b"    suspend");
            if value != NONE {
                field(records, b" v", value);
            }
            field(records, b" b", next);
        }
        Term::Cancelled => records.push(b"    cancelled"),
        Term::Open => unreachable!("every block is terminated"),
    }
}
