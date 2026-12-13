use super::*;

#[test]
fn numbering_borrows_the_original_instructions() {
    let mut first = make_instruction(Opcode::Unreachable, Type::scalar(TypeKind::Void));
    first.next = 1;
    let mut second = first;
    second.next = kNoId;
    let source = [first, second];
    let mut instructions = CompactInstructions::new(&source).unwrap();

    assert_eq!(instructions.mapped_call(0), kNoId);
    let first = instructions.number(0, 7);
    assert!(std::ptr::eq(first, &source[0]));
    assert_eq!(first.next, 1);
    assert_eq!(instructions.mapped_call(first.next), kNoId);
    let second = instructions.number(first.next, 8);
    assert!(std::ptr::eq(second, &source[1]));
    assert_eq!(instructions.mapped_call(0), 7);
    assert_eq!(instructions.mapped_call(first.next), 8);
    assert_eq!(instructions.mapped_call(2), kNoId);
}
