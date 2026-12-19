use super::*;

fn set_back_edge(p: &mut FunctionBody, phi: Value, next: Value) {
    let inst = r!(p, instructions, r!(p, temps, phi.index).def);
    w!(p, operands, inst.extra_first + 3) = next;
}

impl LoopVectorizer<'_, '_> {
    pub(super) fn exact_scalar(&mut self, v: Value, from: Type) -> Result<Value, BadAlloc> {
        let kind = from.kind();
        let p = self.body();
        {
            if !v.is(ValueKind::Temp)
                && !p.temps.is_empty()
                && kind != TypeKind::U32
                && lane_bytes(from) >= 4
            {
                return Ok(v);
            }
        }
        if matches!(
            kind,
            TypeKind::I32 | TypeKind::I64 | TypeKind::F32 | TypeKind::F64
        ) {
            return Ok(v);
        }
        if !v.is(ValueKind::Temp) {
            return Ok(v);
        }
        let wanted = Type::scalar(if lane_bytes(from) == 8 {
            TypeKind::I64
        } else {
            TypeKind::I32
        });
        if lane_bytes(from) == 4 {
            let mut copy = make_instruction(Opcode::Copy, wanted);
            copy.ops[0] = v;
            return self.emit(copy, wanted);
        }
        self.convert(ConvertOp::ZExt, wanted, from, v)
    }
    pub(super) fn broadcast(&mut self, v: Value, r#type: Type) -> Result<Value, BadAlloc> {
        let key = (v, r#type.kind());
        for known in &self.broadcasts {
            if known.0 == key {
                return Ok(known.1);
            }
        }
        let block = self.block;
        let tail = self.tail;
        self.at(self.vector_pre, self.pre_tail);
        // phi_input's exclusive body borrow ends before emission. Literal words are
        // read before any append, and the current insertion state is kept.
        {
            let bytes = lane_bytes(r#type);
            let p = self.body_mut();
            let value = crate::compat::cpp_try!(phi_input(p, r#type, v));

            let out = if v.is(ValueKind::Integer)
                && r!(p, literals, v.index).low == 0
                && r!(p, literals, v.index).high == 0
            {
                crate::compat::cpp_try!(self.vector(
                    VectorOp::Pzero,
                    Value::none(),
                    Value::none(),
                    -1,
                ))
            } else if r#type.is_float() {
                let from = crate::compat::cpp_try!(self.vector(
                    if bytes == 8 {
                        VectorOp::Fromf64
                    } else {
                        VectorOp::Fromf32
                    },
                    value,
                    Value::none(),
                    -1,
                ));
                crate::compat::cpp_try!(self.vector(
                    VectorOp::Pshufd,
                    from,
                    Value::none(),
                    if bytes == 8 { 0x44 } else { 0 },
                ))
            } else if bytes == 8 {
                let exact = crate::compat::cpp_try!(self.exact_scalar(value, r#type));
                let from = crate::compat::cpp_try!(self.vector(
                    VectorOp::Fromi64,
                    exact,
                    Value::none(),
                    -1,
                ));
                crate::compat::cpp_try!(self.vector(VectorOp::Pshufd, from, Value::none(), 0x44,))
            } else if bytes == 4 {
                let exact = crate::compat::cpp_try!(self.exact_scalar(value, r#type));
                let from = crate::compat::cpp_try!(self.vector(
                    VectorOp::Fromi32,
                    exact,
                    Value::none(),
                    -1,
                ));
                crate::compat::cpp_try!(self.vector(VectorOp::Pshufd, from, Value::none(), 0,))
            } else {
                let mut low = crate::compat::cpp_try!(self.exact_scalar(value, r#type));
                if bytes == 1 {
                    low = if v.is(ValueKind::Integer) {
                        let bits = r!(self.body(), literals, v.index).low;
                        crate::compat::cpp_try!(self.literal((bits & 0xff) as i64 * 0x0101))
                    } else {
                        let factor = crate::compat::cpp_try!(self.literal(0x0101));
                        crate::compat::cpp_try!(self.binary(
                            BinaryOp::Mul,
                            Type::scalar(TypeKind::I32),
                            low,
                            factor,
                            Type::scalar(TypeKind::I32),
                        ))
                    };
                } else if v.is(ValueKind::Integer) {
                    let bits = r!(self.body(), literals, v.index).low;
                    low = crate::compat::cpp_try!(self.literal((bits & 0xffff) as i64));
                }
                let from =
                    crate::compat::cpp_try!(
                        self.vector(VectorOp::Fromi32, low, Value::none(), -1,)
                    );
                let words =
                    crate::compat::cpp_try!(
                        self.vector(VectorOp::Pshuflw, from, Value::none(), 0,)
                    );
                crate::compat::cpp_try!(self.vector(VectorOp::Pshufd, words, Value::none(), 0,))
            };
            self.pre_tail = self.tail;
            self.at(block, tail);
            crate::compat::cpp_try!(vector::push(&mut self.broadcasts, (key, out)));
            Ok(out)
        }
    }
    pub(super) fn wide(&mut self, v: Value, r#type: Type) -> Result<Value, BadAlloc> {
        if self.in_body(v) {
            if !self.fixed_lanes.is_empty() && self.fixed_lanes[v.index as usize] != 0 {
                return self.vector(
                    VectorOp::Pshufd,
                    self.wides[v.index as usize],
                    Value::none(),
                    0x55 * (i32::from(self.fixed_lanes[v.index as usize]) - 1),
                );
            }
            return Ok(self.wides[v.index as usize]);
        }
        self.broadcast(v, r#type)
    }
    pub(super) fn scalar(&self, v: Value) -> Value {
        if v.is(ValueKind::Temp)
            && (v.index as usize) < self.scalars.len()
            && !self.scalars[v.index as usize].is(ValueKind::None)
        {
            self.scalars[v.index as usize]
        } else {
            v
        }
    }
    pub(super) fn widen_load(
        &mut self,
        address: Value,
        bytes: u32,
        origin: InstId,
    ) -> Result<Value, BadAlloc> {
        let kind = match bytes {
            16 => TypeKind::V128,
            8 => TypeKind::I64,
            4 => TypeKind::I32,
            _ => TypeKind::U16,
        };
        let mut load = make_instruction(Opcode::Load, Type::scalar(kind));
        load.ops[0] = address;
        load.location = self.body().instructions[origin as usize].location;
        let loaded = crate::compat::cpp_try!(self.emit(load, Type::scalar(kind)));
        if bytes == 16 {
            return Ok(loaded);
        }
        if bytes == 8 {
            return self.vector(VectorOp::Fromi64, loaded, Value::none(), -1);
        }
        if bytes == 4 {
            return self.vector(VectorOp::Fromi32, loaded, Value::none(), -1);
        }
        let v = crate::compat::cpp_try!(self.convert(
            ConvertOp::ZExt,
            Type::scalar(TypeKind::I32),
            Type::scalar(kind),
            loaded,
        ));
        self.vector(VectorOp::Fromi32, v, Value::none(), -1)
    }
    pub(super) fn widen_store(
        &mut self,
        value: Value,
        address: Value,
        bytes: u32,
        origin: InstId,
    ) -> Result<(), BadAlloc> {
        let mut out = value;
        let mut kind = TypeKind::V128;
        if bytes == 8 {
            out = crate::compat::cpp_try!(self.vector(VectorOp::Toi64, value, Value::none(), -1,));
            kind = TypeKind::I64;
        } else if bytes == 4 {
            out = crate::compat::cpp_try!(self.vector(VectorOp::Toi32, value, Value::none(), -1,));
            kind = TypeKind::I32;
        } else if bytes == 2 {
            kind = TypeKind::I16;
            let v =
                crate::compat::cpp_try!(self.vector(VectorOp::Toi32, value, Value::none(), -1,));
            out = crate::compat::cpp_try!(self.convert(
                ConvertOp::Trunc,
                Type::scalar(kind),
                Type::scalar(TypeKind::I32),
                v,
            ));
        }
        let mut store = make_instruction(Opcode::Store, Type::scalar(kind));
        store.ops[0] = out;
        store.ops[1] = address;
        store.location = self.body().instructions[origin as usize].location;
        self.emit_void(&store)
    }
    pub(super) fn extend(
        &mut self,
        mut v: Value,
        mut from: u32,
        to: u32,
        is_signed: bool,
    ) -> Result<Value, BadAlloc> {
        let z = crate::compat::cpp_try!(self.literal(0));
        let zero = crate::compat::cpp_try!(self.broadcast(z, Type::scalar(TypeKind::I32)));
        while from < to {
            if from == 1 {
                if is_signed {
                    let dup = crate::compat::cpp_try!(self.vector(VectorOp::Punpcklbw, v, v, -1,));
                    v = crate::compat::cpp_try!(self.vector(
                        VectorOp::Psrawi,
                        dup,
                        Value::none(),
                        8,
                    ));
                } else {
                    v = crate::compat::cpp_try!(self.vector(VectorOp::Punpcklbw, v, zero, -1,));
                }
            } else if from == 2 {
                if is_signed {
                    let dup = crate::compat::cpp_try!(self.vector(VectorOp::Punpcklwd, v, v, -1,));
                    v = crate::compat::cpp_try!(self.vector(
                        VectorOp::Psradi,
                        dup,
                        Value::none(),
                        16,
                    ));
                } else {
                    v = crate::compat::cpp_try!(self.vector(VectorOp::Punpcklwd, v, zero, -1,));
                }
            } else {
                let sign = if is_signed {
                    crate::compat::cpp_try!(self.vector(VectorOp::Pcmpgtd, zero, v, -1))
                } else {
                    zero
                };
                v = crate::compat::cpp_try!(self.vector(VectorOp::Punpckldq, v, sign, -1));
            }
            from *= 2;
        }
        Ok(v)
    }
    pub(super) fn narrow(
        &mut self,
        mut v: Value,
        mut from: u32,
        to: u32,
    ) -> Result<Value, BadAlloc> {
        while from > to {
            if from == 2 {
                let mask = crate::compat::cpp_try!(self.literal(0xff));
                let mask =
                    crate::compat::cpp_try!(self.broadcast(mask, Type::scalar(TypeKind::I16)));
                let kept = crate::compat::cpp_try!(self.vector(VectorOp::Pand, v, mask, -1));
                v = crate::compat::cpp_try!(self.vector(VectorOp::Packuswb, kept, kept, -1,));
            } else if from == 4 {
                let left =
                    crate::compat::cpp_try!(self.vector(VectorOp::Pslldi, v, Value::none(), 16,));
                let kept =
                    crate::compat::cpp_try!(
                        self.vector(VectorOp::Psradi, left, Value::none(), 16,)
                    );
                v = crate::compat::cpp_try!(self.vector(VectorOp::Packssdw, kept, kept, -1,));
            } else {
                let shuffle = if is_aarch64(self.c.program().target) && self.lanes == 2 {
                    0x88
                } else {
                    0x08
                };
                v = crate::compat::cpp_try!(self.vector(
                    VectorOp::Pshufd,
                    v,
                    Value::none(),
                    shuffle
                ));
            }
            from /= 2;
        }
        Ok(v)
    }
    pub(super) fn pack(
        &mut self,
        mut v: Value,
        from: u32,
        to: u32,
        to_unsigned: bool,
    ) -> Result<Value, BadAlloc> {
        if from == 4 {
            v = self.vector(VectorOp::Packssdw, v, v, -1)?;
        }
        if to == 1 {
            v = self.vector(
                if to_unsigned {
                    VectorOp::Packuswb
                } else {
                    VectorOp::Packsswb
                },
                v,
                v,
                -1,
            )?;
        }
        Ok(v)
    }
    pub(super) fn widen_convert(&mut self, inst: &Instruction) -> Result<(), BadAlloc> {
        let source = convert_source_type(inst);
        let from = lane_bytes(source);
        let to = lane_bytes(inst.r#type);
        let (mut to_unsigned, mut packed_from) = (false, 0);
        let packed = self.packed_source(inst, &mut packed_from, &mut to_unsigned);
        if !packed.is(ValueKind::None) {
            // Copy the type before emission can grow the body storage.
            let ty = r!(self.body(), temps, packed.index).r#type;
            let v = self.wide(packed, ty)?;
            self.wides[inst.result as usize] = self.pack(v, packed_from, to, to_unsigned)?;
            return Ok(());
        }
        let v = crate::compat::cpp_try!(self.wide(inst.ops[0], source));
        let out = match ConvertOp(inst.sub) {
            ConvertOp::SExt => crate::compat::cpp_try!(self.extend(v, from, to, true)),
            ConvertOp::ZExt => crate::compat::cpp_try!(self.extend(v, from, to, false)),
            ConvertOp::Trunc => {
                let input = inst.ops[0];
                if from == 8
                    && to == 4
                    && !self.narrow_counters.is_empty()
                    && input.is(ValueKind::Temp)
                    && (input.index as usize) < self.narrow_counters.len()
                    && self.narrow_counters[input.index as usize] != 0
                {
                    v
                } else {
                    crate::compat::cpp_try!(self.narrow(v, from, to))
                }
            }
            ConvertOp::SIToFP if from == 8 => self.widen_word_to_double(v, true)?,
            ConvertOp::UIToFP => self.widen_word_to_double(v, false)?,
            ConvertOp::SIToFP => crate::compat::cpp_try!(self.vector(
                if to == 8 {
                    VectorOp::Cvtdq2pd
                } else {
                    VectorOp::Cvtdq2ps
                },
                v,
                Value::none(),
                -1,
            )),
            ConvertOp::FPToSI => crate::compat::cpp_try!(self.vector(
                if from == 8 {
                    VectorOp::Cvttpd2dq
                } else {
                    VectorOp::Cvttps2dq
                },
                v,
                Value::none(),
                -1,
            )),
            ConvertOp::FPExt => {
                crate::compat::cpp_try!(self.vector(VectorOp::Cvtps2pd, v, Value::none(), -1,))
            }
            _ => crate::compat::cpp_try!(self.vector(VectorOp::Cvtpd2ps, v, Value::none(), -1,)),
        };
        self.wides[inst.result as usize] = out;
        Ok(())
    }
    pub(super) fn widen_word_to_double(
        &mut self,
        mut v: Value,
        is_signed: bool,
    ) -> Result<Value, BadAlloc> {
        let i64_type = Type::scalar(TypeKind::I64);
        let bits = |this: &mut Self, pattern: u64| -> Result<Value, BadAlloc> {
            let value = this.literal(pattern as i64)?;
            this.broadcast(value, i64_type)
        };
        if is_signed {
            let sign = bits(self, 0x8000000000000000)?;
            v = self.vector(VectorOp::Pxor, v, sign, -1)?;
        }
        let high_bias = bits(self, 0x4530000000000000)?;
        let shifted = self.vector(VectorOp::Psrlqi, v, Value::none(), 32)?;
        let high = self.vector(VectorOp::Por, shifted, high_bias, -1)?;
        let low_bias = bits(self, 0x4330000000000000)?;
        let low_half = bits(self, 0xffffffff)?;
        let masked = self.vector(VectorOp::Pand, v, low_half, -1)?;
        let low = self.vector(VectorOp::Por, masked, low_bias, -1)?;
        let both = bits(
            self,
            if is_signed {
                0x4530000080100000
            } else {
                0x4530000000100000
            },
        )?;
        let above = self.vector(VectorOp::Subpd, high, both, -1)?;
        self.vector(VectorOp::Addpd, above, low, -1)
    }
    pub(super) fn widen_multiply(&mut self, a: Value, b: Value) -> Result<Value, BadAlloc> {
        if self.c.costs.packed_i32_multiply {
            return self.vector(VectorOp::Pmulld, a, b, -1);
        }
        if self.lanes == 2 {
            let spread_a =
                crate::compat::cpp_try!(self.vector(VectorOp::Pshufd, a, Value::none(), 0x50,));
            let spread_b =
                crate::compat::cpp_try!(self.vector(VectorOp::Pshufd, b, Value::none(), 0x50,));
            let product =
                crate::compat::cpp_try!(self.vector(VectorOp::Pmuludq, spread_a, spread_b, -1,));
            return self.vector(VectorOp::Pshufd, product, Value::none(), 0x08);
        }
        let even = crate::compat::cpp_try!(self.vector(VectorOp::Pmuludq, a, b, -1));
        let high_a = crate::compat::cpp_try!(self.vector(VectorOp::Psrlqi, a, Value::none(), 32));
        let high_b = crate::compat::cpp_try!(self.vector(VectorOp::Psrlqi, b, Value::none(), 32));
        let odd = crate::compat::cpp_try!(self.vector(VectorOp::Pmuludq, high_a, high_b, -1));
        let low_even =
            crate::compat::cpp_try!(self.vector(VectorOp::Pshufd, even, Value::none(), 0x08,));
        let low_odd =
            crate::compat::cpp_try!(self.vector(VectorOp::Pshufd, odd, Value::none(), 0x08,));
        self.vector(VectorOp::Punpckldq, low_even, low_odd, -1)
    }
    pub(super) fn widen_mask(
        &mut self,
        test: &Instruction,
        swapped: &mut bool,
    ) -> Result<Value, BadAlloc> {
        let mut a = crate::compat::cpp_try!(self.wide(test.ops[0], test.r#type));
        let mut b = crate::compat::cpp_try!(self.wide(test.ops[1], test.r#type));
        let mut p = ComparePredicate(test.sub);
        *swapped = false;
        if test.r#type.is_float() {
            let op = if lane_bytes(test.r#type) == 8 {
                VectorOp::Cmppd
            } else {
                VectorOp::Cmpps
            };
            return match p {
                ComparePredicate::Eq => self.vector(op, a, b, 0),
                ComparePredicate::Ne => self.vector(op, a, b, 4),
                ComparePredicate::Lt => self.vector(op, a, b, 1),
                ComparePredicate::Le => self.vector(op, a, b, 2),
                ComparePredicate::Gt => self.vector(op, b, a, 1),
                _ => self.vector(op, b, a, 2),
            };
        }
        let bytes = lane_bytes(test.r#type);
        if matches!(
            p,
            ComparePredicate::Ult
                | ComparePredicate::Ule
                | ComparePredicate::Ugt
                | ComparePredicate::Uge
        ) {
            let sign_bit = 1u64 << (bytes * 8 - 1);
            // The read-only bound queries end before any emission mutates storage.
            let body = self.body();
            let flip = index_upper_bound(body, test.ops[0]) >= sign_bit
                || index_upper_bound(body, test.ops[1]) >= sign_bit;
            if flip {
                let value = self.literal(sign_bit as i64)?;
                let sign = self.broadcast(value, test.r#type)?;
                a = self.vector(VectorOp::Pxor, a, sign, -1)?;
                b = self.vector(VectorOp::Pxor, b, sign, -1)?;
            }
            p = match p {
                ComparePredicate::Ult => ComparePredicate::Lt,
                ComparePredicate::Ule => ComparePredicate::Le,
                ComparePredicate::Ugt => ComparePredicate::Gt,
                _ => ComparePredicate::Ge,
            };
        }
        let equal = match bytes {
            1 => VectorOp::Pcmpeqb,
            2 => VectorOp::Pcmpeqw,
            _ => VectorOp::Pcmpeqd,
        };
        let greater = match bytes {
            1 => VectorOp::Pcmpgtb,
            2 => VectorOp::Pcmpgtw,
            _ => VectorOp::Pcmpgtd,
        };
        *swapped = matches!(
            p,
            ComparePredicate::Ne | ComparePredicate::Le | ComparePredicate::Ge
        );
        match p {
            ComparePredicate::Eq | ComparePredicate::Ne => self.vector(equal, a, b, -1),
            ComparePredicate::Gt | ComparePredicate::Le => self.vector(greater, a, b, -1),
            _ => self.vector(greater, b, a, -1),
        }
    }
    pub(super) fn widen_binary(&mut self, inst: &Instruction) -> Result<(), BadAlloc> {
        for k in 0..self.reductions.len() {
            let r = self.reductions[k];
            if r.ordered && r.next == inst.result {
                let lanes = crate::compat::cpp_try!(self.wide(r.operand, r.r#type));
                self.reductions[k].next_sum = crate::compat::cpp_try!(self.add_in_order(
                    &r,
                    self.wides[r.phi as usize],
                    lanes,
                ));
                return Ok(());
            }
        }
        let mut shift = 0;
        if self.halves(inst, &mut shift) {
            let a = crate::compat::cpp_try!(self.wide(inst.ops[0], inst.r#type));
            let sign =
                crate::compat::cpp_try!(self.vector(VectorOp::Psradi, a, Value::none(), 31,));
            let bias = crate::compat::cpp_try!(self.vector(
                VectorOp::Psrldi,
                sign,
                Value::none(),
                32 - shift as i32,
            ));
            let rounded = crate::compat::cpp_try!(self.vector(VectorOp::Paddd, a, bias, -1));
            self.wides[inst.result as usize] = crate::compat::cpp_try!(self.vector(
                VectorOp::Psradi,
                rounded,
                Value::none(),
                shift as i32,
            ));
            return Ok(());
        }
        let operation = BinaryOp(inst.sub);
        let mut op = VectorOp::Pzero;
        {
            if lane_shift(operation, inst.r#type, &mut op) {
                if !inst.ops[1].is(ValueKind::Integer) {
                    self.wides[inst.result as usize] = self.widen_shift(inst)?;
                    return Ok(());
                }
                let a = crate::compat::cpp_try!(self.wide(inst.ops[0], inst.r#type));
                let imm = r!(self.body(), literals, inst.ops[1].index).low as i32;
                self.wides[inst.result as usize] =
                    crate::compat::cpp_try!(self.vector(op, a, Value::none(), imm));
                return Ok(());
            }
            if operation == BinaryOp::Mul
                && !inst.r#type.is_float()
                && lane_bytes(inst.r#type) == 4
                && inst.ops[1].is(ValueKind::Integer)
            {
                let factor = r!(self.body(), literals, inst.ops[1].index).low as u32;
                if factor != 0 && factor & (factor - 1) == 0 {
                    let mut shift = 0;
                    while factor >> shift != 1 {
                        shift += 1;
                    }
                    let a = crate::compat::cpp_try!(self.wide(inst.ops[0], inst.r#type));
                    self.wides[inst.result as usize] = crate::compat::cpp_try!(self.vector(
                        VectorOp::Pslldi,
                        a,
                        Value::none(),
                        shift
                    ));
                    return Ok(());
                }
            }
        }
        let mut a = crate::compat::cpp_try!(self.wide(inst.ops[0], inst.r#type));
        let mut b = crate::compat::cpp_try!(self.wide(inst.ops[1], inst.r#type));
        if !lane_operation(operation, inst.r#type, &mut op) {
            self.wides[inst.result as usize] = self.widen_multiply(a, b)?;
            return Ok(());
        }
        for r in &self.reductions {
            if r.next == inst.result && inst.ops[1] == Value::temp(r.phi) && vector_commutes(op) {
                std::mem::swap(&mut a, &mut b);
            }
        }
        self.wides[inst.result as usize] = self.vector(op, a, b, -1)?;
        Ok(())
    }
    pub(super) fn widen_shift(&mut self, inst: &Instruction) -> Result<Value, BadAlloc> {
        let a = self.wide(inst.ops[0], inst.r#type)?;
        let b = self.wide(inst.ops[1], inst.r#type)?;
        let mut parts = [Value::none(); 4];
        for (lane, part_entry) in parts.iter_mut().enumerate() {
            let extract = |this: &mut Self, mut v: Value| -> Result<Value, BadAlloc> {
                if lane != 0 {
                    v = this.vector(VectorOp::Pshufd, v, Value::none(), 0x55 * lane as i32)?;
                }
                let bits = this.vector(VectorOp::Toi32, v, Value::none(), -1)?;
                let mut copy = make_instruction(Opcode::Copy, inst.r#type);
                copy.ops[0] = bits;
                this.emit(copy, inst.r#type)
            };
            let x = extract(self, a)?;
            let count = extract(self, b)?;
            let shifted = self.binary(BinaryOp(inst.sub), inst.r#type, x, count, inst.r#type)?;
            let exact = self.exact_scalar(shifted, inst.r#type)?;
            *part_entry = self.vector(VectorOp::Fromi32, exact, Value::none(), -1)?;
        }
        let low = self.vector(VectorOp::Punpckldq, parts[0], parts[1], -1)?;
        let high = self.vector(VectorOp::Punpckldq, parts[2], parts[3], -1)?;
        self.vector(VectorOp::Punpcklqdq, low, high, -1)
    }
    pub(super) fn widen_unary(&mut self, inst: &Instruction) -> Result<(), BadAlloc> {
        let operation = UnaryOp(inst.sub);
        let a = crate::compat::cpp_try!(self.wide(inst.ops[0], inst.r#type));
        let bytes = lane_bytes(inst.r#type);
        let is_float = inst.r#type.is_float();

        let out = if operation == UnaryOp::Sqrt {
            crate::compat::cpp_try!(self.vector(
                if bytes == 8 {
                    VectorOp::Sqrtpd
                } else {
                    VectorOp::Sqrtps
                },
                a,
                Value::none(),
                -1,
            ))
        } else if operation == UnaryOp::BitNot {
            let minus = crate::compat::cpp_try!(self.literal(-1));
            let ones = crate::compat::cpp_try!(self.broadcast(minus, Type::scalar(TypeKind::I32)));
            crate::compat::cpp_try!(self.vector(VectorOp::Pxor, a, ones, -1))
        } else if is_float {
            let bits = Type::scalar(if bytes == 8 {
                TypeKind::I64
            } else {
                TypeKind::I32
            });
            let mask = crate::compat::cpp_try!(self.literal(if bytes == 8 {
                i64::MIN
            } else {
                i32::MIN as i64
            }));
            let mask = crate::compat::cpp_try!(self.broadcast(mask, bits));
            crate::compat::cpp_try!(self.vector(VectorOp::Pxor, a, mask, -1))
        } else {
            let mut op = VectorOp::Pzero;
            lane_operation(BinaryOp::Sub, inst.r#type, &mut op);
            let zero = crate::compat::cpp_try!(self.literal(0));
            let zero = crate::compat::cpp_try!(self.broadcast(zero, inst.r#type));
            crate::compat::cpp_try!(self.vector(op, zero, a, -1))
        };
        self.wides[inst.result as usize] = out;
        Ok(())
    }
    pub(super) fn lane_address(&mut self, address: Value, r#type: Type) -> Result<Value, BadAlloc> {
        if !self.backward {
            {
                if !is_aarch64(self.c.program().target)
                    || self.lanes * lane_bytes(r#type) != 16
                    || !address.is(ValueKind::Temp)
                    || r!(self.body(), temps, address.index).def == kNoId
                {
                    return Ok(address);
                }
                let index = r!(
                    self.c.body,
                    instructions,
                    r!(self.body(), temps, address.index).def
                );
                let bytes = storage_bytes(index.r#type);
                if index.op != Opcode::Index
                    || (bytes != 4 && bytes != 8)
                    || !index.ops[1].is(ValueKind::Temp)
                    || r!(self.body(), temps, index.ops[1].index).r#type.kind() != TypeKind::I64
                {
                    return Ok(address);
                }
                let i64 = Type::scalar(TypeKind::I64);
                let mut by_byte = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
                by_byte.ops[0] = index.ops[0];
                let scale = self.literal(bytes as i64)?;
                by_byte.ops[1] = self.binary(BinaryOp::Mul, i64, index.ops[1], scale, i64)?;
                return self.emit(by_byte, self.body().pointer_type());
            }
        }
        let mut low = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
        low.ops[0] = address;
        low.ops[1] = crate::compat::cpp_try!(
            self.literal(-(((self.lanes - 1) * lane_bytes(r#type)) as i64))
        );
        let pointer = self.body().pointer_type();
        self.emit(low, pointer)
    }
    pub(super) fn cell_address(&mut self, r: &Reduction) -> Result<Value, BadAlloc> {
        if !self.in_body(r.cell) {
            return Ok(r.cell);
        }
        let p = self.body();
        {
            let mut field = r!(p, instructions, r!(p, temps, r.cell.index).def);
            field.next = kNoId;
            let r#type = r!(p, temps, r.cell.index).r#type;
            self.emit(field, r#type)
        }
    }
    pub(super) fn group_address(&mut self, cell: &LaneCell, group: i64) -> Result<Value, BadAlloc> {
        if group == 0 {
            return Ok(cell.base);
        }
        let mut field = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
        field.ops[0] = cell.base;
        field.ops[1] = self.literal(group * (self.lanes * lane_bytes(cell.r#type)) as i64)?;
        let p = self.body();
        let pointer = (*p).pointer_type();
        self.emit(field, pointer)
    }
    pub(super) fn stepped(
        &mut self,
        iv: &Induction,
        from: Value,
        by: i64,
    ) -> Result<Value, BadAlloc> {
        if iv.r#type.is_pointer() {
            let mut inst = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
            inst.ops[0] = from;
            inst.ops[1] = self.literal(by)?;
            return self.emit(inst, iv.r#type);
        }
        let mut add = make_instruction(Opcode::Binary, iv.r#type);
        add.sub = BinaryOp::Add.0;
        add.ops[0] = from;
        add.ops[1] = self.literal(by)?;
        if iv.no_wrap {
            add.flags |= IF_NO_WRAP.0;
        }
        self.emit(add, iv.r#type)
    }
    pub(super) fn advance_copy(
        &mut self,
        counters: &[Value],
        lane_counters: &[Value],
        passes: i64,
    ) -> Result<(), BadAlloc> {
        for k in 0..self.inductions.len() {
            let iv = self.inductions[k];
            self.scalars[iv.phi as usize] = self.stepped(&iv, counters[k], iv.step * passes)?;
            if self.in_wide[iv.phi as usize] != 0 {
                let mut add = VectorOp::Pzero;
                let r#type = self.packed_counter_type(&iv);
                lane_operation(BinaryOp::Add, r#type, &mut add);
                let value = self.literal(iv.step * passes)?;
                let value = self.broadcast(value, r#type)?;
                self.wides[iv.phi as usize] = self.vector(add, lane_counters[k], value, -1)?;
            }
        }
        for r in &self.reductions {
            self.wides[r.phi as usize] = if r.ordered {
                r.next_sum
            } else {
                self.wides[r.next as usize]
            };
        }
        Ok(())
    }
    pub(super) fn emit_round(
        &mut self,
        counters: &[Value],
        lane_counters: &[Value],
        cells: &mut [Vec<Value>],
        extra_phi: Option<Value>,
    ) -> Result<Option<Value>, BadAlloc> {
        let mut first_sum = None;
        let lanes = self.lanes as i64;
        for copy in 0..self.copies {
            let group = |this: &Self, k: usize, cells: &[Vec<Value>]| {
                ((this.lane_cells[k].first / lanes + copy) % cells[k].len() as i64) as usize
            };
            if copy != 0 {
                self.advance_copy(counters, lane_counters, copy * lanes)?;
                if let Some(extra) = extra_phi {
                    let r = self.reductions[0];
                    first_sum = Some(self.wides[r.next as usize]);
                    self.wides[r.phi as usize] = extra;
                }
            }
            for k in 0..self.lane_cells.len() {
                self.wides[self.lane_cells[k].value as usize] = cells[k][group(self, k, cells)];
            }
            self.clone_scalars(true)?;
            for k in 0..self.lane_cells.len() {
                let g = group(self, k, cells);
                cells[k][g] = self.wides[self.lane_cells[k].next as usize];
            }
        }
        if let (Some(extra), Some(first)) = (extra_phi, first_sum) {
            let next = self.wides[self.reductions[0].next as usize];
            set_back_edge(self.body_mut(), extra, next);
            self.wides[self.reductions[0].next as usize] = first;
            return Ok(Some(next));
        }
        Ok(None)
    }
    pub(super) fn widen_reduction_select(
        &mut self,
        inst: &Instruction,
        mask: Value,
        swapped: bool,
    ) -> Result<bool, BadAlloc> {
        for k in 0..self.reductions.len() {
            let r = self.reductions[k];
            if !r.conditional || r.next != inst.result {
                continue;
            }
            let takes_update = inst.ops[if swapped { 2 } else { 1 }] != Value::temp(r.phi);
            let mut part = self.wide(r.operand, r.r#type)?;
            if r.op == BinaryOp::And {
                let skip = if takes_update {
                    let minus = self.literal(-1)?;
                    let ones = self.broadcast(minus, Type::scalar(TypeKind::I32))?;
                    self.vector(VectorOp::Pxor, mask, ones, -1)?
                } else {
                    mask
                };
                part = self.vector(VectorOp::Por, part, skip, -1)?;
            } else {
                part = self.vector(
                    if takes_update {
                        VectorOp::Pand
                    } else {
                        VectorOp::Pandn
                    },
                    mask,
                    part,
                    -1,
                )?;
            }
            let mut op = VectorOp::Pzero;
            lane_operation(r.op, r.r#type, &mut op);
            self.wides[inst.result as usize] =
                self.vector(op, self.wides[r.phi as usize], part, -1)?;
            return Ok(true);
        }
        Ok(false)
    }
    pub(super) fn widen(&mut self, inst: &Instruction, origin: InstId) -> Result<(), BadAlloc> {
        let mut role = 0;
        match inst.op {
            Opcode::Load => {
                if self
                    .fixed_reads
                    .iter()
                    .any(|&k| self.accesses[k as usize].inst == origin)
                    || self.pair_sum(origin, &mut role).is_some()
                {
                    return Ok(());
                }
                let address = crate::compat::cpp_try!(
                    self.lane_address(self.scalar(inst.ops[0]), inst.r#type)
                );
                self.wides[inst.result as usize] = crate::compat::cpp_try!(self.widen_load(
                    address,
                    self.lanes * lane_bytes(inst.r#type),
                    origin
                ));
            }
            Opcode::Store => {
                let value = crate::compat::cpp_try!(self.wide(inst.ops[0], inst.r#type));
                let address = crate::compat::cpp_try!(
                    self.lane_address(self.scalar(inst.ops[1]), inst.r#type)
                );
                crate::compat::cpp_try!(self.widen_store(
                    value,
                    address,
                    self.lanes * lane_bytes(inst.r#type),
                    origin,
                ));
            }
            Opcode::Copy => {
                self.wides[inst.result as usize] = self.wides[inst.ops[0].index as usize]
            }
            Opcode::Binary => {
                if let Some(sum) = self.pair_sum(origin, &mut role) {
                    let mut words = [Value::none(); 2];
                    for k in 0..2 {
                        words[k] = if k == 1 && sum.first[1] == sum.first[0] {
                            words[0]
                        } else {
                            // Copy the address before widen_load grows storage.
                            let at = r!(self.body(), instructions, sum.first[k]).ops[0];
                            self.widen_load(self.scalar(at), self.lanes * 4, sum.first[k])?
                        };
                    }
                    self.wides[inst.result as usize] =
                        self.vector(VectorOp::Pmaddwd, words[0], words[1], -1)?;
                } else {
                    self.widen_binary(inst)?;
                }
            }
            Opcode::Unary => crate::compat::cpp_try!(self.widen_unary(inst)),
            Opcode::Convert => crate::compat::cpp_try!(self.widen_convert(inst)),
            Opcode::Select => {
                // The select's recognized compare is copied before widening appends.
                let p = self.body();
                let test = r!(p, instructions, r!(p, temps, inst.ops[0].index).def);
                let mut swapped = false;
                let mask = crate::compat::cpp_try!(self.widen_mask(&test, &mut swapped));
                if self.widen_reduction_select(inst, mask, swapped)? {
                    return Ok(());
                }
                let chosen = crate::compat::cpp_try!(
                    self.wide(inst.ops[if swapped { 2 } else { 1 }], inst.r#type)
                );
                let other = crate::compat::cpp_try!(
                    self.wide(inst.ops[if swapped { 1 } else { 2 }], inst.r#type)
                );
                let taken = crate::compat::cpp_try!(self.vector(VectorOp::Pand, mask, chosen, -1));
                let not_taken =
                    crate::compat::cpp_try!(self.vector(VectorOp::Pandn, mask, other, -1));
                self.wides[inst.result as usize] =
                    crate::compat::cpp_try!(self.vector(VectorOp::Por, taken, not_taken, -1,));
            }
            _ => {}
        }
        Ok(())
    }
    pub(super) fn clone_scalars(&mut self, also_widen: bool) -> Result<(), BadAlloc> {
        {
            for k in 0..self.code.len() {
                let id = self.code[k];
                let inst = r!(self.body(), instructions, id);
                if inst.result != kNoId && self.in_scalar[inst.result as usize] != 0 {
                    let mut copy = inst;
                    for v in &mut copy.ops {
                        *v = self.scalar(*v);
                    }
                    copy.next = kNoId;
                    let r#type = r!(self.body(), temps, inst.result).r#type;
                    self.scalars[inst.result as usize] =
                        crate::compat::cpp_try!(self.emit(copy, r#type));
                }
                if also_widen
                    && (inst.op == Opcode::Store
                        || inst.op == Opcode::Load
                        || self.in_wide[inst.result as usize] != 0)
                {
                    crate::compat::cpp_try!(self.widen(&inst, id));
                }
            }
            Ok(())
        }
    }
    pub(super) fn overlap_guard(&mut self, distance: Value) -> Result<Value, BadAlloc> {
        for iv in &self.inductions {
            self.scalars[iv.phi as usize] = iv.start;
        }
        crate::compat::cpp_try!(self.clone_scalars(false));
        let pointer = self.body().pointer_type();
        let i64 = Type::scalar(TypeKind::I64);
        let counter = self.inductions[self.counter as usize];
        let unit = if counter.step < 0 {
            counter.step.wrapping_neg()
        } else {
            counter.step
        };
        let mut passes = distance;
        if lane_bytes(counter.r#type) == 4 {
            let mut bits = make_instruction(Opcode::Copy, Type::scalar(TypeKind::U32));
            bits.ops[0] = passes;
            let emitted = crate::compat::cpp_try!(self.emit(bits, Type::scalar(TypeKind::U32)));
            passes = crate::compat::cpp_try!(self.convert(
                ConvertOp::ZExt,
                i64,
                Type::scalar(TypeKind::U32),
                emitted,
            ));
        }
        for shift in 0..63 {
            if 1i64 << shift == unit && shift != 0 {
                let by = crate::compat::cpp_try!(self.literal(shift));
                passes =
                    crate::compat::cpp_try!(self.binary(BinaryOp::UShr, i64, passes, by, i64,));
            }
        }
        let mut first = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut first, self.groups.len(), Value::none(),));
        let mut last = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut last, self.groups.len(), Value::none(),));
        let ends = |this: &mut Self,
                    g: u32,
                    first: &mut Vec<Value>,
                    last: &mut Vec<Value>|
         -> Result<(), BadAlloc> {
            let g = g as usize;
            if !first[g].is(ValueKind::None) {
                return Ok(());
            }
            let a = this.accesses[this.groups[g].lowest as usize];
            // The original access instruction is copied before emitted appends.
            let inst = r!(this.body(), instructions, a.inst);
            let lowest = this.scalar(inst.ops[usize::from(a.store)]);
            let spread = this.groups[g].high.wrapping_sub(this.groups[g].low);
            let scale = crate::compat::cpp_try!(this.literal(this.groups[g].scale));
            let bytes =
                crate::compat::cpp_try!(this.binary(BinaryOp::Mul, i64, passes, scale, i64,));
            let step = |this: &mut Self, from: Value, by: Value| {
                let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
                index.ops[0] = from;
                index.ops[1] = by;
                this.emit(index, pointer)
            };
            if this.backward {
                let scale = crate::compat::cpp_try!(this.literal(this.groups[g].scale));
                let down =
                    crate::compat::cpp_try!(this.binary(BinaryOp::Sub, i64, scale, bytes, i64,));
                first[g] = crate::compat::cpp_try!(step(this, lowest, down));
                let by = crate::compat::cpp_try!(
                    this.literal(spread.wrapping_add(this.groups[g].scale))
                );
                last[g] = crate::compat::cpp_try!(step(this, lowest, by));
            } else {
                first[g] = lowest;
                // The pinned C++ evaluates the outer call's second argument
                // before the nested step. Keep that partial-failure boundary.
                let by = crate::compat::cpp_try!(this.literal(spread));
                let from = crate::compat::cpp_try!(step(this, lowest, bytes));
                last[g] = crate::compat::cpp_try!(step(this, from, by));
            }
            Ok(())
        };
        let mut all = Value::none();
        for k in 0..self.tests.len() {
            let test = self.tests[k];
            crate::compat::cpp_try!(ends(self, test.0, &mut first, &mut last));
            crate::compat::cpp_try!(ends(self, test.1, &mut first, &mut last));
            let below = crate::compat::cpp_try!(self.compare(
                ComparePredicate::Ule,
                pointer,
                last[test.0 as usize],
                first[test.1 as usize],
            ));
            let above = crate::compat::cpp_try!(self.compare(
                ComparePredicate::Ule,
                pointer,
                last[test.1 as usize],
                first[test.0 as usize],
            ));
            let apart = crate::compat::cpp_try!(self.binary(BinaryOp::Or, i64, below, above, i64));
            all = if all.is(ValueKind::None) {
                apart
            } else {
                crate::compat::cpp_try!(self.binary(BinaryOp::And, i64, all, apart, i64))
            };
        }
        Ok(all)
    }
    pub(super) fn add_in_order(
        &mut self,
        r: &Reduction,
        mut sum: Value,
        lanes: Value,
    ) -> Result<Value, BadAlloc> {
        let bytes = lane_bytes(r.r#type);
        for k in 0..self.lanes {
            let lane = if self.backward { self.lanes - 1 - k } else { k };
            let moved = if lane == 0 {
                lanes
            } else {
                crate::compat::cpp_try!(self.vector(
                    VectorOp::Pshufd,
                    lanes,
                    Value::none(),
                    if bytes == 8 { 0xee } else { 0x55 * lane as i32 },
                ))
            };
            let value = crate::compat::cpp_try!(self.vector(
                if bytes == 8 {
                    VectorOp::Tof64
                } else {
                    VectorOp::Tof32
                },
                moved,
                Value::none(),
                -1,
            ));
            sum = crate::compat::cpp_try!(self.binary(r.op, r.r#type, sum, value, r.r#type));
        }
        Ok(sum)
    }
    pub(super) fn add_across(
        &mut self,
        r: &Reduction,
        v: Value,
        extra: Option<Value>,
    ) -> Result<Value, BadAlloc> {
        let r#type = r.r#type;
        let bytes = lane_bytes(r#type);
        let mut op = VectorOp::Pzero;
        lane_operation(
            if r.op == BinaryOp::Sub {
                BinaryOp::Add
            } else {
                r.op
            },
            r#type,
            &mut op,
        );
        let mut sum = match extra {
            Some(other) => self.vector(op, v, other, -1)?,
            None => v,
        };
        let mut width = self.lanes * bytes;
        if width == 16 {
            let upper =
                crate::compat::cpp_try!(self.vector(VectorOp::Pshufd, sum, Value::none(), 0x4e,));
            sum = crate::compat::cpp_try!(self.vector(op, sum, upper, -1));
            width = 8;
        }
        if width == 8 && bytes < 8 {
            let upper =
                crate::compat::cpp_try!(self.vector(VectorOp::Pshufd, sum, Value::none(), 0xb1,));
            sum = crate::compat::cpp_try!(self.vector(op, sum, upper, -1));
            width = 4;
        }
        if width == 4 && bytes < 4 {
            let upper =
                crate::compat::cpp_try!(self.vector(VectorOp::Psrldi, sum, Value::none(), 16,));
            sum = crate::compat::cpp_try!(self.vector(op, sum, upper, -1));
            width = 2;
        }
        if width == 2 && bytes < 2 {
            let upper =
                crate::compat::cpp_try!(self.vector(VectorOp::Psrlwi, sum, Value::none(), 8,));
            sum = crate::compat::cpp_try!(self.vector(op, sum, upper, -1));
        }
        let out = crate::compat::cpp_try!(self.vector(
            if bytes == 8 {
                VectorOp::Toi64
            } else {
                VectorOp::Toi32
            },
            sum,
            Value::none(),
            -1,
        ));
        if bytes < 4 {
            return self.convert(ConvertOp::Trunc, r#type, Type::scalar(TypeKind::I32), out);
        }
        if r#type.kind() != TypeKind::U32 {
            return Ok(out);
        }
        let mut copy = make_instruction(Opcode::Copy, r#type);
        copy.ops[0] = out;
        self.emit(copy, r#type)
    }
    pub(super) fn make_phi(
        &mut self,
        block: BlockId,
        r#type: Type,
        pairs: &[Value],
        out: &mut Value,
    ) -> Result<(), BadAlloc> {
        let here = self.block;
        let tail = self.tail;
        let mut phi = make_instruction(Opcode::Phi, r#type);
        let called = append_operands(self.body_mut(), pairs, pairs.len() as u32);
        phi.extra_first = crate::compat::cpp_try!(called);
        phi.extra_count = pairs.len() as u32;
        self.at(block, kNoId);
        *out = crate::compat::cpp_try!(self.emit(phi, r#type));
        self.at(
            here,
            if tail == kNoId && here == block {
                self.tail
            } else {
                tail
            },
        );
        Ok(())
    }
    pub(super) fn place_block(&mut self, kind: BlockKind) -> Result<BlockId, BadAlloc> {
        let p = &mut *self.c.body;
        {
            let block = crate::compat::cpp_try!(append_block(&mut *p, kind));
            let where_ = p
                .layout
                .iter()
                .position(|&b| b == self.b)
                .unwrap_or(p.layout.len());
            crate::compat::cpp_try!(vector::reserve_one(&mut p.layout));
            p.layout.insert(where_, block);
            Ok(block)
        }
    }
    pub(super) fn read_live_outs(&mut self, after: BlockId) -> Result<bool, BadAlloc> {
        let known = |this: &Self, v: Value| {
            this.reductions.iter().any(|r| v == Value::temp(r.next))
                || this.inductions.iter().any(|iv| v == Value::temp(iv.next))
        };
        self.live_outs.clear();
        // The body is read only. The operand callback reads the pass through a
        // shared borrow and writes only the live-out list, lent to it for the
        // call and restored before anything else reads it.
        {
            let p = &*self.c.body;
            for bi in 0..p.layout.len() {
                let b = r!(p, layout, bi);
                if b == self.b {
                    continue;
                }
                let mut i = r!(p, blocks, b).first;
                while i != kNoId {
                    let inst = r!(p, instructions, i);
                    if b == after && inst.op == Opcode::Phi {
                        let mut k = 0;
                        while k + 1 < inst.extra_count {
                            let v = r!(p, operands, inst.extra_first + k + 1);
                            if self.in_body(v)
                                && (r!(p, operands, inst.extra_first + k).index != self.b
                                    || !known(self, v))
                            {
                                return Ok(false);
                            }
                            k += 2;
                        }
                        i = r!(p, instructions, i).next;
                        continue;
                    }
                    let mut fits = true;
                    let mut live_outs = std::mem::take(&mut self.live_outs);
                    let walked = for_each_operand_const(p, &inst, |v| -> Result<(), BadAlloc> {
                        if !self.in_body(*v) || live_outs.contains(&v.index) {
                            return Ok(());
                        }
                        fits = fits && known(self, *v);
                        vector::push(&mut live_outs, v.index)?;
                        Ok(())
                    });
                    self.live_outs = live_outs;
                    walked?;
                    if !fits {
                        return Ok(false);
                    }
                    i = r!(p, instructions, i).next;
                }
            }
        }
        Ok(self.live_outs.is_empty() || self.c.cfg.pred_count(after) == 1)
    }
    pub(super) fn round_copies(&self) -> i64 {
        // A read-only query of the program target and the analyzed instructions.
        {
            let native = !is_wasm(self.c.program().target);
            if self.copies != 1
                || (self.lanes != 2 && !(self.lanes == 4 && native))
                || !self.lane_cells.is_empty()
            {
                return self.copies;
            }
            let ordered = self.reductions.iter().any(|r| r.ordered);
            if if ordered {
                !native || self.reductions.len() != 1 || self.code.len() > kPairedOrderedCode
            } else {
                self.code.len() > kPairedCode
            } {
                return self.copies;
            }
            let p = self.body();
            if native
                && self.lanes == 2
                && self.code.iter().any(|&id| {
                    let inst = r!(p, instructions, id);
                    inst.op == Opcode::Binary
                        && inst.r#type.is_float()
                        && inst.sub == BinaryOp::Div.0
                })
            {
                return 4;
            }
        }
        2
    }
    pub(super) fn literal_distance(&self, distance: &mut u64) -> bool {
        let counter = self.inductions[self.counter as usize];
        if counter.r#type.is_pointer()
            || !counter.start.is(ValueKind::Integer)
            || !self.bound.is(ValueKind::Integer)
        {
            return false;
        }
        let p = self.body();
        {
            let from = r!(p, literals, counter.start.index).low;
            let to = r!(p, literals, self.bound.index)
                .low
                .wrapping_add(self.bound_add as u64);
            *distance = if counter.step > 0 {
                to.wrapping_sub(from)
            } else {
                from.wrapping_sub(to)
            };
            if lane_bytes(counter.r#type) < 8 {
                *distance &= 0xffffffff;
            }
        }
        true
    }
    pub(super) fn literal_rounds(&self, span: i64, whole: &mut bool) -> bool {
        let mut distance = 0;
        if !self.literal_distance(&mut distance) {
            return false;
        }
        *whole = distance % span as u64 == 0;
        true
    }
    pub(super) fn join_exits(
        &mut self,
        after: BlockId,
        exit: BlockId,
        finals: &[Value],
        next_values: &[Value],
    ) -> Result<(), BadAlloc> {
        let finished = |this: &Self, v: Value| {
            for (k, final_entry) in finals[..this.reductions.len()].iter().enumerate() {
                if v == Value::temp(this.reductions[k].next) {
                    return *final_entry;
                }
            }
            for (k, next_value_entry) in next_values[..this.inductions.len()].iter().enumerate() {
                if v == Value::temp(this.inductions[k].next) {
                    return *next_value_entry;
                }
            }
            v
        };
        // Copied phi records avoid references across append/phi creation; the
        // operand callback writes only its current slot.
        {
            let mut i = r!(self.body(), blocks, after).first;
            while i != kNoId {
                let p = self.body();
                if r!(p, instructions, i).op != Opcode::Phi {
                    break;
                }
                let phi = r!(p, instructions, i);
                let mut edges = sequence::copy(
                    &(&p.operands)
                        [phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize],
                )?;
                vector::push(&mut edges, Value::block(exit))?;
                vector::push(&mut edges, finished(self, phi_incoming(p, &phi, self.b)))?;
                let p = self.body_mut();
                let first = append_operands(p, &edges, edges.len() as u32)?;
                w!(p, instructions, i).extra_first = first;
                w!(p, instructions, i).extra_count = edges.len() as u32;
                i = r!(p, instructions, i).next;
            }
            if self.live_outs.is_empty() {
                return Ok(());
            }
            let mut joined = Vec::new();
            vector::assign(&mut joined, self.live_outs.len(), Value::none())?;
            for (k, joined_entry) in joined[..self.live_outs.len()].iter_mut().enumerate() {
                let v = Value::temp(self.live_outs[k]);
                let r#type = r!(self.body(), temps, self.live_outs[k]).r#type;
                let incoming = [
                    Value::block(self.b),
                    v,
                    Value::block(exit),
                    finished(self, v),
                ];
                self.make_phi(after, r#type, &incoming, joined_entry)?;
            }
            let p = &mut *self.c.body;
            for bi in 0..p.layout.len() {
                let b = r!(p, layout, bi);
                if b == self.b {
                    continue;
                }
                let mut i = r!(p, blocks, b).first;
                while i != kNoId {
                    if b != after || r!(p, instructions, i).op != Opcode::Phi {
                        for_each_operand_mut(
                            &mut p.operands,
                            &mut p.instructions[i as usize],
                            |v| -> Result<(), BadAlloc> {
                                for (k, joined_entry) in
                                    joined[..self.live_outs.len()].iter().enumerate()
                                {
                                    if *v == Value::temp(self.live_outs[k]) {
                                        *v = *joined_entry;
                                    }
                                }
                                Ok(())
                            },
                        )?;
                    }
                    i = r!(p, instructions, i).next;
                }
            }
        }
        Ok(())
    }
    pub(super) fn reduction_starts(&mut self) -> Result<Vec<Value>, BadAlloc> {
        let mut wide_start = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut wide_start,
            self.reductions.len(),
            Value::none(),
        ));
        {
            for (k, wide_start_entry) in wide_start[..self.reductions.len()].iter_mut().enumerate()
            {
                let r = self.reductions[k];
                *wide_start_entry = if r.ordered {
                    r.start
                } else if r.op == BinaryOp::And {
                    Value::none()
                } else if r.start.is(ValueKind::Integer)
                    && r!(self.body(), literals, r.start.index).low == 0
                    && r!(self.body(), literals, r.start.index).high == 0
                {
                    crate::compat::cpp_try!(self.vector(
                        VectorOp::Pzero,
                        Value::none(),
                        Value::none(),
                        -1,
                    ))
                } else if r.start.is(ValueKind::Integer) && lane_bytes(r.r#type) < 4 {
                    let mask = if lane_bytes(r.r#type) == 1 {
                        0xff
                    } else {
                        0xffff
                    };
                    let value = crate::compat::cpp_try!(
                        self.literal((r!(self.body(), literals, r.start.index).low & mask) as i64)
                    );
                    crate::compat::cpp_try!(self.vector(
                        VectorOp::Fromi32,
                        value,
                        Value::none(),
                        -1,
                    ))
                } else {
                    let exact = crate::compat::cpp_try!(self.exact_scalar(r.start, r.r#type));
                    crate::compat::cpp_try!(self.vector(
                        if lane_bytes(r.r#type) == 8 {
                            VectorOp::Fromi64
                        } else {
                            VectorOp::Fromi32
                        },
                        exact,
                        Value::none(),
                        -1,
                    ))
                };
            }
            self.pre_tail = self.tail;
            for (k, wide_start_entry) in wide_start[..self.reductions.len()].iter_mut().enumerate()
            {
                if wide_start_entry.is(ValueKind::None) {
                    let r = self.reductions[k];
                    *wide_start_entry = crate::compat::cpp_try!(self.broadcast(r.start, r.r#type));
                }
            }
            Ok(wide_start)
        }
    }
    pub(super) fn fixed_factors(&self) -> Result<Vec<i8>, BadAlloc> {
        let p = self.body();
        {
            if self.fixed_reads.len() < 4
                || self.code.len() <= kBodyInstructions
                || self.lanes != 4
                || !is_aarch64(self.c.program().target)
            {
                return Ok(Vec::new());
            }
            let mut uses = Vec::new();
            vector::assign(&mut uses, self.wides.len(), -1)?;
            for &k in &self.fixed_reads {
                let load = r!(p, instructions, self.accesses[k as usize].inst);
                if load.r#type.is_integer()
                    && lane_bytes(load.r#type) == 4
                    && self.in_wide[load.result as usize] != 0
                    && self.in_scalar[load.result as usize] == 0
                {
                    uses[load.result as usize] = 0;
                }
            }
            let fixed =
                |v: Value, uses: &[i8]| v.is(ValueKind::Temp) && uses[v.index as usize] >= 0;
            for &id in &self.code {
                let inst = r!(p, instructions, id);
                let multiply = inst.op == Opcode::Binary
                    && inst.sub == BinaryOp::Mul.0
                    && inst.r#type.is_integer()
                    && lane_bytes(inst.r#type) == 4
                    && self.in_wide[inst.result as usize] != 0
                    && !(fixed(inst.ops[0], &uses) && fixed(inst.ops[1], &uses));
                for_each_operand_const(p, &inst, |v| {
                    if fixed(*v, &uses) {
                        let count = &mut uses[v.index as usize];
                        *count = if multiply && *count == 0 { 1 } else { 2 };
                    }
                    Ok::<(), BadAlloc>(())
                })?;
            }
            Ok(uses)
        }
    }
    pub(super) fn fixed_factor_pack(&self, start: usize, factors: &[i8]) -> bool {
        if factors.is_empty() || self.fixed_reads.len() - start < 4 {
            return false;
        }
        let first = &self.accesses[self.fixed_reads[start] as usize];
        let p = self.body();
        {
            for lane in 0..4 {
                let a = &self.accesses[self.fixed_reads[start + lane] as usize];
                if a.group != first.group
                    || a.r#type != first.r#type
                    || factors[r!(p, instructions, a.inst).result as usize] != 1
                    || (a.at.offset as u64).wrapping_sub(first.at.offset as u64) != lane as u64 * 4
                {
                    return false;
                }
            }
        }
        true
    }
    pub(super) fn load_fixed_reads(&mut self) -> Result<Vec<Value>, BadAlloc> {
        let factors = self.fixed_factors()?;
        let mut loaded = Vec::new();
        vector::assign(&mut loaded, self.fixed_reads.len(), Value::none())?;
        {
            let mut k = 0;
            while k < self.fixed_reads.len() {
                let id = self.accesses[self.fixed_reads[k] as usize].inst;
                let mut read = r!(self.body(), instructions, id);
                if self.in_wide[read.result as usize] == 0 {
                    k += 1;
                    continue;
                }
                read.next = kNoId;
                if self.in_body(read.ops[0]) {
                    let temp = r!(self.body(), temps, read.ops[0].index);
                    let mut field = r!(self.body(), instructions, temp.def);
                    field.next = kNoId;
                    read.ops[0] = self.emit(field, temp.r#type)?;
                }
                if !self.fixed_factor_pack(k, &factors) {
                    loaded[k] = self.emit(read, read.r#type)?;
                    k += 1;
                    continue;
                }
                let packed = self.widen_load(read.ops[0], 16, id)?;
                if self.fixed_lanes.is_empty() {
                    vector::resize(&mut self.fixed_lanes, self.wides.len(), 0)?;
                }
                for lane in 0..4 {
                    let access = self.accesses[self.fixed_reads[k + lane] as usize];
                    let temp = r!(self.body(), instructions, access.inst).result as usize;
                    self.wides[temp] = packed;
                    self.fixed_lanes[temp] = lane as u8 + 1;
                }
                k += 4;
            }
        }
        Ok(loaded)
    }
    pub(super) fn counter_lanes(&mut self) -> Result<Vec<Value>, BadAlloc> {
        let mut wide_counter = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut wide_counter,
            self.inductions.len(),
            Value::none(),
        ));
        for (k, wide_counter_entry) in wide_counter[..self.inductions.len()].iter_mut().enumerate()
        {
            let iv = self.inductions[k];
            if self.in_wide[iv.phi as usize] == 0 {
                continue;
            }
            self.at(self.vector_pre, self.pre_tail);
            let r#type = self.packed_counter_type(&iv);
            let d = iv.step as u64;
            let pass = |lane: u32| {
                (if self.backward {
                    self.lanes - 1 - lane
                } else {
                    lane
                } as u64)
                    .wrapping_mul(d)
            };
            let bits = |this: &mut Self, value: u64| -> Result<Value, BadAlloc> {
                if value == 0 {
                    this.vector(VectorOp::Pzero, Value::none(), Value::none(), -1)
                } else {
                    let value = crate::compat::cpp_try!(this.literal(value as i64));
                    this.vector(VectorOp::Fromi64, value, Value::none(), -1)
                }
            };
            // Copy pass words before emission so the closure does not borrow self across
            // mutable emission calls. This computes only the source's demanded lanes.
            let low_bits = if lane_bytes(r#type) == 8 {
                pass(0)
            } else {
                (pass(1) << 32) | (pass(0) & 0xffffffff)
            };
            let high_bits = if lane_bytes(r#type) == 8 {
                Some(pass(1))
            } else if self.lanes != 2 {
                Some((pass(3) << 32) | (pass(2) & 0xffffffff))
            } else {
                None
            };
            let low = crate::compat::cpp_try!(bits(self, low_bits));
            let steps = if let Some(high) = high_bits {
                let high = crate::compat::cpp_try!(bits(self, high));
                crate::compat::cpp_try!(self.vector(VectorOp::Punpcklqdq, low, high, -1))
            } else {
                low
            };
            let start = if r#type == iv.r#type {
                iv.start
            } else {
                self.convert(ConvertOp::Trunc, r#type, iv.r#type, iv.start)?
            };
            self.pre_tail = self.tail;
            let from = crate::compat::cpp_try!(self.broadcast(start, r#type));
            self.at(self.vector_pre, self.pre_tail);
            let mut add = VectorOp::Pzero;
            lane_operation(BinaryOp::Add, r#type, &mut add);
            *wide_counter_entry = crate::compat::cpp_try!(self.vector(add, from, steps, -1));
            self.pre_tail = self.tail;
        }
        Ok(wide_counter)
    }
    fn counter_predicates(&self) -> (ComparePredicate, ComparePredicate) {
        let below = if self.unsigned_counter {
            ComparePredicate::Ult
        } else {
            ComparePredicate::Lt
        };
        let within = if self.unsigned_counter {
            ComparePredicate::Ule
        } else {
            ComparePredicate::Le
        };

        (below, within)
    }
    pub(super) fn vectorize(&mut self, r#loop: u32) -> Result<(), BadAlloc> {
        {
            let pre = self.forest.loops[r#loop as usize].preheader;
            let counter = self.inductions[self.counter as usize];
            let up = counter.step > 0;
            let r#type = counter.r#type;
            let v128 = Type::scalar(TypeKind::V128);
            let i64 = Type::scalar(TypeKind::I64);
            let (below, within) = self.counter_predicates();
            let term = r!(
                self.c.body,
                instructions,
                r!(self.body(), blocks, self.b).last
            );
            let after = if term.ops[1].index == self.b {
                term.ops[2].index
            } else {
                term.ops[1].index
            };
            let mut whole = false;
            let may_finish = self.read_live_outs(after)?;
            if may_finish && !self.literal_rounds(1, &mut whole) {
                self.copies = self.round_copies();
            }
            let span = (self.lanes as i64)
                * self.copies
                * if up {
                    counter.step
                } else {
                    counter.step.wrapping_neg()
                };
            let literal_bounds = self.literal_rounds(span, &mut whole);
            let drains = (!literal_bounds || whole) && may_finish;
            let finishes = drains && literal_bounds;
            let guard = if self.tests.is_empty() {
                kNoId
            } else {
                crate::compat::cpp_try!(self.place_block(BlockKind::LoopPreheader))
            };
            self.vector_pre = crate::compat::cpp_try!(self.place_block(BlockKind::LoopPreheader));
            let wide_loop = crate::compat::cpp_try!(self.place_block(BlockKind::WideLoop));
            let exit = crate::compat::cpp_try!(self.place_block(BlockKind::LoopExit));
            let scalar_pre = crate::compat::cpp_try!(self.place_block(BlockKind::LoopPreheader));
            crate::compat::cpp_try!(vector::assign(
                &mut self.scalars,
                self.c.body.temps.len(),
                Value::none(),
            ));
            crate::compat::cpp_try!(vector::assign(
                &mut self.wides,
                self.c.body.temps.len(),
                Value::none(),
            ));
            self.fixed_lanes.clear();
            self.broadcasts.clear();
            self.at(
                pre,
                previous_in_block(self.body(), pre, r!(self.body(), blocks, pre).last),
            );
            let start = counter.start;
            let mut bound = self.bound;
            if self.bound_add != 0 {
                bound = crate::compat::cpp_try!(self.step_counter(bound, self.bound_add));
            }
            let mut difference = make_instruction(Opcode::Binary, r#type);
            difference.sub = BinaryOp::Sub.0;
            difference.ops[0] = if up { bound } else { start };
            difference.ops[1] = if up { start } else { bound };
            let distance = crate::compat::cpp_try!(self.emit(difference, r#type));
            let before = if up {
                crate::compat::cpp_try!(self.compare(below, r#type, start, bound))
            } else {
                crate::compat::cpp_try!(self.compare(below, r#type, bound, start))
            };
            let span_value = crate::compat::cpp_try!(self.literal(span));
            let enough = crate::compat::cpp_try!(self.compare(
                if drains {
                    ComparePredicate::Uge
                } else {
                    ComparePredicate::Ugt
                },
                r#type,
                distance,
                span_value,
            ));
            let test =
                crate::compat::cpp_try!(self.binary(BinaryOp::And, i64, before, enough, i64,));
            {
                let last = r!(self.body(), blocks, pre).last;
                let jump = &mut w!(self.c.body, instructions, last);
                jump.op = Opcode::Branch;
                jump.ops[0] = test;
                jump.ops[1] = Value::block(if guard != kNoId {
                    guard
                } else {
                    self.vector_pre
                });
                jump.ops[2] = Value::block(scalar_pre);
            }
            if guard != kNoId {
                self.at(guard, kNoId);
                let apart = crate::compat::cpp_try!(self.overlap_guard(distance));
                let mut branch = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
                branch.ops[0] = apart;
                branch.ops[1] = Value::block(self.vector_pre);
                branch.ops[2] = Value::block(scalar_pre);
                crate::compat::cpp_try!(self.finish_block(branch));
                crate::compat::cpp_try!(vector::assign(
                    &mut self.scalars,
                    self.c.body.temps.len(),
                    Value::none(),
                ));
            }
            self.at(self.vector_pre, kNoId);
            let limit = crate::compat::cpp_try!(
                self.step_counter(bound, if up { span.wrapping_neg() } else { span })
            );
            for k in 0..self.reductions.len() {
                let r = self.reductions[k];
                if r.load != kNoId {
                    let mut read = r!(self.body(), instructions, r.load);
                    read.ops[0] = crate::compat::cpp_try!(self.cell_address(&r));
                    read.next = kNoId;
                    self.reductions[k].start = crate::compat::cpp_try!(self.emit(read, r.r#type));
                }
            }
            let fixed_values = self.load_fixed_reads()?;
            let wide_start = crate::compat::cpp_try!(self.reduction_starts());
            for (k, fixed_value_entry) in fixed_values[..self.fixed_reads.len()].iter().enumerate()
            {
                if !fixed_value_entry.is(ValueKind::None) {
                    let read = r!(
                        self.c.body,
                        instructions,
                        self.accesses[self.fixed_reads[k] as usize].inst
                    );
                    self.wides[read.result as usize] =
                        self.broadcast(*fixed_value_entry, read.r#type)?;
                }
            }
            let wide_counter = crate::compat::cpp_try!(self.counter_lanes());
            let mut cells = self.load_lane_cells()?;
            // Two independent packed sums break the dependency between
            // unrolled copies. Only the first chain receives the initial value.
            // A store of the phi update can use the combined result on exit.
            // Leave reductions with a separate memory input alone.
            let extra_phi = if self.c.split_integer_reductions
                && self.copies == 2
                && self.lane_cells.is_empty()
                && let [r] = self.reductions.as_slice()
                && r.op == BinaryOp::Add
                && r.r#type.is_integer()
                && !r.conditional
                && r.load == kNoId
                && matches!((self.lanes, lane_bytes(r.r#type)), (4, 4) | (2, 8))
            {
                self.at(self.vector_pre, self.pre_tail);
                let zero = self.vector(VectorOp::Pzero, Value::none(), Value::none(), -1)?;
                self.pre_tail = self.tail;
                let mut phi = Value::none();
                self.make_phi(
                    wide_loop,
                    v128,
                    &[
                        Value::block(self.vector_pre),
                        zero,
                        Value::block(wide_loop),
                        Value::none(),
                    ],
                    &mut phi,
                )?;
                Some(phi)
            } else {
                None
            };
            self.at(wide_loop, kNoId);
            let mut counters = Vec::new();
            crate::compat::cpp_try!(vector::assign(
                &mut counters,
                self.inductions.len(),
                Value::none(),
            ));
            let mut sums = Vec::new();
            crate::compat::cpp_try!(vector::assign(
                &mut sums,
                self.reductions.len(),
                Value::none(),
            ));
            let mut lane_counters = Vec::new();
            crate::compat::cpp_try!(vector::assign(
                &mut lane_counters,
                self.inductions.len(),
                Value::none(),
            ));
            self.build_wide_phis(
                wide_loop,
                v128,
                (&wide_counter, &wide_start),
                (&mut counters, &mut lane_counters),
                &mut sums,
                &mut cells,
            )?;
            let mut cell_phis: Vec<Vec<Value>> = Vec::new();
            cell_phis
                .try_reserve_exact(cells.len())
                .map_err(|_| BadAlloc)?;
            for registers in &cells {
                cell_phis.push(sequence::copy(registers)?);
            }
            self.at(wide_loop, r!(self.body(), blocks, wide_loop).last);
            let extra_sum = self.emit_round(&counters, &lane_counters, &mut cells, extra_phi)?;
            let mut next_values = Vec::new();
            crate::compat::cpp_try!(vector::assign(
                &mut next_values,
                self.inductions.len(),
                Value::none(),
            ));
            let next_counter = self.link_vector_back_edges(
                (&counters, &lane_counters),
                &sums,
                (&cells, &cell_phis),
                &mut next_values,
            )?;
            let finals = self.finish_vector_loop(
                (wide_loop, scalar_pre, exit, after),
                (drains, finishes, up),
                (below, within),
                (r#type, limit, bound),
                &cells,
                (next_counter, &next_values, extra_sum),
            )?;
            self.connect_scalar_loop(
                (pre, scalar_pre, exit, guard),
                finishes,
                &next_values,
                &finals,
            )
        }
    }

    fn connect_scalar_loop(
        &mut self,
        (pre, scalar_pre, exit, guard): (BlockId, BlockId, BlockId, BlockId),
        finishes: bool,
        next_values: &[Value],
        finals: &[Value],
    ) -> Result<(), BadAlloc> {
        self.at(scalar_pre, kNoId);
        let scalar_start = |this: &mut Self,
                            phi_temp: TempId,
                            start_value: Value,
                            from_lanes: Value|
         -> Result<(), BadAlloc> {
            let mut joined = Value::none();
            let r#type = r!(this.body(), temps, phi_temp).r#type;
            if guard != kNoId {
                crate::compat::cpp_try!(this.make_phi(
                    scalar_pre,
                    r#type,
                    &[
                        Value::block(pre),
                        start_value,
                        Value::block(guard),
                        start_value,
                        Value::block(exit),
                        from_lanes,
                    ],
                    &mut joined,
                ));
            } else {
                crate::compat::cpp_try!(this.make_phi(
                    scalar_pre,
                    r#type,
                    &[
                        Value::block(pre),
                        start_value,
                        Value::block(exit),
                        from_lanes,
                    ],
                    &mut joined,
                ));
            }
            let p = this.body_mut();
            let phi = r!(p, instructions, r!(p, temps, phi_temp).def);
            for k in (0..phi.extra_count.saturating_sub(1)).step_by(2) {
                if r!(p, operands, phi.extra_first + k).index == pre {
                    w!(p, operands, phi.extra_first + k + 1) = joined;
                }
            }
            Ok(())
        };
        for (k, next_value_entry) in next_values[..self.inductions.len()].iter().enumerate() {
            if finishes {
                break;
            }
            let iv = self.inductions[k];
            crate::compat::cpp_try!(scalar_start(self, iv.phi, iv.start, *next_value_entry,));
        }
        for (k, final_entry) in finals[..self.reductions.len()].iter().enumerate() {
            if finishes {
                break;
            }
            let r = self.reductions[k];
            if r.load == kNoId {
                crate::compat::cpp_try!(scalar_start(self, r.phi, r.start, *final_entry));
            }
        }
        let mut into = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        into.ops[0] = Value::block(self.b);
        self.at(scalar_pre, r!(self.body(), blocks, scalar_pre).last);
        crate::compat::cpp_try!(self.finish_block(into));
        rename_phi_incoming(&mut self.c.body, self.b, pre, scalar_pre);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.loops_vectorized = self.c.stats.loops_vectorized.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.loops_vectorized.pre_increment();
        }
        Ok(())
    }

    fn finish_vector_loop(
        &mut self,
        (wide_loop, scalar_pre, exit, after): (BlockId, BlockId, BlockId, BlockId),
        (drains, finishes, up): (bool, bool, bool),
        (below, within): (ComparePredicate, ComparePredicate),
        (r#type, limit, bound): (Type, Value, Value),
        cells: &[Vec<Value>],
        (next_counter, next_values, extra_sum): (Value, &[Value], Option<Value>),
    ) -> Result<Vec<Value>, BadAlloc> {
        let keep_going = if drains { within } else { below };
        let more = if up {
            crate::compat::cpp_try!(self.compare(keep_going, r#type, next_counter, limit,))
        } else {
            crate::compat::cpp_try!(self.compare(keep_going, r#type, limit, next_counter,))
        };
        let mut back = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
        back.ops[0] = more;
        back.ops[1] = Value::block(wide_loop);
        back.ops[2] = Value::block(exit);
        crate::compat::cpp_try!(self.finish_block(back));
        self.at(self.vector_pre, self.pre_tail);
        let mut enter = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        enter.ops[0] = Value::block(wide_loop);
        crate::compat::cpp_try!(self.finish_block(enter));
        self.at(exit, kNoId);
        let mut finals = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut finals,
            self.reductions.len(),
            Value::none(),
        ));
        for (k, final_entry) in finals[..self.reductions.len()].iter_mut().enumerate() {
            let r = self.reductions[k];
            *final_entry = if r.ordered {
                r.next_sum
            } else {
                self.add_across(&r, self.wides[r.next as usize], extra_sum)?
            };
            if r.store == kNoId || (r.load == kNoId && !drains) {
                continue;
            }
            let mut write = r!(self.body(), instructions, r.store);
            write.ops[0] = *final_entry;
            write.ops[1] = crate::compat::cpp_try!(self.cell_address(&r));
            write.next = kNoId;
            crate::compat::cpp_try!(self.emit_void(&write));
        }
        for (k, row) in cells.iter().enumerate() {
            let cell = self.lane_cells[k];
            for (g, &value) in row.iter().enumerate() {
                let address = self.group_address(&cell, g as i64)?;
                self.widen_store(
                    value,
                    address,
                    self.lanes * lane_bytes(cell.r#type),
                    cell.store,
                )?;
            }
        }
        if drains && !finishes {
            let left = if up {
                crate::compat::cpp_try!(self.compare(below, r#type, next_counter, bound,))
            } else {
                crate::compat::cpp_try!(self.compare(below, r#type, bound, next_counter,))
            };
            let mut leave = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
            leave.ops[0] = left;
            leave.ops[1] = Value::block(scalar_pre);
            leave.ops[2] = Value::block(after);
            crate::compat::cpp_try!(self.finish_block(leave));
        } else {
            let mut leave = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            leave.ops[0] = Value::block(if finishes { after } else { scalar_pre });
            crate::compat::cpp_try!(self.finish_block(leave));
        }
        if drains {
            self.join_exits(after, exit, &finals, next_values)?;
        }

        Ok(finals)
    }

    fn link_vector_back_edges(
        &mut self,
        (counters, lane_counters): (&[Value], &[Value]),
        sums: &[Value],
        (cells, cell_phis): (&[Vec<Value>], &[Vec<Value>]),
        next_values: &mut [Value],
    ) -> Result<Value, BadAlloc> {
        let mut next_counter = Value::none();
        for k in 0..self.inductions.len() {
            let iv = self.inductions[k];
            let by = iv
                .step
                .wrapping_mul(self.lanes as i64)
                .wrapping_mul(self.copies);
            let next = self.stepped(&iv, counters[k], by)?;
            set_back_edge(self.body_mut(), counters[k], next);
            next_values[k] = next;
            if k == self.counter as usize {
                next_counter = next;
            }
            if self.in_wide[iv.phi as usize] != 0 {
                let mut add = VectorOp::Pzero;
                let packed = self.packed_counter_type(&iv);
                lane_operation(BinaryOp::Add, packed, &mut add);
                let by = crate::compat::cpp_try!(self.literal(by));
                let by = crate::compat::cpp_try!(self.broadcast(by, packed));
                let next = crate::compat::cpp_try!(self.vector(add, lane_counters[k], by, -1,));
                set_back_edge(self.body_mut(), lane_counters[k], next);
            }
        }
        for (k, sum_entry) in sums[..self.reductions.len()].iter().enumerate() {
            let r = self.reductions[k];
            set_back_edge(
                &mut self.c.body,
                *sum_entry,
                if r.ordered {
                    r.next_sum
                } else {
                    self.wides[r.next as usize]
                },
            );
        }
        for k in 0..cells.len() {
            for g in 0..cells[k].len() {
                set_back_edge(self.body_mut(), cell_phis[k][g], cells[k][g]);
            }
        }

        Ok(next_counter)
    }

    fn build_wide_phis(
        &mut self,
        wide_loop: BlockId,
        v128: Type,
        (wide_counter, wide_start): (&[Value], &[Value]),
        (counters, lane_counters): (&mut [Value], &mut [Value]),
        sums: &mut [Value],
        cells: &mut [Vec<Value>],
    ) -> Result<(), BadAlloc> {
        for k in 0..self.inductions.len() {
            let iv = self.inductions[k];
            crate::compat::cpp_try!(self.make_phi(
                wide_loop,
                iv.r#type,
                &[
                    Value::block(self.vector_pre),
                    iv.start,
                    Value::block(wide_loop),
                    Value::none(),
                ],
                &mut counters[k],
            ));
            self.scalars[iv.phi as usize] = counters[k];
            if self.in_wide[iv.phi as usize] != 0 {
                crate::compat::cpp_try!(self.make_phi(
                    wide_loop,
                    v128,
                    &[
                        Value::block(self.vector_pre),
                        wide_counter[k],
                        Value::block(wide_loop),
                        Value::none(),
                    ],
                    &mut lane_counters[k],
                ));
                self.wides[iv.phi as usize] = lane_counters[k];
            }
        }
        for k in 0..self.reductions.len() {
            let r = self.reductions[k];
            crate::compat::cpp_try!(self.make_phi(
                wide_loop,
                if r.ordered { r.r#type } else { v128 },
                &[
                    Value::block(self.vector_pre),
                    wide_start[k],
                    Value::block(wide_loop),
                    Value::none(),
                ],
                &mut sums[k],
            ));
            self.wides[r.phi as usize] = sums[k];
        }
        for registers in cells {
            for v in registers {
                self.make_phi(
                    wide_loop,
                    v128,
                    &[
                        Value::block(self.vector_pre),
                        *v,
                        Value::block(wide_loop),
                        Value::none(),
                    ],
                    v,
                )?;
            }
        }

        Ok(())
    }

    fn load_lane_cells(&mut self) -> Result<Vec<Vec<Value>>, BadAlloc> {
        let mut cells: Vec<Vec<Value>> = Vec::new();
        cells
            .try_reserve_exact(self.lane_cells.len())
            .map_err(|_| BadAlloc)?;
        for _ in 0..self.lane_cells.len() {
            cells.push(Vec::new());
        }
        self.at(self.vector_pre, self.pre_tail);
        for (k, cell_entry) in cells[..self.lane_cells.len()].iter_mut().enumerate() {
            let cell = self.lane_cells[k];
            for g in 0..cell.modulus / self.lanes as i64 {
                let address = self.group_address(&cell, g)?;
                let value =
                    self.widen_load(address, self.lanes * lane_bytes(cell.r#type), cell.load)?;
                vector::push(cell_entry, value)?;
            }
        }
        self.pre_tail = self.tail;

        Ok(cells)
    }

    pub(super) fn run(&mut self) -> Result<bool, BadAlloc> {
        {
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
            if self.forest.loops.is_empty() {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.c.entry_block_of(Some(&VECTORIZE_LOOPS), true));
            let mut changed = false;
            let mut touched = Vec::new();
            for _round in 0..32 {
                crate::compat::cpp_try!(vector::resize(
                    &mut self.done,
                    self.c.body.blocks.len(),
                    0,
                ));
                crate::compat::cpp_try!(vector::assign(&mut touched, self.body().blocks.len(), 0,));
                let mut one = false;
                for r#loop in 0..self.forest.loops.len() {
                    if !crate::compat::cpp_try!(self.analyze(r#loop as u32))
                        || !crate::compat::cpp_try!(claim_loop(
                            &self.c.cfg,
                            &self.forest.loops[r#loop],
                            &mut touched,
                        ))
                    {
                        continue;
                    }
                    if self.forest.loops[r#loop].preheader == kNoId {
                        let made = crate::compat::cpp_try!(make_loop_preheader(
                            &mut self.c.body,
                            &self.c.cfg,
                            &self.forest,
                            r#loop as u32,
                        ));
                        self.done[self.b as usize] = if made { 0 } else { 1 };
                        one = made || one;
                        continue;
                    }
                    self.done[self.b as usize] = 1;
                    crate::compat::cpp_try!(self.vectorize(r#loop as u32));
                    one = true;
                }
                if !one {
                    break;
                }
                changed = true;
                self.c.invalidate_cfg();
                crate::compat::cpp_try!(self.c.ensure_cfg());
                crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
                crate::compat::cpp_try!(map_instruction_blocks(&self.c.body, &mut self.c.block_of));
                self.c.invalidate_block_of();
            }
            Ok(changed)
        }
    }
}
pub fn vectorize_loops(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = LoopVectorizer::new(context);
    pass.run()
}
