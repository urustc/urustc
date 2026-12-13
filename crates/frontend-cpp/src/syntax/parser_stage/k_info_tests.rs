// The staged SpecifierInfo (step K item C) kept from a region and
// carried into one, and the lambda mark (item D); run under Miri in both
// borrow models.
use super::super::ast_names_h::Name;
use super::super::parser_h::{Linked, Parser, SpecifierInfo};
use super::k3_scope_attack_tests::with_parser;
use super::{LiftSpecifierInfo, Ps, SpecifierInfos, Staged};
use crate::compat::node::RefNode;
use crate::compat::stage::{Spec, Speculated};
use crate::compat::zeroed::Zeroed;

type S<'a> = Staged<'a, (), ()>;

fn name<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> RefNode<'s, Name> {
    let mut draft = S::draft::<Name>(p).unwrap();
    draft.set(|n| &n.location, location);
    draft.publish_ref()
}

#[test]
fn specifier_info_kept_and_carried_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let kept = p.rb().speculate::<LiftSpecifierInfo<'_>, (), ()>(
            |q, _| {
                for location in 0..400 {
                    name(&q, location);
                }
                let mut info = <SpecifierInfo<'_, Linked<'_>> as Zeroed>::ZEROED;
                info.has_type = true;
                Ok(Speculated::Kept((info, Some(name(&q, 7)))))
            },
            |_, _| Ok(()),
        );
        let Ok(Speculated::Kept(info)) = kept else {
            panic!("kept")
        };
        let info = SpecifierInfos::join(info);
        assert!(info.has_type);
        assert_eq!(info.type_name.map(|n| n.get().location), Some(7));
        let read = p.rb().speculate_with::<SpecifierInfos<'_>, (), u32, ()>(
            info,
            |_, carried, _| {
                Ok(Speculated::Rewound(
                    carried.type_name.map_or(0, |n| n.get().location),
                ))
            },
            |_, _| Ok(()),
        );
        assert_eq!(read, Ok(Speculated::Rewound(7)));
        assert_eq!(S::lambda_mark(&p).len(), 0);
    });
}
