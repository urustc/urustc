//! Translation of dev/src/native/select/host_eh.cpp.
use super::allocation_cpp::Error;
use super::backend_error_h::BackendError;
use super::function_selector_h::{FunctionSelector, Selecting};
use super::lowir_instruction_h::kNoId;
use super::lowir_types_h::Opcode;
use super::machine_exception_analysis_h::{Error as AnalysisError, ExceptionBlock, ExceptionGraph};
use super::machine_exception_regions_cpp::exception_entry_selector;
use super::mir_h::EhModel;
use super::selector_facts_h::IM_REACHABLE;
use crate::compat::byte_string::ByteString;
use crate::compat::vector;

impl<'q> Selecting<'q> {
    pub fn analyze_host_eh(&mut self) -> Result<(), Error> {
        let body = self.body();
        let n = self.state_.blocks_.len() as u32;
        crate::compat::cpp_try!(vector::assign(&mut self.state_.pad_mir_, n as usize, kNoId));
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.select_mir_,
            n as usize,
            kNoId
        ));
        let mut any = false;
        crate::compat::cpp_try!(self.for_each_inst::<Error>(|_, id, _| {
            let op = body.instructions[id as usize].op;
            any = any
                || (op >= Opcode::EhTry && op <= Opcode::EhEnd)
                || op == Opcode::Throw
                || op == Opcode::Exception
                || op == Opcode::ExceptionSelector
                || op == Opcode::Resume;
            Ok(())
        }));
        if !any {
            return self
                .state_
                .eh_
                .reset(n, body.instructions.len() as u32)
                .map_err(Error::from);
        }
        crate::compat::cpp_try!(vector::resize(
            &mut self.state_.eh_.blocks_,
            n as usize,
            ExceptionBlock::default()
        ));
        for b in 0..n as usize {
            self.state_.eh_.blocks_[b] = ExceptionBlock {
                id: self.state_.blocks_[b].id,
                reachable: self.state_.blocks_[b].reachable,
                handler: self.state_.blocks_[b].handler,
            };
        }
        let (program, symbol) = (self.program(), self.state_.symbol_);
        let (out, state) = self.out_state();
        let graph = ExceptionGraph {
            layout_of: &state.layout_of_,
            succ_first: &state.succ_first_,
            succs: &state.succs_,
            preds_first: &state.preds_first_,
            preds: &state.preds_,
            handler_first: &state.handler_first_,
            handlers: &state.handlers_,
        };
        match state
            .eh_
            .analyze(program, symbol, body, graph, &mut out.eh.tables, false)
        {
            Ok(()) => {}
            Err(AnalysisError::Exception(error)) => {
                let mut message = crate::compat::cpp_try!(ByteString::from_bytes(b"host EH: "));
                crate::compat::cpp_try!(message.append(error.0.what().to_bytes()));
                return Err(
                    crate::compat::cpp_try!(BackendError::from_string(message.as_bytes())).into(),
                );
            }
            Err(AnalysisError::Allocation(error)) => return Err(error.into()),
            Err(AnalysisError::String(error)) => return Err(error.into()),
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.stats().eh_walks = self
                .stats()
                .eh_walks
                .wrapping_add(self.state_.eh_.eh_walks_);
            self.stats().eh_states = self
                .stats()
                .eh_states
                .wrapping_add(self.state_.eh_.eh_states_);
        }
        #[cfg(feature = "telemetry-off")]
        {
            let (walks, states) = (self.state_.eh_.eh_walks_, self.state_.eh_.eh_states_);
            self.stats().eh_walks.add_value(walks);
            self.stats().eh_states.add_value(states);
        }
        let mut pruned = false;
        for b in 0..n as usize {
            if !self.state_.blocks_[b].reachable || self.state_.eh_.blocks_[b].reachable {
                continue;
            }
            self.state_.blocks_[b].reachable = false;
            pruned = true;
            let mut i = body.blocks[self.state_.blocks_[b].id as usize].first;
            while i != kNoId {
                self.state_.marks_[i as usize] &= !IM_REACHABLE;
                i = body.instructions[i as usize].next;
            }
        }
        if pruned {
            crate::compat::cpp_try!(self.reachable_preds());
        }
        if !self.output().eh.tables.landings.is_empty() {
            self.out().eh.slot = crate::compat::cpp_try!(
                self.frame_alloc(if self.state_.eh_.eh_raw_ { 24 } else { 16 }, 8)
            );
        }
        Ok(())
    }
    pub fn eh_entry_selector(&self, b: u32) -> i64 {
        exception_entry_selector(
            self.body(),
            self.state_.blocks_[b as usize].id,
            self.state_.blocks_[b as usize].handler,
        )
    }
    pub fn eh_entry_edge(&self, b: u32) -> bool {
        self.state_.eh_model_ == EhModel::Host && self.eh_entry_selector(b) != 0
    }
    pub fn eh_selects(&self, b: u32, index: u32) -> bool {
        self.state_.eh_.eh_selects(b, index)
    }
}
