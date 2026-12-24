use crate::compat::byte_string::{ByteString, StringError};
use crate::*;

pub fn copy_optimizer(
    source: &optimizer_h::OptimizerOptions,
) -> Result<optimizer_h::OptimizerOptions, StringError> {
    Ok(optimizer_h::OptimizerOptions {
        optional_inlining: source.optional_inlining,
        merge_functions: source.merge_functions,
        vectorize: source.vectorize,
        split_integer_reductions: source.split_integer_reductions,
        level: source.level,
        minimize_size: source.minimize_size,
        limits: source.limits,
        prune_private_c_data: source.prune_private_c_data,
        verify_passes: source.verify_passes,
        verify_dump: ByteString::from_bytes(source.verify_dump.as_bytes())?,
        inline_thunk_targets: source.inline_thunk_targets,
        has_gnu_sincos: source.has_gnu_sincos,
        threads: source.threads,
    })
}
