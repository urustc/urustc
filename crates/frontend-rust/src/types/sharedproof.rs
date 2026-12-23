//! The generic-semantics view's one proof of a commit's conditions (PA21
//! `contracts/callables/nested-callable-input`): `need::<u8>()` with
//! `impl<T> Need for T where T: for<'a> A<'a>, (for<'a> fn(&'a u8) -> <T
//! as A<'a>>::Out): Accept` proves both conditions in one proof.
//!
//! The reference first normalizes the conditions' projections under fn
//! pointers (their scopes, [`super::pointerproof`]), whatever the
//! where-clause order, then proves each quantified condition in a scope
//! of its own (its opening and candidate blocks, as a lone goal's,
//! [`Body::open_goal_proof`]). Closing, each scope with relations gets
//! its last block in scope order, all at the end of the last scope's
//! regions: a block starts where the last one ended unless that one is
//! the same scope's and empty.
//!
//! Quantified conditions whose binders have the same region count share
//! one scope (reference probes `/tmp/l131/G/p/a5`–`a11`: `for<'a> T:
//! A<'a>, for<'b> T: D<'b>` is one scope of one region, `for<'a, 'b>`
//! and `for<'c>` two): the first opens it, a later one only adds its
//! candidate block, and its relations precede the earlier ones' (the
//! openings stay last).

use super::body::Body;
use super::proofrows::{Block, GoalProof, Proof};
use super::ty::Region;
use crate::syntax::NodeId;

/// The proof the condition goals of commit `group` share.
pub struct SharedProof {
    pub group: u32,
    /// The proof's crate index.
    pub at: usize,
    /// Each closed scope's last block, in scope order.
    pub closing: Vec<Block>,
    /// The body region end when the last scope closed.
    pub end: u32,
    /// The quantified conditions' scopes: binder region count, scope and
    /// its openings.
    pub quantified: Vec<(u32, u32, Vec<Region>)>,
}

/// A block of `scope` spanning no regions at `at`.
pub fn empty_block(scope: u32, at: u32) -> Block {
    Block {
        scope,
        aliases: false,
        source: 0,
        start: at,
        end: at,
        relations: Vec::new(),
        types: Vec::new(),
    }
}

impl Body<'_, '_> {
    /// Opens the scope of a quantified condition goal of the commit being
    /// visited ([`super::proofrows::BodyProofs::visiting`]) whose binder
    /// has `count` regions, in the proof its siblings share.
    pub(super) fn open_shared_scope(&mut self, node: u32, count: u32) {
        let group = self.sem.proofs.visiting;
        if self
            .sem
            .proofs
            .shared
            .as_ref()
            .is_some_and(|s| s.group != group)
        {
            self.flush_shared_proof();
        }
        let start = self.cx.next_region;
        if self.sem.proofs.shared.is_none() {
            self.cx.out.proofs.push(Proof {
                body: (self.file, self.root.index()),
                source: (self.file, node),
                sources: Vec::new(),
                scopes: Vec::new(),
                owned: None,
                blocks: vec![empty_block(0, start)],
            });
            let at = self.cx.out.proofs.len() - 1;
            self.sem.proofs.shared = Some(SharedProof {
                group,
                at,
                closing: Vec::new(),
                end: start,
                quantified: Vec::new(),
            });
        }
        let (at, reused) = match &self.sem.proofs.shared {
            Some(s) => (
                s.at,
                s.quantified
                    .iter()
                    .find(|q| q.0 == count)
                    .map(|q| (q.1, q.2.clone())),
            ),
            None => (0, None),
        };
        // A scope of the same binder size: only the candidate block.
        if let Some((scope, opened)) = reused {
            self.cx.out.proofs[at]
                .blocks
                .push(empty_block(scope, start));
            self.sem.proofs.open.push((at, node));
            self.sem.proofs.goal = Some(GoalProof {
                opened,
                pairs: Vec::new(),
                outlives: Vec::new(),
                conditions: false,
                nested: Vec::new(),
                value: false,
            });
            return;
        }
        let proof = &mut self.cx.out.proofs[at];
        proof.scopes.push((0, count, 1));
        let scope = proof.scopes.len() as u32;
        proof.blocks.push(empty_block(scope, start));
        self.sem.proofs.open.push((at, node));
        let opened: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(NodeId::from_index(node), "quantified-proof"))
            .collect();
        let end = self.cx.next_region;
        let proof = &mut self.cx.out.proofs[at];
        if let Some(b) = proof.blocks.last_mut() {
            b.end = end;
        }
        proof.blocks.push(empty_block(scope, end));
        if let Some(s) = &mut self.sem.proofs.shared {
            s.quantified.push((count, scope, opened.clone()));
        }
        self.sem.proofs.goal = Some(GoalProof {
            opened,
            pairs: Vec::new(),
            outlives: Vec::new(),
            conditions: false,
            nested: Vec::new(),
            value: false,
        });
    }

    /// Closes goal `goal`'s scope of shared proof `at` (see
    /// [`Body::open_shared_scope`]): its last block waits for the
    /// siblings. Whether `at` is the shared proof.
    pub(super) fn close_shared_scope(&mut self, at: usize, goal: &mut GoalProof) -> bool {
        let Some(s) = self.sem.proofs.shared.as_mut().filter(|s| s.at == at) else {
            return false;
        };
        let end = self.cx.next_region;
        let Some(candidate) = self.cx.out.proofs[at].blocks.last_mut() else {
            return false;
        };
        candidate.end = end;
        let scope = candidate.scope;
        let pairs: Vec<(bool, Region, Region)> = std::mem::take(&mut goal.pairs)
            .into_iter()
            .chain(std::mem::take(&mut goal.nested))
            .filter(|(g, c)| g != c)
            .map(|(g, c)| (false, g, c))
            .collect();
        let outlives = std::mem::take(&mut goal.outlives)
            .into_iter()
            .map(|(l, s)| (true, l, s));
        s.end = end;
        // A later condition of a shared scope: its relations first.
        if let Some(last) = s.closing.iter_mut().find(|b| b.scope == scope) {
            last.relations.splice(0..0, pairs);
            last.relations.extend(outlives);
            return true;
        }
        let mut last = empty_block(scope, end);
        last.relations.extend(pairs);
        last.relations.extend(
            goal.opened
                .iter()
                .enumerate()
                .map(|(k, &q)| (false, q, Region::bound(0, k as u32))),
        );
        last.relations.extend(outlives);
        s.closing.push(last);
        true
    }

    /// The last block of the goal proof just closed: a shared scope's
    /// waiting one, else the last proof's last.
    pub(super) fn closed_goal_block(&mut self, shared: bool) -> Option<&mut Block> {
        match (shared, self.sem.proofs.shared.as_mut()) {
            (true, Some(s)) => {
                // The goal's scope is its candidate block's, the proof's last.
                let scope = self.cx.out.proofs[s.at]
                    .blocks
                    .last()
                    .map_or(0, |b| b.scope);
                s.closing.iter_mut().find(|b| b.scope == scope)
            }
            _ => self
                .cx
                .out
                .proofs
                .last_mut()
                .and_then(|p| p.blocks.last_mut()),
        }
    }

    /// Records the shared proof's waiting blocks (see the module
    /// documentation).
    pub(super) fn flush_shared_proof(&mut self) {
        let Some(s) = self.sem.proofs.shared.take() else {
            return;
        };
        let proof = &mut self.cx.out.proofs[s.at];
        let end = s.end;
        for b in s.closing {
            if b.relations.is_empty() && b.types.is_empty() {
                continue;
            }
            let n = proof.blocks.len();
            let Some(last) = proof.blocks.last_mut() else {
                continue;
            };
            if n > 1 && last.scope == b.scope && last.start == end {
                last.relations.extend(b.relations);
                last.types.extend(b.types);
                continue;
            }
            if n > 1 {
                last.end = end;
            }
            proof.blocks.push(Block {
                start: end,
                end,
                ..b
            });
        }
        let start = proof.blocks[0].start;
        proof.blocks[0].end = end;
        if end > start {
            proof.owned = Some((start, end));
        }
    }
}
