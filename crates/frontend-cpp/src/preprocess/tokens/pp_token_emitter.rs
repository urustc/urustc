//! Translation of dev/src/preprocess/tokens/pp_token_emitter.h.
//! Spelling and newline callbacks follow the physical source-location callback.
//! Errors propagate after all preceding events, without emitting an EOF.

pub use super::pp_token_emitter_cpp::EmitPPTokens_options;

// Rust has no default arguments; the two-argument entry supplies the frozen default.
pub fn EmitPPTokens(
    source: &super::source_buffer_h::SourceBuffer,
    output: &mut dyn super::IPPTokenStream_h::IPPTokenStream,
) -> Result<(), super::source_buffer_h::SourceFailure> {
    EmitPPTokens_options(
        source,
        output,
        &super::pp_lexer_h::PPLexerOptions::default(),
    )
}
