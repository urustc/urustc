//! Loans: borrow checking over BodyIR with the region check's region
//! graphs.
//!
//! Each typed body's proof ([`flow`]) combines the region check's
//! contract graph and the region types its walk recorded ([`typing`])
//! with use liveness ([`live`]): a region holds the CFG points where a
//! live value or local names it, and what the regions it must outlive
//! hold. Loans of the body's borrows are then live while their regions
//! hold the points a forward state reaches, and every access is checked
//! against the live loans of overlapping places ([`places`], [`check`]).
//! The ownership check's ownership proof runs first; the first failing
//! body is the error.
//!
//! `--emit-loans` renders each body in the region check's order: a body
//! without borrows has no records; another lists its canonical places,
//! loans, points, region values and reached loan states.

mod check;
mod flow;
mod live;
mod order;
mod origin;
mod places;
mod typing;

use std::io::{self, Write};

use crate::bodies::{Bodies, Rvalue};
use crate::names::{Crate, FxMap};
use crate::ownership::CopyTable;
use crate::regions::facts::{BodyView, Retained};
use crate::regions::rty::RTypes;
use crate::syntax::NodeId;
use crate::types::{TResult, TypeError, Typed};
use flow::Body;
pub use order::first_error;
use places::{Root, Step};

/// The rendered loan records and their totals.
#[derive(Default)]
pub struct Loans {
    text: Vec<u8>,
    bodies: u64,
    loans: u64,
    places: u64,
    points: u64,
    region_words: u64,
    state_words: u64,
}

/// Checks the loans of every body; `out` receives the records when given.
/// Closure bodies are checked after every other body, with their owner's
/// facts (walks them inline). They are not rendered. An error found is not
/// yet the one to report ([`first_error`]).
pub fn check_crate(
    k: &Crate,
    typed: &Typed,
    bodies: &Bodies,
    retained: &mut Retained,
    render: bool,
    drops: Option<&crate::drops::Plan>,
) -> TResult<Loans> {
    let copy = CopyTable::new(typed);
    let mut by_source: FxMap<(u32, u32), usize> = FxMap::default();
    for (at, body) in bodies.bodies.iter().enumerate() {
        if body.closure == crate::names::NONE {
            by_source.insert(body.source, at);
        }
    }
    let mut out = Loans::default();
    let cx = Context {
        k,
        typed,
        bodies,
        copy: &copy,
        drops,
    };
    let rt = &mut retained.rt;
    for facts in &retained.bodies {
        let facts = facts.view(&retained.arenas);
        let at = by_source.get(&facts.source()).copied();
        let body = match at {
            Some(at) => {
                let body = cx.check_body(facts, None, rt, at, render)?;
                crate::lower::reified_tracked(k, typed, bodies, at)?;
                body
            }
            None => None,
        };
        // Library bodies (a library ADT's constructor) are not listed,
        // nor is a discriminant without region variables.
        let listed = at.is_none_or(|at| bodies.listed(at));
        if render && facts.source().0 != crate::names::NONE && listed {
            out.render(facts.source(), body.as_ref());
        }
    }
    let mut closures = Vec::new();
    for i in 0..retained.bodies.len() {
        let facts = retained.bodies[i].view(&retained.arenas);
        let Some(&at) = by_source.get(&facts.source()) else {
            continue;
        };
        closures.clear();
        closures.extend(
            (at + 1..bodies.bodies.len())
                .take_while(|&c| bodies.bodies[c].closure != crate::names::NONE)
                .filter(|&c| !typed.owns_closure(bodies.bodies[c].closure)),
        );
        if closures.is_empty() {
            continue;
        }
        // Each closure's regions are valued over the owner's graph from
        // its loans' regions (linear in what they reach, not the
        // owner's graph per closure).
        let reach = live::Reach::new(facts);
        for &c in &closures {
            cx.check_body(facts, Some(&reach), rt, c, false)?;
            crate::lower::reified_tracked(k, typed, bodies, c)?;
        }
    }
    Ok(out)
}

/// What every body's check reads.
struct Context<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    bodies: &'a Bodies,
    copy: &'a CopyTable,
    drops: Option<&'a crate::drops::Plan>,
}

impl<'a> Context<'a> {
    /// Checks body `at` with region facts `facts`: its proof, or `None`
    /// when it borrows nothing.
    fn check_body(
        &self,
        facts: BodyView<'a>,
        reach: Option<&'a live::Reach>,
        rt: &mut RTypes,
        at: usize,
        render: bool,
    ) -> TResult<Option<Body<'a>>> {
        let (k, typed, bodies) = (self.k, self.typed, self.bodies);
        let [locals, values, stmts, blocks, projections] = bodies.ranges(at);
        let has_borrow = bodies.values[values.clone()]
            .iter()
            .any(|v| matches!(v.rvalue, Rvalue::Borrow(_)));
        if !has_borrow {
            return Ok(None);
        }
        let ranges = typing::Ranges {
            locals: locals.clone(),
            values: values.clone(),
            stmts: stmts.clone(),
            projections: projections.clone(),
        };
        let own = match bodies.bodies[at].closure {
            crate::names::NONE => crate::names::NONE,
            id => typed.closures.recs[id as usize].node,
        };
        let t = typing::Typer {
            typed,
            b: bodies,
            facts,
            rt,
            r: &ranges,
            own,
            view: render,
        }
        .type_body();
        let fx = live::Effects {
            b: bodies,
            values: values.start,
            locals: locals.start,
            projections: projections.start,
            nv: values.len() as u32,
        };
        let file = bodies.bodies[at].source.0;
        let mut b = Body {
            b: bodies,
            ast: &k.files[file as usize].ast,
            typed,
            copy: self.copy,
            box_def: k.owned_box_def(),
            facts,
            fx,
            cfg: live::Cfg::new(&bodies.blocks[blocks.clone()]),
            t,
            stmts: stmts.start,
            blocks: blocks.start,
            nstmts: stmts.len(),
            places: places::PlaceIndex::default(),
            proj_place: Vec::new(),
            views: Vec::new(),
            by_root: Default::default(),
            exclusive_by_root: Default::default(),
            loans: Vec::new(),
            loan_of: Vec::new(),
            regions: live::Intervals::default(),
            states: Vec::new(),
            trace: render,
            ends: Default::default(),
            picked: Vec::new(),
            movable: match bodies.bodies[at].closure {
                crate::names::NONE => None,
                id => (typed.types.closures[id as usize].generated)
                    .filter(|kind| !kind.is_immovable()),
            },
            error: None,
            temp_ends: body_temp_ends(bodies, at as u32),
            guards: body_guards(bodies, at as u32),
            drops: self.drops.map(|plan| (plan, at)),
            use_only: false,
            temp_error: None,
            at: 0,
            reach,
            hosted: k.hosted,
        };
        // A member's bounds on its owner's parameters.
        typed.adts.enter_body(bodies.bodies[at].def);
        b.intern_projections(projections.len());
        b.make_loans();
        if render {
            b.intern_index_sources();
            b.ends = origin::Ends::of(&b, rt);
        }
        // (Without a loan nothing asks for a region's points.)
        if render || !b.loans.is_empty() {
            b.region_values(rt);
        }
        // An exceeded region cap leaves no region values to flow over.
        if b.error.is_none() {
            b.flow();
            b.classify_temporary_error(rt);
        }
        typed.adts.enter_body(crate::names::NONE);
        if let Some((mut node, message)) = b.error {
            // A free initializer's errors are at its root, as are a
            // body's exceeded region caps.
            if node == crate::names::NONE || bodies.errors_at_root(k, at) {
                node = bodies.bodies[at].source.1;
            }
            let span = k.files[file as usize]
                .ast
                .node(NodeId::from_index(node))
                .span;
            return Err(TypeError::new(file, span.lo, message));
        }
        Ok(Some(b))
    }
}

impl Loans {
    fn render(&mut self, (file, node): (u32, u32), body: Option<&Body<'_>>) {
        let text = &mut self.text;
        let _ = writeln!(text, "body {} source={file}:{node}", self.bodies);
        self.bodies += 1;
        if let Some(b) = body {
            for (at, p) in b.places.places.iter().enumerate() {
                let _ = write!(text, "  place p{at} root=");
                let _ = match p.root {
                    Root::Local(l) => write!(text, "l{l}"),
                    Root::Temp(v) => write!(text, "v{v}"),
                    Root::Static(s) => write!(text, "static:{s}"),
                };
                if p.parent != crate::names::NONE {
                    let _ = write!(text, " parent=p{} ", p.parent);
                    let _ = match p.step {
                        Step::Deref { mutable } => write!(text, "dereference mutable={mutable}"),
                        Step::Boxed => write!(text, "dereference mutable=true"),
                        Step::TupleField(n) => write!(text, "tuple-field={n}"),
                        Step::NominalField(n)
                        | Step::DtorField(n)
                        | Step::UnionField { at: n, .. } => {
                            write!(text, "nominal-field={n}")
                        }
                        Step::Index(n) => write!(text, "index={n}"),
                        Step::Range(lo, hi) => write!(text, "range={lo}..{hi}"),
                        Step::Dynamic(v) => write!(text, "dynamic=v{v}"),
                        Step::FromEnd { offset, minimum } => {
                            write!(text, "from-end={offset} minimum={minimum}")
                        }
                        Step::Subslice { prefix, suffix } => {
                            write!(text, "subslice prefix={prefix} suffix={suffix}")
                        }
                    };
                }
                let _ = writeln!(text, " shared={}", p.shared);
            }
            for (at, l) in b.loans.iter().enumerate() {
                let _ = writeln!(
                    text,
                    "  loan q{at} borrow=v{} place=p{} region=g{} kind={}",
                    l.borrow,
                    l.listed,
                    l.region,
                    l.kind.name()
                );
            }
            let mut point = 0;
            for block in 0..b.cfg.first.len() {
                let blk = b.b.blocks[b.blocks + block];
                let reachable = b.cfg.reachable[block];
                for s in blk.first..blk.end {
                    let s = s as usize - b.stmts;
                    let _ = writeln!(
                        text,
                        "  point t{point} block=b{block} at=s{s} reachable={reachable}"
                    );
                    point += 1;
                }
                let _ = writeln!(
                    text,
                    "  point t{point} block=b{block} at=end reachable={reachable}"
                );
                point += 1;
            }
            let regions = b.facts.count();
            let mut words = Vec::new();
            for r in 0..regions {
                if r == 1 {
                    continue;
                }
                b.regions.words(r, &mut words);
                for &(w, bits) in &words {
                    let _ = writeln!(text, "  live-region g{r} word={w} bits={bits:016x}");
                    self.region_words += 1;
                }
            }
            for &(point, w, live, act) in &b.states {
                let _ = writeln!(
                    text,
                    "  state t{point} word={w} live={live:016x} activated={act:016x}"
                );
                self.state_words += 1;
            }
            self.loans += b.loans.len() as u64;
            self.places += b.places.places.len() as u64;
            self.points += point as u64;
        }
        text.extend_from_slice(b"end-body\n");
    }
}

/// Writes the `--emit-loans` view.
pub fn write_view(loans: &Loans, out: &mut dyn Write) -> io::Result<()> {
    out.write_all(b"loans-crate 1\n")?;
    out.write_all(&loans.text)?;
    writeln!(
        out,
        "eof bodies={} loans={} places={} points={} region_words={} state_words={}",
        loans.bodies,
        loans.loans,
        loans.places,
        loans.points,
        loans.region_words,
        loans.state_words
    )
}

/// The guards of body `at`.
fn body_guards(bodies: &crate::bodies::Bodies, at: u32) -> &[crate::bodies::GuardRec] {
    let guards = &bodies.guards;
    let lo = guards.partition_point(|g| g.body < at);
    let hi = guards.partition_point(|g| g.body <= at);
    &guards[lo..hi]
}

/// The temporary scope ends of body `at`.
fn body_temp_ends(bodies: &crate::bodies::Bodies, at: u32) -> &[crate::bodies::TempEnd] {
    let ends = &bodies.temp_ends;
    let lo = ends.partition_point(|e| e.body < at);
    let hi = ends.partition_point(|e| e.body <= at);
    &ends[lo..hi]
}
