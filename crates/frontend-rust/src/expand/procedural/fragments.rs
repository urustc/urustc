//! Substituted fragments in a procedural macro's input: which
//! metavariable an image token stands for, and the fragments substituted
//! inside a fragment that a later `macro_rules!` matcher captured again.
//!
//! rustc keeps a fragment's invisible delimiters in the token stream the
//! parser collects for a larger capture, so `⟦1 + 2⟧ * 3` reaches the
//! macro as a group holding a group. A fragment captured again whole is
//! reused (`mbe` parses the invisible group back to the same syntax), so
//! it is delimited once. A token a `tt` capture forwards keeps its span,
//! so a forwarded fragment keeps the delimiters of its first `$x`.
//!
//! Spans follow rustc's metavariable span table (`Recorder`, `span_of`):
//! a span that a substitution already recorded for another `$x` moves to
//! the `$t` of the `tt` substitution that forwards it again, keeping its
//! syntax context (`maybe_use_metavar_location`), and `Span::join` of
//! spans of different contexts reads the table (`Span::to`).
use super::server::{resolve, through};
use crate::expand::{FileInfo, Forward, INHERIT, MetaVar, OriginRec, find_origin, syntax_context};
use crate::lexer::{Span, TokenKind};
use crate::names::{FxMap, SourceFile};

/// A fragment substituted inside a larger one.
#[derive(Clone, Copy, Debug)]
pub(in crate::expand) struct Inner {
    /// Its range in the larger fragment's image copy.
    pub lo: u32,
    pub hi: u32,
    pub var: MetaVar,
    /// For a parsed fragment of the same unit, the image range of the
    /// opaque token it is, which the output copies back.
    pub copy: Option<(u32, u32)>,
}

/// Whether `origin`, a record of unit `file`, copies its source byte for
/// byte (a token or fragment a transcription copied, not a respelled
/// one).
fn copies(units: &[SourceFile], file: u32, origin: &OriginRec) -> bool {
    let text =
        |unit: u32, lo: u32, hi: u32| units[unit as usize].text.get(lo as usize..hi as usize);
    let own = text(file, origin.lo, origin.hi);
    own.is_some() && own == text(origin.file, origin.src_lo, origin.src_hi)
}

/// The metavariable image token (or fragment) `lo..hi` of unit `file`
/// substitutes: its own record, or the record of the token a `tt`
/// capture or a forwarded template copied whole.
pub(super) fn metavar_of(
    units: &[SourceFile],
    infos: &[FileInfo],
    mut file: u32,
    mut lo: u32,
    mut hi: u32,
) -> Option<MetaVar> {
    let mut copied = false;
    loop {
        let info = &infos[file as usize];
        if lo < info.src_len {
            return None;
        }
        let at = info.metavars.partition_point(|m| m.lo < lo);
        if let Some(var) = info.metavars.get(at).filter(|m| m.lo == lo && m.hi == hi) {
            return Some(*var);
        }
        // A procedural macro rebuilt the lifetime's group (rustc's
        // invisible group of a procedural macro, which a `macro_rules!`
        // matcher reads through).
        let at = info.spelled.binary_search_by_key(&lo, |s| s.0);
        if copied && at.is_ok_and(|at| !info.spelled[at].2) {
            return None;
        }
        copied = true;
        let origin = find_origin(info, lo)?;
        if origin.lo != lo || origin.hi != hi || !copies(units, file, origin) {
            return None;
        }
        (file, lo, hi) = (origin.file, origin.src_lo, origin.src_hi);
    }
}

/// The fragments and lifetimes substituted inside the fragment at image
/// `lo..hi` of unit `file`, by start and outermost first. Each earlier
/// image the fragment copies is searched once per copy; a range found at
/// several depths keeps its latest substitution.
pub(in crate::expand) fn inner_fragments(
    units: &[SourceFile],
    infos: &[FileInfo],
    file: u32,
    (lo, hi): (u32, u32),
    out: &mut Vec<Inner>,
) {
    out.clear();
    // Earlier text the fragment copies: its unit, range and offset in the
    // fragment's copy.
    let mut work = vec![(file, lo, hi, lo)];
    while let Some((unit, a, b, at)) = work.pop() {
        let info = &infos[unit as usize];
        if a < info.src_len {
            continue;
        }
        let first = info.metavars.partition_point(|m| m.lo < a);
        for var in info.metavars[first..].iter().take_while(|m| m.lo < b) {
            let (from, to) = (at + var.lo - a, at + var.hi - a);
            if var.hi > b || (from, to) == (lo, hi) {
                continue;
            }
            let text = &units[unit as usize].text;
            if var.fragment {
                let copy = (unit == file).then_some((var.lo, var.hi));
                out.push(Inner {
                    lo: from,
                    hi: to,
                    var: *var,
                    copy,
                });
            } else if text.as_bytes().get(var.lo as usize) == Some(&b'\'') {
                out.push(Inner {
                    lo: from,
                    hi: to,
                    var: *var,
                    copy: None,
                });
            }
        }
        let first = info.origins.partition_point(|o| o.lo < a);
        for origin in info.origins[first..].iter().take_while(|o| o.lo < b) {
            if origin.hi <= b && copies(units, unit, origin) {
                work.push((
                    origin.file,
                    origin.src_lo,
                    origin.src_hi,
                    at + origin.lo - a,
                ));
            }
        }
    }
    // Stable: the first found of equal ranges is the latest substitution.
    out.sort_by_key(|inner| (inner.lo, std::cmp::Reverse(inner.hi)));
    out.dedup_by_key(|inner| (inner.lo, inner.hi));
}

/// The `tt` substitution that made image token (or group, `group`)
/// `lo..hi`, if it moved its span.
fn moved_at(info: &FileInfo, lo: u32, hi: u32, group: bool) -> Option<Forward> {
    let at = info.forwards.partition_point(|f| f.lo < lo);
    (info.forwards[at..].iter())
        .take_while(|f| f.lo == lo)
        .find(|f| f.hi == hi && f.group == group && f.moved)
        .copied()
}

/// The metavariable image token (or fragment, `group`) `lo..hi`
/// substitutes, which gives it its `$x`'s span.
fn substituted(info: &FileInfo, lo: u32, hi: u32, group: bool) -> Option<MetaVar> {
    let at = info.metavars.partition_point(|m| m.lo < lo);
    (info.metavars.get(at))
        .filter(|m| m.lo == lo && m.hi == hi && m.fragment == group)
        .copied()
}

/// One step of a token's span history.
#[derive(Clone, Copy)]
enum Step {
    /// A `tt` substitution moved it to its `$t`.
    Moved(Forward),
    /// A metavariable substitution gave it its `$x`'s span.
    Var(MetaVar),
    /// A procedural macro returned it, as an identifier the span of
    /// rustc's `NtIdent`'s identifier.
    Spelled,
}

/// Which span of a token [`span_of`] gives.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum View {
    /// Of a token that is not an identifier or lifetime, or a group's.
    Token,
    /// An identifier's or lifetime's own: a substituted one's is its
    /// `$x`'s (rustc's `NtIdent` token).
    IdentToken,
    /// An identifier's or lifetime's as a procedural macro sees it: a
    /// substituted one keeps the span of the token its `$x` captured.
    Ident,
}

/// A token's rustc span: the range `lo..hi` of unit `file` its spelling
/// keeps, or a `$x` (`site`) that a substitution or move gave it, and
/// its syntax context.
#[derive(Clone, Copy, Debug)]
pub(super) struct SpanAt {
    pub file: u32,
    pub lo: u32,
    pub hi: u32,
    pub context: u32,
    pub site: bool,
    /// Where the marks below `context` come from.
    pub hygiene: Hygiene,
}

/// What syntax gives a span its hygiene, by unit and offset.
#[derive(Clone, Copy, Debug)]
pub(super) enum Hygiene {
    /// The syntax there has the same.
    Of(u32, u32),
    /// The rules of the context's macro wrote it there.
    Written(u32, u32),
}

impl SpanAt {
    fn at_site(unit: u32, site: Span, context: u32) -> SpanAt {
        let (lo, hi) = (site.lo, site.hi);
        SpanAt {
            file: unit,
            lo,
            hi,
            context,
            site: true,
            hygiene: Hygiene::Written(unit, lo),
        }
    }

    /// The same location with `context`.
    fn with_context(self, context: u32) -> SpanAt {
        SpanAt { context, ..self }
    }

    /// As a metavariable span table key: its physical range and context.
    fn key(self, infos: &[FileInfo]) -> Key {
        let at = resolve(infos, self.file, self.lo, self.hi);
        [at.file, at.lo, at.hi, self.context]
    }
}

/// rustc's span of the token (or group, `group`) at `lo..hi` of unit
/// `file`. It replays the token's history from the earliest copy of it:
/// a `tt` substitution may move a span to its `$t` (rustc's
/// `maybe_use_metavar_location`), an identifier or lifetime
/// substitution gives the token its `$x`'s span while its identifier
/// keeps the captured one, and a procedural macro sees and returns that
/// identifier's. A fragment's group starts at its substitution.
pub(super) fn span_of(
    units: &[SourceFile],
    infos: &[FileInfo],
    (mut file, mut lo, mut hi): (u32, u32, u32),
    group: bool,
    view: View,
) -> SpanAt {
    let mut steps = Vec::new();
    loop {
        let info = &infos[file as usize];
        if lo < info.src_len {
            break;
        }
        if let Some(moved) = moved_at(info, lo, hi, group) {
            steps.push(Step::Moved(moved));
        }
        if let Some(var) = substituted(info, lo, hi, group) {
            steps.push(Step::Var(var));
            if group {
                break;
            }
        }
        let Some(origin) = find_origin(info, lo).filter(|o| o.context == INHERIT) else {
            break;
        };
        let within = origin.lo <= lo && hi <= origin.hi;
        let spelled = info.spelled.binary_search_by_key(&lo, |s| s.0);
        // A returned `NtIdent` the macro did not rebuild stays one.
        match spelled.map(|at| info.spelled[at].2) {
            Ok(false) if within => steps.push(Step::Spelled),
            Ok(true) if within => {}
            _ if within && copies(units, file, origin) => {}
            _ => break,
        }
        (lo, hi) = through(origin, lo, hi);
        file = origin.file;
    }
    let context = syntax_context(infos, file, lo);
    let mut token = SpanAt {
        file,
        lo,
        hi,
        context,
        site: false,
        hygiene: Hygiene::Of(file, lo),
    };
    // The identifier of an `NtIdent` (or `NtLifetime`) token.
    let mut ident = None;
    for step in steps.into_iter().rev() {
        match step {
            Step::Moved(moved) => {
                token = SpanAt {
                    hygiene: token.hygiene,
                    ..SpanAt::at_site(moved.unit, moved.site, token.context)
                }
            }
            Step::Var(var) => {
                ident = ident.or(Some(token));
                token = SpanAt::at_site(var.unit, var.site, var.context);
            }
            Step::Spelled if view != View::Token => token = ident.take().unwrap_or(token),
            Step::Spelled => {}
        }
    }
    match view {
        View::Ident => ident.unwrap_or(token),
        View::Token | View::IdentToken => token,
    }
}

/// A rustc span as a metavariable span table key: a physical range and
/// a syntax context.
type Key = [u32; 4];

/// A metavariable substitution of one transcription, in template order:
/// what rustc's metavariable span table records.
#[derive(Clone, Copy)]
enum Record {
    /// A `tt` substitution: its first image token, the copied ranges of
    /// its first and last token, the first's kind and its `$t`.
    Tt {
        image: Span,
        first: Span,
        last: Span,
        kind: TokenKind,
        site: Span,
    },
    /// An identifier, lifetime or fragment substitution of the range of
    /// the invocation by its `$x`.
    Var { source: Span, site: Span },
}

/// The metavariable span records of one transcription, collected while
/// its image is built when procedural macros may see them.
pub(in crate::expand) struct Recorder<'a> {
    on: bool,
    sites: &'a [(u32, Span, u32)],
    next: usize,
    records: Vec<Record>,
}

impl<'a> Recorder<'a> {
    /// The recorder of the transcription whose pieces start at
    /// `first_piece`, given the `tt` sites; inert unless `on`.
    pub(in crate::expand) fn new(
        on: bool,
        sites: &'a [(u32, Span, u32)],
        first_piece: u32,
    ) -> Self {
        let sites = if on { sites } else { &[] };
        let next = sites.partition_point(|s| s.0 < first_piece);
        Recorder {
            on,
            sites,
            next,
            records: Vec::new(),
        }
    }

    /// Notes piece `at` of `pieces`, copied from `source` to `image` as
    /// a token of kind `kind`, when it starts a `tt` substitution.
    pub(in crate::expand) fn token(
        &mut self,
        pieces: &[crate::macros::Piece],
        at: u32,
        (image, source): (Span, Span),
        kind: TokenKind,
    ) {
        while self.sites.get(self.next).is_some_and(|s| s.0 < at) {
            self.next += 1;
        }
        let Some(&(_, site, last)) = self.sites.get(self.next).filter(|s| s.0 == at) else {
            return;
        };
        let last = match pieces.get(last as usize) {
            Some(&crate::macros::Piece::Token { span, .. }) => span,
            _ => source,
        };
        self.records.push(Record::Tt {
            image,
            first: source,
            last,
            kind,
            site,
        });
    }

    /// Whether it noted nothing.
    pub(in crate::expand) fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Notes the substitution of the invocation's `source` for the `$x`
    /// at `site`.
    pub(in crate::expand) fn var(&mut self, source: Span, site: Span) {
        if self.on {
            self.records.push(Record::Var { source, site });
        }
    }

    /// The [`Forward`]s of the transcription by the `$t`s of unit `unit`
    /// with `context` from invocation unit `file`, recording its spans in
    /// `table`. rustc's `maybe_use_metavar_location` moves a `tt`
    /// substitution's span to its `$t` when the table already holds the
    /// span (a group's open, close or whole span) for another `$x`: a span
    /// substituted or moved before, or one a procedural macro returned.
    /// A `$t` of another crate moves nothing.
    pub(in crate::expand) fn finish(
        self,
        (units, infos): (&[SourceFile], &[FileInfo]),
        table: &mut FxMap<Key, [u32; 4]>,
        (file, unit, context, imported): (u32, u32, u32, bool),
    ) -> Vec<Forward> {
        let mut out = Vec::new();
        for record in self.records {
            let (source, site) = match record {
                Record::Var { source, site } => (source, site),
                Record::Tt { first, site, .. } => (first, site),
            };
            let value = [unit, site.lo, site.hi, context];
            let mut insert = |at: SpanAt| *table.entry(at.key(infos)).or_insert(value) == value;
            let range = (file, source.lo, source.hi);
            let Record::Tt {
                image, last, kind, ..
            } = record
            else {
                insert(span_of(units, infos, range, false, View::Ident));
                continue;
            };
            use crate::lexer::Punct::{OpenBrace, OpenBracket, OpenParen};
            let open = matches!(kind, TokenKind::Punct(OpenParen | OpenBracket | OpenBrace));
            let group = open || kind == TokenKind::Opaque;
            let ident = matches!(
                kind,
                TokenKind::Ident | TokenKind::RawIdent | TokenKind::Lifetime
            );
            let view = if ident { View::IdentToken } else { View::Token };
            let first = span_of(units, infos, range, group, view);
            let close = (open).then(|| {
                let close = span_of(units, infos, (file, last.lo, last.hi), true, View::Token);
                let whole = match first.site {
                    true => first,
                    false => span_of(units, infos, (file, source.lo, last.hi), true, View::Token),
                };
                (close, whole.with_context(first.context))
            });
            let fresh = insert(first)
                && close.is_none_or(|(close, whole)| {
                    let close = if first.site {
                        first.with_context(close.context)
                    } else {
                        close
                    };
                    insert(close) && insert(whole)
                });
            let moved = !fresh && !imported;
            if moved {
                // The moved spans' own records.
                let at = SpanAt::at_site(unit, site, first.context);
                insert(at);
                if let Some((close, _)) = close {
                    insert(at.with_context(close.context));
                }
            }
            out.push(Forward {
                lo: image.lo,
                hi: image.hi,
                group,
                unit,
                site,
                moved,
            });
        }
        out
    }
}
