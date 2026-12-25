//! The spelling image of a macro transcription: its text appended to the
//! invocation's unit, its tokens, where each comes from ([`OriginRec`])
//! and the opaque fragments it substitutes.

use super::*;

/// Where a transcribed `meta` fragment is placed: the invocation `node`
/// of `ast` and the unit's opaque refs.
struct MetaSite<'a> {
    ast: &'a crate::syntax::Ast,
    node: NodeId,
    opaques: &'a [OpaqueRef],
    engine: &'a Engine,
    meta_base: u32,
}

/// Extends `prev` over `cur`, the record after it, when an offset maps to
/// the same source either way: both of one unit and context and either one
/// source span's or its continuation, offset by offset.
#[inline]
fn join(prev: &mut OriginRec, cur: OriginRec) -> bool {
    if prev.file != cur.file || prev.context != cur.context {
        return false;
    }
    if cur.lo == prev.hi + 1
        && cur.src_lo == prev.src_hi + 1
        && (prev.hi - prev.lo) == (prev.src_hi - prev.src_lo)
        && (cur.hi - cur.lo) == (cur.src_hi - cur.src_lo)
    {
        prev.hi = cur.hi;
        prev.src_hi = cur.src_hi;
        return true;
    }
    if prev.src_lo == cur.src_lo && prev.src_hi == cur.src_hi && prev.hi + 1 >= cur.lo {
        prev.hi = cur.hi;
        return true;
    }
    false
}

/// The origin records of a unit an expansion adds to.
struct Origins<'a> {
    records: &'a mut Vec<OriginRec>,
    /// Whether adjoining records join; a listed crate shows each token's.
    join: bool,
}

impl Origins<'_> {
    #[inline]
    fn push(&mut self, cur: OriginRec) {
        if self.join
            && let Some(prev) = self.records.last_mut()
            && join(prev, cur)
        {
            return;
        }
        self.records.push(cur);
    }
}

/// Joins the adjoining records of a unit no expansion adds to any more.
pub(super) fn join_origins(records: &mut Vec<OriginRec>) {
    records.dedup_by(|cur, prev| join(prev, *cur));
    records.shrink_to_fit();
}

/// The origin records of an image spelling `a..b` of [`Macros::images`]
/// copied to image offset `lo` of unit `file`: one per copied token.
fn image_origins(
    parts: &[(u32, Span)],
    (a, b): (u32, u32),
    lo: u32,
    file: u32,
    origins: &mut Origins<'_>,
) {
    let from = parts.partition_point(|part| part.0 < a);
    for &(at, span) in parts[from..].iter().take_while(|part| part.0 < b) {
        let lo = lo + at - a;
        origins.push(OriginRec {
            lo,
            hi: lo + span.hi - span.lo,
            file,
            src_lo: span.lo,
            src_hi: span.hi,
            context: INHERIT,
        });
    }
}

/// Copies the refs of the opaque fragments nested in the unit text
/// `a..b` (`opaques` are the unit's, by offset) for its copy at image
/// offset `lo`. A substituted fragment's spelling is copied verbatim, and
/// the tokens it spells are read again: a `meta` fragment's in an
/// attribute (`#[cfg(all($m, ..))]`), a macro call's input inside a `ty`
/// or `expr` fragment (libc's `c_enum!(@ty $repr)`). The ref at `a` is
/// the fragment's own.
pub(super) fn nested_refs(
    opaques: &[OpaqueRef],
    (a, b): (u32, u32),
    lo: u32,
    refs: &mut Vec<OpaqueRef>,
) {
    let from = opaques.partition_point(|r| r.lo <= a);
    let to = opaques.partition_point(|r| r.lo < b).max(from);
    refs.extend(opaques[from..to].iter().map(|inner| OpaqueRef {
        lo: inner.lo - a + lo,
        ..*inner
    }));
}

/// The root of transcribed fragment `found`; a `meta` one's tokens join
/// `meta_new`.
fn fragment_root(
    site: MetaSite<'_>,
    found: &macros::Capture,
    meta_new: &mut Vec<(Span, TokenKind)>,
) -> OpaqueRoot {
    let root = match found.root {
        FragmentRoot::Node(root) => OpaqueRoot::Nodes {
            first: root.index() + 1 - found.nodes,
            last: root.index(),
        },
        FragmentRoot::Vis(vis) => match vis.get() {
            Some(Some(path)) => OpaqueRoot::Vis {
                vis,
                first: path.index() + 1 - found.nodes,
                last: path.index(),
            },
            _ => OpaqueRoot::Vis {
                vis,
                first: 0,
                last: 0,
            },
        },
        FragmentRoot::None => OpaqueRoot::None,
    };
    match found.frag {
        macros::Frag::Meta => meta_root(site, found, meta_new),
        _ => root,
    }
}

/// The root of a transcribed `meta` fragment. Its tokens stay in the
/// invocation input, listed in `meta_new`; a forwarded one keeps the
/// tokens it names.
fn meta_root(
    site: MetaSite<'_>,
    found: &macros::Capture,
    meta_new: &mut Vec<(Span, TokenKind)>,
) -> OpaqueRoot {
    if let (Spelling::Source(a, b), true) = (found.spelling, found.forwarded) {
        let at = site.opaques.partition_point(|r| r.lo < a);
        if let Some(r) = site
            .opaques
            .get(at)
            .filter(|r| r.lo == a && b > a && matches!(r.root, OpaqueRoot::Meta { .. }))
        {
            return r.root;
        }
    }
    let Kind::Macro { capture, .. } = site.ast.node(site.node).kind else {
        unreachable!("an invocation is a macro node");
    };
    let nodes = site.ast.capture(capture).forest.nodes();
    // Its tokens, relative to its spelling: a source slice, or an image
    // of tokens joined by spaces.
    let toks_lo = site.meta_base + meta_new.len() as u32;
    let tokens = site.engine.input_tokens(found.start, found.end);
    let mut at = 0;
    for tok in tokens.unwrap_or_default() {
        let span = match found.spelling {
            Spelling::Source(a, _) => Span {
                lo: tok.span.lo - a,
                hi: tok.span.hi - a,
            },
            Spelling::Image(..) => {
                let span = Span {
                    lo: at,
                    hi: at + tok.span.hi - tok.span.lo,
                };
                at = span.hi + 1;
                span
            }
        };
        meta_new.push((span, tok.kind.expect("a listed token")));
    }
    let (a, b) = match found.spelling {
        Spelling::Source(a, b) => (a, b),
        Spelling::Image(..) => (0, 0),
    };
    OpaqueRoot::Meta {
        input: capture.0,
        first: nodes.partition_point(|n| n.span.lo < a) as u32,
        end: nodes.partition_point(|n| n.span.lo < b) as u32,
        toks: (toks_lo, site.meta_base + meta_new.len() as u32),
    }
}

/// Translates an existing parsed `meta` fragment forest from `def_ast` into
/// `ast` shifted to `lo`, or rebuilds from `meta_toks` for an image capture
/// without existing nodes. Returns `OpaqueRoot::None` for an absent/empty
/// fragment and propagates a real `TreeError` instead of fabricating capture 0.
fn translate_meta_root(
    def_ast: &crate::syntax::Ast,
    ast: &mut crate::syntax::Ast,
    src: &str,
    lo: u32,
    (orig_input, first, end, toks): (u32, u32, u32, (u32, u32)),
    meta_toks: &[(Span, TokenKind)],
) -> Result<OpaqueRoot, crate::tree::TreeError> {
    let slice = &meta_toks[toks.0 as usize..toks.1 as usize];
    if slice.is_empty() {
        return Ok(OpaqueRoot::None);
    }
    let end_offset = lo + slice.last().map_or(0, |&(s, _)| s.hi);
    // Fast path: reuse the already-parsed token-tree structure from `def_ast`
    // by translating each node's span and rebasing its `after` index.
    if first < end {
        let src_forest = &def_ast.capture(crate::syntax::CaptureId(orig_input)).forest;
        if let Some(src_nodes) = src_forest.nodes().get(first as usize..end as usize)
            && let Some(first_node) = src_nodes.first()
            && let Some(base_lo) = first_node.span.lo.checked_sub(slice[0].0.lo)
        {
            let text_len = src.len() as u32;
            let mut builder = crate::tree::TreeBuilder::with_capacity(src_nodes.len());
            let mut valid = true;
            for node in src_nodes {
                let Some(rel_lo) = node.span.lo.checked_sub(base_lo) else {
                    valid = false;
                    break;
                };
                let Some(rel_hi) = node.span.hi.checked_sub(base_lo) else {
                    valid = false;
                    break;
                };
                let Some(new_lo) = lo.checked_add(rel_lo) else {
                    valid = false;
                    break;
                };
                let Some(new_hi) = lo.checked_add(rel_hi) else {
                    valid = false;
                    break;
                };
                if new_hi > text_len || node.after < first || node.after > end {
                    valid = false;
                    break;
                }
                builder.push_node(crate::tree::Node {
                    span: Span {
                        lo: new_lo,
                        hi: new_hi,
                    },
                    after: node.after - first,
                    kind: node.kind,
                });
            }
            if valid {
                let forest = builder.finish(end_offset)?;
                let count = forest.nodes().len() as u32;
                let id = ast.push_capture(crate::syntax::Capture {
                    span: Span { lo, hi: end_offset },
                    forest,
                });
                return Ok(OpaqueRoot::Meta {
                    input: id.0,
                    first: 0,
                    end: count,
                    toks,
                });
            }
        }
    }
    // Image-spelled `meta` capture (`first == end`): construct from `meta_toks`
    // and propagate any tree error.
    let mut builder = crate::tree::TreeBuilder::with_capacity(slice.len());
    for &(span, kind) in slice {
        let token = crate::lexer::Token {
            span: Span {
                lo: lo + span.lo,
                hi: lo + span.hi,
            },
            kind,
        };
        builder.push(src, token)?;
    }
    let forest = builder.finish(end_offset)?;
    let count = forest.nodes().len() as u32;
    let id = ast.push_capture(crate::syntax::Capture {
        span: Span { lo, hi: end_offset },
        forest,
    });
    Ok(OpaqueRoot::Meta {
        input: id.0,
        first: 0,
        end: count,
        toks,
    })
}

/// Copies the opaque ref at `span.lo` (and any nested refs inside `span`)
/// from `src_opaques` to `refs` shifted to image offset `lo`, recording any
/// cross-unit entries in `cross_metas` for local `Meta` capture fixup.
fn copy_opaque_token(
    src_opaques: &[OpaqueRef],
    span: Span,
    lo: u32,
    from_def: bool,
    refs: &mut Vec<OpaqueRef>,
    cross_metas: &mut Vec<usize>,
) {
    let at = src_opaques.partition_point(|r| r.lo < span.lo);
    if let Some(found) = src_opaques.get(at).filter(|r| r.lo == span.lo) {
        let start = refs.len();
        refs.push(OpaqueRef { lo, ..*found });
        nested_refs(src_opaques, (span.lo, span.hi), lo, refs);
        if from_def {
            cross_metas.extend(start..refs.len());
        }
    }
}

/// Translates local `Meta` captures for any `OpaqueRef` entries copied from
/// another unit's macro definition (`def_file != file`).
fn fixup_cross_metas(
    files: &mut [crate::names::SourceFile],
    file: u32,
    def_file: u32,
    meta_toks: &[(Span, TokenKind)],
    refs: &mut [OpaqueRef],
    cross_metas: &[usize],
) -> Result<(), crate::tree::TreeError> {
    let (source, def_ast) = if file < def_file {
        let (a, b) = files.split_at_mut(def_file as usize);
        (&mut a[file as usize], &b[0].ast)
    } else {
        let (a, b) = files.split_at_mut(file as usize);
        (&mut b[0], &a[def_file as usize].ast)
    };
    for &idx in cross_metas {
        if let OpaqueRoot::Meta {
            input,
            first,
            end,
            toks,
        } = refs[idx].root
        {
            refs[idx].root = translate_meta_root(
                def_ast,
                &mut source.ast,
                &source.text,
                refs[idx].lo,
                (input, first, end, toks),
                meta_toks,
            )?;
        }
    }
    Ok(())
}

/// Clears edition-dependent keywords on transcribed tokens whose origin
/// edition treats them as identifiers.
fn unreserve_edition_keywords(
    k: &Crate,
    state: &State,
    file: u32,
    def_file: u32,
    toks: &mut [Tok],
    candidates: &[(usize, macros::Origin, u32)],
) {
    for &(tok_idx, spelled, orig_lo) in candidates {
        let unit = match spelled {
            macros::Origin::Definition => def_file,
            macros::Origin::Invocation => file,
        };
        let edition = state.edition_at(k, unit, orig_lo);
        if toks[tok_idx].kw.is_some_and(|kw| !kw.reserved_in(edition)) {
            toks[tok_idx].kw = None;
        }
    }
}

/// Borrows `files[file]` mutably together with `files[def_file].opaques`
/// when a macro is defined in a different unit.
fn split_file_opaques(
    files: &mut [FileInfo],
    file: u32,
    def_file: u32,
) -> (&mut FileInfo, Option<&[OpaqueRef]>) {
    if def_file == file {
        (&mut files[file as usize], None)
    } else if file < def_file {
        let (a, b) = files.split_at_mut(def_file as usize);
        (&mut a[file as usize], Some(b[0].opaques.as_slice()))
    } else {
        let (a, b) = files.split_at_mut(file as usize);
        (&mut b[0], Some(a[def_file as usize].opaques.as_slice()))
    }
}

/// Appends the spelling, token, opaque reference and origins of one
/// `Piece::Opaque` capture.
#[allow(clippy::too_many_arguments)]
fn emit_opaque_piece(
    site: MetaSite<'_>,
    text: &str,
    file: u32,
    (id, lo, base): (u32, u32, u32),
    image: &mut String,
    toks: &mut Vec<Tok>,
    refs: &mut Vec<OpaqueRef>,
    meta_new: &mut Vec<(Span, TokenKind)>,
    origins: &mut Origins<'_>,
) -> (u32, macros::Capture) {
    let macros = &site.engine.macros;
    let found = macros.captures[id as usize];
    let (src_lo, src_hi) = match found.spelling {
        Spelling::Source(a, b) => {
            image.push_str(&text[a as usize..b as usize]);
            (a, b)
        }
        Spelling::Image(a, b) => {
            image.push_str(&macros.images[a as usize..b as usize]);
            (a, b)
        }
    };
    let hi = base + image.len() as u32;
    image.push(' ');
    toks.push(Tok {
        span: Span { lo, hi },
        kind: Some(TokenKind::Opaque),
        kw: None,
    });
    let opaques = site.opaques;
    let root = fragment_root(site, &found, meta_new);
    refs.push(OpaqueRef {
        lo,
        fragment: found.frag.grammar().expect("an opaque fragment parses"),
        root,
        spelling_lo: found.base,
        capture: id,
    });
    match found.spelling {
        Spelling::Source(a, b) => {
            nested_refs(opaques, (a, b), lo, refs);
            origins.push(OriginRec {
                lo,
                hi,
                file,
                src_lo,
                src_hi,
                context: INHERIT,
            });
        }
        // An image of the capture's tokens: each token's own source, so
        // spans inside it resolve.
        Spelling::Image(a, b) => image_origins(&macros.image_spans, (a, b), lo, file, origins),
    }
    (hi, found)
}

/// The documentation comment of `text` with body `body`: its span and its
/// token.
fn comment(text: &str, inner: bool, body: Span) -> (Span, TokenKind) {
    let block = text.as_bytes()[body.lo as usize - 2] == b'*';
    let span = Span {
        lo: body.lo - 3,
        hi: body.hi + if block { 2 } else { 0 },
    };
    let kind = match (inner, block) {
        (false, false) => TokenKind::OuterLineDoc,
        (true, false) => TokenKind::InnerLineDoc,
        (false, true) => TokenKind::OuterBlockDoc,
        (true, true) => TokenKind::InnerBlockDoc,
    };
    (span, kind)
}

/// The [`Forward`]s of the transcription `recorder` noted, by the `$x`s
/// of unit `def_file` with `context` from invocation unit `file`; a
/// `$t` of another crate moves no span.
fn forwards(
    (k, state): (&Crate, &State),
    recorder: procedural::fragments::Recorder<'_>,
    table: &mut FxMap<[u32; 4], [u32; 4]>,
    (file, def_file, context, krate_now): (u32, u32, u32, u32),
) -> Vec<Forward> {
    if recorder.is_empty() {
        return Vec::new();
    }
    let unit = physical(&state.files, def_file, 0).0;
    let imported = state.imported_unit(unit).is_some() || k.crate_of_file(unit) != krate_now;
    let files = (&k.files[..], &state.files[..]);
    recorder.finish(files, table, (file, def_file, context, imported))
}

impl Session<'_> {
    /// Appends the transcription's spelling image to the unit and lists
    /// its tokens. Definition tokens are spelled from unit `def_file`.
    pub(super) fn build_image(
        &mut self,
        p: &Pending,
        context: u32,
        def_file: u32,
        expansion: macros::Expansion,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let mut toks = std::mem::take(&mut self.toks);
        let mut image = std::mem::take(&mut self.image);
        let mut refs = std::mem::take(&mut self.opaque_refs);
        let mut meta_new = std::mem::take(&mut self.build_meta_new);
        let mut table = std::mem::take(&mut self.metavar_spans);
        let krate_now = self.krate_now;
        toks.clear();
        image.clear();
        refs.clear();
        meta_new.clear();
        let (k, state) = self.parts();
        let text = &k.files[file as usize].text;
        let def_text = &k.files[def_file as usize].text;
        let base = text.len() as u32 + 1;
        let macros = &state.engine.macros;
        let meta_base = macros.meta_toks.len() as u32;
        let first_piece = expansion.pieces.0;
        let pieces = &macros.pieces[expansion.pieces.0 as usize..expansion.pieces.1 as usize];
        // The metavariable spans a procedural macro may see.
        let on = state.procedural;
        let mut recorder = procedural::fragments::Recorder::new(on, &macros.tt_sites, first_piece);
        let sites = &macros.opaque_sites;
        let mut site_idx = if sites.last().is_none_or(|s| s.0 < first_piece) {
            sites.len()
        } else {
            sites.partition_point(|s| s.0 < first_piece)
        };
        let (info, def_opaques) = split_file_opaques(&mut state.files, file, def_file);
        let opaques = &info.opaques;
        let mut cross_metas: Vec<usize> = Vec::new();
        let mut edition_kws: Vec<(usize, macros::Origin, u32)> = Vec::new();
        let mut noted_dollar = false;
        let origins = &mut Origins {
            records: &mut info.origins,
            join: !state.config.lists_definitions,
        };
        let metavars = &mut info.metavars;
        toks.reserve(pieces.len());
        origins.records.reserve(pieces.len());
        // The record of a token the definition spells at `from`.
        let defined = |at: Span, from: Span| OriginRec {
            lo: at.lo,
            hi: at.hi,
            file: def_file,
            src_lo: from.lo,
            src_hi: from.hi,
            context,
        };
        for (index, piece) in pieces.iter().enumerate() {
            let lo = base + image.len() as u32;
            match *piece {
                Piece::Token {
                    origin: spelled,
                    kind,
                    span,
                } => {
                    let from = match spelled {
                        macros::Origin::Definition => def_text,
                        macros::Origin::Invocation => text,
                    };
                    let slice = &from[span.range()];
                    image.push_str(slice);
                    let hi = base + image.len() as u32;
                    let at = first_piece + index as u32;
                    if on {
                        recorder.token(&macros.pieces, at, (Span { lo, hi }, span), kind);
                    }
                    if matches!(
                        kind,
                        TokenKind::Lifetime | TokenKind::Ident | TokenKind::RawIdent
                    ) && let Some(var) = MetaVar::next_at(
                        sites,
                        &mut site_idx,
                        at,
                        (lo, hi),
                        (def_file, context),
                        false,
                    ) {
                        if on {
                            recorder.var(span, var.site);
                        }
                        metavars.push(var);
                    }
                    image.push(' ');
                    let tok = classify_bytes(slice.as_bytes(), Span { lo, hi }, kind);
                    if tok
                        .kw
                        .is_some_and(|kw| !kw.reserved_in(crate::edition::Edition::E2015))
                    {
                        edition_kws.push((toks.len(), spelled, span.lo));
                    }
                    toks.push(tok);
                    if kind == TokenKind::Opaque {
                        let from_def = spelled == macros::Origin::Definition && def_file != file;
                        let src_opaques = if from_def {
                            def_opaques.unwrap_or(opaques.as_slice())
                        } else {
                            opaques.as_slice()
                        };
                        copy_opaque_token(
                            src_opaques,
                            span,
                            lo,
                            from_def,
                            &mut refs,
                            &mut cross_metas,
                        );
                    }
                    let mut origin = defined(Span { lo, hi }, span);
                    if spelled == macros::Origin::Invocation {
                        (origin.file, origin.context) = (file, INHERIT);
                    }
                    origins.push(origin);
                }
                Piece::Opaque(capture) => {
                    let id = expansion.captures.0 + capture;
                    let site = MetaSite {
                        ast: &k.files[file as usize].ast,
                        node: p.node,
                        opaques,
                        engine: &state.engine,
                        meta_base,
                    };
                    let (hi, found) = emit_opaque_piece(
                        site,
                        text,
                        file,
                        (id, lo, base),
                        &mut image,
                        &mut toks,
                        &mut refs,
                        &mut meta_new,
                        origins,
                    );
                    let at = first_piece + index as u32;
                    if let Some(var) = MetaVar::next_at(
                        sites,
                        &mut site_idx,
                        at,
                        (lo, hi),
                        (def_file, context),
                        true,
                    ) {
                        if on && let Spelling::Source(a, b) = found.spelling {
                            recorder.var(Span { lo: a, hi: b }, var.site);
                        }
                        metavars.push(var);
                    }
                }
                Piece::Crate(span) => {
                    noted_dollar = true;
                    image.push_str("$crate");
                    let hi = base + image.len() as u32;
                    image.push(' ');
                    toks.push(Tok {
                        span: Span { lo, hi },
                        kind: Some(TokenKind::Ident),
                        kw: Some(crate::lexer::Keyword::DollarCrate),
                    });
                    origins.push(defined(Span { lo, hi }, span));
                }
                Piece::Generated { kind, token } => {
                    let crate::macros::GenToken {
                        image: (a, b),
                        span,
                        invocation,
                    } = macros.generated[token as usize];
                    // A metavariable expression's token, which the
                    // definition's context names; a `format_args!`
                    // capture keeps its literal's site and context.
                    let slice = &macros.images[a as usize..b as usize];
                    image.push_str(slice);
                    let hi = base + image.len() as u32;
                    image.push(' ');
                    toks.push(classify_bytes(slice.as_bytes(), Span { lo, hi }, kind));
                    let mut origin = defined(Span { lo, hi }, span);
                    if invocation {
                        (origin.file, origin.context) = (file, INHERIT);
                    }
                    origins.push(origin);
                }
                Piece::Doc { inner, body } => {
                    // The template's comment token, as rustc transcribes
                    // it; a line comment ends its line.
                    let (span, kind) = comment(def_text, inner, body);
                    image.push_str(&def_text[span.range()]);
                    let hi = base + image.len() as u32;
                    image.push(match kind {
                        TokenKind::OuterLineDoc | TokenKind::InnerLineDoc => '\n',
                        _ => ' ',
                    });
                    toks.push(Tok {
                        span: Span { lo, hi },
                        kind: Some(kind),
                        kw: None,
                    });
                    origins.push(defined(Span { lo, hi }, span));
                }
            }
        }
        let found = if recorder.is_empty() {
            Vec::new()
        } else {
            forwards(
                (k, state),
                recorder,
                &mut table,
                (file, def_file, context, krate_now),
            )
        };
        let cross_err = commit_image(
            (k, state),
            (file, def_file),
            (&image, noted_dollar),
            (&cross_metas, &edition_kws),
            (&found, &mut toks, &mut refs, &meta_new),
        );
        self.metavar_spans = table;
        self.toks = toks;
        self.image = image;
        self.opaque_refs = refs;
        self.build_meta_new = meta_new;
        if let Some(error) = cross_err {
            return Err(self.name_error(NameError::new(file, error.offset, error.kind.message())));
        }
        Ok(())
    }
}

/// Appends the spelled image to unit `file` and commits its cross-unit meta
/// captures, edition keyword unreservations, metavariable forwards, opaque
/// references and new meta tokens.
#[allow(clippy::type_complexity)]
fn commit_image(
    (k, state): (&mut Crate, &mut State),
    (file, def_file): (u32, u32),
    (image, noted_dollar): (&str, bool),
    (cross_metas, edition_kws): (&[usize], &[(usize, macros::Origin, u32)]),
    (found, toks, refs, meta_new): (
        &[Forward],
        &mut [Tok],
        &mut [OpaqueRef],
        &[(Span, TokenKind)],
    ),
) -> Option<crate::tree::TreeError> {
    let text = &mut k.files[file as usize].text;
    text.push('\n');
    text.push_str(image);
    if noted_dollar && let Some(c) = state.imported_unit(def_file) {
        k.imported.note_crate(c);
    }
    if !cross_metas.is_empty()
        && let Err(error) = fixup_cross_metas(
            &mut k.files,
            file,
            def_file,
            &state.engine.macros.meta_toks,
            refs,
            cross_metas,
        )
    {
        return Some(error);
    }
    if !edition_kws.is_empty() {
        unreserve_edition_keywords(k, state, file, def_file, toks, edition_kws);
    }
    if !found.is_empty() {
        state.files[file as usize].forwards.extend_from_slice(found);
    }
    if !refs.is_empty() {
        state.files[file as usize].opaques.extend_from_slice(refs);
    }
    if !meta_new.is_empty() {
        state.engine.macros.meta_toks.extend_from_slice(meta_new);
    }
    None
}
