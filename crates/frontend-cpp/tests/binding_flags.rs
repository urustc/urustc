use urc_frontend_cpp::semantic_graph_h::{Binding, BindingKind};

#[test]
fn source_bitfields_match_size_and_preserve_each_other() {
    assert_eq!(size_of::<Binding>(), 64);
    assert_eq!(align_of::<Binding>(), 8);
    // The zero record new_binding's memset leaves: kind 0, every field zero.
    let owner = Binding::zeroed(BindingKind(0), 0);
    let p = &owner;
    for bits in 0..64 {
        Binding::set_hidden(p, bits & 1 != 0);
        Binding::set_invisible(p, bits & 2 != 0);
        Binding::set_scoped(p, bits & 4 != 0);
        Binding::set_dependent(p, bits & 8 != 0);
        Binding::set_value_dependent(p, bits & 16 != 0);
        Binding::set_aligned_alias(p, bits & 32 != 0);
        assert_eq!(Binding::hidden(p), bits & 1 != 0);
        assert_eq!(Binding::invisible(p), bits & 2 != 0);
        assert_eq!(Binding::scoped(p), bits & 4 != 0);
        assert_eq!(Binding::dependent(p), bits & 8 != 0);
        assert_eq!(Binding::value_dependent(p), bits & 16 != 0);
        assert_eq!(Binding::aligned_alias(p), bits & 32 != 0);
        assert_eq!(p.ordinal.get(), 0);
        assert_eq!(p.key.get().0, 0);
        assert!(p.name.get().is_null());
        assert!(p.declared_in.is_null());
    }
}
