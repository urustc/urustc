//! The C ABI and unsafe calls: the loan check's native slice of
//! unsafety checking's unsafe checking and foreign item checking's
//! foreign interfaces.
//!
//! A function definition selects the C ABI with `extern "C"`. A function
//! declared in an `unsafe extern "C"` block is foreign: it has no body,
//! the block's ABI and the block's default safety (unsafe unless declared
//! `safe`). C-ABI signatures are limited to types rustc's
//! `improper_ctypes` lints accept without a warning and LowIR passes as
//! scalars: `bool`, integers, floats and thin references to them, with
//! `()` only as the result. A C-ABI function item is only called
//! directly: it does not coerce to a Rust-ABI function pointer.
//!
//! A call of an unsafe function or pointer outside an `unsafe` block of a
//! safe function is an error. An unsafe function's own body (its closures
//! included, not its nested items) permits them, each one outside an
//! explicit `unsafe` block a use of `unsafe_op_in_unsafe_fn` (warn by
//! default in edition 2024) reported at the operation's own lint level.
//! Both are reported once every body is typed, as rustc's
//! `check_unsafety` follows `typeck`, body by body ([`UnsafeReport`]);
//! rustc's `unused_unsafe` warning is outside this profile.

use super::body::Body;
use super::features::Feature;
use super::infer::{T, View};
use super::ty::{Region, TyId, TyKind};
use super::{CastKind, Cx, INCOMPATIBLE, TResult, UNSUPPORTED, ty};
use crate::literal::Literal;
use crate::names::{FxMap, NONE};
use crate::syntax::{FnSig, Item, ItemKind, Kind, NodeId, Safety};

pub const UNSAFE_CALL: &str = "call to unsafe function requires an unsafe context";
pub const RAW_DEREF: &str = "raw pointer dereference requires an unsafe context";
pub const RAW_STRENGTHEN: &str = "raw pointer coercion cannot strengthen mutability";
/// A `safe` or `unsafe` static outside an external block.
pub const STATIC_SAFETY: &str = "static safety qualifier requires a foreign declaration";
pub const CONVENTION: &str = "incompatible callable convention or safety";
pub const MUT_STATIC: &str = "mutable static access requires an unsafe context";
/// A convention that no target of this compiler has, or no stable program.
const UNSUPPORTED_ABI: &str = "unsupported callable ABI";
/// One of another target (rustc E0570).
const ABI_OF_OTHER_TARGET: &str = "this calling convention is not supported for the current target";
pub const UNION_FIELD: &str = "union field access requires an unsafe context";
pub const UNION_PATTERN: &str = "union pattern access requires an unsafe context";
pub const FOREIGN_STATIC: &str = "foreign static access requires an unsafe context";
pub const FOREIGN_VALUE: &str = "foreign static value is unavailable during constant evaluation";
pub const EXEC_FOREIGN_VALUE: &str = "constant execution cannot read external static contents";
pub const VARIADIC_CONVENTION: &str = "variadic signatures require the C calling convention";
pub const VARIADIC_DEFINITION: &str =
    "variadic definition requires its actual language feature request";
pub const VARIADIC_LIST: &str = "requires `va_list` lang_item";
pub const VARIADIC_PROMOTION: &str = "variadic argument requires an explicit C promotion cast";
pub const VARIADIC_ITEM: &str = "variadic function item requires an explicit function pointer cast";

/// Whether signature parameter `param` is the variadic tail: `...` or
/// `name: ...`.
pub fn is_variadic_param(ast: &crate::syntax::Ast, param: NodeId) -> bool {
    match ast.node(param).kind {
        Kind::Variadic => true,
        Kind::Parameter { ty: Some(t), .. } => matches!(ast.node(t).kind, Kind::Variadic),
        _ => false,
    }
}

/// The unsafe operations typing found.
pub struct Unsafety {
    /// What the body lints report ([`UnsafeReport`]).
    pub report: UnsafeReport,
    /// The lint uses recorded, by node key.
    seen: FxMap<u64, ()>,
    /// The bodies with an error recorded, by root key.
    erred: FxMap<u64, ()>,
    /// The dereference node a raw address operator takes directly
    /// (`&raw const *p`): it reads nothing, so needs no unsafe context
    /// ([`super::rawaddr`]); [`NONE`] otherwise.
    pub raw_deref: u32,
}

impl Unsafety {
    pub fn new() -> Unsafety {
        Unsafety {
            report: UnsafeReport::default(),
            seen: FxMap::default(),
            erred: FxMap::default(),
            raw_deref: NONE,
        }
    }
}

/// The unsafety diagnostics of the typed bodies and the calls
/// `ffi_unwind_calls` finds. The reference reports them body by body,
/// each body's before its `static_mut_refs` and unreachable arms
/// ([`crate::lints::staticrefs`]): a body of neither kind below (an
/// anonymous constant) first, then the functions in definition order,
/// then the initializers. (rustc agrees where it lints both bodies).
/// Within a body they keep typing order: a call's unsafety follows its
/// arguments', its `ffi_unwind_calls` precedes them.
#[derive(Default)]
pub struct UnsafeReport {
    /// In typing order: the lint uses (`unsafe_op_in_unsafe_fn`'s each
    /// node once) and each body's first unsafe operation outside an
    /// unsafe context.
    pub entries: Vec<UnsafeEntry>,
}

/// A body lint typing finds ([`UnsafeReport`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyLint {
    /// `unsafe_op_in_unsafe_fn`.
    UnsafeOp,
    /// `ffi_unwind_calls`: a call of a foreign function (`true`) or a
    /// function pointer with an unwinding convention.
    FfiUnwind(bool),
}

/// An [`UnsafeReport`] entry.
#[derive(Clone, Copy, Debug)]
pub enum UnsafeEntry {
    Lint(BodyLint, UnsafeLint),
    Error(UnsafeError),
}

impl UnsafeEntry {
    fn body(&self) -> (u32, u32) {
        match self {
            UnsafeEntry::Lint(_, l) => (l.file, l.root),
            UnsafeEntry::Error(e) => (e.file, e.root),
        }
    }
}

/// An unsafe operation outside an unsafe context: an error at `offset`
/// of the body `root`.
#[derive(Clone, Copy, Debug)]
pub struct UnsafeError {
    pub file: u32,
    pub root: u32,
    pub offset: u32,
    pub message: &'static str,
}

/// An [`UnsafeReport`]'s entries in body order, reported a body at a time.
pub struct UnsafeQueue<'a> {
    report: &'a UnsafeReport,
    /// `(body rank, entry index)`.
    order: Vec<(u32, u32)>,
    next: usize,
}

impl UnsafeReport {
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entries by body rank: `0` for a body of neither kind, then
    /// `1 + i` for `functions[i]`'s and `initializers[i]`'s after them;
    /// in a body in typing order.
    pub fn queue(
        &self,
        functions: &[super::FnRecord],
        initializers: &[super::InitRecord],
    ) -> UnsafeQueue<'_> {
        let mut order = Vec::new();
        if !self.is_empty() {
            let key = |(file, root): (u32, u32)| crate::names::node_key(file, root);
            let bodies = functions
                .iter()
                .map(|f| f.body)
                .chain(initializers.iter().map(|i| i.value));
            let ranks: FxMap<u64, u32> = bodies
                .enumerate()
                .map(|(at, body)| (key(body), at as u32 + 1))
                .collect();
            order.extend(self.entries.iter().enumerate().map(|(at, e)| {
                let rank = ranks.get(&key(e.body())).copied().unwrap_or(0);
                (rank, at as u32)
            }));
            order.sort_unstable();
        }
        UnsafeQueue {
            report: self,
            order,
            next: 0,
        }
    }
}

impl UnsafeQueue<'_> {
    /// Reports the entries of the bodies ranked up to `rank`: each lint
    /// through `lint`, and the first error as `error` makes it.
    pub fn through<E>(
        &mut self,
        rank: u32,
        lint: &mut dyn FnMut(BodyLint, &UnsafeLint) -> Result<(), E>,
        error: impl FnOnce(&UnsafeError) -> E,
    ) -> Result<(), E> {
        while let Some(&(at, entry)) = self.order.get(self.next)
            && at <= rank
        {
            self.next += 1;
            match &self.report.entries[entry as usize] {
                UnsafeEntry::Lint(kind, site) => lint(*kind, site)?,
                UnsafeEntry::Error(e) => return Err(error(e)),
            }
        }
        Ok(())
    }
}

/// A body's unsafe operation contexts besides its `unsafe` blocks, and
/// the packed places its patterns bind from.
pub struct UnsafePlaces {
    /// Whether the body is an unsafe function's, whose unsafe operations
    /// outside `unsafe` blocks are `unsafe_op_in_unsafe_fn`'s.
    pub unsafe_fn: bool,
    /// The operand of the raw address operator being typed (ungrouped),
    /// or [`NONE`]: its union field projections read nothing.
    pub raw_place: u32,
    /// The last field step's union access and automatic dereference
    /// ([`Body::field`]), which [`Body::chain`] decides.
    pub field_step: (bool, bool),
    /// While a pattern is selected: its scrutinee place, or [`NONE`]
    /// past a dereference or without one, and the smallest packing of
    /// the aggregates its fields select through since (`0`: none), for a
    /// by-reference binding's packed check.
    pub pattern: (u32, u32),
    /// Whether a function body's own convention lets an unwind out under
    /// the crate's panic strategy (rustc's `fn_can_unwind`): Rust's or an
    /// unwinding C convention under `--panic=unwind`. A closure's body
    /// always does then.
    pub unwinds: bool,
}

impl UnsafePlaces {
    pub fn new() -> UnsafePlaces {
        UnsafePlaces {
            unsafe_fn: false,
            raw_place: NONE,
            field_step: (false, false),
            pattern: (NONE, 0),
            unwinds: false,
        }
    }
}

/// An unsafe operation in an unsafe function's body outside an explicit
/// `unsafe` block: a use of `unsafe_op_in_unsafe_fn` at node `node`
/// (reported at `offset`) of the body `root` of definition `def`, whose
/// lint levels it starts from.
#[derive(Clone, Copy, Debug)]
pub struct UnsafeLint {
    pub file: u32,
    pub def: u32,
    pub root: u32,
    pub node: u32,
    pub offset: u32,
}

/// The calling convention and safety a function's syntax selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Callable {
    pub c_abi: super::ty::Conv,
    pub is_unsafe: bool,
}

impl Cx<'_> {
    /// The ABI and safety of function `def`, whose item is `item` at
    /// `node`: a definition's own `extern "C"` and `unsafe`, or a foreign
    /// function's block.
    pub(super) fn callable(
        &self,
        def: u32,
        file: u32,
        node: NodeId,
        item: &Item,
        sig: FnSig,
    ) -> TResult<Callable> {
        let unsupported = |at| Err(self.error(file, at, UNSUPPORTED));
        let Some(&block) = self.k.foreign.get(&def) else {
            // `extern` alone selects C, as `extern "C"` does; `extern
            // "Rust"` is the Rust ABI.
            let c_abi = match sig.abi {
                Some(abi) if self.declares_rust_call(def, file, abi, sig) => ty::Conv::RustCall,
                abi if sig.is_extern => self.selects_conv(def, file, abi)?,
                _ => ty::Conv::Rust,
            };
            let c_abi = self.defined_conv(file, sig, c_abi)?;
            if sig.is_async {
                self.async_signature(file, node, sig)?;
            }
            // A safe function with target features has an `unsafe`
            // signature.
            return Ok(Callable {
                c_abi,
                is_unsafe: sig.safety == Safety::Unsafe || self.safe_target_fn(def),
            });
        };
        let block = NodeId::from_index(block);
        let ast = &self.k.files[file as usize].ast;
        let Kind::Item(id) = ast.node(block).kind else {
            unreachable!("a foreign function's block is an item");
        };
        let ItemKind::ExternBlock { is_unsafe, abi, .. } = ast.item(id).kind else {
            unreachable!("a foreign function's block is an extern block");
        };
        // Before 2024 an external block need not be `unsafe`.
        if !is_unsafe
            && self
                .edition_at(file, ast.node(block).span.lo)
                .at_least_2024()
        {
            return unsupported(block);
        }
        // A variadic tail needs C's convention.
        let variadic = ast
            .list(sig.params)
            .iter()
            .any(|&raw| is_variadic_param(ast, NodeId::from_index(raw)));
        let conv = self.selects_conv(def, file, abi)?;
        let c_abi = match (conv.variadic(), variadic) {
            (Some(conv), true) => conv,
            (None, true) => return Err(self.error(file, node, VARIADIC_CONVENTION)),
            (_, false) => conv,
        };
        // The qualifiers and type parameters are the linkage checks'
        // ([`crate::lints::linkage`]); late-bound lifetimes are
        // permitted.
        let plain = sig.body.is_none() && !sig.is_extern && !sig.is_const && !sig.is_async;
        let lifetimes = ast.list(item.generics).iter().all(|&raw| {
            matches!(ast.node(NodeId::from_index(raw)).kind, Kind::Generic(g) if ast.generic(g).kind == crate::syntax::GenericKind::Lifetime)
        });
        if !plain || !lifetimes {
            return unsupported(node);
        }
        for &raw in ast.list(sig.params) {
            let pat = match ast.node(NodeId::from_index(raw)).kind {
                Kind::Parameter { pat, .. } => pat,
                Kind::Variadic => continue,
                _ => return unsupported(node),
            };
            let binding = matches!(
                ast.node(pat).kind,
                Kind::Wildcard
                    | Kind::Binding {
                        mutable: false,
                        by_ref: false,
                        sub: None,
                        ..
                    }
            );
            if !binding {
                return unsupported(pat);
            }
        }
        // A `safe` one with target features is a safe function with
        // target features (the reference's, `tf/p/g09`).
        Ok(Callable {
            c_abi,
            is_unsafe: sig.safety != Safety::Safe || self.safe_target_fn(def),
        })
    }

    /// The convention of a definition whose qualifiers select `conv`: with
    /// a variadic tail, its own of one ([`crate::lints::linkage`] checked
    /// which may have it).
    fn defined_conv(&self, file: u32, sig: FnSig, conv: ty::Conv) -> TResult<ty::Conv> {
        let ast = &self.k.files[file as usize].ast;
        let last = ast.list(sig.params).last().copied();
        let tail = last.map(NodeId::from_index);
        match tail.filter(|&tail| is_variadic_param(ast, tail)) {
            Some(tail) => {
                (conv.variadic()).ok_or_else(|| self.error(file, tail, VARIADIC_CONVENTION))
            }
            None => Ok(conv),
        }
    }

    /// The type a variadic definition's tail has in the body of `def`: the
    /// `va_list` language struct over a lifetime that is the body's own
    /// (rustc's anonymous free region), numbered after those of the
    /// signature. The arguments end with the call.
    pub(super) fn va_list(&mut self, def: u32, file: u32, tail: NodeId) -> TResult<TyId> {
        let list = self.k.lang_struct("va_list");
        let list = list.filter(|&list| self.out.generics_of(list).0.len() == 1);
        let Some(list) = list.filter(|&list| self.out.params_of(list).is_empty()) else {
            return Err(self.error(file, tail, VARIADIC_LIST));
        };
        let own = self.out.generics_of(def).0.len() as u32;
        let types = &mut self.out.types;
        let args = types.intern_list(&[Region::bound(0, own).raw()]);
        let ty = types.intern(TyKind::Adt {
            def: list,
            args,
            targs: ty::List::EMPTY,
        });
        self.out.va_lists.insert(def, ty);
        Ok(ty)
    }

    /// The convention an item's or block's ABI string selects: none is
    /// C's, `"Rust"` Rust's, and another its own ([`ty::Conv`]), of the C
    /// family where it is C's on this target; one the target has not is
    /// an error at the string.
    pub(super) fn selects_conv(
        &self,
        def: u32,
        file: u32,
        abi: Option<NodeId>,
    ) -> TResult<ty::Conv> {
        match abi {
            None => Ok(ty::Conv::C),
            Some(abi) if self.is_rust_abi(file, abi) => Ok(ty::Conv::Rust),
            // stdarch's LLVM intrinsic declarations (rustc's
            // `abi_unadjusted` gate, the declaring crate's): Rust's
            // convention for typing.
            Some(abi)
                if self.is_abi_named(file, abi, "unadjusted")
                    && self.feature_of(def, Feature::AbiUnadjusted) =>
            {
                Ok(ty::Conv::Rust)
            }
            Some(abi) => self.c_family(file, abi),
        }
    }

    /// Foreign static `def`'s mutability and declared safety.
    pub(super) fn foreign_static(&self, def: u32) -> Option<(bool, Safety)> {
        if self.k.defs[def as usize].kind != crate::names::DefKind::Static
            || !self.k.foreign.contains_key(&def)
        {
            return None;
        }
        match self.item_of(def).2.kind {
            ItemKind::Static {
                mutable, safety, ..
            } => Some((mutable, safety)),
            _ => None,
        }
    }

    /// Lists the foreign `static mut` declarations with the imported
    /// ones ([`super::Typed::imported_mut_statics`]): mutable statics
    /// without a local initializer.
    pub(super) fn note_foreign_statics(&mut self) {
        let mut defs: Vec<u32> = self
            .k
            .foreign
            .keys()
            .copied()
            .filter(|&def| self.foreign_static(def).is_some_and(|(m, _)| m))
            .collect();
        defs.sort_unstable();
        let list = &mut self.out.imported_mut_statics;
        list.extend(defs);
        list.sort_unstable();
    }

    /// Whether function `def` declares the `"rust-call"` convention as a
    /// source core may: with `unboxed_closures` requested, a bodiless
    /// member of the `fn_once`, `fn_mut` or `fn` language item, or any
    /// function of a source core (rustc's feature gate: core's `AsyncFn`
    /// traits and its callable impls for references). Any other is the
    /// reference's unsupported ABI.
    fn declares_rust_call(&self, def: u32, file: u32, abi: NodeId, sig: FnSig) -> bool {
        let source = &self.k.files[file as usize];
        let rust_call = match source.ast.node(abi).kind {
            Kind::Literal(lit) => matches!(
                source.ast.literal_value(&source.text, lit),
                Literal::Str("rust-call")
            ),
            _ => false,
        };
        rust_call
            && self.feature(file, Feature::UnboxedClosures)
            && (self.source_core()
                || sig.body.is_none()
                    && self
                        .out
                        .traits
                        .trait_of_member(def)
                        .is_some_and(|t| t.lang.is_some_and(|l| l.callable_kind().is_some())))
    }

    /// Whether pointer type ABI `abi` is `"rust-call"`, which a source
    /// core requesting `unboxed_closures` may write
    /// (`ineffective-unstable-impl/source-rust-call`).
    pub(super) fn rust_call_pointer(&self, file: u32, abi: NodeId) -> bool {
        let source = &self.k.files[file as usize];
        self.feature(file, Feature::UnboxedClosures)
            && self.source_core()
            && matches!(source.ast.node(abi).kind, Kind::Literal(lit)
                if matches!(source.ast.literal_value(&source.text, lit), Literal::Str("rust-call")))
    }

    /// Whether an ABI string is the literal `name`.
    fn is_abi_named(&self, file: u32, abi: NodeId, name: &str) -> bool {
        let source = &self.k.files[file as usize];
        matches!(source.ast.node(abi).kind, Kind::Literal(lit) if source.ast.literal_value(&source.text, lit) == Literal::Str(name))
    }

    /// The C-family convention that an ABI string names, if the target has it.
    pub(super) fn c_family(&self, file: u32, abi: NodeId) -> TResult<ty::Conv> {
        let source = &self.k.files[file as usize];
        let name = match source.ast.node(abi).kind {
            Kind::Literal(lit) => match source.ast.literal_value(&source.text, lit) {
                Literal::Str(name) => name,
                _ => "",
            },
            _ => "",
        };
        let platform = self.expansion.config.platform;
        match ty::Conv::of_c_family(name) {
            Some(conv) if conv.is_of(platform) => Ok(conv),
            Some(_) => Err(self.error(file, abi, ABI_OF_OTHER_TARGET)),
            None => {
                let other = matches!(
                    name.strip_suffix("-unwind").unwrap_or(name),
                    "aapcs" | "fastcall" | "stdcall" | "thiscall"
                );
                Err(self.error(
                    file,
                    abi,
                    match other {
                        true => ABI_OF_OTHER_TARGET,
                        false => UNSUPPORTED_ABI,
                    },
                ))
            }
        }
    }
}

impl Body<'_, '_> {
    /// Rejects coercing a function item, pointer or closure (`source`) to
    /// function pointer type `target` at `node` when the calling
    /// conventions differ or an `unsafe` source would become safe, before
    /// the signatures are compared (the reference's "incompatible callable
    /// convention or safety"; rustc E0308; `f1`, `f5`, `g1`, `g3`, `g4`).
    pub(super) fn check_convention(
        &mut self,
        node: NodeId,
        source: View,
        target: View,
    ) -> TResult<()> {
        let View::Function {
            is_unsafe, c_abi, ..
        } = target
        else {
            return Ok(());
        };
        let (from_unsafe, from_c) = match source {
            View::Function {
                is_unsafe, c_abi, ..
            } => (is_unsafe, c_abi),
            // A safe function with target features the body has reifies
            // safe.
            View::FnItem(def, sig, _) => match self.view(sig) {
                View::Function {
                    is_unsafe, c_abi, ..
                } => (is_unsafe && !self.reifies_safe(def), c_abi),
                _ => return Ok(()),
            },
            View::Closure(_) => (false, super::ty::Conv::Rust),
            _ => return Ok(()),
        };
        if (from_unsafe && !is_unsafe) || from_c != c_abi {
            return Err(self.error(node, CONVENTION));
        }
        Ok(())
    }

    /// The function pointer that functions, function pointers or closures
    /// of types `a` and `b` meet at when one is `unsafe` and the other
    /// not (rustc's coercion LUB: `if c { safe } else { danger }`): the
    /// unsafe one's, which each coerces to. Safe functions with target
    /// features the body has meet as safe ones. None when their safety
    /// agrees, or when a safe pointer meets an unsafe function, which no
    /// pointer of either type holds.
    pub(super) fn safety_join(&mut self, a: T, b: T) -> Option<T> {
        // Its signature, declared safety and safety here, and whether it
        // is a pointer.
        let callable = |this: &mut Self, t: T| {
            let view = this.view(t);
            let (sig, held) = match view {
                View::Function { .. } => (t, false),
                View::FnItem(def, sig, _) => (sig, this.reifies_safe(def)),
                View::Closure(_) => return Some((None, false, false, false)),
                _ => return None,
            };
            match this.view(sig) {
                View::Function { is_unsafe, .. } => {
                    let pointer = matches!(view, View::Function { .. });
                    Some((Some(sig), is_unsafe, is_unsafe && !held, pointer))
                }
                _ => None,
            }
        };
        let (a_sig, a_declared, a_unsafe, a_pointer) = callable(self, a)?;
        let (b_sig, b_declared, b_unsafe, b_pointer) = callable(self, b)?;
        if a_declared == b_declared && a_declared == a_unsafe && b_declared == b_unsafe {
            return None;
        }
        let refused = (a_pointer && !a_unsafe && b_unsafe) || (b_pointer && !b_unsafe && a_unsafe);
        if refused && !(a_pointer && b_pointer) {
            return None;
        }
        let sig = if a_declared { a_sig } else { b_sig }?;
        let types = &mut self.cx.out.types;
        Some(self.inf.with_safety(sig, types, a_unsafe || b_unsafe))
    }

    /// Coerces `branches` of the join at `node` to function pointer `to`
    /// ([`Self::safety_join`]); a signature that differs is the join's
    /// error.
    pub(super) fn meet_pointer(
        &mut self,
        node: NodeId,
        branches: impl IntoIterator<Item = (NodeId, T)>,
        to: T,
    ) -> TResult<T> {
        for (branch, t) in branches {
            self.coerce(branch, t, to)
                .map_err(|error| match error.message == INCOMPATIBLE {
                    true => self.error(node, INCOMPATIBLE),
                    false => error,
                })?;
        }
        Ok(to)
    }

    /// Records path `node` naming `static mut` `def` outside an unsafe
    /// context as the first unsafe operation (the rule, which operator
    /// typing's `slice-length/mutable-static-unsafe` reaches: `const N:
    /// usize = A.len();`), unless it is a raw address operator's direct
    /// operand (`&raw const X`; `&raw const X.x` reads through the static,
    /// rustc's THIR `check_unsafety`). A foreign static is foreign item
    /// checking's.
    pub(super) fn static_access(&mut self, node: NodeId, def: u32) {
        if self.cx.unsafety.raw_deref == node.index() {
            return;
        }
        // A foreign static's access is unsafe unless it is declared
        // `safe`; a `safe static mut` is still mutable.
        if let Some((_, safety)) = self.cx.foreign_static(def)
            && safety != Safety::Safe
        {
            self.unsafe_op(node, FOREIGN_STATIC);
        } else if self.cx.is_mutable_static(def) {
            self.unsafe_op(node, MUT_STATIC);
        }
    }

    /// Reports value path `node` naming `def` when the crate reports
    /// deprecated uses ([`Cx::deprecated_use`]).
    pub(super) fn deprecated_path(&mut self, node: NodeId, def: u32) -> TResult<()> {
        if self.cx.deprecated.is_none() {
            return Ok(());
        }
        self.deprecated_at(node, self.ast.node(node).span.lo, def)
    }

    /// Reports method call `node` of `def` likewise, at the method's name.
    pub(super) fn deprecated_method(&mut self, node: NodeId, def: u32) -> TResult<()> {
        if self.cx.deprecated.is_none() {
            return Ok(());
        }
        let offset = match self.ast.node(node).kind {
            Kind::MethodCall(id) => self.ast.method(id).name.lo,
            Kind::GenericMethodCall { method, .. } => self.ast.node(method).span.lo,
            _ => self.ast.node(node).span.lo,
        };
        self.deprecated_at(node, offset, def)
    }

    fn deprecated_at(&mut self, node: NodeId, offset: u32, def: u32) -> TResult<()> {
        let site = UnsafeLint {
            file: self.file,
            def: self.def,
            root: self.root.index(),
            node: node.index(),
            offset,
        };
        self.cx.deprecated_use(site, def)
    }

    /// Records unsafe operation `node`: permitted in an explicit `unsafe`
    /// block; in an unsafe function's body otherwise a use of
    /// `unsafe_op_in_unsafe_fn`, each node once; elsewhere an error, each
    /// body's first ([`UnsafeReport`]).
    pub(super) fn unsafe_op(&mut self, node: NodeId, message: &'static str) {
        if self.unsafe_depth > 0 {
            return;
        }
        let offset = self.ast.node(node).span.lo;
        let (file, root) = (self.file, self.root.index());
        let u = &mut self.cx.unsafety;
        if !self.places.unsafe_fn {
            if u.erred
                .insert(crate::names::node_key(file, root), ())
                .is_none()
            {
                u.report.entries.push(UnsafeEntry::Error(UnsafeError {
                    file,
                    root,
                    offset,
                    message,
                }));
            }
            return;
        }
        if u.seen
            .insert(crate::names::node_key(file, node.index()), ())
            .is_none()
        {
            let site = UnsafeLint {
                file,
                def: self.def,
                root,
                node: node.index(),
                offset,
            };
            u.report
                .entries
                .push(UnsafeEntry::Lint(BodyLint::UnsafeOp, site));
        }
    }

    /// Records call `node` of `callee` (of convention `conv`) for
    /// `ffi_unwind_calls` (rustc's `has_ffi_unwind_calls`): in a body
    /// that can unwind (a closure's, or [`UnsafePlaces::unwinds`]), a
    /// call through an unwinding convention of a foreign function item
    /// or of a function pointer. A Rust-defined function never brings a
    /// foreign unwind in, whatever its convention.
    pub(super) fn ffi_unwind_call(
        &mut self,
        node: NodeId,
        callee: super::infer::T,
        conv: super::ty::Conv,
    ) {
        if !conv.unwinds()
            || !self.cx.expansion.config.unwind
            || !(self.places.unwinds || self.closure_context.inner.is_some())
        {
            return;
        }
        // A builtin call through references calls what they reach
        // ([`Body::pointer_callee`]; `callback()` for `callback: &extern
        // "C-unwind" fn()`).
        let mut callee = callee;
        while let View::Reference(_, _, inner) = self.view(callee) {
            callee = inner;
        }
        let foreign = match self.view(callee) {
            View::FnItem(def, ..) if self.cx.k.foreign.contains_key(&def) => true,
            View::Function { .. } => false,
            _ => return,
        };
        let site = UnsafeLint {
            file: self.file,
            def: self.def,
            root: self.root.index(),
            node: node.index(),
            offset: self.ast.node(node).span.lo,
        };
        let entry = UnsafeEntry::Lint(BodyLint::FfiUnwind(foreign), site);
        self.cx.unsafety.report.entries.push(entry);
    }
}

/// The cast kind of a scalar `as` conversion between integers, floats,
/// `bool` and `char`, if Rust permits it (pointer, reference and
/// function casts are [`super::ptrcast::classify`]'s). A `bool` or
/// `char` cast to its own type is rustc's coercion cast.
pub fn cast_kind(source: TyId, target: TyId) -> Option<CastKind> {
    let int = |ty| ty::as_int(ty).is_some();
    let float = |ty| ty::as_float(ty).is_some();
    Some(match (source, target) {
        (ty::BOOL, ty::BOOL) | (ty::CHAR, ty::CHAR) => CastKind::Identity,
        (s, t) if int(s) && int(t) => CastKind::IntegerToInteger,
        (s, t) if int(s) && float(t) => CastKind::IntegerToFloat,
        (s, t) if float(s) && int(t) => CastKind::FloatToInteger,
        (s, t) if float(s) && float(t) => CastKind::FloatToFloat,
        (ty::BOOL, t) if int(t) => CastKind::BoolToInteger,
        (ty::CHAR, t) if int(t) => CastKind::CharToInteger,
        (ty::U8, ty::CHAR) => CastKind::U8ToChar,
        _ => return None,
    })
}

impl super::Typed {
    /// Normalizes the closed function signatures that write projections
    /// (`extern "C" fn f(t: <u32 as Tr>::T)`): a declaration or a C
    /// function's boundary passes its values by their layouts.
    pub(super) fn settle_signatures(&mut self) {
        let types = &self.types;
        let open = |&(_, ty): &(u32, TyId)| match types.kind(ty) {
            TyKind::FnItem { sig, .. } if types.has_projections(sig) && !types.has_params(sig) => {
                Some(sig)
            }
            _ => None,
        };
        let open: Vec<TyId> = self.def_types.iter().filter_map(open).collect();
        for sig in open {
            let normal = self.normalize(sig);
            self.settled_signatures.insert(sig, normal);
        }
    }

    /// The normal form of function signature `sig`.
    pub fn settled_signature(&self, sig: TyId) -> TyId {
        self.settled_signatures.get(&sig).copied().unwrap_or(sig)
    }
}
