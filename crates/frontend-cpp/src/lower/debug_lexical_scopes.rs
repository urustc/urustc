//! Translation of dev/src/lower/debug_lexical_scopes.cpp.
#![forbid(unsafe_code)]
use super::function_lowering_h::{FunctionLowering, LexicalScope};
use super::lowir_debug_info_h::{DebugInfo, DebugLexicalScope};
use super::lowir_instruction_h::kNoId;
use super::lowir_program_h::Symbol;
use crate::compat::{BadAlloc, nullable_owned::NullableOwned, vector};

pub(super) fn append_lexical_scope(
    info: &mut NullableOwned<DebugInfo>,
    symbols: &[Symbol],
    debug_function: u32,
    saved: u32,
) -> Result<Option<u32>, BadAlloc> {
    let Some(info) = info.get_mut() else {
        return Ok(None);
    };
    if debug_function == kNoId {
        return Ok(None);
    }
    let id = info.scopes.len() as u32;
    crate::compat::cpp_try!(vector::push(
        &mut info.scopes,
        DebugLexicalScope {
            owner: symbols[debug_function as usize].name,
            parent: saved,
            next: 0,
        },
    ));
    if debug_function as usize >= info.functions.len() {
        crate::compat::cpp_try!(vector::resize_default(
            &mut info.functions,
            debug_function.wrapping_add(1) as usize,
        ));
    }
    let function = &mut info.functions[debug_function as usize];
    if function.last_scope != 0 {
        info.scopes[function.last_scope as usize].next = id;
    } else {
        function.first_scope = id;
    }
    function.last_scope = id;
    Ok(Some(id))
}

impl<'p, 'a, 'u> LexicalScope<'p, 'a, 'u> {
    #[inline(never)]
    pub fn new(lowering: &FunctionLowering<'p, 'a, 'u>, enter: bool) -> Result<Self, BadAlloc> {
        let saved = lowering.debug_scope_.get();
        let auto_init_parent = lowering.auto_init_current_.get();
        let mut active = false;
        if enter
            && lowering.debug_
            && let Some(id) = crate::compat::cpp_try!(
                lowering
                    .program_
                    .append_lexical_scope(lowering.debug_function_, saved)
            )
        {
            lowering.debug_scope_.set(id);
            let mut location = lowering.builder_.current_location();
            location.scope = id;
            lowering.builder_.set_current_location(location);
            active = true;
        }
        // A failed C++ constructor leaves any appended scope in place and
        // never runs this object's destructor. Delay the Rust Drop owner.
        Ok(Self::from_parts(active, auto_init_parent, saved, *lowering))
    }
}
impl Drop for LexicalScope<'_, '_, '_> {
    fn drop(&mut self) {
        if self.auto_init_parent() != self.lowering().auto_init_current_.get() {
            self.lowering()
                .close_auto_init_scope(self.auto_init_parent());
        }
        if !self.active() {
            return;
        }
        // Restore only scope, preserving current file/line/column and the
        // builder's own location cache invalidation rule.
        self.lowering().debug_scope_.set(self.saved());
        let mut location = self.lowering().builder_.current_location();
        location.scope = self.saved();
        self.lowering().builder_.set_current_location(location);
    }
}
