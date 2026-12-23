//! The failures of a method's callable condition (PA24).
//!
//! A method whose impl asks more of a callable's higher-ranked lifetimes
//! than the callable gives does not apply (rustc's leak check while
//! probing): `f.read(i)` of `f: for<'a> fn(&'a mut &'a u8) -> u8` under
//! `impl<I, O, F: FnMut(&mut I) -> O> Read<I, O> for F`, whose `I` would
//! name the call's lifetime. A path to the member fails at the lifetime.

use super::Rx;
use super::graph::Edge;
use crate::names::node_key;
use crate::syntax::{Ast, Kind, NodeId};

impl Rx<'_> {
    /// The method call whose selected impl's callable condition failing
    /// path `path` of a body of unit `file` breaks at a higher-ranked
    /// lifetime of the condition's.
    pub(super) fn inapplicable_method(&self, file: u32, path: &[u32]) -> Option<u32> {
        let ast = &self.k.files[file as usize].ast;
        let broken = |&at: &u32| {
            let Edge { long, short, .. } = self.g.edges[at as usize];
            let higher = self.g.is_relation(long) || self.g.is_relation(short);
            let mut tests = self.dispatch_tests.iter().filter(|_| higher);
            tests.find(|t| (t.0, t.1) == (long, short)).map(|t| t.2)
        };
        let node = path.iter().find_map(broken)?;
        is_method_call(ast, node).then_some(node)
    }

    /// Whether failing path `path`, reported at `node` of unit `file`,
    /// breaks a higher-ranked condition of a method call whose signature
    /// names an associated type: the implementation that defines the type
    /// asks for the condition.
    pub(super) fn breaks_signature(&self, file: u32, node: u32, path: &[u32]) -> bool {
        let higher = |&k: &u32| {
            let Edge { long, short, .. } = self.g.edges[k as usize];
            self.g.is_relation(long) || self.g.is_relation(short)
        };
        is_method_call(&self.k.files[file as usize].ast, node)
            && self.typed.use_sigs.contains_key(&node_key(file, node))
            && path.iter().any(higher)
    }
}

fn is_method_call(ast: &Ast, node: u32) -> bool {
    let kind = ast.node(NodeId::from_index(node)).kind;
    matches!(kind, Kind::MethodCall(_) | Kind::GenericMethodCall { .. })
}
