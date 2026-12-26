//! Constant data: constants, statics, promoted values and text as
//! read-only data globals `@rg.data.N`, numbered in the order they are
//! materialized.
//!
//! A value ([`super::consteval`]) is the list of its nonzero scalars and
//! pointer relocations at byte offsets; padding, inactive payload bytes
//! and zero scalars become zero runs. A relocation names a [`Target`]: a
//! static (by definition), a text content, an anonymous promoted object
//! or a procedure (demanded when its relocation is written). Code
//! materializes a constant's or static's global at its first use (a
//! constant of object type is snapshot into a fresh slot, a static is
//! addressed in place, a scalar constant is its literal unless it holds a
//! relocation) and a text literal's at its evaluation. A relocation to a
//! target without a global is pending: after the last procedure, pending
//! targets are materialized in the order they were first named (breadth
//! first, as their values name more), one global's relocations at a time
//! with the procedures they name lowered before the next global's, so a
//! target code uses directly keeps the number of that use.
//!
//! Each constant and static is evaluated once from its initializer, on
//! the constant machine ([`super::machine`]: its control flow and the
//! `const fn` bodies it calls). Constants are evaluated depth first
//! on an explicit path: an initializer's entry block is scanned once for
//! the constants it names (up to its first construct outside the
//! profile, a store or a call, so errors keep statement order), those
//! are evaluated first, then the initializer itself; a constant or
//! static the machine reaches unevaluated is pushed when it stops for it,
//! and the initializer then runs again. A long chain costs no host stack, a dependency already
//! on the path is a cycle, and an evaluated value is shared, not copied,
//! by the constants naming it. A value of more than `MAX_WRITES` nonzero
//! scalars is refused before it is built.

use super::aggr::Repr;
use super::consteval::{Stop, Value, byte_writes};
use super::func::Frame;
use super::machine::{Halt, Run};
use super::{LResult, Lower, LowerError, UNSUPPORTED};

/// A constant's read of an imported static whose value the artifact does
/// not carry (only plain scalar, array, tuple and struct values travel).
pub(super) const IMPORTED_VALUE: &str =
    "constant reads of imported statics without exported values are not implemented";
use crate::bodies::{Block, Rvalue, StmtKind};
use crate::configuration::Platform;
use crate::lints::longeval;
use crate::lowered::{DataItem, Global, Inst, Operand, Ty};
use crate::names::{DefKind, FxMap, NONE};
use crate::syntax::NodeId;
use crate::types::layout::NULL_CARRIER;
use crate::types::ty::{TyId, TyKind};
use crate::types::{Bits, Scalar};

const CYCLE: &str = "cycle in enum discriminant or constant dependencies";

/// The most nonzero scalars one constant value may hold: 4M scalars are
/// 128 MB of records and as many lines of global data.
pub(super) const MAX_WRITES: u64 = 1 << 22;

/// The size from which byte arrays and text are word-aligned data.
const WORDS: u64 = 32;

/// A nonzero scalar of a constant value: its byte offset, width in bytes
/// and bits; or (width 0) a pointer relocation whose bits
/// hold the target in the low 32 bits, what the pointer may write
/// ([`Permit`]) above them and the addend in the high 64, and whether it is
/// one of four bytes ([`NARROW`]); or
/// (width [`UNINIT`]) a run of uninitialized bytes whose bits hold its
/// length (an inactive union tail: [`super::image`]); or (width
/// [`FRAGMENT`]) some bytes of a relocation, which hold its target and
/// addend, and the first byte and the count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Write {
    pub offset: u64,
    pub bytes: u8,
    pub bits: u128,
}

impl Write {
    pub(super) fn reloc(offset: u64, target: u32, addend: u64, on: Platform) -> Write {
        let narrow = if on.word() == 4 { NARROW } else { 0 };
        Write {
            offset,
            bytes: 0,
            bits: u128::from(target) | u128::from(addend) << 64 | narrow,
        }
    }

    /// The bytes of the pointer that `self` is or has a part of.
    fn whole(&self) -> u64 {
        if self.bits & NARROW == 0 { 8 } else { 4 }
    }

    /// A relocation's target and addend.
    pub(super) fn target(&self) -> Option<(u32, u64)> {
        (self.bytes == 0).then_some((self.bits as u32, (self.bits >> 64) as u64))
    }

    /// The relocation as a pointer that may write what `permit` says.
    pub(super) fn permitted(self, permit: Permit) -> Write {
        Write {
            bits: self.bits & !(PERMIT_MASK << PERMIT) | u128::from(permit.0) << PERMIT,
            ..self
        }
    }

    /// What pointer `self` may write.
    pub(super) fn permit(&self) -> Permit {
        Permit((self.bits >> PERMIT & PERMIT_MASK) as u32)
    }

    /// The metadata a wide pointer's second word holds: its length, or its
    /// vtable's target over [`TABLE`].
    pub(super) fn meta(&self) -> u64 {
        match self.target() {
            Some((table, _)) => TABLE | u64::from(table),
            None => self.bits as u64,
        }
    }

    /// A run of `len` uninitialized bytes at `offset`.
    pub(super) fn uninit(offset: u64, len: u64) -> Write {
        Write {
            offset,
            bytes: UNINIT,
            bits: u128::from(len),
        }
    }

    pub(super) fn is_uninit(&self) -> bool {
        self.bytes == UNINIT
    }

    /// The bytes the write covers.
    pub(super) fn width(&self) -> u64 {
        match self.bytes {
            0 => self.whole(),
            UNINIT => self.bits as u64,
            FRAGMENT => (self.bits >> FRAGMENT_LEN) as u64 & 0xf,
            bytes => u64::from(bytes),
        }
    }

    /// A relocation's or fragment's first pointer byte and byte count.
    pub(super) fn pointer_bytes(&self) -> Option<(u64, u64)> {
        match self.bytes {
            0 => Some((0, self.whole())),
            FRAGMENT => Some(((self.bits >> FRAGMENT_START) as u64 & 7, self.width())),
            _ => None,
        }
    }

    /// Bytes `[from, from + len)` of relocation or fragment `self`
    /// (relative to its own first), at `offset`.
    pub(super) fn fragment(&self, offset: u64, from: u64, len: u64) -> Write {
        let (start, _) = self.pointer_bytes().unwrap_or_default();
        Write {
            offset,
            bytes: FRAGMENT,
            bits: self.bits & POINTER
                | u128::from(start + from) << FRAGMENT_START
                | u128::from(len) << FRAGMENT_LEN,
        }
    }

    /// `self` followed by fragment `next` when they are consecutive bytes
    /// of one pointer, in order: a whole pointer is its relocation.
    pub(super) fn joined(&self, next: &Write) -> Option<Write> {
        let ((a, n), (b, m)) = (self.pointer_bytes()?, next.pointer_bytes()?);
        let consecutive = self.offset + n == next.offset
            && a + n == b
            && self.bits & POINTER == next.bits & POINTER;
        if !consecutive || self.bytes == 0 || next.bytes == 0 {
            return None;
        }
        if a == 0 && n + m == self.whole() {
            return Some(Write {
                offset: self.offset,
                bytes: 0,
                bits: self.bits & POINTER,
            });
        }
        Some(self.fragment(self.offset, 0, n + m))
    }
}

/// The width of a [`Write`] that is a run of uninitialized bytes.
pub(super) const UNINIT: u8 = u8::MAX;

/// The bit position and mask of a relocation's [`Permit`].
const PERMIT: u32 = 32;
const PERMIT_MASK: u128 = 0xff_ffff;

/// The width of a [`Write`] that is a fragment of a relocation, and the
/// bit positions of its first byte and its byte count (seven at most).
pub(super) const FRAGMENT: u8 = u8::MAX - 1;
const FRAGMENT_START: u32 = 56;
const FRAGMENT_LEN: u32 = 60;
/// Whether a relocation or fragment is of a pointer of four bytes and not of
/// eight. (A first byte is at most seven.)
const NARROW: u128 = 8 << FRAGMENT_START;
/// A relocation's or fragment's pointer bits: target, permit, addend, width.
const POINTER: u128 = !(0xf7 << FRAGMENT_START);

/// What a pointer may write of its object ([`super::constcells`]): any
/// byte, unless a shared reference is among those it is derived from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Permit(u32);

impl Permit {
    /// Derived from no shared reference.
    pub(super) const ANY: Permit = Permit(0);
    /// Derived from a shared reference to storage without an
    /// `UnsafeCell` (rustc's immutable provenance): nothing.
    pub(super) const NONE: Permit = Permit(1);
    /// Derived from a shared reference to storage with an `UnsafeCell`,
    /// then from one to storage without: nothing.
    pub(super) const OUTSIDE: Permit = Permit(2);

    /// Derived from shared reference `view` ([`Data::views`]): the bytes
    /// in its `UnsafeCell`s. Past the last number it is not tracked and
    /// may write any byte, as in rustc.
    pub(super) fn of_view(view: usize) -> Permit {
        match u32::try_from(view + 3) {
            Ok(id) if u128::from(id) <= PERMIT_MASK => Permit(id),
            _ => Permit::ANY,
        }
    }

    pub(super) fn view(self) -> Option<usize> {
        self.0.checked_sub(3).map(|view| view as usize)
    }

    /// Whether the pointer may write nothing.
    pub(super) fn writes_nothing(self) -> bool {
        self == Permit::NONE || self == Permit::OUTSIDE
    }
}

/// The bit that tells a wide pointer's vtable target from a length
/// ([`Write::meta`]).
const TABLE: u64 = 1 << 63;

/// The vtable target of metadata `meta`, if it is one.
pub(super) fn meta_table(meta: u64) -> Option<u32> {
    u32::try_from(meta.checked_sub(TABLE)?).ok()
}

/// What a relocation addresses.
pub(super) enum Target {
    Static(u32),
    Text(Box<[u8]>),
    /// A promoted temporary's value and type.
    Object(Value, TyId),
    Function(u32),
    /// A vtable: the object table selecting its callables and the
    /// object, which has a number once materialized.
    Table(u32, TyId),
}

/// The data materialized so far.
#[derive(Default)]
pub struct Data {
    /// Per constant or static definition, its data global.
    of_def: FxMap<u32, u32>,
    /// A library's published statics' linker names, until their globals
    /// are made; exported statics' and foreign statics'.
    pub(super) static_names: FxMap<u32, String>,
    /// Per linker name, its global: foreign statics naming one symbol,
    /// or an exported static's, share it.
    by_name: FxMap<String, u32>,
    /// The `extern_weak` foreign statics. Each links its symbol's name
    /// ([`Lower::link_foreign_static`]); per static whose name another
    /// declaration or definition took first, that owner, and per owner
    /// the address item the holders store (each `weak!` expansion
    /// declares the symbol again).
    pub(super) weak: FxMap<u32, ()>,
    pub(super) weak_owner: FxMap<u32, u32>,
    weak_targets: FxMap<u32, DataItem>,
    /// The weak declarations made: the owning static, whether it is a
    /// function, and its index. A strong declaration of the same name
    /// (an owner of `strong`) makes the symbol strong ([`Lower::bind_weak`]).
    pub(super) weak_decls: Vec<(u32, bool, u32)>,
    pub(super) strong: FxMap<u32, ()>,
    /// Per distinct text content, its data global.
    texts: FxMap<Box<[u8]>, u32>,
    /// Each evaluated constant's and static's value, shared with
    /// dependents.
    pub(super) values: FxMap<u32, Value>,
    pub(super) targets: Vec<Target>,
    /// The shared references to storage with an `UnsafeCell` that
    /// pointers are derived from ([`super::constcells`]).
    pub(super) views: super::constcells::Views,
    /// The runs that made values of other bytes, and what is checked of
    /// their values ([`super::constvalid`]).
    pub(super) validity: super::constvalid::Validity,
    /// The tables finished activations left ([`super::consttable`]).
    pub(super) spare: Vec<super::consteval::Tables>,
    /// The object targets snapshotting a local of a running body
    /// ([`super::machine`]): storage that expires with its frame, so a
    /// constant's final value must not reach one.
    pub(super) expiring: FxMap<u32, ()>,
    /// The object targets a mutable reference may store to (a mutably
    /// borrowed local's or temporary's storage), whose writes stay
    /// sorted by offset ([`super::machine`]).
    pub(super) writable: FxMap<u32, ()>,
    /// The writable targets in the order made, which a run's completion
    /// freezes ([`Lower::freeze`]).
    pub(super) made_writable: Vec<u32>,
    /// The writable targets of completed runs: a constant's or static's
    /// memory, which rustc interns, so a later run's store faults (a
    /// static's run reads a `static mut`'s `&mut` value).
    pub(super) frozen: FxMap<u32, ()>,
    /// The objects a mutable static's value reaches through mutable
    /// pointers ([`Lower::keep_mutable`]).
    mutable_memory: crate::names::FxSet<u32>,
    /// Per target, an object's global ([`NONE`] before; statics and texts
    /// are found by identity).
    object_global: Vec<u32>,
    /// The targets of statics, texts and procedures, by identity.
    static_targets: FxMap<u32, u32>,
    text_targets: FxMap<Box<[u8]>, u32>,
    function_targets: FxMap<u32, u32>,
    table_targets: FxMap<(TyId, TyId), u32>,
    /// Relocation items written before their target had a global
    /// ([`NONE`] for a runtime relocation's target, a procedure's
    /// demanded there), in runs: the end of each global's run, the next
    /// run and the next relocation to resolve ([`Lower::resolve_pending`]).
    pending: Vec<(u32, u32)>,
    runs: Vec<u32>,
    next_run: usize,
    resolved: usize,
    /// The procedures the resolved pending relocations name, demanded
    /// after the tables those relocations requested are built
    /// ([`Lower::demand_named`]).
    named: Vec<u32>,
    /// Relocations at unaligned offsets (packed fields), which the entry
    /// stores before the Rust main: global, offset, target, addend.
    pub(super) runtime: Vec<(u32, u64, u32, u64)>,
    /// The machine's local storage objects (snapshots and homes) whose
    /// storage has ended: an access through one faults.
    pub(super) dead: FxMap<u32, ()>,
    /// The caller location globals of call sites `(file, node)`, and
    /// the constant machine's location objects ([`super::caller`]).
    pub(super) site_globals: FxMap<(u32, u32), u32>,
    pub(super) site_objects: FxMap<(u32, u32), u32>,
    /// The global that values equal to one of a size and alignment share
    /// ([`Lower::shared_global`]).
    shared: FxMap<(Value, u64, u32), u32>,
    /// Per storage object of a local after its first, the first: the
    /// local's storage, so two objects of one local are one allocation.
    pub(super) origin: FxMap<u32, u32>,
    /// Per running activation and local, its storage objects
    /// ([`super::machine`]).
    pub(super) local_objects: FxMap<(u32, u32), Vec<u32>>,
    /// The (activation, local) keys of [`Self::local_objects`] in
    /// recording order ([`super::machine`]).
    pub(super) object_log: Vec<(u32, u32)>,
    /// The activations started so far (each one's serial number).
    pub(super) activations: u32,
    /// Whether the machine's statement may make a static-only read
    /// ([`super::consteval::Stop::StaticOnly`]): a static's evaluation
    /// outside inline constants.
    pub(super) allow_static_only: bool,
}

/// A constant on the evaluation path: its unevaluated dependencies, in
/// statement order, and the next one to visit.
struct Visit {
    def: u32,
    deps: Vec<u32>,
    next: usize,
    /// Its initializer's run, waiting for a constant it reached.
    run: Option<Run>,
}

/// A constant's initializer: its body, frame and entry block.
struct Init {
    at: usize,
    frame: Frame,
    block: Block,
}

impl Lower<'_> {
    /// A use of constant `def` of type `t`: a snapshot of its data global
    /// in a fresh slot (returned), its literal, a procedure's address or
    /// the pointer it holds loaded from its global (the operand), or
    /// nothing for a zero-sized value.
    pub(super) fn constant(
        &mut self,
        frame: Frame,
        def: u32,
        t: TyId,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        // A suppressed inline constant (a zero-length repeat's operand)
        // is never evaluated: a scalar's operand is an immediate no
        // instruction computes.
        if self.suppressed_inline(def) {
            return Ok(match self.repr_at(frame, t, node)? {
                Repr::Scalar(Ty::Ptr) => (Some(Operand::Null), NONE),
                Repr::Scalar(_) => (Some(Operand::Int(0)), NONE),
                _ => (None, NONE),
            });
        }
        let (size, align) = match self.repr_at(frame, t, node)? {
            Repr::Zero => return Ok((None, NONE)),
            // A wide float's value is its bits stored in a fresh slot, as
            // the reference stores a literal (`float-wide-bounds`).
            Repr::Obj { .. } if super::wide_float_ty(t).is_some() => {
                self.evaluate(def)?;
                let bits = super::consteval::bits_of(&self.data.values[&def]);
                return Ok((None, self.wide_float_slot(t, bits)));
            }
            Repr::Obj { size, align, .. } => (size, align),
            Repr::Scalar(ty) => {
                self.evaluate(def)?;
                let value = Value::clone(&self.data.values[&def]);
                // A procedure's address is its symbol's.
                if let [w] = &value[..]
                    && let Some((target, 0)) = w.target()
                    && let Target::Function(callee) = self.data.targets[target as usize]
                {
                    // A foreign callee takes its linker name at the
                    // use.
                    if self.k.foreign.contains_key(&callee) {
                        self.link_foreign_fn(callee)?
                            .map_err(|message| self.error(frame, node, message))?;
                    }
                    self.demand_proc(callee);
                    let dst = self.temp();
                    self.emit(Inst::Addr { dst, sym: callee });
                    return Ok((Some(Operand::Temp(dst)), NONE));
                }
                if value.iter().any(|w| w.target().is_some()) {
                    let data = self.def_global(def)?;
                    let dst = self.temp();
                    self.emit(Inst::LoadPtr {
                        dst,
                        ty,
                        ptr: Operand::Data(data),
                    });
                    return Ok((Some(Operand::Temp(dst)), NONE));
                }
                let bits = super::consteval::bits_of(&value);
                let scalar = match self.native_of(t) {
                    crate::lower::Native::Scalar(Ty::F32) => {
                        Scalar::Float(crate::literal::FloatTy::F32, Bits::new(bits))
                    }
                    crate::lower::Native::Scalar(Ty::F64) => {
                        Scalar::Float(crate::literal::FloatTy::F64, Bits::new(bits))
                    }
                    _ => Scalar::Integer(Bits::new(bits)),
                };
                return Ok((Some(self.scalar(frame, scalar, t, node)?), NONE));
            }
        };
        let data = self.def_global(def)?;
        let src = self.temp();
        self.emit(Inst::DataAddr { dst: src, data });
        let fresh = self.obj_slot(size, align);
        let dst = self.copy_slot(fresh);
        self.transfer(t, Operand::Temp(src), align, dst, align);
        Ok((None, fresh))
    }

    /// The data global of constant or static `def`, materialized on
    /// first demand.
    pub(super) fn def_global(&mut self, def: u32) -> LResult<u32> {
        if let Some(&id) = self.data.of_def.get(&def) {
            return Ok(id);
        }
        // Another crate's static is its declared symbol.
        if let Some((
            _,
            crate::metadata::Decl::Static {
                symbol, mutable, ..
            },
        )) = self.k.imported.decl(def)
        {
            let layout = *self.typed.layouts.get(self.static_ty(def));
            let exact = !symbol.starts_with(super::unit::SYMBOL_PREFIX);
            if let Some(&id) = self.data.by_name.get(symbol).filter(|_| exact) {
                self.data.of_def.insert(def, id);
                return Ok(id);
            }
            let id = self.p.globals.len() as u32;
            if exact {
                self.data.by_name.insert(symbol.to_owned(), id);
            }
            let name = self.p.symbols.globals.len() as u32;
            self.p.symbols.globals.push(symbol.to_owned());
            self.p.globals.push(Global {
                size: layout.size.max(u64::from(layout.align)),
                align: layout.align,
                items: self.p.data.len() as u32,
                items_end: self.p.data.len() as u32,
                writable: mutable || layout.interior_mutable(),
                thread_local: self.k.is_thread_local(def),
                table: u32::MAX,
                name,
                declare: true,
                weak: false,
            });
            self.data.of_def.insert(def, id);
            return Ok(id);
        }
        if self.k.foreign.contains_key(&def) {
            return self.foreign_global(def);
        }
        self.evaluate(def)?;
        let value = Value::clone(&self.data.values[&def]);
        let t = self.b.bodies[self.init_of[def as usize] as usize].result;
        // (An associated constant's instance is keyed past the definitions.)
        let place = (self.k.defs.get(def as usize)).is_some_and(|d| d.kind == DefKind::Static);
        if !place {
            let id = self.shared_global(value, t);
            self.data.of_def.insert(def, id);
            return Ok(id);
        }
        if self.static_mutable(def) {
            self.keep_mutable(&value);
        }
        let id = self.data_global(value.into_writes(), t);
        // A mutable static's global is written
        // (`generic-captures/cleanup`).
        if self.static_mutable(def) {
            self.p.globals[id as usize].writable = true;
        }
        if self.k.is_thread_local(def) {
            // The entry's stores reach the main thread's copy only.
            if self
                .data
                .runtime
                .last()
                .is_some_and(|&(global, ..)| global == id)
            {
                return Err(self.def_error(def, UNSUPPORTED));
            }
            self.p.globals[id as usize].thread_local = true;
        }
        // An empty static adds nothing to the section it names, where the
        // byte that gives it an address would.
        if let Some(section) = self.p.sections.get(&def)
            && self.typed.layouts.get(t).size != 0
        {
            self.p.global_sections.insert(id, section.clone());
        }
        // A library's published static has its linker name, as does an
        // exported one.
        if let Some(name) = self.data.static_names.remove(&def) {
            self.p.globals[id as usize].name = self.p.symbols.globals.len() as u32;
            self.data.by_name.insert(name.clone(), id);
            self.p.symbols.globals.push(name);
        }
        self.data.of_def.insert(def, id);
        Ok(id)
    }

    /// Foreign static `def`'s global: the global its linker name already
    /// has, or a declaration of external storage of its type. Several
    /// declarations may give it other types, and one stands for them all.
    /// A place took its name at its node; a relocation takes it here, a
    /// conflict at the first function body's root.
    fn foreign_global(&mut self, def: u32) -> LResult<u32> {
        let name = match self.data.static_names.get(&def) {
            Some(name) => name.clone(),
            None => self.k.names.get(self.k.defs[def as usize].name).to_owned(),
        };
        if self.data.weak.contains_key(&def) {
            return self.weak_holder(def, name);
        }
        self.link_foreign_static(def)
            .map_err(|message| self.first_body_error(message))?;
        let known = self.data.by_name.get(&name).copied();
        let t = self.static_ty(def);
        if t == NONE || !self.typed.layouts.get(t).is_sized() {
            return match known {
                Some(id) => {
                    self.data.of_def.insert(def, id);
                    Ok(id)
                }
                None => Err(self.def_error(def, UNSUPPORTED)),
            };
        }
        let layout = *self.typed.layouts.get(t);
        let size = layout.size.max(u64::from(layout.align));
        if let Some(id) = known {
            let writable = self.static_mutable(def) || layout.interior_mutable();
            let global = &mut self.p.globals[id as usize];
            if global.declare {
                global.size = global.size.max(size);
                global.align = global.align.min(layout.align);
                global.writable |= writable;
            }
            self.data.of_def.insert(def, id);
            return Ok(id);
        }
        let id = self.p.globals.len() as u32;
        let symbol = self.p.symbols.globals.len() as u32;
        self.p.symbols.globals.push(name.clone());
        self.p.globals.push(Global {
            size,
            align: layout.align,
            items: self.p.data.len() as u32,
            items_end: self.p.data.len() as u32,
            writable: self.static_mutable(def) || layout.interior_mutable(),
            thread_local: self.k.is_thread_local(def),
            table: u32::MAX,
            name: symbol,
            declare: true,
            weak: false,
        });
        self.data.by_name.insert(name, id);
        self.data.of_def.insert(def, id);
        Ok(id)
    }

    /// `extern_weak` foreign static `def`'s storage, as rustc's
    /// `check_and_apply_linkage` and the reference make it: a read-only
    /// holder of symbol `name`'s address, null when no definition links.
    /// The name is linked like any foreign declaration's (a place linked
    /// it at its node; a relocation links it here).
    fn weak_holder(&mut self, def: u32, name: String) -> LResult<u32> {
        let t = self.static_ty(def);
        if t == NONE || !self.typed.layouts.get(t).is_sized() {
            return Err(self.def_error(def, UNSUPPORTED));
        }
        self.link_foreign_static(def)
            .map_err(|message| self.first_body_error(message))?;
        let layout = *self.typed.layouts.get(t);
        let owner = self.data.weak_owner.get(&def).copied().unwrap_or(def);
        let item = match self.data.weak_targets.get(&owner) {
            Some(&item) => item,
            None => {
                let item = self.weak_target(owner, name)?;
                self.data.weak_targets.insert(owner, item);
                item
            }
        };
        let id = self.p.globals.len() as u32;
        let items = self.p.data.len() as u32;
        self.p.data.push(item);
        self.p.globals.push(Global {
            size: layout.size.max(u64::from(layout.align)),
            align: layout.align,
            items,
            items_end: items + 1,
            writable: false,
            thread_local: false,
            table: u32::MAX,
            name: u32::MAX,
            declare: false,
            weak: false,
        });
        self.data.of_def.insert(def, id);
        Ok(id)
    }

    /// The address item of `owner`, which took a weak static's symbol
    /// `name`. A strong foreign declaration or a definition (an export)
    /// is that procedure or global: the reference's and the linker's
    /// binding. An `extern_weak` static owner's symbol is a weak
    /// declaration: a function of the pointer's signature, queued like a
    /// foreign one ([`super::unit`]), or a global of the static's layout.
    fn weak_target(&mut self, owner: u32, name: String) -> LResult<DataItem> {
        let static_owner = self
            .k
            .defs
            .get(owner as usize)
            .is_some_and(|d| d.kind == crate::names::DefKind::Static);
        if !self.data.weak.contains_key(&owner) {
            if static_owner {
                return Ok(DataItem::Addr {
                    global: self.def_global(owner)?,
                    addend: 0,
                });
            }
            self.demand_proc(owner);
            return Ok(DataItem::Function(owner));
        }
        let t = self.static_ty(owner);
        if self.weak_signature(t).is_some() {
            self.p.symbols.named.insert(owner, name);
            self.demand_proc(owner);
            return Ok(DataItem::Function(owner));
        }
        let layout = *self.typed.layouts.get(t);
        let global = self.p.globals.len() as u32;
        let symbol = self.p.symbols.globals.len() as u32;
        self.p.symbols.globals.push(name.clone());
        self.p.globals.push(Global {
            size: layout.size.max(u64::from(layout.align)),
            align: layout.align,
            items: self.p.data.len() as u32,
            items_end: self.p.data.len() as u32,
            writable: self.static_mutable(owner) || layout.interior_mutable(),
            thread_local: self.k.is_thread_local(owner),
            table: u32::MAX,
            name: symbol,
            declare: true,
            weak: true,
        });
        // A strong foreign static of the same name shares it.
        self.data.by_name.insert(name, global);
        self.data.weak_decls.push((owner, false, global));
        Ok(DataItem::Addr { global, addend: 0 })
    }

    /// Makes each weak declaration whose name a strong declaration also
    /// took strong: one symbol, bound as the strong reference requires
    /// (the reference's single declaration).
    pub(super) fn bind_weak(&mut self) {
        for &(owner, function, at) in &self.data.weak_decls {
            if self.data.strong.contains_key(&owner) {
                match function {
                    true => self.p.functions[at as usize].weak = false,
                    false => self.p.globals[at as usize].weak = false,
                }
            }
        }
    }

    /// The signature of a function pointer type `t`, or of the function
    /// pointer an `Option`-like enum of a pointer's layout wraps.
    pub(super) fn weak_signature(&self, t: TyId) -> Option<TyId> {
        let types = &self.typed.types;
        match types.kind(t) {
            TyKind::Function { .. } => Some(t),
            TyKind::Adt { targs, .. }
                if types.list(targs).len() == 1
                    && self.typed.layouts.get(t).size == self.word_size() =>
            {
                let inner = types.list(targs)[0];
                matches!(types.kind(inner), TyKind::Function { .. }).then_some(inner)
            }
            _ => None,
        }
    }

    /// Whether static `def` is declared `mut`.
    pub(super) fn static_mutable(&self, def: u32) -> bool {
        // (An associated constant's instance is keyed past the
        // definitions.)
        super::unit::static_is_mut(self.k, def)
    }

    /// Evaluates a source library's closed inherent constants of plain
    /// types, used or not, for the values its metadata carries to its
    /// clients' typers (`nested-constant-owners`: `[0;
    /// Renamed::ASSOCIATED[0] as usize]`; alloc's `[0;
    /// char::MAX_LEN_UTF8]`). A failure is left to a use, as an
    /// associated constant's is.
    pub(super) fn inherent_constants(&mut self, unit: &super::Unit<'_>) {
        if !unit.source_core || unit.library.is_none() {
            return;
        }
        for def in self.initialized.clone() {
            let at = self.init_of[def as usize];
            if self.k.defs[def as usize].kind != crate::names::DefKind::Const
                || !self.typed.inherent_headers.contains_key(&def)
                || self.data.values.contains_key(&def)
            {
                continue;
            }
            let ty = self.b.bodies[at as usize].result;
            if crate::metadata::value::leaves(self.typed, ty, 0, &mut |_, _| {}) {
                let _ = self.evaluate(def);
            }
        }
    }

    /// Records each evaluated local constant's and static's value image,
    /// when it is plain bytes (no pointer) within the exported cap, for
    /// the library's metadata.
    pub(super) fn constant_images(&mut self) {
        let defs = self.k.defs.len();
        for (&key, value) in &self.data.values {
            // A closed associated constant's instance is the constant's
            // own value (`nested-constant-owners`: `impl Carrier { pub
            // const ASSOCIATED: [u8; 2] = .. }`).
            let def = match (key as usize).checked_sub(defs) {
                None => key,
                Some(i) if self.mono.const_args[i] == crate::types::ty::List::EMPTY => {
                    self.mono.const_inits[i].0
                }
                Some(_) => continue,
            };
            let Some(d) = self.k.defs.get(def as usize) else {
                continue;
            };
            let at = self.init_of[key as usize];
            if !matches!(
                d.kind,
                crate::names::DefKind::Const | crate::names::DefKind::Static
            ) || d.file == NONE
                || at == NONE
            {
                continue;
            }
            // A value past the exported cap stays with its storage.
            let size = self
                .typed
                .layouts
                .get(self.b.bodies[at as usize].result)
                .size;
            if size > crate::metadata::value::VALUE_CAP {
                continue;
            }
            let size = size as usize;
            let mut image = vec![0u8; size];
            let mut pointers = Vec::new();
            let plain = value.iter().all(|w| {
                if w.is_uninit() {
                    return true;
                }
                // A whole pointer to a local static keeps its target.
                if let Some((t, addend)) = w.target() {
                    return match self.data.targets[t as usize] {
                        Target::Static(target) if !self.k.imported.contains(target) => {
                            pointers.push((w.offset, target, addend));
                            true
                        }
                        _ => false,
                    };
                }
                let (start, len) = (w.offset as usize, usize::from(w.bytes));
                if w.bytes == FRAGMENT || start + len > size {
                    return false;
                }
                image[start..start + len].copy_from_slice(&w.bits.to_le_bytes()[..len]);
                true
            });
            if plain && !self.p.constants.contains_key(&def) {
                self.p.constants.insert(def, image);
                if !pointers.is_empty() {
                    self.p.static_pointers.insert(def, pointers);
                }
            }
        }
    }

    /// The type of static `def`.
    pub(super) fn static_ty(&self, def: u32) -> TyId {
        match self.init_of.get(def as usize) {
            Some(&at) if at != NONE => self.b.bodies[at as usize].result,
            // An imported static's type is its declaration's, as is a
            // foreign one's.
            Some(_) if self.k.imported.contains(def) || self.k.foreign.contains_key(&def) => {
                self.typed.def_type(def).unwrap_or(NONE)
            }
            _ => NONE,
        }
    }

    /// A new read-only data global of type `t` holding `writes`. A
    /// zero-sized value still has aligned, nonnull backing: one zeroed
    /// unit of its alignment. A byte array of at least [`WORDS`] bytes is
    /// eight-aligned and written in words.
    pub(super) fn data_global(&mut self, writes: Vec<Write>, t: TyId) -> u32 {
        let layout = *self.typed.layouts.get(t);
        let bytes = match self.typed.types.kind(t) {
            TyKind::Array { elem, .. } => self.typed.layouts.get(elem).size == 1,
            _ => false,
        };
        let size = layout.size.max(u64::from(layout.align));
        let id = self.global(writes, size, layout.align, bytes && size >= WORDS);
        // Interior-mutable storage is writable (an `AtomicU32`,
        // `atomic-storage-native/projected-constant`).
        if layout.interior_mutable() {
            self.p.globals[id as usize].writable = true;
        }
        id
    }

    /// The data global of constant or promoted value `value`, whose memory
    /// nothing writes to. Such a value has no address of its own: over the
    /// original std equal ones share a global (each index in a macro's
    /// unrolled loop has a location, all of them the macro call's).
    /// Elsewhere each has its own, as the reference numbers them.
    pub(super) fn shared_global(&mut self, value: Value, t: TyId) -> u32 {
        let layout = self.typed.layouts.get(t);
        if !self.k.hosted || layout.interior_mutable() {
            return self.data_global(value.into_writes(), t);
        }
        let key = (value, layout.size, layout.align);
        if let Some(&id) = self.data.shared.get(&key) {
            return id;
        }
        let id = self.data_global(key.0.to_vec(), t);
        self.data.shared.insert(key, id);
        id
    }

    /// The data global holding text `bytes`, shared by equal contents.
    pub(super) fn text_global(&mut self, bytes: &[u8]) -> u32 {
        if let Some(&id) = self.data.texts.get(bytes) {
            return id;
        }
        let size = (bytes.len() as u64).max(1);
        let id = self.global(byte_writes(bytes), size, 1, size >= WORDS);
        self.data.texts.insert(bytes.into(), id);
        id
    }

    /// The target of `target`'s identity (a fresh one per object).
    pub(super) fn target(&mut self, target: Target) -> u32 {
        let next = self.data.targets.len() as u32;
        let existing = match &target {
            Target::Static(def) => *self.data.static_targets.entry(*def).or_insert(next),
            Target::Text(bytes) => match self.data.text_targets.get(bytes) {
                Some(&t) => t,
                None => {
                    self.data.text_targets.insert(bytes.clone(), next);
                    next
                }
            },
            Target::Function(def) => *self.data.function_targets.entry(*def).or_insert(next),
            // One per table, whichever selection names it.
            &Target::Table(source, object) => {
                let concrete = self.mono.tables[source as usize].concrete;
                *self
                    .data
                    .table_targets
                    .entry((concrete, object))
                    .or_insert(next)
            }
            Target::Object(..) => next,
        };
        if existing == next {
            self.data.targets.push(target);
            self.data.object_global.push(NONE);
        }
        existing
    }

    /// The global of target `t`, if materialized.
    fn target_global(&self, t: u32) -> Option<u32> {
        match &self.data.targets[t as usize] {
            Target::Static(def) => self.data.of_def.get(def).copied(),
            Target::Text(bytes) => self.data.texts.get(bytes).copied(),
            Target::Object(..) => Some(self.data.object_global[t as usize]).filter(|&g| g != NONE),
            Target::Function(_) => None,
            &Target::Table(source, object) => self.table_global(source, object),
        }
    }

    /// Keeps the objects a `static mut`'s value `writes` reaches through
    /// mutable pointers writable: they are the static's memory (rustc
    /// interns them as mutable), which the program may store to.
    fn keep_mutable(&mut self, writes: &[Write]) {
        for w in writes {
            let Some((t, _)) = w.target().filter(|_| !w.permit().writes_nothing()) else {
                continue;
            };
            let Target::Object(value, _) = &self.data.targets[t as usize] else {
                continue;
            };
            if self.data.mutable_memory.insert(t) {
                let value = Value::clone(value);
                self.keep_mutable(&value);
            }
            let global = self.data.object_global[t as usize];
            if global != NONE {
                self.p.globals[global as usize].writable = true;
            }
        }
    }

    /// The global of target `t`, materialized on demand.
    fn materialize(&mut self, t: u32) -> LResult<u32> {
        if let Some(global) = self.target_global(t) {
            return Ok(global);
        }
        Ok(match &self.data.targets[t as usize] {
            &Target::Static(def) => self.def_global(def)?,
            Target::Text(bytes) => {
                let bytes = bytes.clone();
                self.text_global(&bytes)
            }
            Target::Object(value, ty) => {
                let (value, ty) = (Value::clone(value), *ty);
                let global = if self.data.mutable_memory.contains(&t) {
                    let global = self.data_global(value.into_writes(), ty);
                    self.p.globals[global as usize].writable = true;
                    global
                } else {
                    self.shared_global(value, ty)
                };
                self.data.object_global[t as usize] = global;
                global
            }
            Target::Function(_) => unreachable!("procedures have no data"),
            &Target::Table(source, object) => self.materialize_table(source, object),
        })
    }

    /// Materializes the pending relocation targets, first named first,
    /// and patches their relocations.
    ///
    /// One global's run at a time, as the reference resolves them: the
    /// run's targets are materialized in order, then the procedures it
    /// names are demanded and lowered (with the tables its targets
    /// requested) before the next run's targets (`static R: fn() = r;
    /// static P: &u32 = &5;` used in that order: `r`'s data precedes
    /// `5`). Returns whether runs remain.
    pub(super) fn resolve_pending(&mut self) -> LResult<bool> {
        while self.data.next_run < self.data.runs.len() {
            let end = self.data.runs[self.data.next_run] as usize;
            self.data.next_run += 1;
            let named = self.data.named.len();
            while self.data.resolved < end {
                let (item, target) = self.data.pending[self.data.resolved];
                self.data.resolved += 1;
                if let Target::Function(def) = self.data.targets[target as usize] {
                    self.data.named.push(def);
                    continue;
                }
                let global = match self.materialize(target) {
                    Ok(global) => global,
                    // A provided function's data outside the profile:
                    // the item's global is left out with its users.
                    Err(_) if self.tolerant => {
                        if item != NONE {
                            self.broken.push(item);
                        }
                        continue;
                    }
                    Err(error) => return Err(error),
                };
                if item == NONE {
                    continue;
                }
                if let DataItem::Addr { global: at, .. } = &mut self.p.data[item as usize] {
                    *at = global;
                }
            }
            if self.data.named.len() > named {
                return Ok(self.data.next_run < self.data.runs.len());
            }
        }
        self.data.pending.clear();
        self.data.runs.clear();
        self.data.next_run = 0;
        self.data.resolved = 0;
        Ok(false)
    }

    /// Demands the procedures the resolved relocations named, in order:
    /// after the tables they requested, whose callables come first
    /// (`callable-dispatch/static`: `const P: &dyn Fn(u8) -> u8 = &F`
    /// lowers its table's target before `F`'s function).
    pub(super) fn demand_named(&mut self) {
        for def in std::mem::take(&mut self.data.named) {
            self.demand_proc(def);
        }
    }

    /// A relocation item to `target`: a procedure (demanded with the
    /// pending ones), a target's global, or a pending one.
    fn reloc_item(&mut self, target: u32, addend: u64) -> DataItem {
        if let Target::Table(source, object) = self.data.targets[target as usize] {
            self.request_table(source, object);
        }
        if let Target::Function(def) = self.data.targets[target as usize] {
            // A procedure a data value names (an instance, a trait impl
            // method, a free function) is demanded with the pending
            // relocations, after the procedures
            // (`dispatch-run-static-pointer`).
            self.data.pending.push((NONE, target));
            return DataItem::Function(def);
        }
        let global = match self.target_global(target) {
            Some(global) => global,
            None => {
                let item = self.p.data.len() as u32;
                self.data.pending.push((item, target));
                NONE
            }
        };
        DataItem::Addr { global, addend }
    }

    /// `w`, or the number that relocation `w` to an object without bytes
    /// comes to: over the original std nothing backs one, and its alignment
    /// is its address, as with rustc. (A table of empty slices would have a
    /// relocation for each.)
    fn settled(&self, w: Write) -> Write {
        let Some((target, addend)) = w.target().filter(|_| self.k.hosted) else {
            return w;
        };
        let align = match &self.data.targets[target as usize] {
            Target::Text(bytes) if bytes.is_empty() => 1,
            Target::Object(_, ty) => match self.typed.layouts.get(*ty) {
                layout if layout.is_sized() && layout.size == 0 => layout.align,
                _ => return w,
            },
            _ => return w,
        };
        Write {
            offset: w.offset,
            bytes: self.word_align() as u8,
            bits: u128::from(self.wrapped_word(u64::from(align).wrapping_add(addend))),
        }
    }

    /// A new read-only data global of `size` bytes at `align`. A scalar
    /// at an offset its width does not divide (a packed field) is written
    /// byte by byte; `words` raises the alignment to eight and writes
    /// each whole eight-byte unit of bytes as one word. A relocation at
    /// an unaligned offset is zero here, stored by the entry: the global
    /// is writable (`thin-native/packed-reference`).
    fn global(&mut self, mut writes: Vec<Write>, size: u64, align: u32, words: bool) -> u32 {
        // Uninitialized bytes are zero data.
        writes.retain(|w| !w.is_uninit());
        writes.sort_by_key(|w| w.offset);
        let items = self.p.data.len() as u32;
        let id = self.p.globals.len() as u32;
        let mark = self.request_mark();
        let pending = self.data.pending.len();
        let mut writable = false;
        let mut at = 0u64;
        let mut next = 0;
        while next < writes.len() {
            let w = self.settled(writes[next]);
            if words && w.offset / 8 < size / 8 {
                // The whole unit's bytes, little-endian.
                let unit = w.offset / 8 * 8;
                let mut bits = 0u64;
                while let Some(b) = writes.get(next).filter(|b| b.offset < unit + 8) {
                    bits |= (b.bits as u64) << (8 * (b.offset - unit));
                    next += 1;
                }
                self.zero(items, unit - at);
                let bits = Bits::new(u128::from(bits));
                self.p.data.push(DataItem::Scalar { ty: Ty::I64, bits });
                at = unit + 8;
                continue;
            }
            next += 1;
            self.zero(items, w.offset - at);
            if let Some((target, addend)) = w.target() {
                if w.offset.is_multiple_of(w.width()) {
                    let item = self.reloc_item(target, addend);
                    self.p.data.push(item);
                } else {
                    self.runtime_reloc(target);
                    self.data.runtime.push((id, w.offset, target, addend));
                    self.zero(items, w.width());
                    writable = true;
                }
                at = w.offset + w.width();
                continue;
            }
            if !w.offset.is_multiple_of(u64::from(w.bytes)) {
                for byte in 0..u64::from(w.bytes) {
                    let bits = (w.bits >> (8 * byte)) & 0xff;
                    if bits == 0 {
                        self.zero(items, 1);
                    } else {
                        let bits = Bits::new(bits);
                        self.p.data.push(DataItem::Scalar { ty: Ty::U8, bits });
                    }
                }
            } else {
                let ty = match w.bytes {
                    1 => Ty::U8,
                    2 => Ty::U16,
                    4 => Ty::U32,
                    8 => Ty::I64,
                    _ => Ty::I128,
                };
                let bits = Bits::new(w.bits);
                self.p.data.push(DataItem::Scalar { ty, bits });
            }
            at = w.offset + u64::from(w.bytes);
        }
        self.zero(items, size - at);
        self.order_requests(mark);
        // This global's pending relocations are one run.
        if self.data.pending.len() > pending {
            self.data.runs.push(self.data.pending.len() as u32);
        }
        debug_assert_eq!(id, self.p.globals.len() as u32, "no global nests");
        self.p.globals.push(Global {
            size,
            align: if words { align.max(8) } else { align },
            items,
            items_end: self.p.data.len() as u32,
            writable,
            thread_local: false,
            table: u32::MAX,
            name: u32::MAX,
            declare: false,
            weak: false,
        });
        id
    }

    /// Demands the target of a relocation the entry stores with the
    /// pending ones, after the last procedure
    /// (`persistent-native/packed-functions`: the function is lowered
    /// last).
    fn runtime_reloc(&mut self, target: u32) {
        let function = matches!(self.data.targets[target as usize], Target::Function(_));
        if function || self.target_global(target).is_none() {
            self.data.pending.push((NONE, target));
        }
    }

    /// Whether a relocation needs the entry's store.
    pub(super) fn has_runtime_relocs(&self) -> bool {
        !self.data.runtime.is_empty()
    }

    /// The entry's stores of the unaligned relocations, in record order:
    /// the target's address into its global at the offset.
    pub(super) fn runtime_relocs(&mut self) {
        for at in 0..self.data.runtime.len() {
            let (global, offset, target, addend) = self.data.runtime[at];
            let value = self.temp();
            match self.data.targets[target as usize] {
                Target::Function(def) => self.emit(Inst::Addr {
                    dst: value,
                    sym: def,
                }),
                _ => {
                    let data = self.target_global(target).expect("materialized");
                    self.emit(Inst::DataAddr { dst: value, data });
                }
            }
            let mut value = Operand::Temp(value);
            if addend != 0 {
                let dst = self.temp();
                let offset = self.p.int(u128::from(addend));
                self.emit(Inst::Index {
                    dst,
                    base: value,
                    offset,
                });
                value = Operand::Temp(dst);
            }
            let base = self.temp();
            self.emit(Inst::DataAddr {
                dst: base,
                data: global,
            });
            let ptr = self.temp();
            let offset = self.p.int(u128::from(offset));
            self.emit(Inst::Index {
                dst: ptr,
                base: Operand::Temp(base),
                offset,
            });
            self.emit(Inst::StorePtr {
                ty: Ty::Ptr,
                value,
                ptr: Operand::Temp(ptr),
            });
        }
    }

    /// Appends `bytes` zero bytes, extending a preceding zero run of the
    /// global whose items start at `items`.
    fn zero(&mut self, items: u32, bytes: u64) {
        if bytes == 0 {
            return;
        }
        let own = self.p.data.len() > items as usize;
        match self.p.data.last_mut() {
            Some(DataItem::Zero(run)) if own => *run += bytes,
            _ => self.p.data.push(DataItem::Zero(bytes)),
        }
    }

    /// Evaluates `root` and the constants it names, dependencies first. A
    /// constant that needs an imported static's value the artifact does
    /// not carry (a reference's target) stops with [`IMPORTED_VALUE`] at
    /// that constant.
    pub(super) fn evaluate(&mut self, root: u32) -> LResult<()> {
        if self.data.values.contains_key(&root) {
            return Ok(());
        }
        // A published primitive constant (`u8::MAX`) has no initializer.
        if let Some(value) = self.primitive_value(root) {
            self.data.values.insert(root, value);
            return Ok(());
        }
        let mut open: FxMap<u32, ()> = FxMap::default();
        open.insert(root, ());
        let mut path = vec![self.visit(root)?];
        while let Some(top) = path.last_mut() {
            if let Some(&dep) = top.deps.get(top.next) {
                top.next += 1;
                if self.data.values.contains_key(&dep) {
                    continue;
                }
                if let Some(value) = self.primitive_value(dep) {
                    self.data.values.insert(dep, value);
                    continue;
                }
                if self.unvalued_import(dep) {
                    return Err(self.def_error(top.def, IMPORTED_VALUE));
                }
                if open.insert(dep, ()).is_some() {
                    return Err(self.cycle_error(dep));
                }
                let visit = self.visit(dep)?;
                path.push(visit);
                continue;
            }
            let def = top.def;
            let mut run = match top.run.take() {
                Some(run) => run,
                None => self.start_run(self.initializer(def)?.at),
            };
            match self.attempt(&mut run)? {
                Ok(value) => {
                    self.data.values.insert(def, value);
                    if let Err(message) = self.finish_run(def, run.first_target, run.forged) {
                        self.data.values.remove(&def);
                        return Err(self.value_error(def, message));
                    }
                    open.remove(&def);
                    path.pop();
                }
                // A constant past the entry block's scan, or a read
                // through a reference that needs a static's value: the
                // run waits for it.
                Err(dep) => {
                    if let Some(value) = self.primitive_value(dep) {
                        self.data.values.insert(dep, value);
                        if let Some(top) = path.last_mut() {
                            top.run = Some(run);
                        }
                        continue;
                    }
                    if self.unvalued_import(dep) {
                        return Err(self.def_error(def, IMPORTED_VALUE));
                    }
                    if open.insert(dep, ()).is_some() {
                        return Err(self.cycle_error(dep));
                    }
                    if let Some(top) = path.last_mut() {
                        top.run = Some(run);
                    }
                    let visit = self.visit(dep)?;
                    path.push(visit);
                }
            }
        }
        Ok(())
    }

    /// An error in the finished value of `def`, at its initializer.
    #[cold]
    pub(super) fn value_error(&self, def: u32, message: &'static str) -> LowerError {
        let (file, root) = self.b.bodies[self.init_of[def as usize] as usize].source;
        self.node_error(file, root, message)
    }

    /// Whether `dep` is imported and its provider stated neither its value
    /// nor its initializer.
    fn unvalued_import(&self, dep: u32) -> bool {
        self.k.imported.contains(dep) && self.init_of[dep as usize] == NONE
    }

    /// An error at a definition's source.
    pub(super) fn def_error(&self, def: u32, message: &'static str) -> LowerError {
        // An associated constant's instance is its constant's, an inline
        // constant's its holder's.
        let mut def = def;
        while let Some(i) = (def as usize).checked_sub(self.k.defs.len()) {
            def = self.mono.const_inits[i].0;
        }
        let d = &self.k.defs[def as usize];
        if d.file == NONE {
            return LowerError::new(0, 0, message);
        }
        let ast = &self.k.files[d.file as usize].ast;
        LowerError::new(
            d.file,
            ast.node(NodeId::from_index(d.node)).span.lo,
            message,
        )
    }

    /// Whether constant `def` is a suppressed inline constant.
    pub(super) fn suppressed_inline(&self, def: u32) -> bool {
        (def as usize)
            .checked_sub(self.k.defs.len())
            .and_then(|i| self.b.inlines.get(i))
            .is_some_and(|i| i.suppressed)
    }

    /// The cycle through constant `def`: an inline constant's is
    /// reported at the body holding it (the typer's messages,
    /// `inline-specialized/cycle`), any other's at its definition.
    fn cycle_error(&self, def: u32) -> LowerError {
        let first = self.k.defs.len();
        let inlines = self.b.inlines.len();
        let mut key = def as usize;
        let mut instance = false;
        while let Some(i) = key.checked_sub(first) {
            if i < inlines {
                let site = self.b.inlines[i];
                let sites = &self.typed.inline_sites;
                let at = sites
                    .binary_search_by_key(&(site.file, site.node), |s| (s.file, s.node))
                    .map_or(site.node, |s| sites[s].parent);
                let message = match instance {
                    true => crate::types::discr::INSTANCE_CYCLE,
                    false => crate::types::discr::INLINE_CYCLE,
                };
                let ast = &self.k.files[site.file as usize].ast;
                let lo = ast.node(NodeId::from_index(at)).span.lo;
                return LowerError::new(site.file, lo, message);
            }
            instance = true;
            key = self.mono.const_inits[i].0 as usize;
        }
        self.def_error(def, CYCLE)
    }

    fn unsupported(&self, file: u32, node: u32) -> LowerError {
        // An imported template's site is its body.
        let Some(source) = self.k.files.get(file as usize) else {
            return LowerError::new(file, 0, UNSUPPORTED);
        };
        let ast = &source.ast;
        LowerError::new(
            file,
            ast.node(NodeId::from_index(node)).span.lo,
            UNSUPPORTED,
        )
    }

    /// Constant or static `def`'s initializer body and its entry block.
    fn initializer(&self, def: u32) -> LResult<Init> {
        let at = self.init_of.get(def as usize).copied().unwrap_or(NONE);
        if at == NONE {
            return Err(self.def_error(def, UNSUPPORTED));
        }
        let record = self.b.bodies[at as usize];
        let [locals, values, _, blocks, projections] = self.b.ranges(at as usize);
        let frame = Frame {
            file: record.source.0,
            locals: locals.start,
            values: values.start,
            blocks: blocks.start,
            projections: projections.start,
            result: record.result,
        };
        let block = self.b.blocks[blocks.start];
        Ok(Init {
            at: at as usize,
            frame,
            block,
        })
    }

    /// Visits constant `def`: the unevaluated constants its initializer
    /// names before its first construct outside the profile.
    fn visit(&self, def: u32) -> LResult<Visit> {
        let init = self.initializer(def)?;
        let mut deps = Vec::new();
        for at in init.block.first..init.block.end {
            let id = match self.b.stmts[at as usize].kind {
                StmtKind::Value(id) => id,
                StmtKind::Live(_)
                | StmtKind::Dead(_)
                | StmtKind::EndStorage { .. }
                | StmtKind::Mention(_)
                | StmtKind::FakeRead(_)
                | StmtKind::GuardStart
                | StmtKind::GuardSuccess { .. }
                | StmtKind::Drop { .. }
                | StmtKind::Project(_)
                | StmtKind::Select { .. } => continue,
                StmtKind::Store { .. } | StmtKind::BindView(_) => break,
            };
            match self.b.values[init.frame.values + id as usize].rvalue {
                Rvalue::Constant(dep) if !self.data.values.contains_key(&dep) => deps.push(dep),
                Rvalue::Call { callee, .. } if !self.ctor_callee(&init, callee) => break,
                Rvalue::IsVariant { .. }
                | Rvalue::Len(_)
                | Rvalue::TextEq { .. }
                | Rvalue::Validate(_) => break,
                _ => {}
            }
        }
        Ok(Visit {
            def,
            deps,
            next: 0,
            run: None,
        })
    }

    /// Whether a call's callee value names a constructor.
    fn ctor_callee(&self, init: &Init, callee: u32) -> bool {
        self.callee_item(init.frame, callee)
            .is_some_and(|(def, _)| self.is_ctor(def))
    }

    /// Evaluates constant or static `def`'s initializer on the constant
    /// machine ([`super::machine`]); its named constants are evaluated.
    /// `Err` names a constant or static a read needs first.
    fn attempt(&mut self, run: &mut Run) -> LResult<Result<Value, u32>> {
        let outer = std::mem::replace(&mut self.data.validity.run, run.forged);
        let ended = self.run_body(run);
        run.forged = std::mem::replace(&mut self.data.validity.run, outer);
        match ended {
            Ok(value) => {
                self.check_final(run, &value)?;
                self.freeze(run);
                Ok(Ok(value))
            }
            Err(Halt {
                stop: Stop::Need(dep),
                ..
            }) => Ok(Err(dep)),
            Err(Halt {
                stop: Stop::Unsupported | Stop::StaticOnly(_),
                file,
                node,
                ..
            }) => Err(self.unsupported(file, node)),
            Err(Halt {
                stop: Stop::Budget,
                file,
                node,
                ..
            }) => Err(self.node_error(file, node, super::consteval::WALK_LIMIT)),
            // A foreign static's read in the initializer is reported at
            // the read; in an executed `const fn` body at the body, with
            // the machine's message.
            Err(Halt {
                stop: Stop::Fault(crate::types::foreign::FOREIGN_VALUE),
                file,
                root,
                node,
            }) => Err(match self.b.bodies[run.body()].source == (file, root) {
                true => self.node_error(file, node, crate::types::foreign::FOREIGN_VALUE),
                false => self.node_error(file, root, crate::types::foreign::EXEC_FOREIGN_VALUE),
            }),
            // A long evaluation is reported at the loop or call taking
            // another turn, as rustc does.
            Err(Halt {
                stop: Stop::Fault(message @ (longeval::MESSAGE | longeval::RUNAWAY)),
                file,
                node,
                ..
            }) => Err(self.node_error(file, node, message)),
            // A fault inside an inline constant is reported at its root.
            Err(Halt {
                stop: Stop::Fault(message),
                file,
                root,
                node,
            }) => {
                let root = self.inline_const_root(file, root, node).unwrap_or(root);
                Err(self.node_error(file, root, message))
            }
        }
    }

    /// A scalar of type `t`, unless its bits are zero.
    pub(super) fn scalar_write(&self, scalar: Scalar, t: TyId) -> Value {
        let bytes = self.typed.layouts.get(t).size as u8;
        let mask = u128::MAX >> (128 - 8 * u32::from(bytes.clamp(1, 16)));
        let bits = match scalar {
            Scalar::Integer(bits) | Scalar::Float(_, bits) => bits.get() & mask,
            Scalar::Bool(value) => u128::from(value),
            Scalar::Char(c) => u128::from(u32::from(c)),
        };
        Value::scalar(bits, u32::from(bytes))
    }

    /// A tuple, array, struct or variant value of `t`: the tag of
    /// `variant` and each operand at its field offset; none past
    /// `MAX_WRITES`.
    pub(super) fn aggregate_writes(
        &self,
        t: TyId,
        variant: u32,
        operands: &[&[Write]],
    ) -> Option<Vec<Write>> {
        let count: u64 = operands.iter().map(|o| o.len() as u64).sum();
        if count >= MAX_WRITES {
            return None;
        }
        let layouts = &self.typed.layouts;
        let layout = *layouts.get(t);
        let adts = &self.typed.adts;
        let mut out = Vec::new();
        let mut first = 0;
        if variant != NONE {
            let v = adts.variants[variant as usize];
            first = v.first - adts.variants[adts.adts[v.adt as usize].first as usize].first;
            // A niche-encoded enum's variant but the payload's is its niche
            // value (a null carrier's the zeroed pointer).
            if layout.flags & NULL_CARRIER != 0
                && let Some(carrier) = layouts.carrier(t)
                && let Some(value) = carrier.value(adts.variant_index(variant))
                && value != 0
            {
                out.push(Write {
                    offset: u64::from(layout.tag_offset),
                    bytes: layouts.get(layout.tag).size as u8,
                    bits: value,
                });
            }
            if layout.tag != NONE && layout.flags & NULL_CARRIER == 0 {
                let bytes = layouts.get(layout.tag).size as u8;
                let mask = u128::MAX >> (128 - 8 * u32::from(bytes));
                let bits = adts.discrs[variant as usize] & mask;
                if bits != 0 {
                    out.push(Write {
                        offset: u64::from(layout.tag_offset),
                        bytes,
                        bits,
                    });
                }
            }
        }
        let stride = match self.typed.types.kind(t) {
            TyKind::Array { elem, .. } => Some(layouts.get(elem).size),
            _ => None,
        };
        for (at, operand) in operands.iter().enumerate() {
            let offset = match stride {
                Some(stride) => stride * at as u64,
                None => layouts.offset(t, first + at as u32),
            };
            out.extend(operand.iter().map(|w| Write {
                offset: w.offset + offset,
                ..*w
            }));
        }
        Some(out)
    }

    /// An array of `t` whose every element is `elem`; none past
    /// `MAX_WRITES`.
    pub(super) fn repeat_writes(&self, t: TyId, elem: &[Write]) -> Option<Vec<Write>> {
        let TyKind::Array {
            elem: elem_ty,
            len_lo,
            len_hi,
        } = self.typed.types.kind(t)
        else {
            return Some(Vec::new());
        };
        if elem.is_empty() {
            return Some(Vec::new());
        }
        let len = u64::from(len_lo) | u64::from(len_hi) << 32;
        if len.saturating_mul(elem.len() as u64) > MAX_WRITES {
            return None;
        }
        let stride = self.typed.layouts.get(elem_ty).size;
        let writes = (0..len)
            .flat_map(|at| {
                elem.iter().map(move |w| Write {
                    offset: w.offset + stride * at,
                    ..*w
                })
            })
            .collect();
        Some(writes)
    }
}

impl Lower<'_> {
    /// Each instance takes the reference's number
    /// ([`crate::monomorphization::trace`]): the walk's trace replayed with each
    /// evaluated constant's value in place of its initializer's walk.
    pub(super) fn renumber(&mut self) {
        let numbers = self.mono.renumber(|key| self.value_demands(key));
        for (symbol, &number) in self.p.symbols.instances.iter_mut().zip(&numbers) {
            symbol.1 = number;
        }
    }

    /// The procedures, statics and object tables constant `key`'s
    /// evaluated value points to, in order, as the reference demands
    /// them; `None` before its evaluation.
    fn value_demands(&self, key: u32) -> Option<Vec<crate::monomorphization::Event>> {
        let value = self.data.values.get(&key)?;
        let mut out = Vec::new();
        self.write_demands(value, &mut out, 0)?;
        Some(out)
    }

    fn write_demands(
        &self,
        value: &[Write],
        out: &mut Vec<crate::monomorphization::Event>,
        depth: u32,
    ) -> Option<()> {
        use crate::monomorphization::Event;
        if depth > 64 {
            return None;
        }
        let trace = &self.mono.trace;
        for write in value {
            let Some((target, _)) = write.target() else {
                continue;
            };
            match self.data.targets.get(target as usize)? {
                &Target::Function(sym) if crate::lowered::is_instance(sym) => {
                    out.push(Event::Use(sym - crate::lowered::SYM_INST));
                }
                &Target::Function(sym) => {
                    let at = match crate::lowered::is_closure(sym) {
                        true => self.closure_body[(sym - crate::lowered::SYM_CLOSURE) as usize],
                        false => self.body_of.get(sym as usize).copied().unwrap_or(NONE),
                    };
                    if let Some(&seg) = trace.body_seg.get(&at) {
                        out.push(Event::Revisit(seg));
                    }
                }
                Target::Object(value, _) => self.write_demands(value, out, depth + 1)?,
                &Target::Static(def) => {
                    if let Some(&seg) = trace.const_seg.get(&def) {
                        out.push(Event::Const(def, seg));
                    }
                }
                Target::Text(_) => {}
                // The selected table, then the upcast one it names.
                &Target::Table(source, object) => {
                    out.push(Event::Table(source));
                    let concrete = self.mono.tables[source as usize].concrete;
                    match self.mono.table_of.get(&(concrete, object)) {
                        Some(&upcast) if upcast != source => out.push(Event::Table(upcast)),
                        _ => {}
                    }
                }
            }
        }
        Some(())
    }
}
