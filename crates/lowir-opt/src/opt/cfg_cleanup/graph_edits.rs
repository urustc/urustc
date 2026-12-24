//! The graph through edits that only take blocks out of it.
//!
//! The cleanup sends the predecessors of an empty block to its target, and
//! joins a block to its only predecessor. Both leave the order in which a walk
//! first reaches the remaining blocks as it was, and make no other block
//! unreachable, so the tables of the graph before the edit give those after it
//! without another walk over the function.
//!
//! The order is that of a walk when the graph was built. A pass that swapped
//! the two targets of a branch since then may have kept the graph, and a new
//! walk could reach some blocks in another order; both are orders of a walk.

use super::*;

/// The block is no longer part of the function.
pub(super) const GONE: u8 = 1;
/// The block ends in another terminator than the graph was built from.
pub(super) const EDITED: u8 = 2;
/// The block is the target of another one that is gone.
pub(super) const REACHED: u8 = 8;
/// The block took over exception instructions with a block joined to it.
pub(super) const TOOK_EH: u8 = 4;

/// Where the handlers of each block stood before the edits. Empty as long as
/// no block that opens a handler was joined to another one.
#[derive(Default)]
pub(super) struct HandlerRows {
    from: Vec<BlockId>,
    /// Two joined blocks both open handlers. A walk now reaches the handlers
    /// of the first one before those of the second, which it did not before.
    mixed: bool,
}

impl HandlerRows {
    fn source(&self, block: BlockId) -> BlockId {
        self.from.get(block as usize).copied().unwrap_or(block)
    }

    /// The block `next` was joined to `block`.
    pub(super) fn join(
        &mut self,
        handlers: &OwnedCsr,
        block: BlockId,
        next: BlockId,
    ) -> Result<(), BadAlloc> {
        let taken = self.source(next);
        if handlers.row_len(taken) == 0 {
            return Ok(());
        }
        if handlers.row_len(self.source(block)) != 0 {
            self.mixed = true;
            return Ok(());
        }
        if self.from.is_empty() {
            for b in 0..handlers.row_count() {
                crate::compat::cpp_try!(vector::push(&mut self.from, b as BlockId));
            }
        }
        self.from[block as usize] = taken;
        Ok(())
    }
}

impl CfgCleanup<'_, '_> {
    /// Whether every block of the function was reachable when the graph was
    /// built. The two edits then leave no block behind that is not.
    pub(super) fn reaches_all(&self) -> bool {
        self.c.cfg.rpo.len() == self.c.body.layout.len()
    }

    /// Takes the blocks that `state` marks as gone out of the layout, and
    /// brings the graph up to date with that and the edited terminators.
    #[inline(never)]
    pub(super) fn take_out(
        &mut self,
        state: &[u8],
        handlers: &HandlerRows,
    ) -> Result<(), BadAlloc> {
        let whole = self.reaches_all();
        let gone = |b: BlockId| state.get(b as usize).is_some_and(|s| s & GONE != 0);
        self.c.invalidate_cfg();
        self.c.invalidate_block_of();
        self.c.body.layout.retain(|&b| !gone(b));
        if !whole || handlers.mixed {
            return Ok(());
        }
        let cfg = self.c.cfg.compact_tables(CfgCompactKey(()));
        crate::compat::cpp_try!(rebuild_rows(&self.c.body, cfg, state, handlers));
        crate::compat::cpp_try!(cfg.pred.build_transpose(&cfg.succ, &mut cfg.scratch));
        crate::compat::cpp_try!(cfg.dfs.take_out(gone, &mut cfg.scratch));
        cfg.rpo.retain(|b| !gone(b));
        for (i, &b) in cfg.rpo.iter().enumerate() {
            cfg.rpo_index[b as usize] = i as u32;
        }
        for ((flags, index), &s) in cfg.flags.iter_mut().zip(&mut cfg.rpo_index).zip(state) {
            if s & GONE != 0 {
                *flags = 0;
                *index = kNoId;
            } else if s & TOOK_EH != 0 {
                *flags |= BF_EH;
            }
        }
        self.c.cfg_light = true;
        Ok(())
    }
}

/// The successors of the edited blocks as their terminators now name them; the
/// other blocks keep theirs.
fn rebuild_rows(
    body: &FunctionBody,
    cfg: &mut CfgTables,
    state: &[u8],
    handlers: &HandlerRows,
) -> Result<(), BadAlloc> {
    let n = cfg.block_count as usize;
    crate::compat::cpp_try!(vector::assign(&mut cfg.scratch, n, kNoId));
    // The predecessors are derived from the successors afterwards; until then
    // their table can hold the old successors.
    std::mem::swap(&mut cfg.succ, &mut cfg.pred);
    crate::compat::cpp_try!(cfg.succ.assign_offsets_zero(n));
    IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
        let old = cfg.pred.bind(blks, blks);
        let mut mark = blks.slice_mut(&mut cfg.scratch);
        let state = blks.slice(state);
        let mut rows = cfg.succ.begin_sequential(blks, blks);
        for b in blks.iter() {
            rows.begin_row(b);
            if state[b] & GONE != 0 {
                continue;
            }
            if state[b] & EDITED == 0 {
                for &t in old.row(b) {
                    crate::compat::cpp_try!(rows.push(t));
                }
                continue;
            }
            let last = body.blocks[b.usize()].last;
            crate::compat::cpp_try!(for_each_successor_const(
                body,
                &body.instructions[last as usize],
                |target| {
                    let t = blks.expect(target);
                    if mark[t] != b.raw() {
                        mark[t] = b.raw();
                        crate::compat::cpp_try!(rows.push(t));
                    }
                    Ok(())
                },
            ));
        }
        rows.finish();
        Ok(())
    })?;
    if handlers.from.is_empty() {
        return Ok(());
    }
    let old = std::mem::take(&mut cfg.handler);
    crate::compat::cpp_try!(cfg.handler.assign_offsets_zero(n));
    IndexSpace::with(n, |blks| {
        let old = old.bind(blks, blks);
        let state = blks.slice(state);
        let mut rows = cfg.handler.begin_sequential(blks, blks);
        for b in blks.iter() {
            rows.begin_row(b);
            if state[b] & GONE == 0 {
                for &t in old.row(blks.expect(handlers.source(b.raw()))) {
                    crate::compat::cpp_try!(rows.push(t));
                }
            }
        }
        rows.finish();
        Ok(())
    })
}
