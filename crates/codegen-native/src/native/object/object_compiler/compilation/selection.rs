//! Selecting the functions of one program on several threads.
//!
//! Selection takes nine tenths of a function's code generation and reads
//! only the program and its options, so the functions can be selected side
//! by side. Encoding appends to one image: it stays on the compiling thread
//! and follows the program's order, and the object is the same whatever the
//! number of threads.

use super::*;
use crate::compat::threads::Threads;
use crate::in_order::in_order;

/// What selection takes from the options, from which each thread makes its
/// own selector.
#[derive(Clone, Copy)]
pub(super) struct Selection {
    pub target: Target,
    pub eh_model: EhModel,
    pub position_independent: bool,
    pub optimization_level: i32,
    pub code_options: X86CodeOptions,
}

impl Selection {
    pub fn selector(&self) -> Result<Selector, BadAlloc> {
        let mut selector = crate::compat::cpp_try!(Selector::create());
        let options = &self.code_options;
        let i386 = target_model_h::is_i386(self.target);
        selector.set_target(self.target);
        if i386 {
            selector.set_i386_abi(options.regparm, options.stack_alignment, options.code16gcc);
        }
        selector.set_eh_model(self.eh_model);
        selector.set_position_independent(self.position_independent);
        selector.set_optimization_level(self.optimization_level);
        selector.set_sse2(options.sse2 && !i386);
        selector.set_jump_tables(options.jump_tables && !i386);
        selector.set_kernel_model(options.kernel_model);
        selector.set_tls_descriptors(options.tls_descriptors && !i386);
        Ok(selector)
    }
}

/// The instructions that keep one thread busy much longer than it takes to
/// start, some ten milliseconds.
const THREAD_LOAD: usize = 4096;

/// A function to compile.
struct Pending {
    symbol: u32,
    extra_preserved: u32,
    /// The entry that stands in for its body.
    thunk: Option<(JumpThunk, bool)>,
    /// Its body has assembly. The sites of one statement share its module
    /// in the object, which they know by its owner: one selector must have
    /// seen them all.
    assembly: bool,
}

/// A function's machine code, once `done`.
#[derive(Default)]
struct Selected {
    done: bool,
    mir: Function,
}

impl ObjectCompiler<'_> {
    /// Rewrites a function for its target just before selection. Only this
    /// step of a function's compilation changes the program.
    pub(super) fn legalize(&mut self, program: &mut Program, symbol: u32) -> Result<(), Error> {
        if target_model_h::is_i386(self.image_.target) {
            crate::compat::cpp_try!(legalize_i386_word_pairs(program, symbol));
            crate::compat::cpp_try!(self.check_i386_function(program, symbol));
        }
        if self.library_copies_ {
            crate::compat::cpp_try!(call_library_for_long_copies(
                program,
                symbol,
                kLibraryCopyBytes,
                kLoopCopyBytes,
            ));
        }
        Ok(())
    }

    /// The registers this function preserves beyond its convention's.
    pub(super) fn extra_preserved(&self, p: &Program, symbol: u32) -> u32 {
        if self.image_.target == Target::MacOS
            && self.eh_model_ == EhModel::Host
            && p.symbols[symbol as usize].metadata.tls_for != kNoId
        {
            kCallerSavedGprs & !((1u32 << RAX) | (1u32 << RDI))
        } else {
            0
        }
    }

    /// Emits every remaining function if there are threads and work for
    /// more than one; otherwise leaves them to the caller.
    pub(super) fn emit_side_by_side(&mut self, program: &mut Program) -> Result<(), Error> {
        let threads = self.selection_.code_options.threads;
        // The statistics count and time one selector's work.
        if threads == Threads::ONE || self.stats_.clocks || self.stats_.census {
            return Ok(());
        }
        let load = self
            .remaining(program)
            .map(|(_, body)| body.instructions.len())
            .sum::<usize>();
        let threads = threads.for_load(load, THREAD_LOAD);
        if threads == Threads::ONE {
            return Ok(());
        }
        let symbols: Vec<u32> = self.remaining(program).map(|(symbol, _)| symbol).collect();
        for &symbol in &symbols {
            crate::compat::cpp_try!(self.legalize(program, symbol));
        }
        let p: &Program = program;
        let mut pending = Vec::with_capacity(symbols.len());
        for symbol in symbols {
            let extra_preserved = self.extra_preserved(p, symbol);
            let thunk = if extra_preserved == 0 {
                crate::compat::cpp_try!(self.jump_thunk(p, symbol))
            } else {
                None
            };
            pending.push(Pending {
                symbol,
                extra_preserved,
                thunk,
                assembly: !p.assembly.is_null() && has_assembly(p, symbol),
            });
        }
        let selection = self.selection_;
        let emitted = in_order(
            threads,
            pending.len(),
            || None,
            |own: &mut Option<Selector>, index, selected: &mut Selected| {
                let function = &pending[index];
                selected.done = false;
                if function.thunk.is_some() || function.assembly {
                    return;
                }
                // An error rests on its thread: the compiling one meets it
                // again when the function's turn comes.
                if own.is_none() {
                    *own = selection.selector().ok();
                }
                let Some(selector) = own else {
                    return;
                };
                let (mir, extra) = (&mut selected.mir, function.extra_preserved);
                selected.done = selector.select(p, function.symbol, mir, extra).is_ok();
            },
            |index, selected| self.take_selected(p, &pending[index], selected),
        );
        // The threads read the program up to the last function; the object
        // is written without the bodies.
        for function in &pending {
            let detail = program.symbols[function.symbol as usize].detail as usize;
            program.functions[detail].body.reset(None);
        }
        emitted
    }

    /// Emits a function in its turn, selecting it here if no thread has.
    fn take_selected(
        &mut self,
        p: &Program,
        function: &Pending,
        selected: &mut Selected,
    ) -> Result<(), Error> {
        let symbol = function.symbol;
        if let Some((thunk, shared)) = function.thunk {
            return self.emit_thunk(symbol, thunk, shared);
        }
        std::mem::swap(&mut self.mir_, &mut selected.mir);
        if !selected.done {
            crate::compat::cpp_try!(self.selector_.as_mut().unwrap().select(
                p,
                symbol,
                &mut self.mir_,
                function.extra_preserved,
            ));
        }
        crate::compat::cpp_try!(self.encode(p, symbol));
        crate::compat::cpp_try!(self.record_function(p, symbol));
        std::mem::swap(&mut self.mir_, &mut selected.mir);
        Ok(())
    }

    /// The functions with bodies not yet emitted, in the program's order.
    fn remaining<'p>(
        &self,
        p: &'p Program,
    ) -> impl Iterator<Item = (u32, &'p FunctionBody)> + use<'_, 'p> {
        p.order.iter().filter_map(|&symbol| {
            let record = &p.symbols[symbol as usize];
            if record.kind != SymbolKind::FunctionDefinition
                || self
                    .emitted_
                    .get(symbol as usize)
                    .is_some_and(|&done| done != 0)
            {
                return None;
            }
            let body = p.functions[record.detail as usize].body.get();
            Some((symbol, body.expect("a definition to emit has a body")))
        })
    }
}

fn has_assembly(p: &Program, symbol: u32) -> bool {
    let detail = p.symbols[symbol as usize].detail as usize;
    let body = p.functions[detail].body.get();
    body.is_some_and(|body| body.instructions.iter().any(|inst| inst.op == Opcode::Asm))
}
