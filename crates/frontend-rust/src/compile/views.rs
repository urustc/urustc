//! The views that type nothing: the source's, the crate's names and the
//! expanded crate.

use super::expansion::{configuration, expand_crate};
use super::{Compiled, Host, Request, Source, Stopped, View};
use crate::records::EmitError;
use crate::{ast_text, diagnostics, literals, macros, names, tokens, trees};
use std::io::Write;

/// Writes a view of the root source alone, or of the names of its crate.
pub(super) fn source(
    source: Source,
    request: &Request,
    host: &mut dyn Host,
    mut out: &mut dyn Write,
) -> Compiled<()> {
    let config = configuration(request);
    let text = source.root.text;
    let emitted = match request.view {
        View::Tokens => tokens::emit_tokens(&text, &mut out),
        View::Literals => literals::emit_literals(&text, &mut out),
        View::TokenTrees => trees::emit_token_trees(&text, &config, &mut out),
        View::Ast => ast_text::emit_ast(&text, &mut out),
        View::CrateAst => ast_text::emit_crate_ast(&text, &config, &mut out),
        View::Expanded => macros::emit_expanded(text, &config, &mut out),
        _ => {
            let root = names::RootSource {
                text,
                ..source.root
            };
            return crate_names(root, &config, host, out);
        }
    };
    let valid = match emitted {
        Ok(()) => true,
        Err(EmitError::Source {
            offset,
            message,
            written,
        }) => {
            diagnostics::error_at(offset, message);
            written?;
            false
        }
        Err(EmitError::Write(error)) => return Err(error.into()),
    };
    out.flush()?;
    valid.then_some(()).ok_or(Stopped::Error)
}

/// Loads and resolves the crate at `root` and writes its name records.
/// Module files are found relative to the root's requested path.
fn crate_names(
    root: names::RootSource,
    config: &crate::configuration::Config,
    host: &mut dyn Host,
    out: &mut dyn Write,
) -> Compiled<()> {
    let krate = names::resolve_crate(root, host, config).map_err(|error| {
        diagnostics::error(format_args!(
            "file {}: {}: {}",
            error.file, error.offset, error.message
        ));
        Stopped::Error
    })?;
    let mut out = std::io::BufWriter::with_capacity(1 << 16, out);
    names::write_records(&krate, &mut out)?;
    Ok(out.flush()?)
}

/// Expands and resolves the crate and writes its records, or a macro
/// crate's interface and harness in place of them.
pub(super) fn expanded_crate(
    source: Source,
    request: &Request,
    host: &mut dyn Host,
    mut out: &mut dyn Write,
) -> Compiled<()> {
    let expanded = expand_crate(source, request, host, true)?;
    let procedural = &request.procedural;
    if procedural.writes_interface() {
        let files = crate::expand::procedural::interface_files(expanded, procedural);
        let files = files.map_err(|error| super::report::expansion(&error))?;
        for (path, text) in files {
            super::written(host.write(&path, text.as_bytes()))?;
        }
        return Ok(());
    }
    crate::expand::text::write_view(expanded, &mut out)?;
    Ok(out.flush()?)
}
