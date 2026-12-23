//! `final` trait methods (`final_associated_functions`, PA31): a trait
//! member no impl overrides, and the reference's checks of its
//! modifiers (probes `/tmp/l174/fin`).
//!
//! A source trait's member is final by its modifier; an imported one by
//! its trait record's [`crate::metadata::MEMBER_FINAL`] flag. An impl
//! that defines a final member is rejected at that member, after every
//! member's name was found in the trait and before signatures conform
//! (`fn f(&self) -> u16` overriding `final fn f(&self) -> u8` is the
//! override).

use super::Cx;
use crate::metadata::{Decl, MEMBER_FINAL, MEMBER_RECEIVER};
use crate::names::{Crate, NONE};
use crate::syntax::{Kind, ModifierKind, NodeId};

pub(super) const OVERRIDE: &str = "cannot override final trait method";

/// Whether sourced definition `def`'s item has the `final` modifier.
pub fn is_final(k: &Crate, def: u32) -> bool {
    let d = &k.defs[def as usize];
    if d.file == NONE {
        return false;
    }
    let ast = &k.files[d.file as usize].ast;
    match ast.node(NodeId::from_index(d.node)).kind {
        Kind::Item(id) => ast
            .item_modifier(id)
            .is_some_and(|m| m.kind == ModifierKind::Final),
        _ => false,
    }
}

/// A sourced trait member's record flags: its receiver and `final`.
pub fn member_flags(k: &Crate, def: u32) -> u8 {
    let receiver = if super::declares_receiver(k, def) {
        MEMBER_RECEIVER
    } else {
        0
    };
    receiver | if is_final(k, def) { MEMBER_FINAL } else { 0 }
}

/// Whether sourced trait `def` is an `unsafe trait`.
pub fn trait_unsafety(k: &Crate, def: u32) -> bool {
    let d = &k.defs[def as usize];
    let ast = &k.files[d.file as usize].ast;
    match ast.node(NodeId::from_index(d.node)).kind {
        Kind::Item(id) => matches!(
            ast.item(id).kind,
            crate::syntax::ItemKind::Trait {
                is_unsafe: true,
                ..
            }
        ),
        _ => false,
    }
}

impl Cx<'_> {
    /// Trait member `m`'s imported record flags, if its trait is
    /// imported.
    pub(super) fn imported_member_flags(&self, m: u32) -> Option<u8> {
        if let Some(&flags) = self.out.traits.imported_flags.get(&m) {
            return Some(flags);
        }
        let &t = self.out.traits.member_of.get(&m)?;
        let trait_def = self.out.traits.decls[t as usize].def;
        let (c, Decl::Trait { members, .. }) = self.k.imported.decl(trait_def)? else {
            return None;
        };
        let imported = &self.k.imported;
        members
            .iter()
            .find(|&&(o, _)| imported.def_of(c, o) == m)
            .map(|&(_, flags)| flags)
    }

    /// Whether trait member `m` is `final`.
    pub(super) fn is_final_member(&self, m: u32) -> bool {
        match self.imported_member_flags(m) {
            Some(flags) => flags & MEMBER_FINAL != 0,
            None => is_final(self.k, m),
        }
    }

    /// Whether imported trait `def` is an `unsafe trait`.
    pub(super) fn imported_unsafety(&self, def: u32) -> Option<bool> {
        match self.k.imported.decl(def)? {
            (_, Decl::Trait { unsafety, .. }) => Some(unsafety),
            _ => None,
        }
    }

    /// Rejects an impl member (`members`, in order) that defines a final
    /// member of `by_name`'s trait: the reference's check after every
    /// member's name and before their signatures.
    pub(super) fn check_final_overrides(
        &mut self,
        by_name: &crate::names::FxMap<u32, u32>,
        members: &[u32],
    ) -> super::TResult<()> {
        for &method in members {
            let name = self.k.defs[method as usize].name.0;
            if by_name
                .get(&name)
                .is_some_and(|&declared| self.is_final_member(declared))
            {
                let (file, node, _) = self.item_of(method);
                return Err(self.error(file, node, OVERRIDE));
            }
        }
        Ok(())
    }
}
