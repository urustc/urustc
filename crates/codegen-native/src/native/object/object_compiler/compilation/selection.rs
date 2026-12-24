//! What happens to one function on both sides of its selection.

use super::*;

/// What selection takes from the options.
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
        Ok(selector)
    }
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
}
