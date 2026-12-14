use std::ptr;
use urc_frontend_cpp::identifier_table_h::{Identifier, IdentifierTable};
use urc_frontend_cpp::token_kind_h::TokenKind;
use urc_memory::arena_h::{Arena, MonotonicArena};

#[test]
fn interned_references_are_unique_and_survive_growth() {
    let mut owner = Arena::new();
    // The table and the test allocate in the same arena through copies of
    // one handle.
    let arena = MonotonicArena::from_mut(&mut owner);
    let table = IdentifierTable::new(arena).unwrap();
    let first: &Identifier = table.intern_bytes(b"first").unwrap();
    let mut all = Vec::new();
    // Past the initial 1024 slots, so grow rehashes the retained records.
    for i in 0..3000 {
        let name = format!("name{i}");
        let id = table.intern_bytes(name.as_bytes()).unwrap();
        assert_eq!(id.spelling_bytes(), name.as_bytes());
        all.push(id);
        arena.allocate(7, 1).unwrap();
    }
    assert_eq!(table.size(), 3001);
    assert!(ptr::eq(table.intern_bytes(b"first").unwrap(), first));
    for (i, id) in all.iter().enumerate() {
        let again = table.intern_bytes(format!("name{i}").as_bytes()).unwrap();
        assert!(ptr::eq(again, *id));
        assert_eq!(id.id(), i as u32 + 1);
        assert_eq!(id.length() as usize, id.spelling_bytes().len());
        assert_eq!(id.spelling_cstr().to_bytes(), id.spelling_bytes());
    }
    assert_eq!(first.spelling_cstr(), c"first");
}

#[test]
fn preprocessor_state_cells_change_after_interning() {
    use urc_frontend_cpp::macro_definition_cpp::MakeBuiltinMacro;
    use urc_frontend_cpp::macro_definition_h::BuiltinMacro;
    use urc_memory::arena_h::MonotonicArenaStorage;
    let mut owner = MonotonicArenaStorage::new();
    let arena = owner.monotonic();
    let table = IdentifierTable::new(arena).unwrap();
    let a = table.intern_node(b"alpha").unwrap();
    let b = table.intern_bytes(b"beta").unwrap();
    assert!(a.r#macro.get().is_none());
    let def = MakeBuiltinMacro(arena, a, BuiltinMacro::File).unwrap();
    a.set_link(|id| &id.r#macro, Some(def));
    a.parameter_slot.set(3);
    a.role.set(7);
    a.macro_open_serial.set(9);
    let again = table.intern_bytes(b"alpha").unwrap();
    assert_eq!(again.parameter_slot.get(), 3);
    assert_eq!(again.role.get(), 7);
    assert_eq!(again.macro_open_serial.get(), 9);
    let mut macros = Vec::new();
    table.current_macros(&mut macros).unwrap();
    assert_eq!(macros.len(), 1);
    assert!(ptr::eq(macros[0], def.as_ref()));
    let mut kind = TokenKind(0);
    assert!(!b.simple_token(&mut kind));
    b.set_keyword(5);
    assert!(b.simple_token(&mut kind));
    assert_eq!(kind, TokenKind(4));
    let keyword = table.intern_bytes(b"while").unwrap();
    assert_ne!(keyword.keyword(), 0);
}

#[test]
fn empty_spelling_and_length_key() {
    let mut owner = Arena::new();
    let table = IdentifierTable::new(MonotonicArena::from_mut(&mut owner)).unwrap();
    let empty = table.intern_bytes(b"").unwrap();
    assert_eq!(empty.spelling_bytes(), b"");
    assert_eq!(empty.spelling_cstr(), c"");
    let same = table.intern_borrowed(&[]).unwrap();
    assert!(ptr::eq(same, empty));
    let key = empty.length_key();
    assert_eq!(key.addr(), ptr::from_ref(empty).addr() + 8);
}
