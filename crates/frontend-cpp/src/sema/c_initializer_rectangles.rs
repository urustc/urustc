#![forbid(unsafe_code)]
//! Translation of dev/src/sema/c_initializer_rectangles.cpp.

use super::c_initializer_intervals_h::CArrayRectangle;
use crate::compat::{
    BadAlloc,
    algorithm::{lower_bound, unique},
    heap,
    ordered_map::OrderedMap,
    sort::sort,
    vector,
};

struct VisibleColumns {
    no_value_: u32,
    result_: Vec<CArrayRectangle>,
    columns_: OrderedMap<u64, Open>,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Open {
    row: u64,
    value: u32,
}

impl VisibleColumns {
    fn new(first: u64, limit: u64, no_value: u32) -> Result<Self, BadAlloc> {
        let mut visible = Self {
            no_value_: no_value,
            result_: Vec::new(),
            columns_: OrderedMap::new(),
        };
        visible.columns_.emplace_cursor(
            first,
            Open {
                row: 0,
                value: no_value,
            },
        )?;
        visible.columns_.emplace_cursor(
            limit,
            Open {
                row: 0,
                value: no_value,
            },
        )?;
        Ok(visible)
    }

    fn assign(&mut self, first: u64, limit: u64, row: u64, value: u32) -> Result<(), BadAlloc> {
        let mut interval = self.columns_.interval_after_splits(first, limit)?;
        let mut current = interval.begin();
        loop {
            let (column, open) = current.entry().unwrap();
            if column == limit {
                break;
            }
            let open = *open;
            if open.value != self.no_value_ && open.row < row {
                let next = current.next();
                let (column_limit, _) = next.entry().unwrap();
                Self::append(
                    &mut self.result_,
                    CArrayRectangle {
                        row: open.row,
                        row_limit: row,
                        column,
                        column_limit,
                        value: open.value,
                    },
                )?;
            }
            current = current.next();
        }
        interval.erase_between();
        interval.set_begin(Open {
            row: if value == self.no_value_ { 0 } else { row },
            value,
        });
        interval.finish(Self::same);
        Ok(())
    }

    fn take(&mut self) -> Vec<CArrayRectangle> {
        std::mem::take(&mut self.result_)
    }

    fn same(left: Open, right: Open) -> bool {
        left.row == right.row && left.value == right.value
    }

    fn append(
        result: &mut Vec<CArrayRectangle>,
        rectangle: CArrayRectangle,
    ) -> Result<(), BadAlloc> {
        if let Some(previous) = result.last_mut()
            && previous.value == rectangle.value
            && previous.row == rectangle.row
            && previous.row_limit == rectangle.row_limit
            && previous.column_limit == rectangle.column
        {
            previous.column_limit = rectangle.column_limit;
            return Ok(());
        }
        vector::push(result, rectangle)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ColumnRanks {
    local: u32,
    earliest: u32,
    latest: u32,
}

#[repr(C)]
#[derive(Default)]
struct ColumnNode {
    ranks: Vec<u32>,
    before: ColumnRanks,
    current: ColumnRanks,
    generation: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RectangleEvent {
    row: u64,
    rank: u32,
    enter: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ColumnInterval {
    first: usize,
    limit: usize,
}

// Maintain the maximum source rank per column while sweeping row endpoints.
// Keep the old summaries only on touched paths. Comparing a row's completed
// update to those summaries skips unchanged winners and hidden writes.
struct RectangleSweep<'a> {
    writes_: &'a [CArrayRectangle],
    no_value_: u32,
    cells_: Vec<ColumnNode>,
    edges_: Vec<u64>,
    active_: Vec<u8>,
    generation_: usize,
}

impl<'a> RectangleSweep<'a> {
    fn new(writes: &'a [CArrayRectangle], no_value: u32) -> Result<Self, BadAlloc> {
        let mut sweep = Self {
            writes_: writes,
            no_value_: no_value,
            active_: Vec::new(),
            edges_: Vec::new(),
            cells_: Vec::new(),
            generation_: 0,
        };
        vector::resize(&mut sweep.active_, writes.len().wrapping_add(1), 0)?;
        vector::reserve(&mut sweep.edges_, writes.len().wrapping_mul(2))?;
        for write in writes {
            vector::push(&mut sweep.edges_, write.column)?;
            vector::push(&mut sweep.edges_, write.column_limit)?;
        }
        sort(&mut sweep.edges_, |a, b| a < b);
        let count = unique(&mut sweep.edges_);
        sweep.edges_.truncate(count);
        vector::resize_default(
            &mut sweep.cells_,
            4usize.wrapping_mul(sweep.edges_.len() - 1),
        )?;
        Ok(sweep)
    }

    fn run(&mut self) -> Result<Vec<CArrayRectangle>, BadAlloc> {
        let mut events = Vec::new();
        let mut columns = Vec::new();
        vector::reserve(&mut events, self.writes_.len().wrapping_mul(2))?;
        vector::reserve(&mut columns, self.writes_.len())?;
        for write in self.writes_ {
            vector::push(
                &mut columns,
                ColumnInterval {
                    first: self.edge(write.column),
                    limit: self.edge(write.column_limit),
                },
            )?;
            let rank = columns.len() as u32;
            vector::push(
                &mut events,
                RectangleEvent {
                    row: write.row,
                    rank,
                    enter: true,
                },
            )?;
            vector::push(
                &mut events,
                RectangleEvent {
                    row: write.row_limit,
                    rank,
                    enter: false,
                },
            )?;
        }
        sort(&mut events, |a, b| a.row < b.row);
        let mut visible =
            VisibleColumns::new(self.edges_[0], *self.edges_.last().unwrap(), self.no_value_)?;
        let count = self.edges_.len() - 1;
        let mut i = 0;
        while i != events.len() {
            let row = events[i].row;
            self.generation_ = self.generation_.wrapping_add(1);
            loop {
                let event = events[i];
                i += 1;
                self.active_[event.rank as usize] = u8::from(event.enter);
                self.change(1, 0, count, columns[event.rank as usize - 1], event)?;
                if i == events.len() || events[i].row != row {
                    break;
                }
            }
            self.collect(1, (0, count), (0, 0), row, &mut visible)?;
        }
        Ok(visible.take())
    }

    fn edge(&self, value: u64) -> usize {
        lower_bound(&self.edges_, &value, &|a, b| a < b)
    }

    fn change(
        &mut self,
        node: usize,
        lo: usize,
        hi: usize,
        range: ColumnInterval,
        event: RectangleEvent,
    ) -> Result<(), BadAlloc> {
        let cell = &mut self.cells_[node];
        if cell.generation != self.generation_ {
            cell.before = cell.current;
            cell.generation = self.generation_;
        }
        if range.first <= lo && hi <= range.limit {
            let heap = &mut cell.ranks;
            if event.enter {
                vector::push(heap, event.rank)?;
                heap::push_heap(heap, |a, b| a < b);
            }
            while !heap.is_empty() && self.active_[heap[0] as usize] == 0 {
                heap::pop_heap(heap, |a, b| a < b);
                heap.pop();
            }
            cell.current.local = heap.first().copied().unwrap_or(0);
        } else {
            let mid = lo + (hi - lo) / 2;
            if range.first < mid {
                self.change(2 * node, lo, mid, range, event)?;
            }
            if mid < range.limit {
                self.change(2 * node + 1, mid, hi, range, event)?;
            }
        }
        self.refresh(node, hi - lo == 1);
        Ok(())
    }

    fn refresh(&mut self, node: usize, leaf: bool) {
        let current = &mut self.cells_[node].current;
        current.latest = current.local;
        current.earliest = current.latest;
        if !leaf {
            let left = self.cells_[2 * node].current;
            let right = self.cells_[2 * node + 1].current;
            let current = &mut self.cells_[node].current;
            current.earliest = current.local.max(left.earliest.min(right.earliest));
            current.latest = current.local.max(left.latest.max(right.latest));
        }
    }

    fn value(&self, rank: u32) -> u32 {
        if rank == 0 {
            self.no_value_
        } else {
            self.writes_[rank as usize - 1].value
        }
    }

    fn collect(
        &self,
        node: usize,
        (lo, hi): (usize, usize),
        (before, after): (u32, u32),
        row: u64,
        visible: &mut VisibleColumns,
    ) -> Result<(), BadAlloc> {
        let cell = &self.cells_[node];
        let changed = cell.generation == self.generation_;
        let old = if changed { cell.before } else { cell.current };
        let now = cell.current;
        let old_first = before.max(old.earliest);
        let new_first = after.max(now.earliest);
        if !changed && old_first == new_first {
            return Ok(());
        }
        if old_first == before.max(old.latest) && new_first == after.max(now.latest) {
            if self.value(old_first) != self.value(new_first) {
                visible.assign(self.edges_[lo], self.edges_[hi], row, self.value(new_first))?;
            }
            return Ok(());
        }
        let mid = lo + (hi - lo) / 2;
        self.collect(
            2 * node,
            (lo, mid),
            (before.max(old.local), after.max(now.local)),
            row,
            visible,
        )?;
        self.collect(
            2 * node + 1,
            (mid, hi),
            (before.max(old.local), after.max(now.local)),
            row,
            visible,
        )
    }
}

pub fn WinningInitializerRectangles(
    writes: &[CArrayRectangle],
    no_value: u32,
) -> Result<Vec<CArrayRectangle>, BadAlloc> {
    if writes.is_empty() {
        Ok(Vec::new())
    } else {
        RectangleSweep::new(writes, no_value)?.run()
    }
}
