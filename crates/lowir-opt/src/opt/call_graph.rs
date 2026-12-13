//! Translation of dev/src/opt/call_graph.h.
use super::lowir_instruction_h::SymbolId;

/// Dense definition order, direct call sites, observations and Tarjan SCCs.
#[derive(Default)]
pub struct CallGraph {
    pub functions: Vec<SymbolId>,
    pub index_of: Vec<u32>,
    pub callee_first: Vec<u32>,
    pub callees: Vec<u32>,
    pub calls_in: Vec<u32>,
    pub callers_in: Vec<u32>,
    pub observed: Vec<u8>,
    pub recursive: Vec<u8>,
    pub component: Vec<u32>,
    pub bottom_up: Vec<u32>,
}

// Rust drops fields forwards; C++ destroys the vector members backwards.
impl Drop for CallGraph {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.bottom_up));
        drop(std::mem::take(&mut self.component));
        drop(std::mem::take(&mut self.recursive));
        drop(std::mem::take(&mut self.observed));
        drop(std::mem::take(&mut self.callers_in));
        drop(std::mem::take(&mut self.calls_in));
        drop(std::mem::take(&mut self.callees));
        drop(std::mem::take(&mut self.callee_first));
        drop(std::mem::take(&mut self.index_of));
        drop(std::mem::take(&mut self.functions));
    }
}

pub use super::call_graph_cpp::{
    build_call_graph, discardable, prune_private_constant_data, prune_unreachable,
    this_adjusting_thunk,
};

impl CallGraph {
    pub fn function_of(&self, symbol: SymbolId) -> u32 {
        if (symbol as usize) < self.index_of.len() {
            self.index_of[symbol as usize]
        } else {
            super::lowir_instruction_h::kNoId
        }
    }
}
