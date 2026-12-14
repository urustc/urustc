use urc_lowir::lowir_model_h::*;

#[test]
fn visible_defaults_are_not_ir_keywords() {
    let mut value = SV_PROTECTED;
    for text in [b"".as_slice(), b"default", b"hidden!"] {
        assert!(!from_spelling_SymbolVisibility(
            text,
            text.len(),
            &mut value
        ));
        assert_eq!(value, SV_PROTECTED);
    }
    assert!(from_spelling_SymbolVisibility(b"hidden!", 6, &mut value));
    assert_eq!(value, SV_HIDDEN);
    assert!(source_visibility(b"default", 7, &mut value));
    assert_eq!(value, SV_DEFAULT);
}

#[test]
fn type_parser_includes_void_and_excludes_object_storage() {
    let mut value = TypeKind::Obj;
    for index in 0..TypeKind::Obj.0 {
        let expected = TypeKind(index);
        let word = spelling_TypeKind(expected).to_bytes();
        assert!(from_spelling_TypeKind(word, word.len(), &mut value));
        assert_eq!(value, expected);
    }
    let previous = value;
    assert!(!from_spelling_TypeKind(b"obj", 3, &mut value));
    assert_eq!(value, previous);
}

#[test]
fn opcode_table_round_trips() {
    for index in 0..kOpcodeCount {
        let expected = Opcode(index as u8);
        let word = spelling_Opcode(expected).to_bytes();
        let mut value = Opcode(u8::MAX);
        assert!(from_spelling_Opcode(word, word.len(), &mut value));
        assert_eq!(value, expected);
    }
}
