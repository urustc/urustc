//! Translation of dev/src/wasm/select_objects.cpp.
use super::{
    lowir_instruction_h::{Instruction, Value, kNoId},
    lowir_types_h::{Opcode, TypeKind, storage_bytes},
    wasm_abi_h::memory_value,
    wasm_mir_h::{Error, Op},
    wasm_selector_h::{Place, Selector},
};

const INLINE_BYTES: u64 = 64;

#[derive(Clone, Copy)]
struct Piece {
    load: Op,
    store: Op,
    bytes: u32,
}

fn piece_of(bytes: u64) -> Piece {
    if bytes >= 8 {
        return Piece {
            load: Op::I64Load,
            store: Op::I64Store,
            bytes: 8,
        };
    }
    if bytes >= 4 {
        return Piece {
            load: Op::I32Load,
            store: Op::I32Store,
            bytes: 4,
        };
    }
    if bytes >= 2 {
        return Piece {
            load: Op::I32Load16U,
            store: Op::I32Store16,
            bytes: 2,
        };
    }
    Piece {
        load: Op::I32Load8U,
        store: Op::I32Store8,
        bytes: 1,
    }
}

impl Selector<'_> {
    pub(super) fn copy_bytes(
        &mut self,
        destination: &Place,
        source: &Place,
        bytes: u64,
    ) -> Result<(), Error> {
        if destination.local != kNoId
            && destination.local == source.local
            && destination.offset == source.offset
        {
            return Ok(());
        }
        if bytes == 0
            || bytes > INLINE_BYTES
            || bytes > (u32::MAX - destination.offset).into()
            || bytes > (u32::MAX - source.offset).into()
        {
            self.place_address(destination)?;
            self.place_address(source)?;
            self.address_constant(bytes)?;
            self.out_.emit(Op::MemoryCopy, &[0, 0])?;
            return Ok(());
        }
        // All loads precede the stores, even when the places overlap.
        const PIECES: usize = INLINE_BYTES as usize / 8 + 3;
        let mut pieces = [Piece {
            load: Op::Unreachable,
            store: Op::Unreachable,
            bytes: 0,
        }; PIECES];
        let mut offsets = [0; PIECES];
        let mut count = 0;
        let mut at = 0;
        while at < bytes {
            pieces[count] = piece_of(bytes - at);
            offsets[count] = at as u32;
            self.place_base(destination)?;
            self.place_base(source)?;
            self.out_
                .emit(pieces[count].load, &[0, u64::from(source.offset) + at])?;
            at += u64::from(pieces[count].bytes);
            count += 1;
        }
        while count != 0 {
            count -= 1;
            self.out_.emit(
                pieces[count].store,
                &[0, (destination.offset + offsets[count]).into()],
            )?;
        }
        Ok(())
    }

    pub(super) fn zero_bytes(&mut self, destination: &Place, bytes: u64) -> Result<(), Error> {
        if bytes == 0 || bytes > INLINE_BYTES || bytes > (u32::MAX - destination.offset).into() {
            self.place_address(destination)?;
            self.out_.emit(Op::I32Const, &[0])?;
            self.address_constant(bytes)?;
            self.out_.emit(Op::MemoryFill, &[0])?;
            return Ok(());
        }
        let mut at = 0;
        while at < bytes {
            let piece = piece_of(bytes - at);
            self.place_base(destination)?;
            self.out_.emit(
                if piece.bytes == 8 {
                    Op::I64Const
                } else {
                    Op::I32Const
                },
                &[0],
            )?;
            self.out_
                .emit(piece.store, &[0, u64::from(destination.offset) + at])?;
            at += u64::from(piece.bytes);
        }
        Ok(())
    }

    fn copy_object(&mut self, source: Value, destination: Value, bytes: u64) -> Result<(), Error> {
        self.copy_bytes(&self.place_of(destination), &self.place_of(source), bytes)
    }

    pub(super) fn object_instruction(&mut self, inst: &Instruction) -> Result<bool, Error> {
        if !memory_value(inst.r#type) {
            return Ok(false);
        }
        match inst.op {
            Opcode::Load | Opcode::Copy => {
                if inst.r#type.kind() == TypeKind::I128 && inst.op == Opcode::Copy {
                    return Ok(false);
                }
                self.copy_object(
                    inst.ops[0],
                    Value::temp(inst.result),
                    storage_bytes(inst.r#type),
                )?;
            }
            Opcode::Store => {
                if inst.r#type.kind() == TypeKind::I128 {
                    self.wide_part(inst.ops[0], 0)?;
                    self.wide_part(inst.ops[0], 1)?;
                    self.store_wide(inst.ops[1])?;
                    return Ok(true);
                }
                self.copy_object(inst.ops[0], inst.ops[1], storage_bytes(inst.r#type))?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
