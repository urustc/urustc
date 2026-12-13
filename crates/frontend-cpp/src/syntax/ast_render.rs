//! Translation of dev/src/syntax/ast_render.h.
//! Private template_parameters(list, lambda = false) is defined in the mapped
//! implementation; Rust callers pass the source default explicitly.
use super::ast_h::Expr;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::node::Node;

pub struct SyntaxRenderer<'out, 'ast> {
    pub(super) out_: &'out mut ByteString,
    // Persistent across calls, including propagation of an allocation failure.
    pub(super) spine_: Vec<Node<'ast, Expr>>,
}

impl<'out, 'ast> SyntaxRenderer<'out, 'ast> {
    pub fn new(out: &'out mut ByteString) -> Self {
        Self {
            out_: out,
            spine_: Vec::new(),
        }
    }

    pub(super) fn text(&mut self, text: &[u8]) -> Result<(), StringError> {
        self.out_.append(text)
    }
}
