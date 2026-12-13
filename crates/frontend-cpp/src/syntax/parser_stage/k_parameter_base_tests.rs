// Batch 3 of the lanes' kernel requests (S-7, second half): the staged
// record_parameter_base over a real parser, with a template head built
// in safe code (its parameter list through StageArena::reserve_array):
// no head, then a head whose type parameter is the name (the base is
// noted, once), then a pack mismatch (nothing noted). Run under Miri.
use super::super::ast_h::*;
use super::super::name_scopes_h::ScopeKind;
use super::super::parser_h::Parser;
use super::k3_scope_attack_tests::with_parser;
use super::{Staged, StagedParser};
use crate::compat::node::OptRef;
use crate::compat::stage::Spec;

type S<'a> = Staged<'a, (), ()>;

#[test]
fn staged_record_parameter_base_pass_miri() {
    with_parser(|parser, name| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let class_scope = p.st().scopes().push_unnamed(ScopeKind::Class).unwrap();
        S::record_parameter_base(&p, class_scope, name, false).unwrap();
        assert_eq!(class_scope.parameter_bases.get(), 0);
        let mut parameter = S::draft::<TemplateParameter>(&p).unwrap();
        parameter.set(|t| &t.kind, TemplateParameterKind::Type);
        parameter.set_ident(|t| &t.name, Some(name));
        let parameter = parameter.publish_ref();
        let mut list = p
            .arena()
            .reserve_array::<OptRef<TemplateParameter>>(1)
            .unwrap();
        list.at(0).set_ref(|x| x, Some(parameter));
        let mut head = S::draft::<TemplateParameterList>(&p).unwrap();
        head.set_opt_ref_list(|h| &h.parameters, list.publish());
        let head = head.publish_ref();
        S::with_template_head(&mut p, Some(head), |mut q| {
            S::record_parameter_base(&q, class_scope, name, false).unwrap();
            S::record_parameter_base(&q, class_scope, name, false).unwrap();
            let other = q.st().scopes().push_unnamed(ScopeKind::Class).unwrap();
            S::record_parameter_base(&q, other, name, true).unwrap();
            assert_eq!(other.parameter_bases.get(), 0);
        });
        assert_eq!(class_scope.parameter_bases.get(), 1);
    });
}
