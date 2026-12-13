//! Translation of dev/src/machine/parallel_register_moves.h.

#[derive(Clone, Copy)]
pub struct ScalarTransfer {
    pub destination: u32,
    pub source: u32,
}

pub const kSmallTransfers: usize = 8;
pub const kTransferLiteral: u32 = u32::MAX;
pub const kTransferSaved: u32 = u32::MAX - 1;

pub fn parallel_scalar_transfers<const LIMIT: usize, C, E>(
    moves: &mut [ScalarTransfer],
    context: &mut C,
    mut save: impl FnMut(&mut C, usize) -> Result<(), E>,
    mut emit: impl FnMut(&mut C, usize, u32) -> Result<(), E>,
) -> Result<bool, E> {
    const { assert!(LIMIT <= 32) };
    let count = moves.len();
    if count > LIMIT {
        return Ok(false);
    }
    for i in 0..count {
        for j in 0..i {
            if moves[i].destination == moves[j].destination {
                return Ok(false);
            }
        }
    }
    let mut pending = if count == 32 {
        u32::MAX
    } else {
        (1u32 << count) - 1
    };
    while pending != 0 {
        let mut ready = pending;
        for i in 0..count {
            if pending & (1u32 << i) != 0 {
                for j in 0..count {
                    if i != j && moves[i].source == moves[j].destination {
                        ready &= !(1u32 << j);
                    }
                }
            }
        }
        let next = (if ready != 0 { ready } else { pending }).trailing_zeros() as usize;
        if ready == 0 {
            crate::compat::cpp_try!(save(context, next));
            let destination = moves[next].destination;
            for m in &mut *moves {
                if m.source == destination {
                    m.source = kTransferSaved;
                }
            }
        }
        crate::compat::cpp_try!(emit(context, next, moves[next].source));
        pending &= !(1u32 << next);
    }
    Ok(true)
}
