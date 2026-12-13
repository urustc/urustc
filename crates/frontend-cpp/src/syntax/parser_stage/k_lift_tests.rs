// Request S-10: a region of a function generic over the parser's
// lifetime keeps an info record (LiftSpecifierInfo<'a>, LiftVal of a
// NameInfo<'a>) and carries one (SpecifierInfos<'a>). Before Liftable's
// and Carry's `At` lost `where Self: 'a`, these helpers did not
// type-check: the region's `for<'i>` closure needed `'a: 'static`.
use super::super::parser_h::{Linked, NameInfo, Parser, SpecifierInfo};
use super::k3_scope_attack_tests::with_parser;
use super::{
    CommitDeps, LambdaQueue, LiftSpecifierInfo, ParserFailure, Ps, QueueMark, ReadingLambdas,
    SpecifierInfos, Staged,
};
use crate::compat::stage::{LiftVal, Spec, Speculated};
use crate::compat::zeroed::Zeroed;

pub(super) struct NoLambdas;
impl<'a> CommitDeps<'a, ()> for NoLambdas {
    fn parse_deferred_lambdas<'s>(
        _: Ps<'_, 's, 'a, ()>,
        _: QueueMark<'s, LambdaQueue>,
    ) -> Result<(), ParserFailure<()>> {
        unreachable!("no lambda is deferred")
    }
    fn parse_deferred_reading_lambdas<'s>(
        _: Ps<'_, 's, 'a, ()>,
        _: QueueMark<'s, ReadingLambdas>,
    ) -> Result<(), ParserFailure<()>> {
        unreachable!("no lambda is deferred")
    }
}
type S<'a> = Staged<'a, (), NoLambdas>;

fn kept_info<'s, 'a>(
    p: Ps<'_, 's, 'a, ()>,
) -> Result<Speculated<SpecifierInfo<'a, Linked<'s>>, ()>, ParserFailure<()>> {
    let result = S::<'a>::tentative::<LiftSpecifierInfo<'a>, ()>(p, |_q, _| {
        let mut info = <SpecifierInfo<'a, Linked<'static>> as Zeroed>::ZEROED;
        info.has_type = true;
        Ok(Speculated::Kept((info, None)))
    })?;
    Ok(match result {
        Speculated::Kept(info) => Speculated::Kept(SpecifierInfos::join(info)),
        Speculated::Rewound(()) => Speculated::Rewound(()),
    })
}

fn carried_info<'s, 'a>(
    p: Ps<'_, 's, 'a, ()>,
    info: SpecifierInfo<'a, Linked<'s>>,
) -> Result<Speculated<(), bool>, ParserFailure<()>> {
    S::<'a>::tentative_with::<SpecifierInfos<'a>, (), bool>(p, info, |_q, carried, _| {
        Ok(Speculated::Rewound(carried.has_type))
    })
}

fn kept_name_info<'s, 'a>(
    p: Ps<'_, 's, 'a, ()>,
) -> Result<Speculated<NameInfo<'a>, ()>, ParserFailure<()>> {
    S::<'a>::tentative::<LiftVal<NameInfo<'a>>, ()>(p, |_q, _| {
        Ok(Speculated::Kept(<NameInfo<'a> as Zeroed>::ZEROED))
    })
}

#[test]
fn info_markers_holding_the_parser_lifetime_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let Ok(Speculated::Kept(info)) = kept_info(p.rb()) else {
            panic!("kept")
        };
        assert!(info.has_type);
        assert!(matches!(
            carried_info(p.rb(), info),
            Ok(Speculated::Rewound(true))
        ));
        assert!(matches!(kept_name_info(p.rb()), Ok(Speculated::Kept(_))));
    });
}
