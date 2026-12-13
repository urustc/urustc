//! Translation of dev/src/sema/default_comparison_shapes.cpp.
#![forbid(unsafe_code)]
use super::analyzer_h::AnalyzerFailure;
use super::default_comparison_fallback_cpp::comparison_fallback;
use super::default_comparisons_cpp::ComparisonShape;
use super::token_kind_h::TokenKind;
use crate::compat::cpp_try;
use crate::compat::node::Must as _;

#[inline(never)]
pub(super) fn comparison_scalar(
    shape: &mut ComparisonShape<'_, '_>,
    category: &mut u8,
    eligible: &mut bool,
    nothrow: &mut bool,
) -> Result<(), AnalyzerFailure> {
    let result_type = cpp_try!(shape.probe(eligible, nothrow));
    let comparison = if result_type.is_some() {
        Some(cpp_try!(shape.binary()))
    } else if shape.operator() == TokenKind::OP_SPACESHIP && !shape.inferred(shape.declared()) {
        let class = shape.category(shape.declared());
        cpp_try!(comparison_fallback(
            class.spelling,
            |rank| shape.is_standard(rank, &class),
            |name| shape.value(&class, name),
            |op, reverse, yes, no| shape.choice(op, reverse, yes, no),
        ))
    } else {
        None
    };
    let Some(mut comparison) = comparison.filter(|part| part.present()) else {
        shape.delete();
        return Ok(());
    };
    if shape.operator() == TokenKind::OP_SPACESHIP {
        let declared = shape.declared();
        if shape.inferred(declared) {
            let class = shape.category(result_type.must());
            let rank = match class.spelling {
                b"strong_ordering" => 0,
                b"weak_ordering" => 1,
                b"partial_ordering" => 2,
                _ => 3,
            };
            if rank == 3 || !cpp_try!(shape.is_standard(rank, &class)) {
                shape.delete();
                return Ok(());
            }
            if rank > u32::from(*category) {
                *category = rank as u8;
            }
        } else {
            comparison = cpp_try!(shape.cast(comparison, declared));
        }
        shape.emit_spaceship(comparison)
    } else {
        shape.emit_equality(comparison)
    }
}
