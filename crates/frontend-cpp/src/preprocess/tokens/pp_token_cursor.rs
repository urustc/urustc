//! Translation of dev/src/preprocess/tokens/pp_token_cursor.h.

use super::pp_token_h::PPToken;
use super::source_buffer_h::SourceFailure;

// C++ permits every producer exception to escape the virtual demand. E keeps
// that set allocation-free; lexer-only users retain the original default.
pub trait PPTokenCursor<E = SourceFailure> {
    fn next(&mut self) -> Result<&PPToken, E>;
}

// Explicit empty base subobject: Rust traits cannot have a destructor. The
// concrete owner's last field drops after its members, as the C++ base does.
pub(crate) struct PPTokenCursorBase;

impl Drop for PPTokenCursorBase {
    fn drop(&mut self) {}
}
