//! The crate expanded and resolved, configured as its request says.

use super::{Compiled, Host, Request, Source, Stopped, report};
use crate::configuration::{Config, SourceGate};
use crate::diagnostics;
use crate::expand::Expanded;
use crate::metadata::profiles::{BOOTSTRAP_PROFILE, SourceRole};

/// The target's configuration with the request's options and edition.
pub(super) fn configuration(request: &Request) -> Config {
    let mut config = Config::of(request.platform, &request.cfg);
    config.edition = request.edition;
    config
}

/// Expands the crate of `source` against its graph, reporting a source
/// error. `listed`: only the expanded crate is wanted. The crate lives as
/// long as the process: typing's importing contexts hold it beside the
/// typed crate ([`crate::types::Typed::with_host`]).
pub(super) fn expand_crate(
    source: Source,
    request: &Request,
    host: &mut dyn Host,
    listed: bool,
) -> Compiled<&'static Expanded> {
    let role = &request.source;
    // A source client's provider is one of its graph's source cores.
    if let SourceRole::Client {
        name,
        disambiguator,
        ..
    } = role
        && let Err(message) = source.graph.source_provider(name, disambiguator)
    {
        diagnostics::error(format_args!("file 0: 0: {message}"));
        return Err(Stopped::Error);
    }
    let mut config = configuration(request);
    config.lists_definitions = listed;
    config.cap_lints = request.cap_lints;
    config.source_core = role.provides();
    config.source_gate = match role {
        SourceRole::Core { profile } if profile.as_deref() != Some(BOOTSTRAP_PROFILE) => {
            SourceGate::Provider
        }
        SourceRole::Client { name, .. } => SourceGate::Client {
            core: name == "core",
            std: source.graph.externs.iter().any(|e| e.0 == "std"),
        },
        _ => SourceGate::Ordinary,
    };
    if request.unwind {
        config.set_unwind();
    }
    let procedural = &request.procedural;
    if procedural.crate_name.is_some() || !procedural.externs.is_empty() {
        config.procedural = Some(std::rc::Rc::new(procedural.clone()));
    }
    config.session = request.session.clone();
    // Doc comments are observable in a listing, by macros and by lints.
    config.skip_docs = request.cap_lints && !listed && config.procedural.is_none();
    let expanded = crate::expand::expand_crate(
        source.root,
        source.file_name,
        host,
        &config,
        request.crate_name.clone(),
        source.graph,
        &request.guests,
    );
    let mut expanded = expanded.map_err(|error| report::expansion(&error))?;
    for (path, reads) in &expanded.state.guest_reads {
        super::written(host.write(path, reads.rules([path.clone()]).as_bytes()))?;
    }
    // rustc's allocator checks of the graph follow name resolution.
    if let Err((at, message)) = crate::expand::check_allocators(&expanded.state) {
        return Err(match at {
            Some((unit, offset)) => report::located(&expanded, (unit, offset, message)),
            None => {
                diagnostics::error(format_args!("input: {message}"));
                Stopped::Error
            }
        });
    }
    let k = &mut expanded.krate;
    k.source_layout = !matches!(role, SourceRole::None);
    k.source_library = matches!(role, SourceRole::Client { library: true, .. });
    let hosted = |profile: Option<&str>| profile.is_some_and(crate::metadata::is_hosted);
    k.hosted = !k.guests.is_empty()
        || hosted(role.profile())
        || (k.imported.graph.crates.iter()).any(|a| hosted(a.source.as_deref()));
    if !listed {
        expanded.release_post_expand(request.wants.metadata);
    }
    Ok(Box::leak(Box::new(expanded)))
}
