//! Pattern selection: typing every pattern once into the sparse
//! selected-pattern arenas ([`super::select`]).
//!
//! A pattern is selected against its input type and the default binding
//! mode. A non-reference pattern (a literal, range, product, slice or
//! constructor path) met by a reference input first dereferences it
//! implicitly, which makes the default mode `ref` (or `ref mut` through a
//! mutable reference reached in move or `ref mut` mode); edition 2024
//! rejects written binding qualifiers and reference patterns under a
//! non-move default. A binding captures by value or through a fresh
//! `pattern-borrow` region. Alternatives of an or-pattern share their
//! binding definitions (defines the first alternative's): a later
//! alternative's binding is mapped by name and its local type unified with
//! the first's, a differing outer region becoming a region equality.
//!
//! Selection records inference types; [`Body::finish_patterns`] resolves
//! them once the body's types are known, computes range ranks from the
//! literal bits and publishes the records crate-wide. A match records its
//! arms; coverage runs once every body is typed ([`super::coverage`]).

use super::body::{Body, Expect, OpClass, Operator};
use super::constpat::{CEnd, DeferredConst, DeferredRange};
use super::infer::{Shape, T, VarKind, View};
use super::select::{ArmRec, Capture, FieldSel, MatchRec, PField, Pat, PatKind, Range, Root};
use super::ty::{self, TyId};
use super::{INCOMPATIBLE, RegionRecord, TResult, TypeError, UNSUPPORTED};
use crate::names::{DefKind, FxMap, NONE, Ns, node_key};
use crate::syntax::{Kind, ListId, LitId, LitValue, NodeId, PatFlavor, Shape as AdtShape, UnOp};

pub(super) const QUALIFIED_ARGS: &str = "qualified variant does not accept generic arguments";
/// The shape a pattern gave a pending projection's variable: its normal
/// form's disagreement is the pattern's ([`Body::pattern_mismatch`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum PatShape {
    Reference(bool),
    Tuple(u32),
}

const FIELD_COUNT: &str = "pattern field count disagrees with its type";
pub(super) const TUPLE_COUNT: &str = "tuple pattern length disagrees with its type";
pub(super) const TUPLE_TYPE: &str = "tuple pattern requires a tuple type";
pub(super) const ARRAY_TYPE: &str = "array pattern requires an array or slice type";
const DUPLICATE_FIELD: &str = "pattern binds a field more than once";
const MISSING_FIELD: &str = "pattern does not mention every field";
const OPEN_FIELDS: &str = "a pattern of another crate's non-exhaustive type requires `..`";
const UNION_FIELDS: &str = "union pattern requires exactly one field";
const UNION_REST: &str = "union patterns cannot contain rest";
const NOT_CONSTRUCTOR: &str = "pattern requires a resolved constructor";
/// A unit variant's or struct's name with a tuple suffix, or a tuple
/// constructor's without one.
const CONSTRUCTOR_FORM: &str = "variant pattern does not match its constructor form";
const SINGLE_VARIANT: &str = "expected a single variant name";
const RANGE_END: &str = "pattern endpoint requires a scalar literal or constant";
/// A pattern constant a caller's assumption would select.
const SYMBOLIC: &str = "concrete dispatch cannot use a symbolic assumption";
const QUALIFIER: &str =
    "explicit binding qualifiers require the move default binding mode in edition 2024";
const REF_PATTERN_MODE: &str =
    "reference patterns require the move default binding mode in edition 2024";
const REF_PATTERN_MUT: &str = "reference pattern mutability disagrees with its type";
const REF_PATTERN_TYPE: &str = "reference pattern requires a reference type";
const BOOL_RANGE: &str = "boolean ranges are not valid patterns";
pub(super) const NOT_STRUCTURAL: &str = "constant pattern type must implement PartialEq";
const UNSIZED_CONSTANT: &str = "constant pattern cannot reference an unsized non-slice value";
const EMPTY_RANGE: &str = "empty scalar pattern range";
pub(super) const ARRAY_LENGTH: &str = "array pattern length disagrees with its type";
pub(super) const MULTIPLE_RESTS: &str = "multiple rest patterns in one array";

/// The default binding mode of a subpattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Move,
    Ref,
    RefMut,
}

/// A selected pattern still holding inference types.
#[derive(Clone, Copy, Debug)]
pub struct PPat {
    pub node: u32,
    pub input: T,
    pub kind: PKind,
}

#[derive(Clone, Copy, Debug)]
pub enum PKind {
    /// Allocated and not selected yet.
    Open,
    Wildcard,
    Range(u32),
    Bind {
        def: u32,
        local: T,
        mutable: bool,
        capture: Capture,
        region: u32,
        sub: u32,
    },
    Deref {
        mutable: bool,
        implicit: bool,
        pat: u32,
    },
    Product {
        variant: u32,
        first: u32,
        end: u32,
    },
    Slice {
        minimum: u32,
        exact: bool,
        first: u32,
        end: u32,
    },
    Or {
        first: u32,
        end: u32,
    },
    /// A named product, reference or text constant, expanded once every
    /// body is typed ([`super::constpat`]).
    Const(u32),
    /// A string or byte-string literal, expanded with the constants.
    Text(LitId),
}

/// A component's subpattern, what it selects and its type.
type Selected = (NodeId, FieldSel, T);

/// A range endpoint before its type is final.
#[derive(Clone, Copy, Debug)]
pub enum End {
    /// The type's least or greatest rank.
    Min,
    Max,
    Lit {
        node: NodeId,
        lit: LitId,
        negated: bool,
    },
    /// A named scalar constant, evaluated once every body is typed.
    Const(u32),
}

#[derive(Clone, Copy, Debug)]
pub struct PRange {
    /// The pattern node the range's errors are reported at.
    pub node: NodeId,
    pub ty: T,
    pub lo: End,
    pub hi: End,
    /// The upper endpoint excludes its value.
    pub exclusive: bool,
}

/// One arm before its body is checked.
#[derive(Clone, Copy, Debug)]
pub struct PArm {
    pub node: u32,
    pub pat: u32,
    pub guard: u32,
    pub value: u32,
}

/// A match of the body: its record and its arms `first..end` of the
/// pending arms.
#[derive(Clone, Copy, Debug)]
pub struct PMatch {
    pub node: u32,
    pub scrutinee: u32,
    pub first: u32,
    pub end: u32,
}

/// A coverage query of the body, in typing order.
#[derive(Clone, Copy, Debug)]
pub enum PCheck {
    Match(u32),
    /// A binding root: its syntax node and pattern, whether it may be
    /// refutable (a `let`-`else`), and its initializer node or `NONE`.
    Binding(u32, u32, bool, u32),
}

/// A body's selections, reused by every body.
#[derive(Default)]
pub struct Pending {
    pub checks: Vec<PCheck>,
    pub pats: Vec<PPat>,
    pub fields: Vec<PField>,
    pub alts: Vec<u32>,
    pub ranges: Vec<PRange>,
    /// `(syntax node, pattern)` of each root.
    pub roots: Vec<(u32, u32)>,
    pub matches: Vec<PMatch>,
    pub arms: Vec<PArm>,
    /// The constant patterns to expand, in selection order, and whether
    /// each is in a const context.
    pub consts: Vec<(u32, bool)>,
    /// `(node, input, root, otherwise)` of each conditional selection.
    pub conds: Vec<(u32, u32, u32, u32)>,
    pub chains: u64,
    /// The current root's bindings by name: definition and local type.
    names: FxMap<u32, (u32, T)>,
    /// The current root is a `let`'s without `else`, whose array patterns
    /// decide an open input's length.
    pub local: bool,
}

impl Pending {
    pub fn clear(&mut self) {
        self.checks.clear();
        self.pats.clear();
        self.fields.clear();
        self.alts.clear();
        self.ranges.clear();
        self.roots.clear();
        self.matches.clear();
        self.arms.clear();
        self.consts.clear();
        self.conds.clear();
        self.chains = 0;
        self.names.clear();
        self.local = false;
    }
}

impl Body<'_, '_> {
    /// The message of a pattern that shaped pending projection variable
    /// `var` against the projection's normal form `normal`, which the
    /// reference checks the pattern with (`|&mut c|` for `I::Output =
    /// &u8` disagrees in mutability; `|(a, b)|` for `u8` requires a
    /// tuple).
    pub(super) fn pattern_mismatch(&mut self, var: T, normal: T) -> Option<&'static str> {
        if self.pattern_shapes.is_empty() {
            return None;
        }
        let root = self.inf.var_root(var)?;
        let at = self
            .pattern_shapes
            .iter()
            .position(|&(t, _)| self.inf.var_root(t) == Some(root))?;
        let shape = self.pattern_shapes[at].1;
        let normal = self.inf.shallow(normal);
        Some(match (shape, self.view(normal)) {
            (PatShape::Reference(m), View::Reference(n, ..)) if m != n => REF_PATTERN_MUT,
            (PatShape::Reference(_), View::Reference(..)) => return None,
            (PatShape::Reference(_), _) => REF_PATTERN_TYPE,
            (PatShape::Tuple(n), View::Tuple(list)) => {
                if self.inf.child_count(list, &self.cx.out.types) as u32 == n {
                    return None;
                }
                TUPLE_COUNT
            }
            (PatShape::Tuple(_), _) => TUPLE_TYPE,
        })
    }

    /// `match scrutinee { arms }`.
    pub fn match_expr(
        &mut self,
        node: NodeId,
        scrutinee: NodeId,
        arms: ListId,
        expect: Expect,
    ) -> TResult<T> {
        let expect = self.for_branches(expect);
        let outer_div = std::mem::replace(&mut self.div, false);
        let input = self.expr(scrutinee, Expect::None)?;
        if !self.place_calls_empty() {
            let ast = self.ast;
            let pats: Vec<NodeId> = self
                .active_list(arms)
                .into_iter()
                .filter_map(|arm| match ast.node(arm).kind {
                    Kind::Arm { pat, .. } => Some(pat),
                    _ => None,
                })
                .collect();
            self.ref_mut_scrutinee(scrutinee, &pats)?;
        }
        let scrutinee_div = self.div;
        // The match and its arms precede the matches nested in its guards
        // and bodies: arms follow their matches' order (fixtures
        // `empty-arms/nested-empty-arms`), so the arms are reserved here.
        let arm_nodes = self.active_list(arms);
        let record = self.pp.matches.len();
        let first = self.pp.arms.len();
        self.pp.arms.resize(
            first + arm_nodes.len(),
            PArm {
                node: NONE,
                pat: NONE,
                guard: NONE,
                value: NONE,
            },
        );
        self.pp.checks.push(PCheck::Match(record as u32));
        self.pp.matches.push(PMatch {
            node: node.index(),
            scrutinee: scrutinee.index(),
            first: first as u32,
            end: self.pp.arms.len() as u32,
        });
        let mut joined: Option<(NodeId, T)> = None;
        // The arms met without a recorded step ([`Body::join_arms`]).
        let mut plain: Vec<super::control::PlainArm> = Vec::new();
        let mut nevers = Vec::new();
        let mut all_div = true;
        for (at, arm) in arm_nodes.into_iter().enumerate() {
            let Kind::Arm { pat, guard, body } = self.ast.node(arm).kind else {
                return Err(self.error(arm, UNSUPPORTED));
            };
            let root = self.root_pattern(pat, input, Some(scrutinee))?;
            if let Some(guard) = guard {
                self.condition(guard)?;
            }
            self.pp.arms[first + at] = PArm {
                node: arm.index(),
                pat: root,
                guard: guard.map_or(NONE, NodeId::index),
                value: body.index(),
            };
            self.div = false;
            let t = self.expr(body, expect)?;
            all_div &= self.div;
            if self.is_never(t) {
                nevers.push(body);
                continue;
            }
            self.settle_branch(t, expect)?;
            self.settle_expected(t, expect)?;
            joined = Some(match joined {
                None => {
                    let at = self.facts.len();
                    plain.push((body, at..at, t));
                    (body, t)
                }
                Some((last, joined)) => {
                    let t = self.join(node, (last, joined), (body, t), expect, Some(&mut plain))?;
                    (body, t)
                }
            });
        }
        let t = match joined {
            Some((_, t)) => {
                for body in nevers {
                    self.adjust(body, super::AdjustKind::Never, t);
                }
                t
            }
            None => T::canon(ty::NEVER),
        };
        self.div = outer_div || scrutinee_div || all_div;
        Ok(t)
    }

    /// Whether `pat` is a simple value binding or wildcard, which binds
    /// directly and has no selected root.
    pub fn is_direct(&self, pat: NodeId) -> bool {
        let pat = self.ungroup(pat);
        match self.ast.node(pat).kind {
            Kind::Wildcard => true,
            Kind::Binding {
                by_ref: false,
                sub: None,
                ..
            } => self.cx.reference(self.file, pat, Ns::Value).is_none(),
            _ => false,
        }
    }

    /// Binds a `let` or parameter pattern: directly when simple, else
    /// through a selected root, which coverage proves irrefutable unless
    /// a failure path (`let else`) handles it.
    pub fn bind_pattern(
        &mut self,
        pat: NodeId,
        input: T,
        irrefutable: bool,
        init: Option<NodeId>,
    ) -> TResult<u32> {
        // A `let`-`else` always decides (fixture
        // `conditions/let-else-wildcard`).
        if irrefutable && self.is_direct(pat) {
            self.pattern(pat, input)?;
            return Ok(NONE);
        }
        let root = self.root_pattern(pat, input, init)?;
        self.pp.checks.push(PCheck::Binding(
            pat.index(),
            root,
            !irrefutable,
            init.map_or(NONE, NodeId::index),
        ));
        Ok(root)
    }

    /// Whether a condition is a let chain: a let operand, or a `&&` with
    /// one among its operands.
    pub fn is_chain(&self, cond: NodeId) -> bool {
        let mut stack = vec![cond];
        while let Some(node) = stack.pop() {
            match self.ast.node(node).kind {
                Kind::LetCondition { .. } => return true,
                Kind::Binary {
                    op: crate::syntax::BinOp::And,
                    left,
                    right,
                } => stack.extend([left, right]),
                Kind::Attributed { .. } => {
                    if let Some(owned) = crate::names::walk::active(self.ast, self.configured, node)
                    {
                        stack.push(owned);
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// An `if`, `while` or guard condition: a boolean, or a let chain
    /// whose let operands select their patterns against their inputs, in
    /// written order, and whose other operands are booleans. As for `&&`,
    /// only the first operand's divergence makes the chain diverge
    /// (fixture `conditions/reject-chain-right-diverges`).
    pub fn condition(&mut self, cond: NodeId) -> TResult<()> {
        let bool_ty = T::canon(ty::BOOL);
        if !self.is_chain(cond) {
            return self.expr_coerce(cond, bool_ty);
        }
        let outer = std::mem::replace(&mut self.div, false);
        let mut first = None;
        let mut stack = vec![cond];
        while let Some(node) = stack.pop() {
            match self.ast.node(node).kind {
                Kind::Binary {
                    op: crate::syntax::BinOp::And,
                    left,
                    right,
                } => {
                    self.pp.chains += 1;
                    self.record(node, bool_ty);
                    stack.extend([right, left]);
                }
                Kind::LetCondition { pat, value } => {
                    self.pp.chains += 1;
                    self.div = false;
                    let mut t = self.expr(value, Expect::None)?;
                    self.ref_mut_scrutinee(value, &[pat])?;
                    first.get_or_insert(self.div);
                    // A diverging input coerces to the pattern's type, as
                    // a `let` initializer does (fixture
                    // `conditions/if-never`).
                    if self.is_never(t) {
                        let var = self.inf.new_var(VarKind::General);
                        self.coerce(value, t, var)?;
                        t = var;
                    }
                    let root = self.root_pattern(pat, t, Some(value))?;
                    self.pp
                        .conds
                        .push((node.index(), value.index(), root, NONE));
                    self.record(node, bool_ty);
                }
                _ => {
                    self.div = false;
                    self.expr_coerce(node, bool_ty)?;
                    first.get_or_insert(self.div);
                }
            }
        }
        self.div = outer || first.unwrap_or(false);
        Ok(())
    }

    /// Selects a root pattern against `input`, the value of place
    /// expression `scrutinee` when it has one.
    pub fn root_pattern(
        &mut self,
        pat: NodeId,
        input: T,
        scrutinee: Option<NodeId>,
    ) -> TResult<u32> {
        self.pp.names.clear();
        let id = self.alloc_pats(1);
        self.pp.roots.push((pat.index(), id));
        let place = scrutinee.map_or(NONE, |s| self.ungroup(s).index());
        let outer = std::mem::replace(&mut self.places.pattern, (place, 0));
        let selected = self.select(pat, input, Mode::Move, id);
        self.places.pattern = outer;
        selected?;
        Ok(id)
    }

    /// Selects `pat` against the referent of a dereference: a reference
    /// is aligned whatever packing holds it.
    fn select_referent(&mut self, pat: NodeId, referent: T, mode: Mode, id: u32) -> TResult<()> {
        let outer = std::mem::replace(&mut self.places.pattern, (NONE, 0));
        let selected = self.select(pat, referent, mode, id);
        self.places.pattern = outer;
        selected
    }

    /// Selects a constructor pattern's fields of aggregate `adt`, whose
    /// packing holds them.
    fn packed_fields(
        &mut self,
        adt: u32,
        children: &[Selected],
        mode: Mode,
    ) -> TResult<(u32, u32)> {
        let outer = self.places.pattern;
        let packed = self.cx.out.records.adts[adt as usize].repr.packed;
        if packed != 0 {
            self.places.pattern.1 = if outer.1 == 0 {
                packed
            } else {
                outer.1.min(packed)
            };
        }
        let selected = self.fields(children, mode);
        self.places.pattern = outer;
        selected
    }

    /// Records a by-reference binding `pat` of a place that may lie in
    /// packed storage (rustc's `check_packed_ref` on the binding's
    /// borrow): one selected through a packed field, or a field or
    /// element scrutinee.
    fn packed_binding(&mut self, pat: NodeId) {
        let (place, pattern) = self.places.pattern;
        let field_place = place != NONE
            && matches!(
                self.ast.node(NodeId::from_index(place)).kind,
                Kind::Field { .. } | Kind::Index { .. }
            );
        if pattern == 0 && !field_place {
            return;
        }
        let function = place == NONE || self.packed_reference_site(NodeId::from_index(place));
        let record = super::layout::PlaceBorrow {
            file: self.file,
            node: pat.index(),
            place,
            function,
            binding: true,
            pattern,
        };
        self.cx.place_borrows.push(record);
    }

    fn alloc_pats(&mut self, count: usize) -> u32 {
        let first = self.pp.pats.len() as u32;
        let open = PPat {
            node: NONE,
            input: T::canon(ty::UNIT),
            kind: PKind::Open,
        };
        self.pp.pats.resize(self.pp.pats.len() + count, open);
        first
    }

    fn set(&mut self, id: u32, node: NodeId, input: T, kind: PKind) {
        self.pp.pats[id as usize] = PPat {
            node: node.index(),
            input,
            kind,
        };
    }

    pub fn ungroup(&self, mut pat: NodeId) -> NodeId {
        while let Kind::Group(inner) = self.ast.node(pat).kind {
            pat = inner;
        }
        pat
    }

    /// Whether `pat` is a non-reference pattern, which dereferences a
    /// reference input implicitly.
    fn derefs(&self, pat: NodeId) -> bool {
        match self.ast.node(pat).kind {
            Kind::Literal(lit) => !matches!(
                self.ast.literal(lit),
                LitValue::Str(_) | LitValue::ByteStr(_) | LitValue::CStr(_)
            ),
            Kind::Unary { .. } | Kind::PatternRange { .. } | Kind::StructPattern { .. } => true,
            Kind::Tuple(_) => true,
            Kind::Qualified { .. } => !self.reference_constant(pat),
            Kind::Name | Kind::Path { .. } => !self.reference_constant(pat),
            Kind::Pattern { flavor, .. } => flavor != PatFlavor::Or,
            Kind::Binding { .. } => {
                self.cx.reference(self.file, pat, Ns::Value).is_some()
                    && !self.reference_constant(pat)
            }
            _ => false,
        }
    }

    /// Whether `pat` names a constant of reference type, which matches a
    /// reference input itself.
    fn reference_constant(&self, pat: NodeId) -> bool {
        let reference = |def: u32| {
            self.cx.k.defs[def as usize].kind == DefKind::Const
                && self.cx.out.def_ty[def as usize] != NONE
                && matches!(
                    self.cx.out.types.kind(self.cx.out.def_ty[def as usize]),
                    ty::TyKind::Reference { .. }
                )
        };
        match self.cx.reference(self.file, pat, Ns::Value) {
            Some(def) => reference(def),
            // An associated constant of that name with a reference type
            // (its use is selected only when typed).
            None if self.assoc_path(pat) => self.assoc_name(pat).is_some_and(|name| {
                let traits = &self.cx.out.traits;
                let declared = traits
                    .consts_by_name
                    .get(&name)
                    .map_or(&[][..], Vec::as_slice);
                let inherent = self
                    .cx
                    .out
                    .inherent
                    .const_names
                    .get(&name)
                    .map_or(&[][..], Vec::as_slice);
                declared.iter().chain(inherent).any(|&def| reference(def))
            }),
            None => false,
        }
    }

    /// Whether `pat` is an associated constant path, typed as such, whose
    /// candidate declared types are projections.
    fn projected_constant(&self, pat: NodeId) -> bool {
        let types = &self.cx.out.types;
        let projected = |def: u32| {
            let ty = self.cx.out.def_ty[def as usize];
            self.cx.k.defs[def as usize].kind == DefKind::Const
                && ty != NONE
                && types.has_projections(ty)
        };
        let candidates = |name: u32| {
            let declared = self.cx.out.traits.consts_by_name.get(&name);
            let inherent = self.cx.out.inherent.const_names.get(&name);
            let declared = declared.map_or(&[][..], Vec::as_slice);
            let inherent = inherent.map_or(&[][..], Vec::as_slice);
            declared.iter().chain(inherent).any(|&def| projected(def))
        };
        let assoc = |pat| self.assoc_path(pat) && self.assoc_name(pat).is_some_and(candidates);
        match (
            self.ast.node(pat).kind,
            self.cx.reference(self.file, pat, Ns::Value),
        ) {
            (Kind::Qualified { .. }, _) => assoc(pat),
            (Kind::Name | Kind::Path { .. }, Some(def)) => {
                self.cx.out.traits.member_of.contains_key(&def) && projected(def)
            }
            (Kind::Name | Kind::Path { .. }, None) => {
                assoc(pat) && !self.cx.ambiguous_associated(self.file, pat)
            }
            _ => false,
        }
    }

    /// Progresses the goals that can decide open pattern input `input`,
    /// whose shape a pattern reads (rustc's
    /// `try_structurally_resolve_type`: `match value.pick() { [head, ..]
    /// => .. }` takes a selected bound's or a unique impl's array).
    fn input_shape(&mut self, input: T) -> TResult<()> {
        match self.view(input) {
            View::Var(var)
                if self.inf.var_kind(var) == super::infer::VarKind::General
                    && !self.goals.is_empty() =>
            {
                self.progress_goals_for(input)
            }
            _ => Ok(()),
        }
    }

    /// Selects `pat` against `input` into the allocated record `id`.
    fn select(&mut self, pat: NodeId, input: T, mode: Mode, id: u32) -> TResult<()> {
        let group = pat;
        let pat = self.ungroup(pat);
        if pat != group {
            self.record(group, input);
        }
        let mut derefs = self.derefs(pat);
        // A constant declared through a projection (`const C: Self::Out`)
        // peels by its selected type: typed first, a reference constant
        // matches a reference input itself
        // (`projected-initializer-patterns`).
        if derefs
            && self.typed_path.is_none_or(|(typed, _)| typed != pat)
            && self.projected_constant(pat)
        {
            let t = self.path(pat)?;
            self.normalize_projections()?;
            if let Some(ty) = self.inf.resolve(t, &mut self.cx.out.types)
                && matches!(self.cx.out.types.kind(ty), ty::TyKind::Reference { .. })
            {
                derefs = false;
            }
            self.typed_path = Some((pat, t));
        }
        // An input that is a pending projection normalizes first, as rustc
        // resolves a scrutinee structurally before peeling its references
        // or matching a reference pattern (core's `while let Some([l, r]) =
        // iter.next()` over `Windows`' `Item = &'a [T]`).
        let shallow = self.inf.shallow(input);
        if (derefs || matches!(self.ast.node(pat).kind, Kind::ReferencePattern { .. }))
            && matches!(self.view(shallow), View::Var(_))
            && self.pending_projection(shallow)
        {
            self.normalize_projections()?;
        }
        if derefs {
            self.input_shape(input)?;
            let shallow = self.inf.shallow(input);
            if let View::Reference(mutable, _, referent) = self.view(shallow) {
                let child = self.alloc_pats(1);
                let kind = PKind::Deref {
                    mutable,
                    implicit: true,
                    pat: child,
                };
                self.set(id, pat, input, kind);
                let mode = if mutable && mode != Mode::Ref {
                    Mode::RefMut
                } else {
                    Mode::Ref
                };
                return self.select_referent(pat, referent, mode, child);
            }
        }
        self.record(pat, input);
        let ast = self.ast;
        let kind = match ast.node(pat).kind {
            // A projected constant typed before its peel (above), whose
            // typing resolved its path.
            _ if self.typed_path.is_some_and(|(typed, _)| typed == pat) => {
                self.assoc_pattern(pat, input)?
            }
            // A rest under a slice element's binding selects no operation.
            Kind::Wildcard | Kind::RestPattern => PKind::Wildcard,
            Kind::Binding {
                mutable,
                by_ref,
                sub,
                name,
            } => match self.cx.reference(self.file, pat, Ns::Value) {
                Some(def) => self.path_pattern(pat, def, Some(pat), input)?,
                None => {
                    let flags = (mutable, by_ref);
                    return self.binding(pat, name, flags, sub, input, mode, id);
                }
            },
            Kind::Name | Kind::Path { .. } => match self.cx.reference(self.file, pat, Ns::Value) {
                // A trait's constant `A::C` is selected over its use's
                // `Self` (`trait-inferred`).
                Some(def) if self.cx.out.traits.member_of.contains_key(&def) => {
                    self.assoc_pattern(pat, input)?
                }
                Some(def) => self.path_pattern(pat, def, Some(pat), input)?,
                None => match self.relative_pattern(pat, pat, input, Ns::Value)? {
                    Some(def) => self.path_pattern(pat, def, None, input)?,
                    None if self.assoc_path(pat)
                        && !self.cx.ambiguous_associated(self.file, pat) =>
                    {
                        self.assoc_pattern(pat, input)?
                    }
                    None => return Err(self.error(pat, NOT_CONSTRUCTOR)),
                },
            },
            Kind::Qualified { .. } if self.assoc_path(pat) => self.assoc_pattern(pat, input)?,
            Kind::Qualified { .. } => {
                let def = self.qualified_def(pat, pat, input, Ns::Value)?;
                self.path_pattern(pat, def, None, input)?
            }
            Kind::Literal(lit) => self.literal_pattern(pat, lit, input)?,
            Kind::Unary {
                op: UnOp::Negate,
                operand,
            } => self.negative_pattern(pat, operand, input)?,
            Kind::PatternRange {
                start,
                end,
                inclusive,
            } => self.range_pattern(pat, start, end, inclusive, input)?,
            Kind::Pattern {
                flavor: PatFlavor::Variant,
                path: Some(path),
                children,
            } => self.tuple_struct_pattern(pat, path, children, input, mode)?,
            Kind::Pattern {
                flavor: PatFlavor::Tuple,
                path: None,
                children,
            } => self.tuple_pattern(pat, children, input, mode)?,
            Kind::Pattern {
                flavor: PatFlavor::Slice,
                children,
                ..
            } => self.slice_pattern(pat, children, input, mode)?,
            Kind::Pattern {
                flavor: PatFlavor::Or,
                children,
                ..
            } => self.or_pattern(pat, children, input, mode)?,
            Kind::Tuple(items) if ast.list(items).is_empty() => {
                self.unify(pat, input, T::canon(ty::UNIT))?;
                let at = self.pp.fields.len() as u32;
                PKind::Product {
                    variant: NONE,
                    first: at,
                    end: at,
                }
            }
            Kind::StructPattern { path, fields, rest } => {
                self.struct_pattern(pat, path, fields, rest, input, mode)?
            }
            Kind::ReferencePattern {
                mutable,
                pat: inner,
            } => self.reference_pattern(pat, mutable, inner, input, mode)?,
            _ => return Err(self.error(pat, UNSUPPORTED)),
        };
        if let PKind::Const(_) | PKind::Text(_) = kind {
            let in_const = self.const_context();
            self.pp.consts.push((id, in_const));
        }
        self.set(id, pat, input, kind);
        Ok(())
    }

    /// A binding `[ref] [mut] name [@ sub]`. From edition 2024 a qualifier
    /// needs the move default binding mode; before it, `ref` and `ref mut`
    /// bind explicitly and `mut` resets the mode to move (rustc's RFC 2005
    /// rules by the pattern's edition).
    #[allow(clippy::too_many_arguments)]
    fn binding(
        &mut self,
        pat: NodeId,
        name: crate::lexer::Span,
        (mutable, by_ref): (bool, bool),
        sub: Option<NodeId>,
        input: T,
        mode: Mode,
        id: u32,
    ) -> TResult<()> {
        if (mutable || by_ref) && mode != Mode::Move && self.at_least_2024(pat) {
            return Err(self.error(pat, QUALIFIER));
        }
        let capture = match (by_ref, mutable, mode) {
            (true, false, _) => Capture::Ref,
            (true, true, _) => Capture::RefMut,
            (false, _, Mode::Move) | (false, true, _) => Capture::Value,
            (false, _, Mode::Ref) => Capture::Ref,
            (false, _, Mode::RefMut) => Capture::RefMut,
        };
        let (local, region) = match capture {
            Capture::Value => (input, NONE),
            Capture::Ref | Capture::RefMut => {
                self.packed_binding(pat);
                let region = self.fresh_region(pat, "pattern-borrow");
                let shape = Shape::Reference(capture == Capture::RefMut, region, input);
                let local = self.inf.shape(shape);
                // A known capture type is interned at its selection
                // (fixture `slices/condition-chain`).
                let _ = self.inf.resolve(local, &mut self.cx.out.types);
                (local, region.raw())
            }
        };
        let text = self.field_text(name).to_owned();
        let name_id = self.cx.k.names.find(&text).map_or(NONE, |n| n.0);
        let key = node_key(self.file, pat.index());
        let def = match self.cx.def_at.get(&key) {
            Some(&def) => {
                self.locals.insert(def, local);
                self.bindings.push((def, local));
                self.pp.names.insert(name_id, (def, local));
                def
            }
            None => {
                let Some(&(def, first)) = self.pp.names.get(&name_id) else {
                    return Err(self.error(pat, UNSUPPORTED));
                };
                // A later alternative's capture type is its own type
                // before it joins the first alternative's.
                // The first alternative's type is interned before it.
                let _ = self.inf.resolve(first, &mut self.cx.out.types);
                let _ = self.inf.resolve(local, &mut self.cx.out.types);
                self.unify_binding(pat, first, local)?;
                def
            }
        };
        self.fact(pat, super::body::PFact::Binding(def));
        let sub_id = match sub {
            Some(sub) => {
                let child = self.alloc_pats(1);
                self.select(sub, input, mode, child)?;
                child
            }
            None => NONE,
        };
        let kind = PKind::Bind {
            def,
            local: self.pp_local(def, local),
            mutable: mutable && !by_ref,
            capture,
            region,
            sub: sub_id,
        };
        self.set(id, pat, input, kind);
        Ok(())
    }

    /// The local type a binding record shows: its definition's first.
    fn pp_local(&self, def: u32, local: T) -> T {
        self.locals.get(&def).copied().unwrap_or(local)
    }

    /// Unifies a later alternative's binding type with the first's: equal
    /// up to the outermost reference region, which becomes a pending
    /// region equality.
    fn unify_binding(&mut self, pat: NodeId, first: T, local: T) -> TResult<()> {
        let a = self.inf.shallow(first);
        let b = self.inf.shallow(local);
        if let (View::Reference(m1, r1, x), View::Reference(m2, r2, y)) =
            (self.view(a), self.view(b))
            && m1 == m2
        {
            if r1 != r2 {
                self.push_region(RegionRecord::Equal {
                    body: (self.file, self.root.index()),
                    left: r1.raw(),
                    right: r2.raw(),
                });
            }
            return self.unify(pat, x, y);
        }
        self.unify(pat, first, local)
    }

    /// A literal pattern: a scalar singleton range. Text literals are
    /// later work.
    fn literal_pattern(&mut self, pat: NodeId, lit: LitId, input: T) -> TResult<PKind> {
        if matches!(
            self.ast.literal(lit),
            LitValue::Str(_) | LitValue::ByteStr(_) | LitValue::CStr(_)
        ) {
            self.text_pattern_type(pat, lit, input)?;
            return Ok(PKind::Text(lit));
        }
        let t = self.literal_at(pat, lit, input)?;
        let end = End::Lit {
            node: pat,
            lit,
            negated: false,
        };
        Ok(self.push_range(pat, t, end, end, false))
    }

    /// Checks a text literal pattern against its input, which it matches
    /// without dereferencing: a string needs `&str`, a byte string of `N`
    /// bytes `&[u8; N]` or `&[u8]` (fixtures `text/reject-byte-length`,
    /// `text/reject-string-nested-ref`).
    fn text_pattern_type(&mut self, pat: NodeId, lit: LitId, input: T) -> TResult<()> {
        let expected = match *self.ast.literal(lit) {
            LitValue::Str(_) => T::canon(ty::STR),
            LitValue::ByteStr(text) => {
                let file = &self.cx.k.files[self.file as usize];
                let len = file.ast.text(&file.text, text).len() as u64;
                T::canon(self.cx.out.types.intern(ty::TyKind::array(ty::U8, len)))
            }
            _ => return Err(self.error(pat, UNSUPPORTED)),
        };
        // The literal's own type, `&'static` text (fixtures
        // `text/accept-conditional`, `text/accept-byte-slice`).
        self.static_ref(expected.as_canon().expect("a canonical text type"));
        let mut shallow = self.inf.shallow(input);
        // An input standing for a pending projection takes its normal form
        // first (rustc resolves the expected type structurally: std's
        // `match fields.nth(1) { Some(b"") => .. }` over `SplitN`'s
        // `Item`, `&[u8]`).
        if self.inf.has_projection_work() && matches!(self.view(shallow), View::Var(_)) {
            self.normalize_projections()?;
            shallow = self.inf.shallow(input);
        }
        // A string relates its own type to an open input, whose region the
        // body infers (`string-inputs/pattern`: a borrowed `T: Arg<'a>`
        // result); a byte string reads its input's shape first.
        let bytes = matches!(self.view(expected), View::Array(..));
        if bytes {
            self.input_shape(shallow)?;
            shallow = self.inf.shallow(shallow);
        }
        if let View::Var(var) = self.view(shallow)
            && self.inf.var_kind(var) == super::infer::VarKind::General
        {
            if bytes {
                return Err(self.error(pat, super::ANNOTATIONS_NEEDED));
            }
            let region = self.fresh_region(pat, "inference");
            let text = self.cx.out.types.intern(ty::TyKind::Reference {
                mutable: false,
                region,
                referent: ty::STR,
            });
            return self.unify(pat, shallow, T::canon(text));
        }
        let View::Reference(false, _, referent) = self.view(shallow) else {
            return Err(self.error(pat, INCOMPATIBLE));
        };
        let mut referent = self.inf.shallow(referent);
        // So does a referent standing for one (rustc resolves the
        // expected reference's referent structurally before it decides
        // between the array and the slice: `match name.get(..3) {
        // Some(b"pld") => .. }`, `&<RangeTo<usize> as
        // SliceIndex<[u8]>>::Output`).
        if self.inf.has_projection_work()
            && let View::Var(var) = self.view(referent)
            && self.inf.pending_projection_of(var).is_some()
        {
            self.normalize_projections()?;
            referent = self.inf.shallow(referent);
        }
        // A byte-string pattern also resolves an open referent constrained
        // by a trait goal (`match name.as_ref() { b"plist" => .., b"dict" => .. }`
        // where `LocalName: AsRef<[u8]>`) before deciding between `&[u8]`
        // and `&[u8; N]`.
        if bytes {
            self.input_shape(referent)?;
            referent = self.inf.shallow(referent);
        }
        // The element type of the input may still be open (`&[0; 2]`): the
        // literal decides it.
        match self.view(referent) {
            View::Slice(elem) if bytes => {
                self.unify(pat, elem, T::canon(ty::U8))?;
                let slice = self.cx.out.types.intern(ty::TyKind::Slice(ty::U8));
                self.static_ref(slice);
                Ok(())
            }
            _ => self.unify(pat, referent, expected),
        }
    }

    /// The type of a literal endpoint against the pattern's input.
    fn literal_at(&mut self, node: NodeId, lit: LitId, input: T) -> TResult<T> {
        let t = self.literal(node, lit, Expect::Has(input))?;
        self.record(node, t);
        // The scrutinee's type is known by now, whatever decided it.
        let input = self.inf.shallow(input);
        self.unify(node, input, t)?;
        Ok(t)
    }

    /// `-literal`.
    fn negative_pattern(&mut self, pat: NodeId, operand: NodeId, input: T) -> TResult<PKind> {
        let end = self.negative_end(pat, operand, input)?;
        Ok(self.push_range(pat, input, end, end, false))
    }

    fn negative_end(&mut self, node: NodeId, operand: NodeId, input: T) -> TResult<End> {
        let inner = self.ungroup(operand);
        let Kind::Literal(lit) = self.ast.node(inner).kind else {
            return Err(self.error(node, UNSUPPORTED));
        };
        let t = self.literal_at(inner, lit, input)?;
        if inner != operand {
            self.record(operand, t);
        }
        // A `no_core` crate's negative literal owes `neg`.
        self.source_operator(node, super::opcall::LANG_NEG)?;
        self.negate_literal(operand);
        self.check_class(node, t, OpClass::Signed, Operator::Unary)?;
        self.fact(
            node,
            super::body::PFact::Unary {
                negate: true,
                operand: t,
                literal: true,
            },
        );
        self.record(node, t);
        Ok(End::Lit {
            node: inner,
            lit,
            negated: true,
        })
    }

    /// A range endpoint: a literal, a negated literal or a named scalar
    /// constant.
    fn range_end(&mut self, node: NodeId, input: T) -> TResult<End> {
        let inner = self.ungroup(node);
        match self.ast.node(inner).kind {
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. }
                if self.cx.reference(self.file, inner, Ns::Value).is_none()
                    && self.assoc_path(inner) =>
            {
                let (id, _) = self.assoc_value(inner, input)?;
                Ok(End::Const(id))
            }
            Kind::Name | Kind::Path { .. } => {
                match self.cx.reference(self.file, inner, Ns::Value) {
                    Some(def) if self.cx.k.defs[def as usize].kind == DefKind::Const => {
                        self.constant_type(inner, def, input)?;
                        Ok(End::Const(def))
                    }
                    _ => Err(self.error(inner, RANGE_END)),
                }
            }
            Kind::Literal(lit) => {
                self.literal_at(inner, lit, input)?;
                Ok(End::Lit {
                    node: inner,
                    lit,
                    negated: false,
                })
            }
            Kind::Unary {
                op: UnOp::Negate,
                operand,
            } => self.negative_end(inner, operand, input),
            _ => Err(self.error(node, UNSUPPORTED)),
        }
    }

    fn range_pattern(
        &mut self,
        pat: NodeId,
        start: Option<NodeId>,
        end: Option<NodeId>,
        inclusive: bool,
        input: T,
    ) -> TResult<PKind> {
        // An obsolete `a...b` lints as typing reaches it.
        if inclusive && self.cx.deprecated.is_some() && self.ast.is_ellipsis_range(pat) {
            let text = &self.cx.k.files[self.file as usize].text;
            let site = super::foreign::UnsafeLint {
                file: self.file,
                def: self.def,
                root: self.root.index(),
                node: pat.index(),
                offset: self.ast.ellipsis_offset(text, pat),
            };
            self.cx.site_lint(site, super::SiteLint::EllipsisRange)?;
        }
        let lo = match start {
            Some(node) => self.range_end(node, input)?,
            None => End::Min,
        };
        let hi = match end {
            Some(node) => self.range_end(node, input)?,
            None => End::Max,
        };
        if self.inf.shallow(input) == T::canon(ty::BOOL) {
            return Err(self.error(pat, BOOL_RANGE));
        }
        let exclusive = !inclusive && end.is_some();
        Ok(self.push_range(pat, input, lo, hi, exclusive))
    }

    fn push_range(&mut self, node: NodeId, ty: T, lo: End, hi: End, exclusive: bool) -> PKind {
        let id = self.pp.ranges.len() as u32;
        self.pp.ranges.push(PRange {
            node,
            ty,
            lo,
            hi,
            exclusive,
        });
        PKind::Range(id)
    }

    /// Whether pattern `pat`'s span edition is 2024 or later (rustc's
    /// `pat.span`): its binding modifiers and reference patterns may
    /// not meet a by-reference default binding mode.
    fn at_least_2024(&self, pat: NodeId) -> bool {
        let lo = self.ast.node(pat).span.lo;
        self.cx.edition_at(self.file, lo).at_least_2024()
    }

    /// `&pat` or `&mut pat`: an explicit dereference in move mode. Before
    /// edition 2024 it may meet a by-reference default mode, which it
    /// resets to move.
    fn reference_pattern(
        &mut self,
        pat: NodeId,
        mutable: bool,
        inner: NodeId,
        input: T,
        mode: Mode,
    ) -> TResult<PKind> {
        if mode != Mode::Move && self.at_least_2024(pat) {
            return Err(self.error(pat, REF_PATTERN_MODE));
        }
        let shallow = self.inf.shallow(input);
        let referent = match self.view(shallow) {
            View::Reference(m, _, referent) if m == mutable => referent,
            View::Reference(..) => return Err(self.error(pat, REF_PATTERN_MUT)),
            View::Var(_) => {
                if self.pending_projection(shallow) {
                    self.pattern_shapes
                        .push((shallow, PatShape::Reference(mutable)));
                }
                let referent = self.inf.new_var(super::infer::VarKind::General);
                let region = self.fresh_region(pat, "pattern-input");
                let t = self.inf.shape(Shape::Reference(mutable, region, referent));
                self.unify(pat, input, t)?;
                referent
            }
            _ => return Err(self.error(pat, REF_PATTERN_TYPE)),
        };
        let child = self.alloc_pats(1);
        self.select_referent(inner, referent, Mode::Move, child)?;
        Ok(PKind::Deref {
            mutable,
            implicit: false,
            pat: child,
        })
    }

    /// `p0 | .. | pN`: each alternative against the same input.
    fn or_pattern(
        &mut self,
        _pat: NodeId,
        children: ListId,
        input: T,
        mode: Mode,
    ) -> TResult<PKind> {
        let alts = self.active_list(children);
        let first_pat = self.alloc_pats(alts.len());
        let first = self.pp.alts.len() as u32;
        self.pp
            .alts
            .extend((0..alts.len() as u32).map(|at| first_pat + at));
        let end = self.pp.alts.len() as u32;
        for (at, &alt) in alts.iter().enumerate() {
            self.select(alt, input, mode, first_pat + at as u32)?;
        }
        Ok(PKind::Or { first, end })
    }

    /// Allocates field edges and their patterns, then selects each child.
    fn fields(&mut self, children: &[Selected], mode: Mode) -> TResult<(u32, u32)> {
        let first_pat = self.alloc_pats(children.len());
        let first = self.pp.fields.len() as u32;
        for (at, &(_, sel, _)) in children.iter().enumerate() {
            self.pp.fields.push(PField {
                sel,
                pat: first_pat + at as u32,
            });
        }
        let end = self.pp.fields.len() as u32;
        for (at, &(child, _, t)) in children.iter().enumerate() {
            self.select(child, t, mode, first_pat + at as u32)?;
        }
        Ok((first, end))
    }

    /// Unifies a constructor pattern's input with the variant's aggregate
    /// and returns the aggregate's type arguments: those the path `named`
    /// writes (`S::<u8, _> { .. }`, `E::V::<T>(_)`, `E::<T>::V`) and
    /// inferred ones. No path is `named` when the constructor was found
    /// through a type the input already has.
    fn constructor(
        &mut self,
        pat: NodeId,
        variant: u32,
        named: Option<(NodeId, u32)>,
        input: T,
    ) -> TResult<Vec<T>> {
        self.cx.ready_variant(variant)?;
        let v = self.cx.out.records.variants[variant as usize];
        let a = self.cx.out.records.adts[v.adt as usize];
        let (def, args) = match self.cx.out.types.kind(a.ty) {
            ty::TyKind::Adt { def, args, .. } => (def, args),
            _ => (NONE, ty::List::EMPTY),
        };
        let count = if def == NONE {
            0
        } else {
            self.cx.params_of(def).len()
        };
        let targs: Vec<T> = match named {
            Some((path, selected)) if count > 0 && self.writes_args(path, selected) => {
                self.value_targs_of(path, selected, def)?
            }
            _ => (0..count)
                .map(|_| self.inf.new_var(super::infer::VarKind::General))
                .collect(),
        };
        let expected = if count == 0 {
            T::canon(a.ty)
        } else {
            self.inf.adt(def, args, &targs)
        };
        self.unify(pat, input, expected)?;
        self.fact(pat, super::body::PFact::Aggregate(variant));
        if def != NONE {
            self.region_fields(pat, input, def);
        }
        Ok(targs)
    }

    /// A pattern field's type under its aggregate's arguments.
    fn field_type(&mut self, field: u32, targs: &[T]) -> T {
        let template = self.cx.out.records.fields[field as usize].ty;
        self.inf
            .instantiate(&mut self.cx.out.types, template, targs)
    }

    /// The constructor a `Self`-rooted pattern path `path` names in an
    /// impl, its input the impl's `Self` type.
    fn self_pattern(
        &mut self,
        pat: NodeId,
        path: NodeId,
        input: T,
        ns: Ns,
    ) -> TResult<Option<u32>> {
        let Some((def, template)) = self.self_constructor(path, ns)? else {
            return Ok(None);
        };
        self.unify(pat, input, T::canon(template))?;
        Ok(Some(def))
    }

    /// The constructor a pattern path through a type alias names
    /// ([`Body::alias_constructor`]), the aliased type the pattern's
    /// input. `None` for another path.
    fn alias_pattern(
        &mut self,
        pat: NodeId,
        path: NodeId,
        input: T,
        ns: Ns,
    ) -> TResult<Option<u32>> {
        let Some((def, t)) = self.alias_constructor(path, ns)? else {
            return Ok(None);
        };
        self.unify(pat, input, t)?;
        Ok(Some(def))
    }

    /// The constructor a pattern path names through an impl's `Self` or a
    /// type alias, its type the pattern's input.
    fn relative_pattern(
        &mut self,
        pat: NodeId,
        path: NodeId,
        input: T,
        ns: Ns,
    ) -> TResult<Option<u32>> {
        if let Some(def) = self.self_pattern(pat, path, input, ns)? {
            return Ok(Some(def));
        }
        if let Some(def) = self.alias_pattern(pat, path, input, ns)? {
            return Ok(Some(def));
        }
        // A record pattern's associated type (`Self::Record { .. }`).
        if ns != Ns::Type {
            return Ok(None);
        }
        let Some((def, t)) = self.projected_constructor(path)? else {
            return Ok(None);
        };
        self.unify(pat, input, t)?;
        Ok(Some(def))
    }

    /// The variant a value path names, if it is a constructor.
    pub(super) fn variant_of_def(&self, def: u32) -> Option<u32> {
        match self.cx.k.defs[def as usize].kind {
            DefKind::Constructor | DefKind::Variant | DefKind::Struct => {
                self.cx.out.records.variant_of.get(&def).copied()
            }
            _ => None,
        }
    }

    /// Whether value path `node` (unresolved by name) names an associated
    /// constant: its last name is some associated constant's, and a
    /// type-qualified path's type is no enum with such a variant.
    fn assoc_path(&self, node: NodeId) -> bool {
        let k = self.cx.k;
        let Some(name) = self.assoc_name(node) else {
            return false;
        };
        match self.ast.node(node).kind {
            Kind::Qualified {
                trait_path: None,
                ty,
                ..
            } => !self
                .cx
                .reference(self.file, ty, Ns::Type)
                .is_some_and(|def| {
                    k.defs[def as usize].kind == DefKind::Enum
                        && k.members_of(def)
                            .and_then(|scope| {
                                k.binding(scope, Ns::Value, crate::names::intern::NameId(name))
                            })
                            .is_some_and(|b| self.variant_of_def(b.def).is_some())
                }),
            _ => true,
        }
    }

    /// The name ID of value path `node`'s last name when some associated
    /// constant has it.
    fn assoc_name(&self, node: NodeId) -> Option<u32> {
        let k = self.cx.k;
        let last = match self.ast.node(node).kind {
            Kind::Qualified { rest, .. } => rest,
            Kind::Path { segments, .. } => NodeId::from_index(*self.ast.list(segments).last()?),
            _ => return None,
        };
        let last = match self.ast.node(last).kind {
            Kind::Applied { base, .. } => base,
            _ => last,
        };
        if !matches!(self.ast.node(last).kind, Kind::Name) {
            return None;
        }
        let text = &k.files[self.file as usize].text[self.ast.node(last).span.range()];
        let text = text.strip_prefix("r#").unwrap_or(text);
        let name = k.names.find(text)?.0;
        // The published primitive constants (`u8::MAX`, `f32::MIN`): a
        // primitive base's own (an integer has no `MIN`).
        let primitive = matches!(text, "MAX" | "MIN")
            && k.library.primitive_max[1] != NONE
            && (text == "MAX" || self.primitive_min_base(node));
        (primitive
            || self.cx.out.traits.consts_by_name.contains_key(&name)
            || self.cx.out.inherent.const_names.contains_key(&name))
        .then_some(name)
    }

    /// Whether type-relative path `node` (`T::MIN`) may name a published
    /// primitive `MIN`: its base is no primitive, or one with a `MIN`
    /// (`char` and the floats).
    fn primitive_min_base(&self, node: NodeId) -> bool {
        let key = node_key(self.file, node.index());
        match self.cx.drops.associated.get(&key) {
            Some(&base) if self.cx.k.defs[base as usize].kind == DefKind::Primitive => {
                let ty = self.cx.out.def_ty[base as usize];
                self.cx.primitive_max_of(ty, true).is_some()
            }
            _ => true,
        }
    }

    /// An associated constant used as a pattern: typed as a value path,
    /// its use selected and evaluated after typing like a named
    /// constant's (a pseudo constant past the definitions).
    fn assoc_pattern(&mut self, pat: NodeId, input: T) -> TResult<PKind> {
        let (id, ty) = self.assoc_value(pat, input)?;
        self.constant_structural(pat, ty)?;
        if super::constval::unsized_referent(self.cx, ty) {
            return Err(self.error(pat, UNSIZED_CONSTANT));
        }
        if !super::select::ScalarClass::has(ty) {
            return Ok(PKind::Const(id));
        }
        let end = End::Const(id);
        Ok(self.push_range(pat, input, end, end, false))
    }

    /// Types associated constant path `node` against `input`: its pseudo
    /// constant and closed type.
    fn assoc_value(&mut self, node: NodeId, input: T) -> TResult<(u32, TyId)> {
        let t = match self.typed_path.take() {
            Some((typed, t)) if typed == node => t,
            _ => self.path(node)?,
        };
        let key = crate::names::node_key(self.file, node.index());
        let def = match self
            .cx
            .refs
            .get(&super::ref_key(self.file, node.index(), Ns::Value))
        {
            // A primitive constant is a named constant with its value.
            Some(&def) if self.cx.primitive_const(def).is_some() => {
                let ty = self.constant_type(node, def, input)?;
                return Ok((def, ty));
            }
            Some(&def) if self.cx.const_owner(def).is_some() => def,
            _ => return Err(self.error(node, NOT_CONSTRUCTOR)),
        };
        // A caller's symbolic assumption of the constant's trait (one
        // naming a parameter or a lifetime) cannot supply a value; a
        // concrete one (`where S: A`) leaves the impl's.
        let traits = &self.cx.out.traits;
        let owner = match (traits.member_of.get(&def), traits.impl_member.get(&def)) {
            (Some(&t), _) => Some(traits.decls[t as usize].def),
            (_, Some(&i)) => Some(traits.impls[i as usize].tref.def),
            _ => None,
        };
        if let Some(trait_def) = owner {
            let env = self.env();
            let types = &self.cx.out.types;
            if env.iter().any(|a| {
                a.def == trait_def
                    && (a.args != super::ty::List::EMPTY
                        || types
                            .list(a.targs)
                            .iter()
                            .any(|&t| types.has_params(t) || types.names_lifetime(t)))
            }) {
                return Err(self.error(node, SYMBOLIC));
            }
        }
        // A trait's constant over an inferred `Self` (`A::C`) takes the
        // scrutinee's type, as the expected type of rustc's path pattern.
        if self.inf.resolve(t, &mut self.cx.out.types).is_none() {
            self.unify(node, input, t)?;
            self.normalize_projections()?;
        }
        let ty = match self.inf.resolve(t, &mut self.cx.out.types) {
            Some(ty) => ty,
            None => match self.cx.out.def_ty[def as usize] {
                ty if ty != NONE && !self.cx.out.types.has_params(ty) => ty,
                _ => return Err(self.error(node, UNSUPPORTED)),
            },
        };
        self.record(node, T::canon(ty));
        self.unify_value(node, input, ty)?;
        let id = (self.cx.k.defs.len() + self.cx.consts.pattern_keys.len()) as u32;
        self.cx.consts.pattern_keys.push(key);
        Ok((id, ty))
    }

    /// A named constant's declared type as the pattern's input; endpoints
    /// do not coerce.
    fn constant_type(&mut self, node: NodeId, def: u32, input: T) -> TResult<TyId> {
        let ty = self.cx.out.def_ty[def as usize];
        if ty == NONE {
            return Err(self.error(node, UNSUPPORTED));
        }
        self.record(node, T::canon(ty));
        self.unify_value(node, input, ty)?;
        Ok(ty)
    }

    /// Unifies a value pattern's input with a constant's type up to the
    /// regions of its references: the constant's storage lifetime is not
    /// imposed on the input.
    fn unify_value(&mut self, node: NodeId, input: T, ty: TyId) -> TResult<()> {
        let mut input = input;
        let mut ty = ty;
        loop {
            let ty::TyKind::Reference {
                mutable, referent, ..
            } = self.cx.out.types.kind(ty)
            else {
                return self.unify_shape(node, input, ty);
            };
            let shallow = self.inf.shallow(input);
            match self.view(shallow) {
                View::Reference(m, _, inner) if m == mutable => {
                    input = inner;
                    ty = referent;
                }
                _ => return self.unify_shape(node, input, ty),
            }
        }
    }

    /// Unifies an input with a constant's type: a known input may differ
    /// in the regions of nested references (fixture `text/accept-tuple`).
    fn unify_shape(&mut self, node: NodeId, input: T, ty: TyId) -> TResult<()> {
        if let Some(known) = self.inf.resolve(input, &mut self.cx.out.types)
            && self.same_shape(T::canon(known), T::canon(ty))
        {
            return Ok(());
        }
        self.unify(node, input, T::canon(ty))
    }

    /// A unit struct or unit variant path, or a named scalar constant.
    fn path_pattern(
        &mut self,
        pat: NodeId,
        def: u32,
        named: Option<NodeId>,
        input: T,
    ) -> TResult<PKind> {
        if self.cx.k.defs[def as usize].kind == DefKind::Const {
            let ty = self.constant_type(pat, def, input)?;
            self.constant_structural(pat, ty)?;
            if super::constval::unsized_referent(self.cx, ty) {
                return Err(self.error(pat, UNSIZED_CONSTANT));
            }
            if !super::select::ScalarClass::has(ty) {
                return Ok(PKind::Const(def));
            }
            let end = End::Const(def);
            return Ok(self.push_range(pat, input, end, end, false));
        }
        let Some(variant) = self.variant_of_def(def) else {
            return Err(self.error(pat, NOT_CONSTRUCTOR));
        };
        self.constructor(pat, variant, named.map(|path| (path, def)), input)?;
        self.constructor_form(pat, variant, AdtShape::Unit)?;
        // An empty product's edge range starts at the current edge count.
        let at = self.pp.fields.len() as u32;
        Ok(PKind::Product {
            variant,
            first: at,
            end: at,
        })
    }

    /// Requires the constructor of `variant` to have the form `shape`,
    /// unit or tuple, its pattern `pat` is written in. A record has no
    /// constructor in the value namespace.
    fn constructor_form(&self, pat: NodeId, variant: u32, shape: AdtShape) -> TResult<()> {
        match self.cx.out.records.variants[variant as usize].shape {
            found if found == shape => Ok(()),
            AdtShape::Unit | AdtShape::Tuple => Err(self.error(pat, CONSTRUCTOR_FORM)),
            _ => Err(self.error(pat, NOT_CONSTRUCTOR)),
        }
    }

    /// `Path(p0, .., pN)` of a tuple struct or tuple variant.
    fn tuple_struct_pattern(
        &mut self,
        pat: NodeId,
        path: NodeId,
        children: ListId,
        input: T,
        mode: Mode,
    ) -> TResult<PKind> {
        let children = self.active_list(children);
        let (variant, selected) = self.tuple_struct_fields(pat, path, &children, input)?;
        for &(child, sel, _) in &selected {
            if let FieldSel::Nominal(field) = sel {
                self.fact(child, super::body::PFact::Field(field));
            }
        }
        let adt = self.cx.out.records.variants[variant as usize].adt;
        let (first, end) = self.packed_fields(adt, &selected, mode)?;
        Ok(PKind::Product {
            variant,
            first,
            end,
        })
    }

    /// The variant that `path` names in `node`, `Path(p0, .., pN)` of
    /// `children` for an input of type `input`, and each child's field and
    /// type: the path names it itself ([`Body::constructor`]) or through
    /// `input`.
    fn tuple_struct_fields(
        &mut self,
        node: NodeId,
        path: NodeId,
        children: &[NodeId],
        input: T,
    ) -> TResult<(u32, Vec<Selected>)> {
        let (def, named) = match self.ast.node(path).kind {
            Kind::Qualified { .. } => (self.qualified_def(node, path, input, Ns::Value)?, None),
            _ => match self.cx.reference(self.file, path, Ns::Value) {
                Some(def) => (def, Some((path, def))),
                None => match self.relative_pattern(node, path, input, Ns::Value)? {
                    Some(def) => (def, None),
                    None => return Err(self.error(node, NOT_CONSTRUCTOR)),
                },
            },
        };
        let Some(variant) = self.variant_of_def(def) else {
            return Err(self.error(node, NOT_CONSTRUCTOR));
        };
        let targs = self.constructor(node, variant, named, input)?;
        self.constructor_form(node, variant, AdtShape::Tuple)?;
        self.list_read_storage(input);
        let v = self.cx.out.records.variants[variant as usize];
        let mut selected = Vec::new();
        for (child, at) in self.positions(node, children, (v.count, FIELD_COUNT))? {
            let field = v.first + at;
            if !self.field_accessible(field) {
                return Err(self.error(child, super::aggr::PRIVATE_FIELD));
            }
            let ty = self.field_type(field, &targs);
            selected.push((child, FieldSel::Nominal(field), ty));
        }
        Ok((variant, selected))
    }

    /// The type of destructuring assignee `node`, `Path(..)` of
    /// `components`, and each component's, as the pattern's, or `None`
    /// when `path` names no tuple constructor that every value of its type
    /// has.
    pub(super) fn constructor_assignee(
        &mut self,
        node: NodeId,
        path: NodeId,
        components: &[NodeId],
    ) -> TResult<Option<(T, Vec<T>)>> {
        let input = self.inf.new_var(super::infer::VarKind::General);
        let (variant, selected) = match self.tuple_struct_fields(node, path, components, input) {
            Ok(found) => found,
            Err(error) if error.message == NOT_CONSTRUCTOR => return Ok(None),
            Err(error) => return Err(error),
        };
        let v = self.cx.out.records.variants[variant as usize];
        if self.cx.out.records.adts[v.adt as usize].count > 1 {
            return Ok(None);
        }
        // The path is an expression's: the constructor's item, whose result
        // names the type's lifetimes.
        self.cx.ready_constructor(v.ctor)?;
        let value = self.inf.shallow(input);
        let args: Vec<T> = match self.view(value) {
            View::Adt(_, args) => {
                let types = &self.cx.out.types;
                let count = self.inf.child_count(args, types);
                (0..count)
                    .map(|at| self.inf.child(args, types, at))
                    .collect()
            }
            _ => Vec::new(),
        };
        let item = self.cx.out.def_ty[v.ctor as usize];
        let item = self.inf.instantiate(&mut self.cx.out.types, item, &args);
        self.record(path, item);
        let View::FnItem(_, sig, _) = self.view(item) else {
            return Ok(None);
        };
        let signature = self.instantiate_call(node, sig);
        let View::Function { result, .. } = self.view(signature) else {
            return Ok(None);
        };
        self.unify(node, input, result)?;
        Ok(Some((result, selected.into_iter().map(|s| s.2).collect())))
    }

    /// `(p0, .., pN)` of a tuple: each element at its index.
    fn tuple_pattern(
        &mut self,
        pat: NodeId,
        children: ListId,
        input: T,
        mode: Mode,
    ) -> TResult<PKind> {
        let children = self.active_list(children);
        let shallow = self.inf.shallow(input);
        let elems: Vec<T> = match self.view(shallow) {
            View::Tuple(list) => {
                let types = &self.cx.out.types;
                let n = self.inf.child_count(list, types);
                (0..n).map(|at| self.inf.child(list, types, at)).collect()
            }
            View::Var(_) => {
                // Without a rest pattern the arity decides the tuple.
                if children.iter().any(|&c| self.is_rest(c)) {
                    return Err(self.error(pat, super::ANNOTATIONS_NEEDED));
                }
                if self.pending_projection(shallow) {
                    self.pattern_shapes
                        .push((shallow, PatShape::Tuple(children.len() as u32)));
                }
                let vars: Vec<T> = children
                    .iter()
                    .map(|_| self.inf.new_var(super::infer::VarKind::General))
                    .collect();
                let tuple = self.inf.tuple(&vars);
                self.unify(pat, input, tuple)?;
                vars
            }
            _ => return Err(self.error(pat, TUPLE_TYPE)),
        };
        let mut selected = Vec::new();
        for (child, at) in self.positions(pat, &children, (elems.len() as u32, TUPLE_COUNT))? {
            self.fact(child, super::body::PFact::Field(at));
            selected.push((child, FieldSel::Tuple(at), elems[at as usize]));
        }
        let (first, end) = self.fields(&selected, mode)?;
        Ok(PKind::Product {
            variant: NONE,
            first,
            end,
        })
    }

    fn is_rest(&self, pat: NodeId) -> bool {
        matches!(self.ast.node(pat).kind, Kind::RestPattern)
            || super::destructure::is_rest(self.ast, pat)
    }

    /// The rest pattern of a slice element, possibly bound: `..` or
    /// `name @ ..`.
    fn rest_of(&self, pat: NodeId) -> Option<NodeId> {
        let pat = self.ungroup(pat);
        match self.ast.node(pat).kind {
            Kind::RestPattern => Some(pat),
            Kind::Binding { sub: Some(sub), .. } => {
                let sub = self.ungroup(sub);
                self.is_rest(sub).then_some(sub)
            }
            _ => None,
        }
    }

    /// The written subpatterns of a positional pattern and the field index
    /// each selects, around at most one `..`.
    fn positions(
        &self,
        pat: NodeId,
        children: &[NodeId],
        (count, message): (u32, &'static str),
    ) -> TResult<Vec<(NodeId, u32)>> {
        let rests = children.iter().filter(|&&c| self.is_rest(c)).count();
        let written = (children.len() - rests) as u32;
        if rests > 1 {
            return Err(self.error(pat, UNSUPPORTED));
        }
        if (rests == 0 && written != count) || written > count {
            return Err(self.error(pat, message));
        }
        let mut out = Vec::with_capacity(written as usize);
        let mut at = 0u32;
        for &child in children {
            if self.is_rest(child) {
                at = count - (written - at);
                continue;
            }
            out.push((child, at));
            at += 1;
        }
        Ok(out)
    }

    /// `[p0, .., pN]` against an array (a product) or a slice.
    fn slice_pattern(
        &mut self,
        pat: NodeId,
        children: ListId,
        input: T,
        mode: Mode,
    ) -> TResult<PKind> {
        let children = self.active_list(children);
        let rests: Vec<usize> = (0..children.len())
            .filter(|&at| self.rest_of(children[at]).is_some())
            .collect();
        if rests.len() > 1 {
            return Err(self.error(children[rests[1]], MULTIPLE_RESTS));
        }
        let rest = rests.first().copied();
        let written = (children.len() - rests.len()) as u64;
        let mut shallow = self.inf.shallow(input);
        // A scrutinee that is a pending projection (a projected tail
        // field, `&s.tail` of `tail: T::Out`) normalizes first: its
        // definition may be a slice (`different-length`).
        if matches!(self.view(shallow), View::Var(_)) && self.pending_projection(shallow) {
            self.normalize_projections()?;
            shallow = self.inf.shallow(input);
        }
        // Only a `let` tells an open input that it is an array: another
        // pattern reads whether it is one or a slice.
        if !self.pp.local && matches!(self.view(shallow), View::Var(_)) {
            self.input_shape(shallow)?;
            shallow = self.inf.shallow(shallow);
            if matches!(self.view(shallow), View::Var(_)) {
                return Err(self.error(pat, super::ANNOTATIONS_NEEDED));
            }
        }
        // A length term (a generic call's inferred length) is a known
        // length once resolved; an open one takes the pattern's.
        let view = match self.view(shallow) {
            View::ArrayN(elem, len) => match self.view(len) {
                View::Len(len) => View::Array(elem, len),
                View::Var(_) if rest.is_none() => View::Var(0),
                other => other,
            },
            view => view,
        };
        let (elem, len) = match view {
            View::Array(elem, len) => (elem, Some(len)),
            View::Slice(elem) => (elem, None),
            View::Var(_) if rest.is_none() => {
                let elem = self.inf.new_var(super::infer::VarKind::General);
                let array = self.inf.shape(Shape::Array(elem, written));
                self.unify(pat, input, array)?;
                (elem, Some(written))
            }
            _ => return Err(self.error(pat, ARRAY_TYPE)),
        };
        if let Some(len) = len
            && (len < written || (rest.is_none() && len != written))
        {
            return Err(self.error(pat, ARRAY_LENGTH));
        }
        let prefix = rest.unwrap_or(children.len());
        let suffix = children.len() - prefix - usize::from(rest.is_some());
        let mut selected = Vec::new();
        for (at, &child) in children.iter().enumerate() {
            let (sel, t) = if Some(at) == rest {
                let Some(binding) = self.rest_binding(child) else {
                    continue;
                };
                let _ = binding;
                match len {
                    Some(len) => {
                        let lo = prefix as u32;
                        let hi = (len - suffix as u64) as u32;
                        let sub = self.inf.shape(Shape::Array(elem, u64::from(hi - lo)));
                        // A known subarray type is interned with its
                        // pattern, before its elements' captures
                        // (fixture `bindings/accept-array-rest`).
                        let _ = self.inf.resolve(sub, &mut self.cx.out.types);
                        (FieldSel::Subarray(lo, hi), sub)
                    }
                    None => {
                        let sub = self.inf.shape(Shape::Slice(elem));
                        (FieldSel::Subslice(prefix as u32, suffix as u32), sub)
                    }
                }
            } else if at < prefix {
                (FieldSel::Index(at as u32), elem)
            } else {
                let from_end = (children.len() - at) as u32;
                match len {
                    Some(len) => (FieldSel::Index((len - u64::from(from_end)) as u32), elem),
                    None => (FieldSel::FromEnd(from_end, written as u32), elem),
                }
            };
            selected.push((child, sel, t));
        }
        let (first, end) = self.fields(&selected, mode)?;
        Ok(match len {
            Some(_) => PKind::Product {
                variant: NONE,
                first,
                end,
            },
            None => PKind::Slice {
                minimum: written as u32,
                exact: rest.is_none(),
                first,
                end,
            },
        })
    }

    /// The binding of a slice rest `name @ ..`, or `None` for a bare `..`.
    fn rest_binding(&self, child: NodeId) -> Option<NodeId> {
        let pat = self.ungroup(child);
        matches!(self.ast.node(pat).kind, Kind::Binding { .. }).then_some(pat)
    }

    /// `Path { field: pat, shorthand, .. }` of a struct or variant.
    fn struct_pattern(
        &mut self,
        pat: NodeId,
        path: NodeId,
        fields: ListId,
        rest: bool,
        input: T,
        mode: Mode,
    ) -> TResult<PKind> {
        let (variant, selected) = self.written_fields(pat, path, fields, rest, input)?;
        for &(sub, sel, _) in &selected {
            if let FieldSel::Nominal(field) = sel {
                self.fact(sub, super::body::PFact::Field(field));
            }
        }
        let adt = self.cx.out.records.variants[variant as usize].adt;
        let (first, end) = self.packed_fields(adt, &selected, mode)?;
        Ok(PKind::Product {
            variant,
            first,
            end,
        })
    }

    /// The type of destructuring assignee `node`, `Path { .. }` of `fields`
    /// (others ignored when `open`), and each field's, as the pattern's, or
    /// `None` when `path` names no struct that every value of its type is.
    pub(super) fn record_assignee(
        &mut self,
        node: NodeId,
        path: NodeId,
        fields: ListId,
        open: bool,
    ) -> TResult<Option<(T, Vec<T>)>> {
        let input = self.inf.new_var(super::infer::VarKind::General);
        let (variant, selected) = match self.written_fields(node, path, fields, open, input) {
            Ok(found) => found,
            Err(error) if error.message == NOT_CONSTRUCTOR => return Ok(None),
            Err(error) => return Err(error),
        };
        let adt = self.cx.out.records.variants[variant as usize].adt;
        Ok((self.cx.out.records.adts[adt as usize].count == 1)
            .then(|| (input, selected.into_iter().map(|s| s.2).collect())))
    }

    /// The variant that `path` names in `pat`, `Path { field: sub, .. }`
    /// for an input of type `input`, and each written field and its type,
    /// noted at its initializer.
    fn written_fields(
        &mut self,
        pat: NodeId,
        path: NodeId,
        fields: ListId,
        rest: bool,
        input: T,
    ) -> TResult<(u32, Vec<Selected>)> {
        let (def, named) = match self.cx.reference(self.file, path, Ns::Type) {
            Some(def) if self.variant_of_def(def).is_some() => (Some(def), Some((path, def))),
            _ if matches!(self.ast.node(path).kind, Kind::Qualified { .. }) => {
                (Some(self.qualified_def(pat, path, input, Ns::Type)?), None)
            }
            _ => (self.relative_pattern(pat, path, input, Ns::Type)?, None),
        };
        let Some(variant) = def.and_then(|def| self.variant_of_def(def)) else {
            return Err(self.error(pat, NOT_CONSTRUCTOR));
        };
        let targs = self.constructor(pat, variant, named, input)?;
        self.list_read_storage(input);
        let v = self.cx.out.records.variants[variant as usize];
        let mut selected: Vec<Selected> = Vec::new();
        // Marked per variant field (a scan per field was quadratic for
        // wide records).
        let mut seen = vec![false; v.count as usize];
        let mut written = 0u32;
        for field_node in self.active_list(fields) {
            let (name, sub) = match self.ast.node(field_node).kind {
                Kind::PatternField { name, pat } => (name, pat),
                Kind::FieldInit { name, value } => (name, value),
                Kind::Binding { name, .. } => (name, field_node),
                _ => return Err(self.error(field_node, UNSUPPORTED)),
            };
            let text = self.field_text(name).to_owned();
            let Some(field) = self.variant_field_at(variant, &text, name.lo) else {
                return Err(self.error(field_node, super::aggr::UNKNOWN_FIELD));
            };
            if std::mem::replace(&mut seen[(field - v.first) as usize], true) {
                return Err(self.error(field_node, DUPLICATE_FIELD));
            }
            written += 1;
            if !self.field_accessible(field) {
                return Err(self.error(field_node, super::aggr::PRIVATE_FIELD));
            }
            let ty = self.field_type(field, &targs);
            if sub != field_node {
                self.fact(field_node, super::body::PFact::Field(field));
                self.record(field_node, ty);
            }
            selected.push((sub, FieldSel::Nominal(field), ty));
        }
        // A union pattern selects exactly one field and reads it unless
        // it is a wildcard (rustc's E0784 and THIR `check_unsafety`).
        if self.cx.out.records.adts[v.adt as usize].is_union {
            if written != 1 {
                return Err(self.error(pat, UNION_FIELDS));
            }
            if rest {
                return Err(self.error(pat, UNION_REST));
            }
            if selected.iter().any(|&(sub, _, _)| self.reads_value(sub)) {
                self.unsafe_op(pat, super::foreign::UNION_PATTERN);
            }
        } else if !rest && (v.open || written < v.count) {
            let message = if v.open { OPEN_FIELDS } else { MISSING_FIELD };
            return Err(self.error(pat, message));
        }
        Ok((variant, selected))
    }

    /// Whether pattern `pat` reads its input: anything but a wildcard or
    /// an or-pattern of wildcards (groups aside).
    fn reads_value(&self, pat: NodeId) -> bool {
        let mut stack = vec![pat];
        while let Some(p) = stack.pop() {
            match self.ast.node(self.ungroup(p)).kind {
                Kind::Wildcard => {}
                Kind::Pattern {
                    flavor: crate::syntax::PatFlavor::Or,
                    children,
                    ..
                } => stack.extend(self.active_list(children)),
                _ => return true,
            }
        }
        false
    }

    /// The variant pattern `pat`'s type-relative path `path`, `<E>::Name`,
    /// names in namespace `ns`, `E` the pattern's input.
    fn qualified_def(&mut self, pat: NodeId, path: NodeId, input: T, ns: Ns) -> TResult<u32> {
        let Kind::Qualified {
            ty,
            trait_path: None,
            rest,
        } = self.ast.node(path).kind
        else {
            return Err(self.error(pat, NOT_CONSTRUCTOR));
        };
        if !matches!(self.ast.node(rest).kind, Kind::Name) {
            return Err(self.error(rest, SINGLE_VARIANT));
        }
        let t = self.annotation(ty)?;
        let Some((def, _)) = self.enum_member_in(path, t, rest, ns) else {
            return Err(self.error(pat, NOT_CONSTRUCTOR));
        };
        self.unify(pat, input, t)?;
        Ok(def)
    }

    /// The variant constructor a type-relative path `<E>::Name` names,
    /// recorded as the path's value reference, and the enum's type and
    /// const arguments, which the variant takes (`<E<_>>::V`,
    /// `<A<u16>>::V`).
    pub fn qualified_variant(&mut self, node: NodeId) -> TResult<(u32, Vec<T>)> {
        let (t, name) = self.qualified_prefix(node)?;
        self.enum_member(node, t, name)
    }

    /// The type `E` of a path `<E>::Name`, and its name.
    fn qualified_prefix(&mut self, node: NodeId) -> TResult<(T, NodeId)> {
        let Kind::Qualified {
            ty,
            trait_path: None,
            rest,
        } = self.ast.node(node).kind
        else {
            return Err(self.error(node, UNSUPPORTED));
        };
        match self.ast.node(rest).kind {
            Kind::Name => {}
            // `<E>::V::<A>`: rustc's E0109 on the variant segment.
            Kind::Path { segments, .. }
                if self.ast.list(segments).len() == 1
                    && matches!(
                        self.ast
                            .node(NodeId::from_index(self.ast.list(segments)[0]))
                            .kind,
                        Kind::Applied { .. }
                    ) =>
            {
                return Err(self.error(rest, QUALIFIED_ARGS));
            }
            _ => return Err(self.error(node, UNSUPPORTED)),
        }
        Ok((self.annotation(ty)?, rest))
    }

    /// The variant named `name` of the enum type `t` that a value path
    /// `node` selects, with the enum's type and const arguments.
    pub fn enum_member(&mut self, node: NodeId, t: T, name: NodeId) -> TResult<(u32, Vec<T>)> {
        self.enum_member_in(node, t, name, Ns::Value)
            .ok_or_else(|| self.error(node, super::aggr::NO_CONSTRUCTOR))
    }

    /// [`Body::enum_member`] of a path in namespace `ns`: a struct
    /// expression or pattern names the variant in the type namespace.
    /// `None` when `t` is no enum, or one without that variant.
    pub(super) fn enum_member_in(
        &mut self,
        node: NodeId,
        t: T,
        name: NodeId,
        ns: Ns,
    ) -> Option<(u32, Vec<T>)> {
        let (enum_def, children) = match self.inf.view(t, &self.cx.out.types) {
            View::Adt(def, children) if self.cx.k.defs[def as usize].kind == DefKind::Enum => {
                (def, children)
            }
            // Associated items of other types are trait selection's.
            _ => return None,
        };
        let types = &self.cx.out.types;
        let targs: Vec<T> = (0..self.inf.child_count(children, types))
            .map(|at| self.inf.child(children, types, at))
            .collect();
        let rest = name;
        let k = self.cx.k;
        let text = &k.files[self.file as usize].text[self.ast.node(rest).span.range()];
        let text = text.strip_prefix("r#").unwrap_or(text);
        let def = k
            .members_of(enum_def)
            .zip(k.names.find(text))
            .and_then(|(scope, name)| k.binding(scope, ns, name))
            .map(|binding| binding.def)
            .filter(|&def| self.variant_of_def(def).is_some())?;
        self.cx
            .refs
            .insert(super::ref_key(self.file, node.index(), ns), def);
        Some((def, targs))
    }

    /// Resolves the body's selections and publishes them crate-wide.
    pub fn finish_patterns(&mut self) -> TResult<()> {
        let ranges = std::mem::take(&mut self.pp.ranges);
        let range_base = self.cx.out.patterns.ranges.len() as u32;
        let mut done = Vec::with_capacity(ranges.len());
        for (at, r) in ranges.iter().enumerate() {
            done.push(self.finish_range(r, range_base + at as u32)?);
        }
        self.pp.ranges = ranges;
        let out_base = self.cx.out.patterns.pats.len() as u32;
        let field_base = self.cx.out.patterns.fields.len() as u32;
        let alt_base = self.cx.out.patterns.alts.len() as u32;
        let root_error = TypeError::new(
            self.file,
            self.ast.node(self.root).span.lo,
            super::ANNOTATIONS_NEEDED,
        );
        for at in 0..self.pp.pats.len() {
            let p = self.pp.pats[at];
            let input = self.resolve(p.input).ok_or_else(|| root_error.clone())?;
            let kind = match p.kind {
                PKind::Open => unreachable!("every allocated pattern is selected"),
                PKind::Wildcard => PatKind::Wildcard,
                PKind::Range(r) => PatKind::Range(range_base + r),
                PKind::Bind {
                    def,
                    local,
                    mutable,
                    capture,
                    region,
                    sub,
                } => PatKind::Bind {
                    def,
                    local: self.resolve(local).ok_or_else(|| root_error.clone())?,
                    mutable,
                    capture,
                    region,
                    sub: if sub == NONE { NONE } else { out_base + sub },
                },
                PKind::Deref {
                    mutable,
                    implicit,
                    pat,
                } => PatKind::Deref {
                    mutable,
                    implicit,
                    pat: out_base + pat,
                },
                PKind::Product {
                    variant,
                    first,
                    end,
                } => PatKind::Product {
                    variant,
                    first: field_base + first,
                    end: field_base + end,
                },
                PKind::Slice {
                    minimum,
                    exact,
                    first,
                    end,
                } => PatKind::Slice {
                    minimum,
                    exact,
                    first: field_base + first,
                    end: field_base + end,
                },
                PKind::Or { first, end } => PatKind::Or {
                    first: alt_base + first,
                    end: alt_base + end,
                },
                // Expanded in place once constants are evaluated.
                PKind::Const(_) | PKind::Text(_) => PatKind::Wildcard,
            };
            self.cx.out.patterns.pats.push(Pat {
                node: p.node,
                input,
                kind,
            });
        }
        for &(id, in_const) in &self.pp.consts {
            let p = self.pp.pats[id as usize];
            let (def, lit) = match p.kind {
                PKind::Const(def) => (def, NONE),
                PKind::Text(lit) => (NONE, lit.0),
                _ => unreachable!("a constant pattern"),
            };
            let input = self.cx.out.patterns.pats[(out_base + id) as usize].input;
            self.cx.pattern_consts.push(DeferredConst {
                file: self.file,
                node: p.node,
                pat: out_base + id,
                def,
                lit,
                input,
                in_const,
            });
        }
        let out = &mut self.cx.out.patterns;
        for &(node, input, pat, otherwise) in &self.pp.conds {
            out.conditions.push(super::select::CondRec {
                file: self.file,
                node,
                input,
                pat: out_base + pat,
                otherwise,
            });
        }
        out.chains += self.pp.chains;
        out.fields.extend(self.pp.fields.iter().map(|f| PField {
            sel: f.sel,
            pat: out_base + f.pat,
        }));
        out.alts.extend(self.pp.alts.iter().map(|&a| out_base + a));
        out.ranges.extend(done);
        for &(node, pat) in &self.pp.roots {
            out.root_of
                .insert(node_key(self.file, node), out_base + pat);
            out.roots.push(Root {
                file: self.file,
                node,
                pat: out_base + pat,
            });
        }
        let match_base = out.matches.len() as u32;
        for &check in &self.pp.checks {
            out.checks.push(match check {
                PCheck::Match(m) => super::select::Check::Match(match_base + m),
                PCheck::Binding(node, pat, refutable, init) => super::select::Check::Binding {
                    file: self.file,
                    node,
                    pat: out_base + pat,
                    module: self.module,
                    refutable,
                    init,
                },
            });
        }
        let arm_base = out.arms.len() as u32;
        out.arms.extend(self.pp.arms.iter().map(|a| ArmRec {
            node: a.node,
            pat: out_base + a.pat,
            guard: a.guard,
            value: a.value,
            useful: true,
            irrefutable: false,
        }));
        for m in &self.pp.matches {
            out.match_of
                .insert(node_key(self.file, m.node), out.matches.len() as u32);
            out.matches.push(MatchRec {
                file: self.file,
                node: m.node,
                scrutinee: m.scrutinee,
                first: arm_base + m.first,
                end: arm_base + m.end,
                module: self.module,
                def: self.def,
                root: self.root.index(),
                uninhabited: false,
                work: 0,
            });
        }
        Ok(())
    }

    /// A range's ranks in its final type; a range with a constant
    /// endpoint finishes once constants are evaluated
    /// ([`super::constpat`]).
    fn finish_range(&mut self, r: &PRange, index: u32) -> TResult<Range> {
        let ty = self.resolve(r.ty).ok_or_else(|| {
            TypeError::new(
                self.file,
                self.ast.node(self.root).span.lo,
                super::ANNOTATIONS_NEEDED,
            )
        })?;
        let Some(class) = super::select::ScalarClass::of(ty, self.cx.platform()) else {
            return Err(self.error(r.node, super::INCOMPATIBLE));
        };
        let lo = self.end_rank(r.lo, ty, class)?;
        let hi = self.end_rank(r.hi, ty, class)?;
        let open = (matches!(r.lo, End::Min), matches!(r.hi, End::Max));
        if let (CEnd::Rank(lo), CEnd::Rank(hi)) = (lo, hi) {
            return super::constpat::bounds(lo, hi, r.exclusive, open)
                .ok_or_else(|| self.error(r.node, EMPTY_RANGE));
        }
        self.cx.pattern_ranges.push(DeferredRange {
            file: self.file,
            node: r.node,
            range: index,
            class,
            lo,
            hi,
            exclusive: r.exclusive,
            open,
        });
        Ok(Range { lo: 0, hi: 0, open })
    }

    fn end_rank(&mut self, end: End, ty: TyId, class: super::select::ScalarClass) -> TResult<CEnd> {
        Ok(CEnd::Rank(match end {
            End::Const(def) => return Ok(CEnd::Const(def)),
            End::Min => 0,
            End::Max => class.max_rank(),
            End::Lit { node, lit, negated } => {
                let bits = match self.scalar_bits(node, lit, ty, negated)? {
                    Some(bits) => bits,
                    None => return Err(self.error(node, UNSUPPORTED)),
                };
                match class.rank(bits) {
                    Some(rank) => rank,
                    None => return Err(self.error(node, UNSUPPORTED)),
                }
            }
        }))
    }
}

impl Body<'_, '_> {
    /// The value bits of a literal endpoint in its final type, negated
    /// when written with `-`.
    fn scalar_bits(
        &mut self,
        node: NodeId,
        lit: LitId,
        ty: TyId,
        negated: bool,
    ) -> TResult<Option<u128>> {
        use super::Scalar;
        Ok(Some(match self.scalar(node, lit, ty, negated)? {
            Scalar::Integer(bits) => {
                let bits = bits.get();
                match ty::as_int(ty) {
                    Some(int) if negated => {
                        let mask = u128::MAX >> (128 - int.bits(self.cx.platform()));
                        bits.wrapping_neg() & mask
                    }
                    _ => bits,
                }
            }
            Scalar::Float(float, bits) => {
                let sign = match float {
                    crate::literal::FloatTy::F16 => 1u128 << 15,
                    crate::literal::FloatTy::F32 => 1u128 << 31,
                    crate::literal::FloatTy::F64 => 1u128 << 63,
                    crate::literal::FloatTy::F128 => 1u128 << 127,
                };
                if negated {
                    bits.get() ^ sign
                } else {
                    bits.get()
                }
            }
            Scalar::Bool(value) => u128::from(value),
            Scalar::Char(c) => u128::from(u32::from(c)),
        }))
    }
}
