// Output format of DebugPostTokenOutputStream from the CPPGM PA2 starter code
// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/src/lex/post_token_writer.h.

use crate::compat::byte_string::ByteString;
use crate::compat::lent::Lent;
use crate::compat::output_stream::OutputStream;

pub struct PostTokenWriter<'a> {
    pub(super) out_: Lent<'a, dyn OutputStream + 'a>,
    pub(super) buffer_: ByteString,
}
