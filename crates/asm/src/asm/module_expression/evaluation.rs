//! Translation of dev/src/asm/module_expression.cpp.
use super::{
    asm_model_h::{Register, kNoId},
    asm_registers_h::parse_register,
    assembly_module_expression_h::{ExpressionSymbols, ModuleExpression, ModuleValue, Step},
    assembly_module_text_h::{ModuleCursor, ModuleError, ModuleLine},
};
use crate::compat::{byte_string::ByteString, vector};

struct Expression<'a, 'source, 'symbols> {
    cursor_: &'a mut ModuleCursor<'source>,
    symbols_: Option<&'a mut (dyn ExpressionSymbols + 'symbols)>,
    plan_: Option<&'a mut ModuleExpression>,
    registers_: bool,
    fold_difference_: bool,
}

#[derive(Clone, Copy, Default)]
struct Value {
    data: ModuleValue,
    reg: Register,
}

impl Value {
    fn new(data: ModuleValue) -> Self {
        Self {
            data,
            reg: Register::default(),
        }
    }
}

#[derive(Clone, Copy)]
struct Operator {
    text: &'static [u8],
    precedence: u32,
}

impl<'a, 'source, 'symbols> Expression<'a, 'source, 'symbols> {
    fn new(
        cursor: &'a mut ModuleCursor<'source>,
        registers: bool,
        symbols: Option<&'a mut (dyn ExpressionSymbols + 'symbols)>,
        plan: Option<&'a mut ModuleExpression>,
    ) -> Self {
        Self {
            cursor_: cursor,
            symbols_: symbols,
            plan_: plan,
            registers_: registers,
            fold_difference_: true,
        }
    }

    fn run(&mut self) -> Result<u64, ModuleError> {
        let result = self.binary(1, 0)?;
        self.integer(result)
    }

    fn addend(&mut self) -> Result<u64, ModuleError> {
        let result = self.tail(Value::default(), 1, 0)?;
        self.integer(result)
    }

    fn relocatable(&mut self, fold: bool) -> Result<ModuleValue, ModuleError> {
        self.fold_difference_ = fold;
        Ok(self.binary(1, 0)?.data)
    }

    fn instruction_addend(&mut self, initial: ModuleValue) -> Result<ModuleValue, ModuleError> {
        self.fold_difference_ = false;
        Ok(self.tail(Value::new(initial), 1, 0)?.data)
    }

    fn operation(&mut self) -> Operator {
        self.cursor_.space();
        const OPERATORS: &[Operator] = &[
            Operator {
                text: b"||",
                precedence: 1,
            },
            Operator {
                text: b"&&",
                precedence: 2,
            },
            Operator {
                text: b"==",
                precedence: 3,
            },
            Operator {
                text: b"!=",
                precedence: 3,
            },
            Operator {
                text: b"<>",
                precedence: 3,
            },
            Operator {
                text: b"<=",
                precedence: 3,
            },
            Operator {
                text: b">=",
                precedence: 3,
            },
            Operator {
                text: b"<<",
                precedence: 6,
            },
            Operator {
                text: b">>",
                precedence: 6,
            },
            Operator {
                text: b"+",
                precedence: 4,
            },
            Operator {
                text: b"-",
                precedence: 4,
            },
            Operator {
                text: b"<",
                precedence: 3,
            },
            Operator {
                text: b">",
                precedence: 3,
            },
            Operator {
                text: b"|",
                precedence: 5,
            },
            Operator {
                text: b"&",
                precedence: 5,
            },
            Operator {
                text: b"^",
                precedence: 5,
            },
            Operator {
                text: b"!",
                precedence: 5,
            },
            Operator {
                text: b"*",
                precedence: 6,
            },
            Operator {
                text: b"/",
                precedence: 6,
            },
            Operator {
                text: b"%",
                precedence: 6,
            },
        ];
        let first = self.cursor_.current(0);
        if first != 0 && b"|&=!<>+-^*/%".contains(&first) {
            for &op in OPERATORS {
                if op.text[0] == first && self.cursor_.starts_with(op.text) {
                    return op;
                }
            }
        }
        Operator {
            text: b"",
            precedence: 0,
        }
    }

    fn integer(&self, value: Value) -> Result<u64, ModuleError> {
        if value.reg.bits != 0 {
            return Err(self
                .cursor_
                .fail_literal(b"absolute expression cannot use a register as an integer"));
        }
        if value.data.relocatable() {
            return Err(self
                .cursor_
                .fail_literal(b"absolute expression cannot use a relocatable symbol"));
        }
        Ok(value.data.bits)
    }

    fn primary(&mut self, depth: u32) -> Result<Value, ModuleError> {
        if depth > 64 {
            return Err(self
                .cursor_
                .fail_literal(b"module expression nesting exceeds limit"));
        }
        let mut result = Value::default();
        let prefix = if self.cursor_.take(b'-') {
            Some(b"-".as_slice())
        } else if self.cursor_.take(b'~') {
            Some(b"~".as_slice())
        } else if self.cursor_.take(b'+') {
            Some(b"+".as_slice())
        } else if self.cursor_.take(b'!') {
            Some(b"!".as_slice())
        } else {
            None
        };
        if let Some(prefix) = prefix {
            result = self.primary(depth + 1)?;
            if let Some(plan) = &mut self.plan_ {
                vector::push(
                    &mut plan.steps,
                    Step {
                        op: Some(prefix),
                        literal: ModuleValue::default(),
                        unary: true,
                    },
                )?;
            } else {
                result = self.unary(prefix[0], result)?;
            }
        } else if self.cursor_.take(b'(') {
            result = self.binary(1, depth + 1)?;
            if !self.cursor_.take(b')') {
                return Err(self.cursor_.fail_literal(b"unclosed module expression"));
            }
        } else if self.registers_ && self.cursor_.take(b'%') {
            let name = self.cursor_.word()?;
            if !parse_register(name.as_bytes(), name.len(), &mut result.reg) {
                return Err(self.cursor_.fail(&ByteString::concat(
                    b"unknown register in assembly expression: ",
                    name.as_bytes(),
                )?));
            }
        } else {
            self.cursor_.space();
            if let Some(symbols) = &mut self.symbols_
                && (self.cursor_.symbol_use().is_some()
                    || !self.cursor_.numeric()
                    || self.cursor_.numbered_label())
            {
                result.data = symbols.expression_symbol(self.cursor_)?;
            } else if self.cursor_.symbol_use().is_some() {
                return Err(self
                    .cursor_
                    .fail_literal(b"absolute expression cannot use a relocatable symbol"));
            } else {
                result.data.bits = self.cursor_.number()?;
            }
            if let Some(plan) = &mut self.plan_ {
                plan.has_symbols |= result.data.relocatable();
                vector::push(
                    &mut plan.steps,
                    Step {
                        op: None,
                        literal: result.data,
                        unary: false,
                    },
                )?;
            }
        }
        Ok(result)
    }

    fn binary(&mut self, minimum: u32, depth: u32) -> Result<Value, ModuleError> {
        let result = self.primary(depth)?;
        self.tail(result, minimum, depth)
    }

    fn tail(&mut self, mut result: Value, minimum: u32, depth: u32) -> Result<Value, ModuleError> {
        loop {
            let op = self.operation();
            if op.precedence < minimum {
                return Ok(result);
            }
            self.cursor_.advance(op.text.len() as u32);
            let right = self.binary(op.precedence + 1, depth + 1)?;
            if let Some(plan) = &mut self.plan_ {
                vector::push(
                    &mut plan.steps,
                    Step {
                        op: Some(op.text),
                        literal: ModuleValue::default(),
                        unary: false,
                    },
                )?;
            } else {
                result = self.binary_value(op.text, result, right)?;
            }
        }
    }

    fn unary(&self, op: u8, mut operand: Value) -> Result<Value, ModuleError> {
        if op == b'~' {
            return Ok(Value::new(ModuleValue::new(!self.integer(operand)?)));
        }
        if op == b'!' {
            return Ok(Value::new(ModuleValue::new(u64::from(
                self.integer(operand)? == 0,
            ))));
        }
        if operand.reg.bits != 0 {
            return Err(self
                .cursor_
                .fail_literal(b"absolute expression cannot use a register as an integer"));
        }
        if op == b'-' {
            operand.data.bits = operand.data.bits.wrapping_neg();
            std::mem::swap(&mut operand.data.positive, &mut operand.data.negative);
        }
        Ok(operand)
    }

    fn binary_value(
        &mut self,
        op: &'static [u8],
        left: Value,
        right: Value,
    ) -> Result<Value, ModuleError> {
        if left.data.relocatable() || right.data.relocatable() {
            if !matches!(op[0], b'+' | b'-') || left.reg.bits != 0 || right.reg.bits != 0 {
                return Err(self
                    .cursor_
                    .fail_literal(b"non-additive operation on a relocatable symbol"));
            }
            return Ok(Value::new(self.combine(
                left.data,
                right.data,
                op[0] == b'-',
            )?));
        }
        Ok(Value::new(ModuleValue::new(self.apply(
            &ByteString::from_bytes(op)?,
            left,
            right,
        )?)))
    }

    fn evaluate(&mut self, plan: &ModuleExpression) -> Result<ModuleValue, ModuleError> {
        let mut stack: Vec<Value> = Vec::new();
        for step in &plan.steps {
            if let Some(op) = step.op {
                if step.unary {
                    let last = stack.last_mut().expect("unary expression has an operand");
                    *last = self.unary(op[0], *last)?;
                } else {
                    let right = stack.pop().expect("binary expression has a right operand");
                    let left = stack
                        .last_mut()
                        .expect("binary expression has a left operand");
                    *left = self.binary_value(op, *left, right)?;
                }
            } else {
                let mut value = step.literal;
                self.symbols_
                    .as_mut()
                    .expect("plan evaluation has a symbol resolver")
                    .fold_difference(&mut value)?;
                vector::push(&mut stack, Value::new(value))?;
            }
        }
        Ok(stack.last().expect("a parsed expression has a result").data)
    }

    fn combine(
        &mut self,
        mut a: ModuleValue,
        mut b: ModuleValue,
        subtract: bool,
    ) -> Result<ModuleValue, ModuleError> {
        let absent = kNoId;
        if subtract {
            std::mem::swap(&mut b.positive, &mut b.negative);
            b.bits = b.bits.wrapping_neg();
        }
        if a.positive == b.negative {
            b.negative = absent;
            a.positive = absent;
        }
        if a.negative == b.positive {
            b.positive = absent;
            a.negative = absent;
        }
        if (a.positive != absent && b.positive != absent)
            || (a.negative != absent && b.negative != absent)
        {
            return Err(self
                .cursor_
                .fail_literal(b"module expression combines too many relocatable symbols"));
        }
        a.bits = a.bits.wrapping_add(b.bits);
        if a.positive == absent {
            a.positive = b.positive;
        }
        if a.negative == absent {
            a.negative = b.negative;
        }
        if self.fold_difference_ {
            self.symbols_
                .as_mut()
                .expect("relocatable expression has a symbol resolver")
                .fold_difference(&mut a)?;
        }
        Ok(a)
    }

    fn apply(&self, op: &ByteString, left: Value, right: Value) -> Result<u64, ModuleError> {
        let op = op.as_bytes();
        let left_register = left.reg.bits != 0;
        let right_register = right.reg.bits != 0;
        if left_register || right_register {
            if !left_register || !right_register || !matches!(op, b"==" | b"!=" | b"<>") {
                return Err(self.cursor_.fail_literal(
                    b"registers require an equality comparison with another register",
                ));
            }
            let equal = left.reg.bank == right.reg.bank
                && left.reg.number == right.reg.number
                && left.reg.bits == right.reg.bits
                && left.reg.offset == right.reg.offset;
            return Ok(if equal == (op == b"==") { u64::MAX } else { 0 });
        }
        let (a, b) = (left.data.bits, right.data.bits);
        match op {
            b"+" => return Ok(a.wrapping_add(b)),
            b"-" => return Ok(a.wrapping_sub(b)),
            b"*" => return Ok(a.wrapping_mul(b)),
            b"&" => return Ok(a & b),
            b"|" => return Ok(a | b),
            b"^" => return Ok(a ^ b),
            b"!" => return Ok(a | !b),
            b"&&" => return Ok(u64::from(a != 0 && b != 0)),
            b"||" => return Ok(u64::from(a != 0 || b != 0)),
            b"<<" | b">>" => {
                if b >= 64 {
                    return Err(self
                        .cursor_
                        .fail_literal(b"module expression shift exceeds 63 bits"));
                }
                return Ok(if op == b"<<" { a << b } else { a >> b });
            }
            b"/" | b"%" => {
                if b == 0 {
                    return Err(self
                        .cursor_
                        .fail_literal(b"division by zero in module expression"));
                }
                if a == (1 << 63) && b == u64::MAX {
                    return Ok(if op == b"/" { a } else { 0 });
                }
                return Ok(if op == b"/" {
                    (a as i64 / b as i64) as u64
                } else {
                    (a as i64 % b as i64) as u64
                });
            }
            _ => {}
        }
        let (x, y) = (a as i64, b as i64);
        let truth = match op {
            b"==" => x == y,
            b"!=" | b"<>" => x != y,
            b"<" => x < y,
            b">" => x > y,
            b"<=" => x <= y,
            _ => x >= y,
        };
        Ok(if truth { u64::MAX } else { 0 })
    }
}

pub fn assembly_integer_expression(cursor: &mut ModuleCursor<'_>) -> Result<u64, ModuleError> {
    Expression::new(cursor, false, None, None).run()
}

pub fn assembly_integer_addend(cursor: &mut ModuleCursor<'_>) -> Result<u64, ModuleError> {
    Expression::new(cursor, false, None, None).addend()
}

pub fn assembly_module_expression(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut dyn ExpressionSymbols,
) -> Result<ModuleValue, ModuleError> {
    Expression::new(cursor, false, Some(symbols), None).relocatable(true)
}

pub fn assembly_instruction_addend(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut dyn ExpressionSymbols,
    initial: ModuleValue,
) -> Result<ModuleValue, ModuleError> {
    Expression::new(cursor, false, Some(symbols), None).instruction_addend(initial)
}

pub fn assembly_instruction_expression(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut dyn ExpressionSymbols,
) -> Result<ModuleValue, ModuleError> {
    Expression::new(cursor, false, Some(symbols), None).relocatable(false)
}

pub fn parse_module_expression(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut dyn ExpressionSymbols,
) -> Result<ModuleExpression, ModuleError> {
    let mut plan = ModuleExpression {
        line: cursor.line(),
        column: cursor.column(),
        ..ModuleExpression::default()
    };
    Expression::new(cursor, false, Some(symbols), Some(&mut plan)).relocatable(true)?;
    Ok(plan)
}

pub fn evaluate_module_expression(
    plan: &ModuleExpression,
    symbols: &mut dyn ExpressionSymbols,
) -> Result<ModuleValue, ModuleError> {
    let mut cursor = ModuleCursor::from_source(b"", 0, plan.line, plan.column, None);
    Expression::new(&mut cursor, false, Some(symbols), None).evaluate(plan)
}

pub fn module_expression(
    line: &ModuleLine,
    first: u32,
    symbols: Option<&mut dyn ExpressionSymbols>,
) -> Result<u64, ModuleError> {
    let mut cursor = ModuleCursor::new(line);
    cursor.advance(first);
    module_expression_cursor(&mut cursor, symbols)
}

pub fn module_expression_cursor(
    cursor: &mut ModuleCursor<'_>,
    symbols: Option<&mut dyn ExpressionSymbols>,
) -> Result<u64, ModuleError> {
    let result = Expression::new(cursor, true, symbols, None).run()?;
    cursor.finish()?;
    Ok(result)
}
