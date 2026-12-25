//! The test harness of a rustc command line's `--test`, as rustc's
//! `expand_test_or_bench` and `test_harness` build it.
//!
//! Each `#[test]` function of the crate stays, followed by an impl that
//! states its `test::TestDescAndFn`: `Case for Slot<N>`, with `N` the
//! test's number, which the crate root can name whatever module holds
//! the test. The root's text ends in one more test ([`injection`]),
//! kept back until everything is expanded: its output declares `Case`
//! and `Slot` and the program's entry, which hands libtest every case in
//! name order. The generated syntax has the `test` macro's allowances
//! (`#[allow_internal_unstable(test)]`) and reports at the attribute.

use super::attrs::AttrWork;
use super::derive::{at_attribute, unwrapped_entry};
use super::location::Lines;
use super::{ExpandError, InvPos, Pending, Session};
use crate::attr::{AttrInput, AttrKind};
use crate::configuration::Config;
use crate::names::NONE;
use crate::session::Entrance;
use crate::syntax::generated::{Grammar, ItemContext};
use crate::syntax::{ItemKind, Kind};

/// The program's entry when it is a harness or a macro crate's host.
pub const ENTRY: &str = "__urustc_test_main";
/// The function whose `#[test]` the entry replaces.
const PLACE: &str = "__urustc_harness";
/// The generated module's `test` crate.
const LIBRARY: &str = "crate::__urustc_tests::test";

/// The tests of the crate being expanded.
#[derive(Default)]
pub(super) struct Harness {
    /// Each test's name, by its slot.
    names: Vec<String>,
    lines: Lines,
    /// The entry's attribute and macro, waiting for the last test.
    entry: Option<(AttrWork, u32)>,
}

/// The item the root text of a crate with a generated entry ends in,
/// after rustc's own injection of `library` (`std` or `core`).
pub(super) fn injection(library: &str) -> String {
    format!("#[::{library}::prelude::v1::test]\nfn {PLACE}() {{}}\n")
}

/// What program crate `krate` of the graph becomes, by its entry.
pub(super) fn entrance(config: &Config, krate: u32) -> Entrance {
    let session = config.session.as_ref();
    let session = session.filter(|session| session.krate == krate);
    session.map_or(Entrance::Main, |session| session.entrance)
}

impl Session<'_> {
    /// What program the crate being expanded becomes.
    fn entrance(&mut self) -> Entrance {
        let krate = self.krate_now;
        entrance(&self.state().config, krate)
    }

    /// Whether the crate being expanded becomes a harness.
    pub(super) fn builds_harness(&mut self) -> bool {
        self.entrance() == Entrance::Tests
    }

    /// Applies `#[test]` (bound builtin `mac`) at `w`: outside a harness
    /// the function goes away, as does one inside a body, which no path
    /// names (rustc's `unnameable_test_items`).
    pub(super) fn apply_test(&mut self, w: &AttrWork, mac: u32) -> Result<(), ExpandError> {
        let module = self.c.krate.modules[w.ctx.module as usize];
        let entrance = self.entrance();
        if entrance == Entrance::Main || module.scope != w.ctx.scope {
            self.finish_attr_textual(w);
            return Ok(());
        }
        let file = w.ctx.file;
        let source = &self.c.krate.files[file as usize];
        let item = unwrapped_entry(&source.ast, w.outer);
        let name = match source.ast.node(item).kind {
            Kind::Item(id) if matches!(source.ast.item(id).kind, ItemKind::Function(_)) => {
                source.ast.item(id).name.get()
            }
            _ => None,
        };
        let Some(span) = name else {
            self.finish_attr_textual(w);
            return Ok(());
        };
        let name = source.text[span.range()].to_owned();
        if name == PLACE && module.parent == NONE {
            self.finish_attr_textual(w);
            let mut entry = *w;
            entry.text_node = NONE;
            self.harness.entry = Some((entry, mac));
            return Ok(());
        }
        if entrance != Entrance::Tests {
            self.finish_attr_textual(w);
            return Ok(());
        }
        let (_, mut path) = self.module_names(w.ctx.module);
        path.push(self.shown_name(&name, (file, span.lo)));
        let path = path.join("::");
        let case = self.case(w, (&name, span.lo), &path);
        self.harness.names.push(path);
        self.append_after(w, mac, case)
    }

    /// The impl stating the test of function `name` (at offset `lo` of
    /// its unit) as the next slot's.
    fn case(&mut self, w: &AttrWork, (name, lo): (&str, u32), path: &str) -> String {
        let file = w.ctx.file;
        let k = &self.c.krate;
        let state = self.c.pa8.as_deref().expect("expansion state");
        let source = &k.files[file as usize];
        let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
        let string = |first, after| state.attr_string(&source.ast, src, file, (first, after));
        let (mut ignore, mut reason) = (false, None);
        let mut panics = None;
        let attrs = state.effective_attrs(&source.ast, src, file, w.outer);
        for effect in attrs.iter().flat_map(|attrs| attrs.iter()) {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            let value = match item.input {
                AttrInput::Value { first, after } => string(first, after),
                // `(expected = "...")`.
                AttrInput::Group(group) => {
                    let inner = forest.children(group);
                    string(inner.start + 2, inner.end.min(inner.start + 3))
                }
                AttrInput::Word => None,
            };
            // Of two of a kind the first counts.
            if item.path.is_word(forest, src, "ignore") && !ignore {
                (ignore, reason) = (true, value);
            } else if item.path.is_word(forest, src, "should_panic") && panics.is_none() {
                panics = Some(match value {
                    Some(message) => format!("YesWithMessage({message:?})"),
                    None => String::from("Yes"),
                });
            }
        }
        let panics = panics.unwrap_or_else(|| String::from("No"));
        let (physical, offset) = state.physical(file, lo);
        let (line, column) = state.position(k, physical, offset, &mut self.harness.lines);
        let end = column + name.chars().count() as u32;
        let shown = super::requested_path(&state.files, file, lo);
        // rustc's kind of a test, from the folder the crate's root is in.
        let root = k.modules[k.root_of_crate(self.krate_now) as usize].file;
        let root = std::path::Path::new(&state.files[root as usize].path);
        let folder = root.parent().and_then(|folder| folder.file_name());
        let kind = match folder.and_then(|name| name.to_str()) {
            Some("src") => "UnitTest",
            Some("tests") => "IntegrationTest",
            _ => "Unknown",
        };
        let slot = self.harness.names.len();
        format!(
            "impl crate::__urustc_tests::Case for crate::__urustc_tests::Slot<{slot}> {{ \
             fn case() -> {LIBRARY}::TestDescAndFn {{ {LIBRARY}::TestDescAndFn {{ \
             desc: {LIBRARY}::TestDesc {{ name: {LIBRARY}::StaticTestName({path:?}), \
             ignore: {ignore}, ignore_message: {}, source_file: {shown:?}, \
             start_line: {line}, start_col: {column}, end_line: {line}, end_col: {end}, \
             should_panic: {LIBRARY}::ShouldPanic::{panics}, compile_fail: false, no_run: false, \
             test_type: {LIBRARY}::TestType::{kind} }}, \
             testfn: {LIBRARY}::StaticTestFn(|| {LIBRARY}::assert_test_result({name}())) }} }} }}",
            match reason {
                Some(reason) => format!("::core::option::Option::Some({reason:?})"),
                None => String::from("::core::option::Option::None"),
            },
        )
    }

    /// Expands the entry, once every other expansion of the crate is
    /// done.
    pub(super) fn finish_harness(&mut self) -> Result<(), ExpandError> {
        let harness = std::mem::take(&mut self.harness);
        let host = self.host()?;
        let Some((w, mac)) = harness.entry else {
            return Ok(());
        };
        if let Some(entry) = host {
            let mac = self.host_macro();
            self.append_after(&w, mac, entry)?;
            self.take_found()?;
            return self.run();
        }
        let mut slots: Vec<usize> = (0..harness.names.len()).collect();
        slots.sort_by(|&a, &b| harness.names[a].cmp(&harness.names[b]));
        let cases: Vec<String> = (slots.iter())
            .map(|slot| {
                format!(
                    "&<crate::__urustc_tests::Slot<{slot}> as crate::__urustc_tests::Case>::case()"
                )
            })
            .collect();
        let entry = format!(
            "mod __urustc_tests {{ pub(crate) extern crate test; \
             pub(crate) trait Case {{ fn case() -> self::test::TestDescAndFn; }} \
             pub(crate) struct Slot<const N: usize>; }} \
             fn {ENTRY}() {{ {LIBRARY}::test_main_static(&[{}]) }}",
            cases.join(", ")
        );
        self.append_after(&w, mac, entry)?;
        self.take_found()?;
        self.run()
    }

    /// Puts the item of `w` back without its attribute, `text` before it.
    fn append_after(&mut self, w: &AttrWork, mac: u32, text: String) -> Result<(), ExpandError> {
        let file = w.ctx.file;
        let item = unwrapped_entry(&self.c.krate.files[file as usize].ast, w.outer);
        let id = self.record_derive(w, mac, NONE);
        self.append_derived(w, item, (&[(text, id, at_attribute(w))], false));
        let p = Pending {
            ctx: w.ctx,
            node: w.outer,
            pos: InvPos::Items(ItemContext::Module),
            textual: w.textual,
            text_node: w.text_node,
            parent: w.parent,
            depth: w.depth,
            waiter: NONE,
            found: Default::default(),
        };
        self.c.krate.files[file as usize]
            .configured
            .keep_slot(w.outer.index());
        self.install(&p, id, Grammar::Items(ItemContext::Module))
    }
}
