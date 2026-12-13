//! Translation of dev/src/native/runtime/runtime.h.
//! The handler stack and process runtime use the frozen course EH ABI.
//! Runtime state is BSS-backed in the emitted image; emitters never execute it
//! in the compiler process. Definitions stay in the separate implementation files.
pub use crate::cpu_query_cpp::{emit_cpu_query, emit_xstate_query};
pub use crate::runtime_cpp::{
    builtin_known, declare_runtime, emit_builtin_routine, emit_dispatcher, emit_exit,
    emit_jump_thunk, emit_runtime, emit_tls_wrapper, kEhCatchSymbol, kEhDispatchSymbol,
    kEhPayloadSymbol, kEhSelectorSymbol, kEhTopSymbol, kEhUncaughtSymbol, kFloatConversionSymbols,
    kWideDivisionSymbols,
};
pub use crate::tlv_cpp::emit_tlv_lookup;
