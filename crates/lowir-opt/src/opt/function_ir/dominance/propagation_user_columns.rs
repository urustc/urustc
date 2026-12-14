use super::propagation::propagation_users;
use super::*;

fn columns_body() -> FunctionBody {
    let mut body = FunctionBody::default();
    body.temps.extend((0..3).map(|_| Temp {
        name: 0,
        r#type: Type::scalar(TypeKind::I64),
        def: kNoId,
        kind: super::super::lowir_local_kinds_h::TempKind(0),
    }));
    body.blocks.push(Block {
        name: 0,
        kind: super::super::lowir_local_kinds_h::BlockKind::Plain,
        first: 0,
        last: 1,
    });
    body.layout.push(0);
    let phi = Instruction {
        op: Opcode::Phi,
        sub: 0,
        flags: 0,
        order: MemoryOrder(0),
        result: kNoId,
        next: 1,
        location: 0,
        r#type: Type::scalar(TypeKind::I64),
        ops: [Value::none(); 3],
        extra_first: 0,
        extra_count: 4,
        immediate: 0,
    };
    let call = Instruction {
        op: Opcode::Call,
        ops: [Value::temp(0), Value::none(), Value::none()],
        extra_first: 4,
        extra_count: 2,
        next: kNoId,
        ..phi
    };
    body.instructions.extend([phi, call]);
    body.operands.extend([
        Value::block(0),
        Value::temp(1),
        Value::block(0),
        Value::temp(0),
        Value::temp(2),
        Value::temp(0),
    ]);
    body
}

#[test]
fn counted_fill_preserves_repeat_order_and_phi_operand_identity() {
    let body = columns_body();
    for phis_present in [false, true] {
        let mut first = [0; 4];
        let mut users = Vec::new();
        let mut operands = vec![42];
        let fill =
            propagation_users(&body, &mut first, &mut users, &mut operands, phis_present).unwrap();
        assert_eq!(first, [0, 3, 4, 5]);
        assert_eq!(users, [0, 1, 1, 0, 1]);
        assert_eq!(fill, [3, 4, 5]);
        if phis_present {
            assert_eq!(operands, [3, kNoId, kNoId, 1, kNoId]);
        } else {
            assert_eq!(operands, [42]);
        }
    }
}

#[test]
#[should_panic]
fn arbitrary_temp_index_is_checked_before_the_fill_walk() {
    let mut body = columns_body();
    body.operands[3] = Value::temp(kNoId);
    let _ = propagation_users(&body, &mut [0; 4], &mut Vec::new(), &mut Vec::new(), true);
}
