//! A program whose functions several threads rewrite at once.
//!
//! A phase of the optimizer visits the functions in an order, and what it
//! makes of one can depend on what it has made of others. [`Phase`] keeps
//! that order's result where threads finish the functions out of order.
//! Every thread works on a copy of the program that shares its tables and
//! names; the function bodies lie in the phase, as they were and, once
//! finished, as they are. A visit sees another function as the phase in its
//! order would show it: finished if it comes earlier, else as it was.
//!
//! Two things cannot be known before a visit's turn: what an earlier visit
//! that is not finished will make of its function, and the numbers of the
//! symbols and other records that the program does not have yet. A visit
//! that needs one of them is *refused*. Its result means nothing, and it is
//! made again in its turn, on the program itself, when all earlier visits
//! are finished.

use super::*;
use crate::compat::{BadAlloc, owned::Owned, vector};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

type Body = NullableOwned<FunctionBody>;

/// What a visit finds out about its function besides the body.
#[derive(Clone, Copy, Default)]
pub struct Facts {
    pub read_only: bool,
    /// No call of it unwinds.
    pub nounwind: bool,
    /// The instructions that unrolling its loops added.
    pub unrolled: u32,
}

#[derive(Default)]
struct Visit {
    /// The function as the phase finds it, for as long as an earlier visit
    /// can ask or its own may be made again.
    before: Option<Arc<Body>>,
    after: Option<Arc<Body>>,
}

impl Facts {
    const FOUND: u64 = 1;

    fn packed(self) -> u64 {
        u64::from(self.unrolled) << 32
            | u64::from(self.read_only) << 1
            | u64::from(self.nounwind) << 2
            | Self::FOUND
    }

    /// None as long as they are not found.
    fn of(packed: u64) -> Option<Self> {
        (packed & Self::FOUND != 0).then_some(Self {
            read_only: packed & 2 != 0,
            nounwind: packed & 4 != 0,
            unrolled: (packed >> 32) as u32,
        })
    }
}

/// The functions of one phase in the order of their visits.
pub struct Phase {
    /// By function: the place of its visit, or `kNoId`.
    places: Vec<u32>,
    /// By place, and the names of those that are visited.
    functions: Vec<u32>,
    symbols: Vec<SymbolId>,
    visits: Vec<Mutex<Visit>>,
    /// By place, packed: what the finished visits found.
    facts: Vec<AtomicU64>,
    /// Whether visits find out facts, or only change bodies.
    finds_facts: bool,
    /// What the visits in their turn added to the program, in their order.
    additions: Mutex<Vec<Arc<Additions>>>,
    count: AtomicUsize,
}

/// The records one visit added to a program.
struct Additions {
    names: Vec<Box<[u8]>>,
    symbols: Vec<Symbol>,
    order: Vec<SymbolId>,
    globals: Vec<Global>,
    data_items: Vec<DataItem>,
    functions: Vec<(SignatureId, DebugLocation)>,
    signatures: Vec<Signature>,
    parameters: Vec<Parameter>,
}

/// How many of each record a program had.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Sizes {
    names: u32,
    symbols: usize,
    order: usize,
    globals: usize,
    data_items: usize,
    functions: usize,
    signatures: usize,
    parameters: usize,
}

/// One thread's look at the other functions during a visit.
pub(crate) struct View {
    phase: Arc<Phase>,
    /// The places of the functions the visit rewrites together.
    own: std::ops::Range<u32>,
    in_turn: bool,
    refused: AtomicBool,
    /// The additions the program has taken over, and its sizes with them.
    known: usize,
    sizes: Sizes,
}

/// A function's body, wherever it lies.
pub enum BodyRef<'a> {
    Here(&'a FunctionBody),
    Visited(Arc<Body>),
}

impl std::ops::Deref for BodyRef<'_> {
    type Target = FunctionBody;

    fn deref(&self) -> &FunctionBody {
        match self {
            Self::Here(body) => body,
            Self::Visited(body) => body.get().expect("a visited function has a body"),
        }
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Phase {
    /// The number of functions to visit.
    pub fn visits(&self) -> usize {
        self.symbols.len()
    }

    /// The function that the visit at `place` rewrites.
    pub fn symbol(&self, place: usize) -> SymbolId {
        self.symbols[place]
    }

    fn visit(&self, place: u32) -> MutexGuard<'_, Visit> {
        locked(&self.visits[place as usize])
    }

    /// The visit at `place` and all before it are final: no visit asks any
    /// more for the function as it was.
    pub fn settle(&self, place: usize) {
        let before = self.visit(place as u32).before.take();
        drop(before);
    }

    /// A visit that leaves its function as it is, about which `facts` are
    /// known.
    pub fn pass_over(&self, place: usize, facts: Facts) {
        let mut visit = self.visit(place as u32);
        visit.after = visit.before.clone();
        self.facts[place].store(facts.packed(), Ordering::Release);
    }

    /// The facts that a finished visit found.
    pub fn facts(&self, place: usize) -> Option<Facts> {
        Facts::of(self.facts[place].load(Ordering::Acquire))
    }
}

impl View {
    /// The place of a function that another visit rewrites.
    fn place(&self, function: usize) -> Option<u32> {
        let place = *self.phase.places.get(function)?;
        (place != kNoId && !self.own.contains(&place)).then_some(place)
    }

    fn refuse(&self) {
        self.refused.store(true, Ordering::Relaxed);
    }

    fn body(&self, function: usize) -> Option<Arc<Body>> {
        let place = self.place(function)?;
        let visit = self.phase.visit(place);
        if place > self.own.start {
            visit.before.clone()
        } else {
            if visit.after.is_none() {
                self.refuse();
            }
            visit.after.clone()
        }
    }

    fn facts(&self, symbol: SymbolId, function: usize) -> Option<Facts> {
        // A later function has the facts the phase found, which every copy
        // of the program keeps. So has another name of a function.
        let place = (self.place(function))
            .filter(|&place| place < self.own.start)
            .filter(|&place| self.phase.symbols[place as usize] == symbol)?;
        let facts = self.phase.facts(place as usize);
        if facts.is_none() {
            self.refuse();
        }
        facts
    }
}

impl FunctionBody {
    /// Another body of the same instructions.
    pub fn copied(&self) -> Result<Owned<Self>, BadAlloc> {
        Owned::try_new_with(|| {
            let mut copy = Self::default();
            copy.parameter_count = self.parameter_count;
            copy.construction_state = self.construction_state;
            copy.pointer_bytes = self.pointer_bytes;
            vector::assign_copy(&mut copy.temps, &self.temps)?;
            vector::assign_copy(&mut copy.slots, &self.slots)?;
            vector::assign_copy(&mut copy.blocks, &self.blocks)?;
            vector::assign_copy(&mut copy.layout, &self.layout)?;
            vector::assign_copy(&mut copy.instructions, &self.instructions)?;
            vector::assign_copy(&mut copy.operands, &self.operands)?;
            vector::assign_copy(&mut copy.literals, &self.literals)?;
            vector::assign_copy(&mut copy.locations, &self.locations)?;
            vector::assign_copy(&mut copy.argument_facts, &self.argument_facts)?;
            vector::assign_copy(&mut copy.code_labels, &self.code_labels)?;
            Ok(copy)
        })
    }
}

impl Program {
    /// The body of a function, which another thread may have in hand: as
    /// the visit in its turn would find it. None for a function without one
    /// and for the function that is being rewritten.
    pub fn body_of(&self, symbol: SymbolId) -> Option<BodyRef<'_>> {
        let function = self.symbols[symbol as usize].detail as usize;
        match (self.functions[function].body.get(), &self.view) {
            (Some(body), _) => Some(BodyRef::Here(body)),
            (None, None) => None,
            (None, Some(view)) => view.body(function).map(BodyRef::Visited),
        }
    }

    /// What a finished visit before this one found out about `symbol`; None
    /// where the program's own records say it.
    #[inline]
    pub fn facts_of(&self, symbol: SymbolId) -> Option<Facts> {
        match &self.view {
            Some(view) if view.phase.finds_facts => {
                let symbol_record = &self.symbols[symbol as usize];
                if !is_function_kind(symbol_record.kind) {
                    return None;
                }
                view.facts(symbol, symbol_record.detail as usize)
            }
            _ => None,
        }
    }

    /// Whether no call of `symbol` writes memory.
    #[inline]
    pub fn is_read_only(&self, symbol: SymbolId) -> bool {
        match self.facts_of(symbol) {
            None => {
                let known = self.read_only_functions.get(symbol as usize);
                known.is_some_and(|&read_only| read_only != 0)
            }
            Some(facts) => facts.read_only,
        }
    }

    /// Whether this visit must be made in its turn to go on with something
    /// that depends on all earlier ones. Its result is then refused.
    pub fn waits_for_turn(&self) -> bool {
        match &self.view {
            None => false,
            Some(view) if view.in_turn => false,
            Some(view) => {
                view.refuse();
                true
            }
        }
    }

    /// Fails for a name the program does not have before the visit's turn:
    /// an earlier visit may add another first.
    pub(super) fn may_name(&self, text: &[u8]) -> Result<(), BadAlloc> {
        if text.is_empty() || self.names.find_bytes(text) != 0 || !self.waits_for_turn() {
            Ok(())
        } else {
            Err(BadAlloc)
        }
    }

    /// Whether a visit in its turn changed records that the other threads
    /// have. No later visit may be made before [`Self::reunite`].
    pub fn differs_from_copies(&self) -> bool {
        self.symbols.replaces()
            || self.globals.replaces()
            || self.data_items.replaces()
            || self.signatures.replaces()
            || self.parameters.replaces()
    }

    fn sizes(&self) -> Sizes {
        Sizes {
            names: self.names.size(),
            symbols: self.symbols.len(),
            order: self.order.len(),
            globals: self.globals.len(),
            data_items: self.data_items.len(),
            functions: self.functions.len(),
            signatures: self.signatures.len(),
            parameters: self.parameters.len(),
        }
    }

    /// Hands the program's bodies to a phase that visits `symbols` in this
    /// order, and shares its tables until [`Self::reunite`]. A function not
    /// among them comes last, and no visit changes it. None if threads
    /// cannot share the program: what inlining changes in the debugging
    /// records has no place beside them, and a body under two names would
    /// be visited twice.
    pub fn divide(
        &mut self,
        symbols: &[SymbolId],
        finds_facts: bool,
    ) -> Result<Option<Arc<Phase>>, BadAlloc> {
        if !self.debug.is_null() {
            return Ok(None);
        }
        let mut places = vec![kNoId; self.functions.len()];
        for (place, &symbol) in symbols.iter().enumerate() {
            let entry = &mut places[self.symbols[symbol as usize].detail as usize];
            if *entry != kNoId {
                return Ok(None);
            }
            *entry = place as u32;
        }
        let mut functions: Vec<u32> = (symbols.iter())
            .map(|&symbol| self.symbols[symbol as usize].detail)
            .collect();
        for (function, place) in places.iter_mut().enumerate() {
            if *place == kNoId && !self.functions[function].body.is_null() {
                *place = functions.len() as u32;
                functions.push(function as u32);
            }
        }
        let mut visits = Vec::with_capacity(functions.len());
        for &function in &functions {
            let body = std::mem::take(&mut self.functions[function as usize].body);
            visits.push(Mutex::new(Visit {
                before: Some(Arc::new(body)),
                after: None,
            }));
        }
        self.names.share()?;
        self.symbols.share();
        self.globals.share();
        self.data_items.share();
        self.signatures.share();
        self.parameters.share();
        self.assembly.share();
        let phase = Arc::new(Phase {
            places,
            functions,
            symbols: symbols.to_vec(),
            facts: visits.iter().map(|_| AtomicU64::new(0)).collect(),
            visits,
            finds_facts,
            additions: Mutex::new(Vec::new()),
            count: AtomicUsize::new(0),
        });
        self.look_at(&phase, true);
        Ok(Some(phase))
    }

    fn look_at(&mut self, phase: &Arc<Phase>, in_turn: bool) {
        self.view = Some(Box::new(View {
            phase: Arc::clone(phase),
            own: 0..0,
            in_turn,
            refused: AtomicBool::new(false),
            known: 0,
            sizes: self.sizes(),
        }));
    }

    /// A copy of a divided program for another thread. It has no bodies.
    pub fn copy_for_thread(&self) -> Result<Self, BadAlloc> {
        let view = self.view.as_ref().expect("a divided program");
        let functions = self.functions.iter().map(|function| Function {
            signature: function.signature,
            location: function.location,
            body: NullableOwned::default(),
        });
        let mut copy = Self {
            target: self.target,
            explicit_target: self.explicit_target,
            deferred_constant_probes: self.deferred_constant_probes,
            exception_abi: self.exception_abi,
            names: self.names.over()?,
            symbols: self.symbols.over(),
            symbol_by_name: self.symbol_by_name.clone(),
            order: self.order.clone(),
            globals: self.globals.over(),
            data_items: self.data_items.over(),
            data_item_offsets: Default::default(),
            functions: functions.collect(),
            signatures: self.signatures.over(),
            parameters: self.parameters.over(),
            aliases: self.aliases.clone(),
            function_bindings: self.function_bindings.clone(),
            equivalent_entries: self.equivalent_entries.clone(),
            forward_boundaries: self.forward_boundaries.clone(),
            forward_globals: self.forward_globals.clone(),
            jump_thunks: self.jump_thunks.clone(),
            assembly: self.assembly.over(),
            debug: Default::default(),
            allocation_functions: self.allocation_functions.clone(),
            unkept_parameters: self.unkept_parameters.clone(),
            function_writes: self.function_writes.clone(),
            read_only_functions: self.read_only_functions.clone(),
            view: None,
        };
        copy.look_at(&view.phase, false);
        Ok(copy)
    }

    /// Prepares the visit of the functions at `places`: the program knows
    /// what the visits made in their turn added to it, and has the bodies to
    /// rewrite.
    pub fn begin_visit(&mut self, places: std::ops::Range<u32>) -> Result<(), BadAlloc> {
        self.take_additions()?;
        let view = self.view.as_mut().expect("a divided program");
        view.own = places.clone();
        *view.refused.get_mut() = false;
        let phase = Arc::clone(&view.phase);
        for place in places {
            let before = phase.visit(place).before.clone();
            let before = before.expect("a visit that is not final");
            let body = before.get().expect("a function of the phase has a body");
            let function = phase.functions[place as usize] as usize;
            self.functions[function].body.reset(Some(body.copied()?));
        }
        Ok(())
    }

    /// Ends the visit. If it was `made` and nothing refused it, its bodies
    /// and the `facts` of each function are what later visits see; whether
    /// that is so. Otherwise the program is as before it.
    pub fn end_visit(&mut self, made: bool, facts: &[Facts]) -> bool {
        let sizes = self.sizes();
        let view = self.view.as_mut().expect("a divided program");
        let known = view.sizes;
        let adds = sizes != known;
        // The body may name what was added by a number that is not its own.
        let made = made && !*view.refused.get_mut() && (view.in_turn || !adds);
        let phase = Arc::clone(&view.phase);
        for (place, facts) in view.own.clone().zip(facts) {
            let function = phase.functions[place as usize] as usize;
            let body = std::mem::take(&mut self.functions[function].body);
            if made {
                phase.visit(place).after = Some(Arc::new(body));
                phase.facts[place as usize].store(facts.packed(), Ordering::Release);
            }
        }
        if adds && made {
            self.publish_additions(known);
        } else if adds {
            self.keep_only(known);
        }
        made
    }

    /// Lets the other threads know what this visit added.
    fn publish_additions(&mut self, before: Sizes) {
        let from = |added: usize, total: usize, known: usize| added - (total - known);
        let additions = Additions {
            names: (before.names..self.names.size())
                .map(|name| self.names.spelling_bytes(name).into())
                .collect(),
            symbols: {
                let added = self.symbols.added();
                added[from(added.len(), self.symbols.len(), before.symbols)..].to_vec()
            },
            order: self.order[before.order..].to_vec(),
            globals: {
                let added = self.globals.added();
                added[from(added.len(), self.globals.len(), before.globals)..].to_vec()
            },
            data_items: {
                let added = self.data_items.added();
                added[from(added.len(), self.data_items.len(), before.data_items)..].to_vec()
            },
            functions: self.functions[before.functions..]
                .iter()
                .map(|function| (function.signature, function.location))
                .collect(),
            signatures: {
                let added = self.signatures.added();
                added[from(added.len(), self.signatures.len(), before.signatures)..].to_vec()
            },
            parameters: {
                let added = self.parameters.added();
                added[from(added.len(), self.parameters.len(), before.parameters)..].to_vec()
            },
        };
        let sizes = self.sizes();
        let view = self.view.as_mut().expect("a divided program");
        view.sizes = sizes;
        view.known += 1;
        let mut all = locked(&view.phase.additions);
        all.push(Arc::new(additions));
        view.phase.count.store(all.len(), Ordering::Release);
    }

    /// Takes over what visits on other threads added.
    fn take_additions(&mut self) -> Result<(), BadAlloc> {
        let view = self.view.as_ref().expect("a divided program");
        if view.phase.count.load(Ordering::Acquire) == view.known {
            return Ok(());
        }
        let news = locked(&view.phase.additions)[view.known..].to_vec();
        for additions in &news {
            for name in &additions.names {
                self.names.intern_bytes(name)?;
            }
            for symbol in &additions.symbols {
                let name = symbol.name as usize;
                if self.symbol_by_name.len() <= name {
                    vector::resize(&mut self.symbol_by_name, name + 1, kNoId)?;
                }
                self.symbol_by_name[name] = self.symbols.len() as SymbolId;
                self.symbols.add(*symbol)?;
            }
            self.order.extend_from_slice(&additions.order);
            for global in &additions.globals {
                self.globals.add(*global)?;
            }
            for item in &additions.data_items {
                self.data_items.add(*item)?;
            }
            for &(signature, location) in &additions.functions {
                self.functions.push(Function {
                    signature,
                    location,
                    body: NullableOwned::default(),
                });
            }
            for signature in &additions.signatures {
                self.signatures.add(*signature)?;
            }
            for parameter in &additions.parameters {
                self.parameters.add(*parameter)?;
            }
        }
        let sizes = self.sizes();
        let view = self.view.as_mut().expect("a divided program");
        view.known += news.len();
        view.sizes = sizes;
        Ok(())
    }

    /// Forgets what a visit that does not count added, names apart: only a
    /// visit in its turn adds one, and none follows one that failed.
    fn keep_only(&mut self, sizes: Sizes) {
        let kept = |total: usize, added: usize, known: usize| known - (total - added);
        for symbol in sizes.symbols..self.symbols.len() {
            self.symbol_by_name[self.symbols[symbol].name as usize] = kNoId;
        }
        self.order.truncate(sizes.order);
        self.functions.truncate(sizes.functions);
        let (total, added) = (self.symbols.len(), self.symbols.added().len());
        self.symbols.keep_added(kept(total, added, sizes.symbols));
        let (total, added) = (self.globals.len(), self.globals.added().len());
        self.globals.keep_added(kept(total, added, sizes.globals));
        let (total, added) = (self.data_items.len(), self.data_items.added().len());
        self.data_items
            .keep_added(kept(total, added, sizes.data_items));
        let (total, added) = (self.signatures.len(), self.signatures.added().len());
        self.signatures
            .keep_added(kept(total, added, sizes.signatures));
        let (total, added) = (self.parameters.len(), self.parameters.added().len());
        self.parameters
            .keep_added(kept(total, added, sizes.parameters));
        let sizes = self.sizes();
        self.view.as_mut().expect("a divided program").sizes = sizes;
    }

    /// Makes the program whole once no other thread has a copy: the first
    /// `finished` functions of the phase as their visits left them, the
    /// others as they were.
    pub fn reunite(&mut self, phase: Arc<Phase>, finished: usize) -> Result<(), BadAlloc> {
        self.view = None;
        let phase = Arc::try_unwrap(phase);
        let phase = phase.unwrap_or_else(|_| panic!("a copy of the program is left"));
        for (place, (function, visit)) in phase.functions.iter().zip(phase.visits).enumerate() {
            let visit = visit.into_inner().unwrap_or_else(PoisonError::into_inner);
            let kept = if place < finished {
                drop(visit.before);
                visit.after
            } else {
                drop(visit.after);
                visit.before
            };
            let body = Arc::try_unwrap(kept.expect("a function of the phase has a body"));
            self.functions[*function as usize].body =
                body.unwrap_or_else(|_| panic!("a visit still reads the function"));
        }
        self.names.settle()?;
        self.symbols.settle();
        self.globals.settle();
        self.data_items.settle();
        self.signatures.settle();
        self.parameters.settle();
        self.assembly.settle();
        Ok(())
    }
}
