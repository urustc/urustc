//! A pointer or integer widened to i128 and packed with a fixed upper word.
//! If all direct callers agree on that word, fold its extraction in place.
//! Two repeated values can share two bodies without inlining at every call.
use super::*;

fn high_word(body: &FunctionBody, value: Value) -> Option<u64> {
    let def = |v: Value| {
        let temp = v
            .is(ValueKind::Temp)
            .then(|| &body.temps[v.index as usize])?;
        body.instructions.get(temp.def as usize)
    };
    let packed = def(value)?;
    if packed.op != Opcode::Binary || packed.sub != BinaryOp::Or.0 {
        return None;
    }
    let (a, b) = (packed.ops[0], packed.ops[1]);
    let (bits, low) = if a.is(ValueKind::Integer) {
        (a, b)
    } else {
        (b, a)
    };
    let ext = def(low)?;
    (bits.is(ValueKind::Integer)
        && ext.op == Opcode::Convert
        && ext.sub == ConvertOp::ZExt.0
        && storage_bytes(convert_source_type(ext)) <= 8)
        .then(|| body.literals[bits.index as usize].high)
}

fn extraction(body: &FunctionBody, param: u32) -> Option<usize> {
    let entry = body.layout.first()?;
    let mut id = body.blocks[*entry as usize].first;
    for _ in 0..16 {
        let inst = body.instructions.get(id as usize)?;
        let shift = inst.ops[1];
        if inst.op == Opcode::Binary
            && inst.sub == BinaryOp::UShr.0
            && inst.r#type.kind() == TypeKind::I128
            && inst.ops[0] == Value::temp(param)
            && shift.is(ValueKind::Integer)
        {
            let literal = body.literals[shift.index as usize];
            if literal.low == 64 && literal.high == 0 {
                return Some(id as usize);
            }
        }
        id = inst.next;
    }
    None
}

fn fold(
    program: &mut Program,
    function: SymbolId,
    index: usize,
    high: u64,
) -> Result<(), BadAlloc> {
    let detail = program.symbols[function as usize].detail as usize;
    let body = program.functions[detail]
        .body
        .get_mut()
        .expect("a private definition");
    let value = integer_value(body, Literal { low: high, high: 0 })?;
    let inst = &mut body.instructions[index];
    inst.op = Opcode::Copy;
    inst.sub = 0;
    inst.ops = [value, Value::none(), Value::none()];
    Ok(())
}

impl Specializer<'_> {
    pub(super) fn specialize_packed(
        &mut self,
        f: u32,
        names: &mut u32,
    ) -> Result<Option<SymbolId>, BadAlloc> {
        let sites = &self.sites[f as usize];
        if sites.len() < 2 || sites.len() > 64 {
            return Ok(None);
        }
        let symbol = self.graph.functions[f as usize];
        let meta = self.program.symbols[symbol as usize].metadata;
        if meta.facts.flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0) != 0 {
            return Ok(None);
        }
        let sig = self.signature_of(f);
        let Some(param) = (0..sig.parameter_count).find(|&p| {
            self.program.parameters[(sig.first_parameter + p) as usize]
                .r#type
                .kind()
                == TypeKind::I128
        }) else {
            return Ok(None);
        };
        let Some(index) = extraction(self.body_ref(f), param) else {
            return Ok(None);
        };
        let mut values = [0; 2];
        let mut second = 0u64;
        for (n, site) in sites.iter().enumerate() {
            let b = self.body_ref(site.caller);
            let call = &b.instructions[site.inst as usize];
            let v = b.operands[(call.extra_first + param) as usize];
            let Some(word) = high_word(b, v) else {
                return Ok(None);
            };
            if n == 0 {
                values[0] = word;
            }
            if word != values[0] {
                if second != 0 && word != values[1] {
                    return Ok(None);
                }
                values[1] = word;
                second |= 1 << n;
            }
        }
        let copy = if second != 0 {
            let count = second.count_ones() as usize;
            if count < 2 || sites.len() - count < 2 || self.body_ref(f).instructions.len() > 256 {
                return Ok(None);
            }
            let copy = private_copy(self.program, symbol, names)?;
            fold(self.program, copy, index, values[1])?;
            for (n, site) in sites.iter().enumerate() {
                if second & (1 << n) != 0 {
                    let caller = self.graph.functions[site.caller as usize];
                    let detail = self.program.symbols[caller as usize].detail as usize;
                    let b = self.program.functions[detail]
                        .body
                        .get_mut()
                        .expect("a caller");
                    b.instructions[site.inst as usize].ops[0] = Value::symbol(copy);
                }
            }
            copy
        } else {
            kNoId
        };
        fold(self.program, symbol, index, values[0])?;
        Ok(Some(copy))
    }
}
