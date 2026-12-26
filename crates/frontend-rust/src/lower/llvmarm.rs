//! Calls of the LLVM intrinsics of Arm ([`crate::isa::llvmarm`]): one
//! assembly block per call, the row's instructions over registers that the
//! backend allocates.
//!
//! A vector travels by its storage, which holds 8 or 16 bytes, and an `f16`
//! by its 2. Any other scalar passes its value. The vectors of a list are
//! in registers from `v0` on, as its instruction needs consecutive ones. A
//! result is written to its place, or to a slot that a scalar is read from.

use super::aggr::Repr;
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::isa::llvmarm::{self, Piece, Value};
use crate::lowered::{
    AsmDialect, AsmOperand, AsmPiece, AsmRegs, Assembly, InlineAsm, Inst, Operand, Ty, XMM,
};
use crate::names::NONE;
use crate::types::ty::{self, TyId, TyKind};

/// How a type fills a register: `lanes` of `bits`, 0 lanes for a scalar.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Shape {
    lanes: u32,
    bits: u32,
}

/// A call as its instructions name its values.
struct Call<'a> {
    frame: Frame,
    node: u32,
    values: &'a [u32],
    result: TyId,
    /// The result's storage, or a scalar's slot.
    out: u32,
    /// The first lowered argument.
    start: usize,
    /// An instruction reads after another has written.
    several: bool,
    operands: Vec<AsmOperand>,
    /// Each value that has an operand, and its element in a list.
    named: Vec<(Value, u8)>,
}

/// A register's place in a list: its number there and the list's length.
type Element = Option<(u8, u8)>;

impl Lower<'_> {
    /// A call of LLVM intrinsic `name` with call arguments `args` and result
    /// type `result`; `None` for a name without a row.
    pub(super) fn llvm_arm_call(
        &mut self,
        frame: Frame,
        name: &str,
        (args, result): (u32, TyId),
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        let first = args as usize + 1;
        let count = self.b.args[args as usize] as usize;
        let values = self.b.args[first..first + count].to_vec();
        if name == "llvm.prefetch.p0" {
            return self.arm_prefetch((frame, node), &values).map(Some);
        }
        let Some(text) = llvmarm::row(name) else {
            return Ok(None);
        };
        let signature = |this: &Self| this.error(frame, node, llvmarm::SIGNATURE);
        let pieces = llvmarm::pieces(text).ok_or_else(|| signature(self))?;
        let parameters = pieces.iter().filter_map(last_parameter).max();
        if parameters.map_or(0, |last| usize::from(last) + 1) != count {
            return Err(signature(self));
        }
        let whole = self.repr_at(frame, result, node)?;
        let out = match whole {
            Repr::Obj { size, align, .. } => self.obj_slot(size, align),
            Repr::Scalar(ty) => {
                let bytes = ty.bits(self.platform) / 8;
                self.obj_slot(u64::from(bytes), bytes)
            }
            Repr::Zero => NONE,
        };
        let mut call = Call {
            frame,
            node,
            values: &values,
            result,
            out,
            start: self.p.args.len(),
            several: text.contains('\n'),
            operands: Vec::new(),
            named: Vec::new(),
        };
        let vector = llvmarm::named_vector(name).map(|(lanes, bits)| Shape { lanes, bits });
        let mut written = Vec::new();
        for piece in pieces {
            self.arm_piece(&mut call, piece, vector, &mut written)?;
        }
        self.arm_extensions(&mut written);
        let instruction = text.split(' ').next().unwrap_or_default();
        let memory = match text.contains("[$x") {
            true if instruction.starts_with("ld") => "read",
            true => "readwrite",
            false if matches!(instruction, "dmb" | "dsb" | "isb" | "hint") => "readwrite",
            false => "none",
        };
        // Only memory, a random number and a random tag are more than their
        // operands' values.
        let effect = memory != "none" || matches!(instruction, "mrs" | "irg");
        let (operands, start) = (call.operands, call.start);
        self.arm_block((operands, start), written, (memory, effect));
        Ok(Some(match whole {
            Repr::Scalar(ty) => {
                let dst = self.temp();
                self.emit(Inst::Load { dst, ty, slot: out });
                (Some(Operand::Temp(dst)), NONE)
            }
            _ => (None, out),
        }))
    }

    /// Emits the block of `pieces` over `operands`, whose arguments start at
    /// `start`.
    fn arm_block(
        &mut self,
        (operands, start): (Vec<AsmOperand>, usize),
        pieces: Vec<AsmPiece>,
        (memory, effect): (&'static str, bool),
    ) {
        let count = (self.p.args.len() - start) as u32;
        self.p.inline_asms.push(InlineAsm {
            dialect: AsmDialect::AArch64,
            memory,
            properties: if effect { 1 } else { 2 },
            state_read: 0,
            state_write: 1,
            args: count,
            operands,
            clobbers: 0,
            pieces,
        });
        let asm = self.p.assemblies.len() as u32;
        self.p
            .assemblies
            .push(Assembly::Inline(self.p.inline_asms.len() as u32 - 1));
        self.emit(Inst::AsmCall {
            asm,
            args: start as u32,
            count,
        });
    }

    /// `llvm.prefetch.p0(address, write, locality, data)`: the operation's
    /// number has the cache level, and locality 0 is a stream.
    fn arm_prefetch(
        &mut self,
        (frame, node): (Frame, u32),
        values: &[u32],
    ) -> LResult<(Option<Operand>, u32)> {
        let &[address, write, locality, data] = values else {
            return Err(self.error(frame, node, llvmarm::SIGNATURE));
        };
        let mut constant = |arg| -> LResult<i64> {
            self.constant_arg(frame, arg, node)?
                .ok_or_else(|| self.error(frame, node, llvmarm::CONSTANT))
        };
        let (write, locality, data) = (constant(write)?, constant(locality)?, constant(data)?);
        let level = if locality == 0 { 0 } else { 3 - locality };
        let operation = write << 4 | (1 - data) << 3 | level << 1 | i64::from(locality == 0);
        let start = self.p.args.len();
        let address = self.operand(frame, address, node)?;
        self.p.args.push(address);
        let operand = AsmOperand {
            ty: Some(Ty::Ptr),
            bytes: 16,
            input: 0,
            output: NONE,
            access: 1,
            storage: false,
            early: false,
            regs: AsmRegs::ArmGeneral,
        };
        let pieces = vec![
            AsmPiece::Text(format!("prfm #{operation}, [").into()),
            AsmPiece::Use {
                operand: 0,
                bits: 64,
                shift: 0,
            },
            AsmPiece::Text("]".into()),
        ];
        self.arm_block((vec![operand], start), pieces, ("readwrite", true));
        Ok((None, NONE))
    }

    /// Writes `piece` of `call`'s instructions to `out`. `vector` is the
    /// shape that the intrinsic's name states.
    fn arm_piece(
        &mut self,
        call: &mut Call<'_>,
        piece: Piece,
        vector: Option<Shape>,
        out: &mut Vec<AsmPiece>,
    ) -> LResult<()> {
        let text = |out: &mut Vec<AsmPiece>, text: String| out.push(AsmPiece::Text(text.into()));
        match piece {
            Piece::Text(fixed) => out.push(AsmPiece::Text(fixed.into())),
            Piece::Constant(at) => {
                let arg = call.values[usize::from(at)];
                let value = self
                    .constant_arg(call.frame, arg, call.node)?
                    .ok_or_else(|| self.error(call.frame, call.node, llvmarm::CONSTANT))?;
                text(out, value.to_string());
            }
            Piece::Register(value, view) => {
                let shape = self.arm_shape(call, value)?;
                let general = match view {
                    b'w' | b'x' => true,
                    b'g' => shape.lanes == 0 && shape.bits >= 32,
                    _ => false,
                };
                let operand = self.arm_operand(call, value, None, general)?;
                let (bits, suffix) = match view {
                    b'v' => (0, String::new()),
                    b'e' => (0, format!(".{}", letter(shape.bits))),
                    b'b' => (8, String::new()),
                    b'h' => (16, String::new()),
                    b's' | b'w' => (32, String::new()),
                    b'd' | b'x' => (64, String::new()),
                    b'q' => (128, String::new()),
                    _ if shape.lanes > 1 => (0, arrangement(shape)),
                    _ => (shape.bits as u16, String::new()),
                };
                out.push(AsmPiece::Use {
                    operand,
                    bits,
                    shift: 0,
                });
                if !suffix.is_empty() {
                    text(out, suffix);
                }
            }
            Piece::List {
                value,
                count,
                elements,
            } => {
                let shape = match value {
                    Value::Parameter(_) => self.arm_shape(call, value)?,
                    Value::Result { .. } => {
                        vector.ok_or_else(|| self.error(call.frame, call.node, UNSUPPORTED))?
                    }
                };
                let suffix = match elements {
                    true => format!(".{}", letter(shape.bits)),
                    false => arrangement(shape),
                };
                for at in 0..count {
                    text(out, if at == 0 { "{" } else { ", " }.to_owned());
                    let operand = self.arm_operand(call, value, Some((at, count)), false)?;
                    out.push(AsmPiece::Use {
                        operand,
                        bits: 0,
                        shift: 0,
                    });
                    text(out, suffix.clone());
                }
                text(out, "}".to_owned());
            }
        }
        Ok(())
    }

    /// The operand of `value`, or of vector `element` of the list that starts
    /// with it, made where it is named first.
    fn arm_operand(
        &mut self,
        call: &mut Call<'_>,
        value: Value,
        element: Element,
        general: bool,
    ) -> LResult<u32> {
        let (frame, node) = (call.frame, call.node);
        let at = element.map_or(0, |(at, _)| at);
        // The register of a tied result is named as the result only.
        let known = call.named.iter().position(|&named| named == (value, at));
        if let Some(known) = known {
            return Ok(known as u32);
        }
        let regs = match element {
            Some((at, _)) => AsmRegs::Fixed(XMM[usize::from(at)]),
            None if general => AsmRegs::ArmGeneral,
            None => AsmRegs::ArmVector(32),
        };
        let mut operand = AsmOperand {
            ty: None,
            bytes: 16,
            input: NONE,
            output: NONE,
            access: 0,
            storage: false,
            early: false,
            regs,
        };
        let input = match value {
            Value::Parameter(first) => Some(first + at),
            Value::Result { from, .. } => from.map(|first| first + at),
        };
        if let Some(input) = input {
            let arg = call.values[usize::from(input)];
            let t = self.val(frame, arg).0;
            (operand.ty, operand.bytes) = self.arm_register(frame, t, node)?;
            operand.storage = operand.ty.is_none();
            let passed = match operand.ty {
                None => self.object_address(frame, arg, node)?,
                Some(_) => self.operand(frame, arg, node)?,
            };
            operand.input = (self.p.args.len() - call.start) as u32;
            operand.access |= 1;
            self.p.args.push(passed);
        }
        if let Value::Result { field, .. } = value {
            let mut offset = 0;
            let t = match field {
                Some(field) => {
                    offset = self.typed.layouts.offset(call.result, u32::from(field));
                    self.arm_field(call, field)?
                }
                None => call.result,
            };
            let (ty, bytes) = match element {
                // A result of several vectors is one after the other.
                Some((at, count)) => match self.repr_at(frame, t, node)? {
                    Repr::Obj { size, .. } if matches!(size / u64::from(count), 8 | 16) => {
                        let bytes = size / u64::from(count);
                        offset += u64::from(at) * bytes;
                        (None, bytes as u8)
                    }
                    _ => return Err(self.error(frame, node, llvmarm::SIGNATURE)),
                },
                None => self.arm_register(frame, t, node)?,
            };
            if input.is_some() && (ty.is_none(), bytes) != (operand.ty.is_none(), operand.bytes) {
                return Err(self.error(frame, node, llvmarm::SIGNATURE));
            }
            (operand.ty, operand.bytes) = (ty, bytes);
            operand.early = call.several && input.is_none();
            let mut address = self.slot_addr(call.out);
            if offset != 0 {
                let dst = self.temp();
                let offset = self.p.int(u128::from(offset));
                self.emit(Inst::Index {
                    dst,
                    base: address,
                    offset,
                });
                address = Operand::Temp(dst);
            }
            operand.output = (self.p.args.len() - call.start) as u32;
            operand.access |= 2;
            self.p.args.push(address);
        }
        call.operands.push(operand);
        call.named.push((value, at));
        Ok(call.operands.len() as u32 - 1)
    }

    /// The type a value of type `t` passes in a register, or `None` and the
    /// bytes of its storage.
    fn arm_register(&self, frame: Frame, t: TyId, node: u32) -> LResult<(Option<Ty>, u8)> {
        match self.repr_at(frame, t, node)? {
            // A register holds more than the bit.
            Repr::Scalar(Ty::I1) => Ok((Some(Ty::U8), 16)),
            Repr::Scalar(ty) => Ok((Some(ty), 16)),
            Repr::Obj { size, .. } if matches!(size, 2 | 8 | 16) => Ok((None, size as u8)),
            _ => Err(self.error(frame, node, UNSUPPORTED)),
        }
    }

    /// How `value` of `call` fills a register.
    fn arm_shape(&self, call: &Call<'_>, value: Value) -> LResult<Shape> {
        let t = match value {
            Value::Parameter(at) => self.val(call.frame, call.values[usize::from(at)]).0,
            Value::Result { field: None, .. } => call.result,
            Value::Result {
                field: Some(field), ..
            } => self.arm_field(call, field)?,
        };
        let (element, lanes) = match self.vector_shape(t) {
            Some((element, lanes)) => (element, lanes as u32),
            None => (t, 0),
        };
        let bits = match (ty::as_int(element), ty::as_float(element)) {
            (Some(int), _) => int.bits(self.platform),
            (_, Some(float)) => float.bits(),
            // A pointer, or a flag, whose instruction states its width.
            _ => 64,
        };
        Ok(Shape { lanes, bits })
    }

    /// The type of field `field` of `call`'s result.
    fn arm_field(&self, call: &Call<'_>, field: u8) -> LResult<TyId> {
        let types = &self.typed.types;
        let found = match types.kind(call.result) {
            TyKind::Tuple(list) => types.list(list).get(usize::from(field)).copied(),
            _ => self.typed.adts.of_ty(types, call.result).and_then(|adt| {
                let first = self.typed.adts.adts[adt as usize].first;
                let fields = self.typed.adts.variant_fields(first);
                fields.get(usize::from(field)).map(|f| f.ty)
            }),
        };
        found.ok_or_else(|| self.error(call.frame, call.node, llvmarm::SIGNATURE))
    }
}

/// The last parameter that `piece` names.
fn last_parameter(piece: &Piece) -> Option<u8> {
    let named = |value| match value {
        Value::Parameter(at) => Some(at),
        Value::Result { from, .. } => from,
    };
    match *piece {
        Piece::Text(_) => None,
        Piece::Constant(at) => Some(at),
        Piece::Register(value, _) => named(value),
        Piece::List { value, count, .. } => named(value).map(|first| first + count - 1),
    }
}

/// The letter of an element of `bits`.
fn letter(bits: u32) -> char {
    match bits {
        8 => 'b',
        16 => 'h',
        32 => 's',
        64 => 'd',
        _ => 'q',
    }
}

/// A vector's lanes as its register's name states them.
fn arrangement(shape: Shape) -> String {
    format!(".{}{}", shape.lanes, letter(shape.bits))
}
