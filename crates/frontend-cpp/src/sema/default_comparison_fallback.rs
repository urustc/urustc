#![forbid(unsafe_code)]
//! Translation of dev/src/sema/default_comparison_fallback.cpp.
use super::analyzer_h::AnalyzerFailure;
use super::token_kind_h::TokenKind;
use crate::compat::cpp_try;

/// Select the source's fallback after its spelling and category tests.
/// Expression pieces are values from the syntax owner. Each callback is
/// demanded only at the corresponding source allocation or lookup.
#[inline(never)]
pub(super) fn comparison_fallback<Expr>(
    spelling: &[u8],
    is_standard: impl FnOnce(u32) -> Result<bool, AnalyzerFailure>,
    mut value: impl FnMut(&[u8]) -> Result<Expr, AnalyzerFailure>,
    mut choice: impl FnMut(TokenKind, bool, Expr, Expr) -> Result<Expr, AnalyzerFailure>,
) -> Result<Option<Expr>, AnalyzerFailure> {
    let rank = match spelling {
        b"strong_ordering" => 0,
        b"weak_ordering" => 1,
        b"partial_ordering" => 2,
        _ => return Ok(None),
    };
    if !cpp_try!(is_standard(rank)) {
        return Ok(None);
    }
    let mut result = if rank == 2 {
        let unordered = cpp_try!(value(b"unordered"));
        let greater = cpp_try!(value(b"greater"));
        cpp_try!(choice(TokenKind::OP_LT, true, greater, unordered))
    } else {
        cpp_try!(value(b"greater"))
    };
    let less = cpp_try!(value(b"less"));
    result = cpp_try!(choice(TokenKind::OP_LT, false, less, result));
    let equal = cpp_try!(value(if rank == 0 { b"equal" } else { b"equivalent" }));
    Ok(Some(cpp_try!(choice(
        TokenKind::OP_EQ,
        false,
        equal,
        result
    ))))
}
