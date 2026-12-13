// SPDX-License-Identifier: Apache-2.0
//! Speculative staging of one arena: the parser's tentative regions.
//!
//! A parser allocates its tree in one arena and, when a tentative reading
//! fails, rewinds the arena to where the reading began. Everything allocated
//! by the failed reading is freed and the storage is handed out again, so a
//! handle to it must be dead by then. This module makes that a property of
//! types, at the cost the raw form has (one mark, one rewind).
//!
//! # The invariant ("staged arena")
//!
//! A *host* `T` owns one [`StageCore`], the exclusive claim to an arena. All
//! allocation and all rewinding of that arena goes through a [`Spec`], the
//! parser's handle to its host, which carries two lifetimes:
//!
//! * `'p`, an exclusive borrow. A `Spec` is not `Copy`; a callee receives a
//!   reborrow ([`Spec::rb`]) or the handle itself, so at any time at most one
//!   handle of a host can be used: the innermost one.
//! * `'s`, the *brand*: a time during which nothing allocated through this
//!   handle is rewound. Every allocation method returns `'s` data.
//!
//! [`Spec::speculate`] takes the handle, marks the arena and runs a closure
//! with a new handle whose brand `'i` is universally quantified. Because the
//! closure must be well typed for every `'i`, a value it can type at `'i` is
//! (a) allocated through the inner handle, (b) valid for the enclosing brand
//! `'s` (the closure is told `'s: 'i`), or (c) valid for as long as the host
//! (`T: 'i` is implied). Nothing typed `'i` can be stored where it survives
//! the closure, and no reference to a local or to another, shorter-lived arena
//! can be typed `'i` at all. When the closure returns [`Speculated::Kept`]
//! the region is kept and the value is retyped to `'s`, which (a) to (c) make
//! true; otherwise the host restores its state and rewinds the arena, and no
//! `'i` value exists any more. The enclosing handle is moved into `speculate`
//! for the call, so nothing can be allocated at an enclosing brand while a
//! region is open: that is the whole exclusion, and it costs nothing at run
//! time (no lock word, no depth test).
//!
//! An RAII guard cannot stand in for the closure. A guard's brand would be
//! the lifetime of a borrow of the guard, a concrete region, and every value
//! that happens to outlive that borrow (a node of an unrelated temporary
//! arena, a reference to a local declared before the guard) coerces to it by
//! covariance and could then be kept. The quantified `'i` is what excludes
//! them.
//!
//! The mark and the rewind are the host's: `speculate` calls
//! [`StageHost::save`] when a region opens and [`StageHost::restore`] when it
//! fails, and the host's implementation marks and rewinds the arena there,
//! together with the state outside the arena that a failed region must undo
//! (token position, scope log, queues). That keeps the raw form's cost (one
//! call each) and lets a host order the rewind among its own steps. `restore`
//! is an unsafe method that only `speculate` may call, so there is no way to
//! rewind without a region failing, and host code may rely on that pairing;
//! `save` takes a [`SaveToken`], which only `speculate` makes, so no other
//! code can open a host's state without a region.
//!
//! # What the types reject
//!
//! An outer node is usable inside a region and a kept node outside it:
//!
//! ```
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::node::RefNode;
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # #[derive(Clone, Copy)]
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn fine<'s>(mut p: Spec<'_, 's, Host<'_>>) -> RefNode<'s, Leaf> {
//!     let before = leaf(&p, 1);
//!     p.rb().speculate::<LiftRefNode<Leaf>, (), ()>(
//!         |q, _| Ok(Speculated::Kept(leaf(&q, before.value + 1))),
//!         |_, _| Ok(()),
//!     ).unwrap().kept().unwrap()
//! }
//! ```
//!
//! A node of a region cannot be stored where it outlives the region:
//!
//! ```compile_fail,E0521
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::node::RefNode;
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # #[derive(Clone, Copy)]
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn escape(mut p: Spec<'_, '_, Host<'_>>) {
//!     let mut stolen = None;
//!     let _ = p.rb().speculate::<LiftVal<()>, (), ()>(
//!         |q, _| { stolen = Some(leaf(&q, 1)); Ok(Speculated::Rewound(())) },
//!         |_, _| Ok(()),
//!     );
//! }
//! ```
//!
//! nor can the region's handle:
//!
//! ```compile_fail,E0521
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::node::RefNode;
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # #[derive(Clone, Copy)]
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn handle_out(mut p: Spec<'_, '_, Host<'_>>) {
//!     let mut out = None;
//!     let _ = p.rb().speculate::<LiftVal<()>, (), ()>(
//!         |q, _| { out = Some(q); Ok(Speculated::Rewound(())) },
//!         |_, _| Ok(()),
//!     );
//! }
//! ```
//!
//! The enclosing handle cannot allocate while a region is open:
//!
//! ```compile_fail,E0499
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::node::RefNode;
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # #[derive(Clone, Copy)]
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn outer_inside(mut p: Spec<'_, '_, Host<'_>>) {
//!     let outer = p.rb();
//!     let _ = p.rb().speculate::<LiftVal<()>, (), ()>(
//!         |_q, _| { let _n = leaf(&outer, 1); Ok(Speculated::Rewound(())) },
//!         |_, _| Ok(()),
//!     );
//! }
//! ```
//!
//! A reference to a local cannot be kept as if it were arena data:
//!
//! ```compile_fail,E0597
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::node::RefNode;
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # #[derive(Clone, Copy)]
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn keep_local<'s>(mut p: Spec<'_, 's, Host<'_>>) -> &'s u64 {
//!     let local = 5u64;
//!     let r = &local;
//!     p.rb().speculate::<LiftRef<u64>, (), ()>(
//!         |_q, _| Ok(Speculated::Kept(r)),
//!         |_, _| Ok(()),
//!     ).unwrap().kept().unwrap()
//! }
//! ```
//!
//! and neither can a node of another, shorter-lived arena:
//!
//! ```compile_fail,E0597
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::node::RefNode;
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # #[derive(Clone, Copy)]
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn keep_foreign<'s>(mut p: Spec<'_, 's, Host<'_>>) -> RefNode<'s, Leaf> {
//!     let mut tmp = Arena::new();
//!     let mut other = Host { core: StageCore::new(&mut tmp) };
//!     let o = Spec::root(&mut other);
//!     let foreign = leaf(&o, 3);
//!     p.rb().speculate::<LiftRefNode<Leaf>, (), ()>(
//!         |_q, _| Ok(Speculated::Kept(foreign)),
//!         |_, _| Ok(()),
//!     ).unwrap().kept().unwrap()
//! }
//! ```
//!
//! The arena loan of the enclosing handle cannot be used while a region is open:
//!
//! ```compile_fail,E0502
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn loan_across<'s>(mut p: Spec<'_, 's, Host<'_>>) -> RefNode<'s, Leaf> {
//!     let mut loan = p.arena();
//!     let mut outer = None;
//!     let _ = p.rb().speculate::<(), (), ()>(
//!         |_q, _| {
//!             outer = Some(loan.alloc_zeroed::<Leaf>().unwrap().publish_ref());
//!             Ok(Speculated::Rewound(()))
//!         },
//!         |_, _| Ok(()),
//!     );
//!     outer.unwrap()
//! }
//! ```
//!
//! A slot reserved at the enclosing brand cannot be filled inside a region (the
//! record could link a node of the region):
//!
//! ```compile_fail,E0521
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn outer_slot<'s>(mut p: Spec<'_, 's, Host<'_>>) -> Option<RefNode<'s, Rec>> {
//!     let slot = p.arena().reserve::<Rec>().unwrap();
//!     let mut filled = None;
//!     let _ = p.rb().speculate::<(), (), ()>(
//!         |q, _| {
//!             let mut value = DraftVal::<Rec>::zeroed();
//!             value.set_opt_ref(|r| &r.child, Some(leaf(&q, 7)));
//!             filled = Some(slot.fill(value).publish_ref());
//!             Ok(Speculated::Rewound(()))
//!         },
//!         |_, _| Ok(()),
//!     );
//!     filled
//! }
//! ```
//!
//! A draft of a region (it may link the region's nodes) cannot leave a failed
//! region, and a draft list cannot be stored outside:
//!
//! ```compile_fail
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn draft_out<'s>(mut p: Spec<'_, 's, Host<'_>>) -> bool {
//!     let out = p.rb().speculate::<(), DraftVal<'_, Rec>, ()>(
//!         |q, _| {
//!             let mut value = DraftVal::<Rec>::zeroed();
//!             value.set_opt_ref(|r| &r.child, Some(leaf(&q, 7)));
//!             Ok(Speculated::Rewound(value))
//!         },
//!         |_, _| Ok(()),
//!     );
//!     matches!(out, Ok(Speculated::Rewound(value)) if value.child.get().is_some())
//! }
//! ```
//!
//! ```compile_fail,E0521
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn list_out<'s>(mut p: Spec<'_, 's, Host<'_>>) -> usize {
//!     let mut lists = None;
//!     let _ = p.rb().speculate::<(), (), ()>(
//!         |q, _| {
//!             let mut list = StageList::<Rec, 4>::new();
//!             let mut value = DraftVal::<Rec>::zeroed();
//!             value.set_opt_ref(|r| &r.child, Some(leaf(&q, 7)));
//!             list.push(value).unwrap();
//!             lists = Some(list);
//!             Ok(Speculated::Rewound(()))
//!         },
//!         |_, _| Ok(()),
//!     );
//!     lists.map_or(0, |list: StageList<'_, Rec, 4>| list.len())
//! }
//! ```
//!
//! A region node cannot be kept through the marker for brand-free values:
//!
//! ```compile_fail,E0521
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! // The region's body as a function (the same body returning a plain
//! // `u64` through `LiftVal<u64>` compiles): written as a closure, the
//! // rejection carries no error code on some toolchains.
//! fn region_node<'o, 'i, 'h>(
//!     q: Spec<'_, 'i, Host<'h>>,
//!     _: Outlives<'o, 'i>,
//! ) -> Result<Speculated<RefNode<'i, Leaf>, ()>, ()> {
//!     Ok(Speculated::Kept(leaf(&q, 9)))
//! }
//! fn plain_value<'s>(mut p: Spec<'_, 's, Host<'_>>) -> RefNode<'s, Leaf> {
//!     p.rb()
//!         .speculate::<LiftVal<RefNode<'s, Leaf>>, (), ()>(region_node, |_, _| Ok(()))
//!         .unwrap()
//!         .kept()
//!         .unwrap()
//! }
//! ```
//!
//! A handle keeps its brand and its host type (both are invariant):
//!
//! ```compile_fail
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn shorter_brand<'p, 'long: 'short, 'short: 'p, 'a>(
//!     p: Spec<'p, 'long, Host<'a>>,
//! ) -> Spec<'p, 'short, Host<'a>> {
//!     p
//! }
//! ```
//!
//! ```compile_fail
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn longer_brand<'p, 'long: 'short, 'short: 'p, 'a>(
//!     p: Spec<'p, 'short, Host<'a>>,
//! ) -> Spec<'p, 'long, Host<'a>> {
//!     p
//! }
//! ```
//!
//! ```compile_fail
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn other_host<'p, 's: 'p, 'long: 'short, 'short: 's>(
//!     p: Spec<'p, 's, Host<'long>>,
//! ) -> Spec<'p, 's, Host<'short>> {
//!     p
//! }
//! ```
//!
//! The witness of the region closure cannot be made for a bound that does not
//! hold:
//!
//! ```compile_fail
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn forged<'short, 'long: 'short>(node: RefNode<'short, Leaf>) -> RefNode<'long, Leaf> {
//!     let witness: Outlives<'short, 'long> = Outlives::new();
//!     witness.reborrow_ref_node(node)
//! }
//! ```
//!
//! Records given to `copy_drafts` are moved (a record may own something that it
//! gives up through a shared reference):
//!
//! ```compile_fail,E0382
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn copied_twice<'s>(p: &Spec<'_, 's, Host<'_>>, record: DraftVal<'s, Rec>) -> bool {
//!     let copied = p.arena().copy_drafts([record]).unwrap();
//!     copied.len() == 1 && record.child.is_null()
//! }
//! ```
//!
//! A draft list takes no record with drop glue (a list may be dropped after the
//! arena, and a destructor could read a link then):
//!
//! ```compile_fail,E0080
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! struct Droppy { child: OptRef<Leaf> }
//! impl Drop for Droppy {
//!     fn drop(&mut self) { let _ = self.child.get(); }
//! }
//! impl CppDefault for Droppy {
//!     fn cpp_default() -> std::mem::MaybeUninit<Self> {
//!         std::mem::MaybeUninit::new(Droppy { child: OptRef::null() })
//!     }
//! }
//! let list = StageList::<Droppy, 4>::new();
//! assert!(list.is_empty());
//! ```
//!
//! A handle is not `Sync`, whatever its host: a shared `&Spec` on a second
//! thread would be a second usable handle (review S-S4).
//!
//! ```compile_fail,E0277
//! # use urc_memory::stage::Spec;
//! fn shared<T: Sync>() {}
//! shared::<Spec<'static, 'static, u64>>();
//! ```
//!
//! Safe code cannot open a host's region state: `save` takes a
//! [`SaveToken`], which only [`Spec::speculate`] makes (review K0, stray
//! `save`).
//!
//! ```compile_fail,E0451
//! # use urc_memory::stage::{SaveToken, StageHost};
//! fn stray<H: StageHost>(host: &H) -> H::Checkpoint {
//!     host.save(SaveToken { _private: () })
//! }
//! ```
//!
//! A `ListFrame`, which owns everything above its start and checks nothing,
//! is made by unsafe code only, so it cannot be opened beside a
//! `RecordFrame` from safe code (review K0-F1, K0-F2: r40 to r42, r48).
//!
//! ```compile_fail,E0133
//! #![forbid(unsafe_code)]
//! # use urc_memory::scratch_list_h::ScratchStack;
//! let stack = ScratchStack::<u64>::new();
//! stack.with_frame(|frame| frame.push(1).unwrap());
//! ```
//!
//! A node frame holds nodes of its own brand only: a region cannot push one
//! of its nodes into an enclosing frame, whose `take` would lift it.
//!
//! ```compile_fail,E0521
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::node::RefNode;
//! # use urc_memory::scratch_list_h::ScratchStack;
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # #[derive(Clone, Copy)]
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! fn smuggle<'s>(mut p: Spec<'_, 's, Host<'_>>, stack: &ScratchStack<*mut Leaf>) {
//!     stack.with_refs(|outer| {
//!         let _ = p.rb().speculate::<(), (), ()>(
//!             |q, _| {
//!                 outer.push(Some(leaf(&q, 1))).unwrap();
//!                 Ok(Speculated::Rewound(()))
//!             },
//!             |_, _| Ok(()),
//!         );
//!         let _ = outer.take_opt_refs(&mut p.arena());
//!     });
//! }
//! ```
//!
//! A carried value is narrowed by subtyping, so a type that is invariant in
//! its brand (here a cell a region could fill with one of its own nodes)
//! has no `Carry` impl: the identity does not type-check, and nothing else
//! makes the value.
//!
//! ```compile_fail
//! # use urc_memory::stage::Carry;
//! struct Slot;
//! impl Carry for Slot {
//!     type At<'x> = &'x std::cell::Cell<&'x u64>;
//!     fn narrow<'o: 'i, 'i>(value: Self::At<'o>) -> Self::At<'i> {
//!         value
//!     }
//! }
//! ```
//!
//! The lift markers are a closed set:
//!
//! ```compile_fail,E0277
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::cpp_default::CppDefault;
//! # use urc_memory::node::{DraftVal, OptRef, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Leaf { value: u64 }
//! # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
//! # struct Rec { child: OptRef<Leaf> }
//! # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
//! # impl CppDefault for Rec {
//! #     fn cpp_default() -> std::mem::MaybeUninit<Self> { std::mem::MaybeUninit::new(Self::ZEROED) }
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = Mark;
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
//! #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
//! #         unsafe { self.core.rewind(mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
//! #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
//! #     draft.set(|leaf| &leaf.value, value);
//! #     draft.publish_ref()
//! # }
//! struct Mine;
//! impl Liftable for Mine {
//!     type At<'a> = &'a u8;
//!     unsafe fn lift_unchecked<'from, 'to>(value: &'from u8) -> &'to u8 {
//!         let _ = value;
//!         &0
//!     }
//! }
//! ```
use super::BadAlloc;
use super::arena_h::{Arena, DiscardArena, Mark, ReservedWithChild};
use super::arena_slice::ArenaSlice;
use super::cpp_default::CppDefault;
use super::node::{DraftNode, DraftVal};
pub use super::rewind_arena::{
    LiftArenaSlice, LiftDraftNode, LiftLateFill, LiftLateRecord, LiftNode, LiftRebrand, LiftRef,
    LiftRefNode, LiftSliceRef, LiftVal, LiftVec, Liftable, Outlives, Rebrand,
};
use super::scratch_list_h::SmallList;
use super::zeroed::Zeroed;
use std::cell::Cell;
use std::marker::PhantomData;
use std::mem::{MaybeUninit, align_of, needs_drop, size_of};
use std::num::NonZeroU32;
use std::ops::Deref;
use std::ptr::NonNull;

mod managed;
pub use managed::*;
mod tail_link;
pub use tail_link::{DeferredHead, TailLink};

/// The exclusive claim to the arena a host stages.
///
/// It is neither `Copy` nor `Clone`, and it lends the arena only to the
/// allocation and rewind methods of this module.
///
/// It also counts the open regions and keeps the innermost one's mark
/// (request S-5), and the table of deferred links
/// ([`Spec::tail_link`]), so that what a rewind or a close does to them is
/// done by the core itself.
pub struct StageCore<'a> {
    arena: NonNull<Arena>,
    /// The address of the arena's cursor when the innermost open region
    /// opened (its mark), put back at every close from the closed region's
    /// [`RegionMark`]: a record allocated after it was allocated in the
    /// innermost open region. Meaningless with none open.
    top: Cell<usize>,
    /// The number of open regions.
    depth: Cell<u32>,
    /// The arena's mark when the core claimed it: with no region open, a
    /// record allocated since is a record of the arena's current brand.
    base: Cell<Mark>,
    links: tail_link::Links,
    _claim: PhantomData<&'a mut Arena>,
}

/// A region the core has opened ([`StageCore::open_region`]): its depth,
/// taken once by the close (the internal commit hook or
/// [`StageCore::rewind_region`]), which stops the program unless it is the
/// core's depth then (the region is the innermost open one), and the
/// innermost region's mark before it opened, which the close puts back. A
/// token taken cannot close another region, so siblings at one depth are
/// told apart. Neither `Copy` nor `Clone`, made only by `open_region`.
pub struct RegionMark {
    enclosing: usize,
    depth: Cell<Option<NonZeroU32>>,
}

#[cfg(target_pointer_width = "64")]
const _: () = assert!(size_of::<RegionMark>() == 16);

impl<'a> StageCore<'a> {
    /// Claims `arena` for `'a`.
    #[inline(always)]
    pub fn new(arena: &'a mut Arena) -> Self {
        let base = arena.mark();
        Self {
            arena: NonNull::from(arena),
            top: Cell::new(0),
            depth: Cell::new(0),
            base: Cell::new(base),
            links: tail_link::Links::new(),
            _claim: PhantomData,
        }
    }

    /// Arena::bytes_reserved.
    #[inline(always)]
    pub fn bytes_reserved(&self) -> usize {
        // SAFETY: the claim: the arena is live and no reference to its record
        // overlaps this read.
        unsafe { (*self.arena.as_ptr()).bytes_reserved() }
    }

    /// Arena::mark, for a host's [`StageHost::save`].
    #[inline(always)]
    pub fn mark(&self) -> Mark {
        // SAFETY: the claim: the arena is live and no reference to its record
        // overlaps this read.
        unsafe { (*self.arena.as_ptr()).mark() }
    }

    /// Arena::rewind, for a host's [`StageHost::restore`].
    ///
    /// # Safety
    /// `mark` was taken from this core and is still reachable, and nothing
    /// allocated after it is used again: the caller is a `restore` under
    /// [`StageHost::restore`]'s contract, rewinding to the mark of the `save`
    /// it undoes. No region opened in the core after `mark` was taken stays
    /// open past the rewind, except the one [`Spec::speculate_with`] opened
    /// itself for that save, which it closes right after the `restore` (it
    /// checks before the `restore` that every region inside is closed).
    ///
    /// The deferred links whose head or holder the rewind frees are dropped
    /// first. The open regions are not changed: a host that registers its
    /// regions rewinds with [`StageCore::rewind_region`].
    #[inline(always)]
    pub unsafe fn rewind(&self, mark: &Mark) {
        self.links.drop_rewound(self, mark);
        // SAFETY: the caller's contract.
        unsafe { self.rewind_arena(mark) }
    }

    /// Arena::rewind.
    ///
    /// # Safety
    /// The mark is reachable in this arena, all records after the mark
    /// are dead, and the deferred stores naming them have been dropped.
    #[inline(always)]
    unsafe fn rewind_arena(&self, mark: &Mark) {
        // SAFETY: the claim (live arena, no reference to its record) and the
        // caller's contract, which is Arena::rewind's.
        unsafe { (*self.arena.as_ptr()).rewind(mark) }
    }

    /// Opens a region at the arena's cursor now: one more open region, the
    /// innermost until the internal commit hook or
    /// [`StageCore::rewind_region`] closes it with the token returned. A
    /// host calls it in [`StageHost::save`] (and for regions opened outside
    /// [`Spec`]); a region opened and never closed stops the close of the
    /// region enclosing it, and the next root borrow.
    #[inline(always)]
    pub fn open_region(&self) -> RegionMark {
        let enclosing = self.top.get();
        RegionMark {
            enclosing,
            depth: Cell::new(Some(self.open())),
        }
    }

    /// [`StageCore::open_region`] without the token (the caller keeps the
    /// enclosing mark, `self.top` before the call).
    #[inline(always)]
    fn open(&self) -> NonZeroU32 {
        let depth = NonZeroU32::MIN
            .checked_add(self.depth.get())
            .unwrap_or_else(|| regions_exhausted());
        self.depth.set(depth.get());
        self.top.set(self.mark().next.addr());
        depth
    }

    #[inline(always)]
    #[cfg(test)]
    fn finish_kept(&self, region: &RegionMark) {
        self.pop(region);
        self.links.settle(self);
    }

    /// Rewinds the arena to `mark` and closes `region`: the deferred links
    /// whose head or holder the rewind frees are dropped first, and those
    /// whose holder is now in the innermost region are stored, as at a kept
    /// close (C++ keeps a store the rewind does not free). Stops the
    /// program unless `region` is the innermost open region.
    ///
    /// # Safety
    /// [`StageCore::rewind`]'s contract, for the mark taken when `region`
    /// opened.
    #[inline(always)]
    pub unsafe fn rewind_region(&self, region: &RegionMark, mark: &Mark) {
        self.pop(region);
        self.links.drop_rewound(self, mark);
        // SAFETY: the caller's contract.
        unsafe { self.rewind_arena(mark) };
        self.links.settle(self);
    }

    /// Whether `address` lies in storage allocated in the innermost open
    /// region, since its mark, or since the core claimed the arena with
    /// none open. Such a record is of the innermost brand exactly. Every
    /// argument is safe, as for [`StageCore::allocated_since`]; a record of
    /// another arena, or a local, is never inside.
    #[inline(always)]
    pub fn allocated_in_innermost<T>(&self, address: *const T) -> bool {
        if self.depth.get() == 0 {
            self.allocated_since(&self.base.get(), address)
        } else {
            self.allocated_since_cursor(self.top.get(), address.addr())
        }
    }

    /// Whether `address` lies in storage the arena handed out after its
    /// cursor was `cursor`: in a live block newer than the one holding the
    /// cursor, or at or above the cursor in that block. False when no live
    /// block holds the cursor (a rewind freed it: then every live block that
    /// could hold `address` is older, or newer than that rewind, which only
    /// makes the answer conservative); a null cursor (an empty arena) is
    /// before every block. A cursor at the end of its block is held by that
    /// block, not by one that starts there (a block's payload follows its
    /// header).
    #[inline(always)]
    fn allocated_since_cursor(&self, cursor: usize, address: usize) -> bool {
        // SAFETY: the claim: the arena is live and no reference to its record
        // overlaps this read of its current block.
        let (head, limit) =
            unsafe { ((*self.arena.as_ptr()).head_, (*self.arena.as_ptr()).limit_) };
        let payload = head.addr().wrapping_add(size_of::<super::arena_h::Block>());
        if !head.is_null() && payload <= cursor && cursor <= limit.addr() {
            return cursor <= address && address < limit.addr();
        }
        self.allocated_since_cursor_in_older_blocks(cursor, address)
    }

    // allocated_since_cursor when the cursor is not in the current block.
    #[cold]
    #[inline(never)]
    fn allocated_since_cursor_in_older_blocks(&self, cursor: usize, address: usize) -> bool {
        let mut newer = false;
        // SAFETY: the claim: the arena is live and no reference to its record
        // overlaps this read.
        let mut block = unsafe { (*self.arena.as_ptr()).head_ };
        while !block.is_null() {
            // SAFETY: block is in the arena's live chain (the claim keeps the
            // arena live, and only its own rewind or drop frees a block): a
            // live allocation of `size` bytes that starts with its header.
            let (next, size) = unsafe { ((*block).next, (*block).size) };
            let start = block.addr();
            let end = start.wrapping_add(size);
            let holds_address = start <= address && address < end;
            if cursor != 0
                && start.wrapping_add(size_of::<super::arena_h::Block>()) <= cursor
                && cursor <= end
            {
                return newer || (holds_address && cursor <= address);
            }
            newer |= holds_address;
            block = next;
        }
        // A null cursor: the arena was empty, every live block is newer.
        cursor == 0 && newer
    }

    /// One fewer open region: `region`'s token, taken once, must be the
    /// innermost region's depth; the enclosing region's mark is put back.
    #[inline(always)]
    fn pop(&self, region: &RegionMark) {
        let depth = self.depth.get();
        match region.depth.get() {
            Some(token) if token.get() == depth => {
                region.depth.set(None);
                self.depth.set(depth - 1);
                self.top.set(region.enclosing);
            }
            _ => region_not_innermost(),
        }
    }

    /// Whether `address` lies in storage the arena handed out after `mark`
    /// was taken: the storage a rewind to `mark` gives back. A host's
    /// `restore` uses it, before it rewinds, to drop a pointer it keeps
    /// outside its checkpoint that the rewind would leave dangling (the
    /// parser's pending attributes).
    ///
    /// Only addresses are compared, and only the headers of the arena's own
    /// live blocks are read, so every argument is safe: a mark of another
    /// arena or one a rewind has already passed, and a null, dangling or
    /// foreign address. The answer is meaningful for a mark of this arena
    /// that is still reachable; for any other mark it is some `bool`.
    #[inline(always)]
    pub fn allocated_since<T>(&self, mark: &Mark, address: *const T) -> bool {
        let address = address.addr();
        // SAFETY: the claim: the arena is live and no reference to its record
        // overlaps this read of its current block.
        let head = unsafe { (*self.arena.as_ptr()).head_ };
        if head == mark.head {
            // No block was added since the mark: what a rewind gives back is
            // the rest of the mark's block from the mark's cursor.
            return mark.next.addr() <= address && address < mark.limit.addr();
        }
        self.allocated_since_in_newer_blocks(mark, address)
    }

    // allocated_since when blocks were added after the mark: the blocks from
    // the current one down to the mark's block (exclusive), then the rest of
    // the mark's block.
    #[cold]
    #[inline(never)]
    fn allocated_since_in_newer_blocks(&self, mark: &Mark, address: usize) -> bool {
        // SAFETY: the claim: the arena is live and no reference to its record
        // overlaps this read.
        let mut block = unsafe { (*self.arena.as_ptr()).head_ };
        while !block.is_null() && block != mark.head {
            // SAFETY: block is in the arena's live chain (the claim keeps the
            // arena live, and only its own rewind or drop frees a block): a
            // live allocation of `size` bytes that starts with its header.
            let (next, size) = unsafe { ((*block).next, (*block).size) };
            let start = block.addr();
            if start <= address && address - start < size {
                return true;
            }
            block = next;
        }
        mark.next.addr() <= address && address < mark.limit.addr()
    }
}

/// A region was closed that is not the innermost open one (closed out of
/// nesting order, or twice).
#[cold]
#[inline(never)]
fn region_not_innermost() -> ! {
    panic!("a region closed that is not the innermost open region")
}

/// A region of [`Spec::speculate_with`] ends while it is not the innermost
/// open one: a stop, unless one is already under way (the region's close
/// stopped, and the region is dropped while the panic unwinds), when the
/// region is left open, as the stop left it.
#[cold]
#[inline(never)]
fn stop_unless_panicking() -> bool {
    if !std::thread::panicking() {
        region_not_innermost();
    }
    false
}

/// 2^32 - 1 regions open.
#[cold]
#[inline(never)]
fn regions_exhausted() -> ! {
    panic!("too many open regions")
}

/// A root borrow began while the core still had a region open.
#[cold]
#[inline(never)]
fn region_open_at_root() -> ! {
    panic!("a root borrow began with a region open")
}

impl StageCore<'_> {
    /// A root borrow begins: no region can be open, and no value of the
    /// last root borrow's brand stays in the table.
    #[inline(always)]
    fn rooted(&self) {
        if self.depth.get() != 0 {
            region_open_at_root();
        }
        self.links.clear();
        self.base.set(self.mark());
    }

    /// After a host's `save` for a region of [`Spec::speculate_with`] made
    /// at `before` open regions (the caller keeps the innermost mark from
    /// before the save): the host opened one in the core, or, for a host
    /// that does not register its regions, the core opens one now. A host
    /// that opened more than one is stopped.
    #[inline(always)]
    fn region_after_save(&self, before: u32) {
        let depth = self.depth.get();
        if depth == before {
            self.open();
        } else if depth != before.wrapping_add(1) {
            region_not_innermost();
        }
    }

    /// Before the host's `restore` of a region of [`Spec::speculate_with`]
    /// at `depth`: whether it is the innermost open one (every region opened
    /// inside it closed), so that no open region's mark lies above the
    /// rewind. A region opened inside it and left open stops the program
    /// here, before anything is rewound; during a panic (a stop already
    /// under way) the answer is false and nothing is restored or closed.
    #[inline(always)]
    fn before_restore(&self, depth: u32) -> bool {
        self.depth.get() == depth || stop_unless_panicking()
    }

    /// The end of a region of [`Spec::speculate_with`] at `depth`, opened
    /// when the innermost mark was `enclosing`, after the host's `restore`
    /// or the kept callback: a host that closed it in the core has left one
    /// fewer; otherwise the core closes it now, putting `enclosing` back and
    /// storing the deferred links whose holder is now innermost (a host that
    /// does not register its regions rewinds with [`StageCore::rewind`],
    /// which has dropped the links it freed). Anything else stops the
    /// program.
    #[inline(always)]
    fn end_region(&self, depth: u32, enclosing: usize) {
        let now = self.depth.get();
        if now == depth.wrapping_sub(1) {
            return;
        }
        if now != depth {
            // Left as it is during a panic: nothing was rewound.
            stop_unless_panicking();
            return;
        }
        self.depth.set(now - 1);
        self.top.set(enclosing);
        self.links.settle(self);
    }
}

/// The proof that [`Spec::speculate`] is opening a region: the argument of
/// [`StageHost::save`]. Only this module makes one, so code that can reach a
/// host cannot call its `save` outside the protocol (a stray save would
/// leave host state open that only a region's end closes, such as a
/// parser's retained tokens and its scope-log depth). It is a zero-sized
/// value and costs nothing.
pub struct SaveToken {
    _private: (),
}

/// Private proof of a commit at the end of the kept callback.
pub struct CommitToken {
    _private: (),
}

/// A record that owns a [`StageCore`] and the state a failed region undoes.
///
/// # Safety
/// * `stage` returns the same core on every call: a member of `self` itself
///   that no other host can reach, not one reached through a reference or a
///   smart pointer, and not one that `&self` can replace (no `Cell` or
///   `RefCell` around it). A forwarding implementation (for `&H`, `&mut H`,
///   `Box<H>`, `Rc<H>`, or a wrapper whose `stage` returns another host's
///   core) is forbidden: two hosts on one core would be two independent
///   handle chains on one arena.
/// * `restore(c)` rewinds that core's arena to the mark it had when the
///   `save` that returned `c` was called, and nothing else that safe code can
///   reach through the host rewinds, frees or moves the arena.
/// * Everything in the core's arena that safe code can reach is typed at the
///   brand of the handle that allocated it: no safe method of the host, and
///   nothing safe code reaches through the host (its fields, the values its
///   methods return), allocates in that arena and hands out or stores a
///   reference typed at a longer lifetime, the host's own for instance. Such
///   a value would outlive the region that rewinds it. Allocation that yields
///   raw pointers only is not covered: using those is unsafe code under its
///   own contract.
/// * Everything that `restore` frees, rewinds or invalidates, in any storage
///   of the host and not only in the core's arena (a second arena, a table
///   or queue that holds addresses into either, a token run), is reachable
///   from safe code only at brands that end when `restore` frees it (the
///   region that made it, or a region it was kept into), or through unsafe
///   code. No safe method of the host, and nothing safe code reaches
///   through it, returns such data typed at `'p`, at the host's own
///   lifetime, or as a copy with no lifetime that a safe method can read
///   through; no safe code outside the host's own module can write the
///   bookkeeping `restore` relies on to find it (review K2-6: a host that
///   meets every other point here, with a second arena that `restore`
///   rewinds and a safe getter into it, still hands out freed memory).
/// * A value of a root handle's brand that the host keeps outside its
///   checkpoint is not handed out, read or dereferenced after that root
///   borrow ends: [`rooted`](Self::rooted) drops it, and no safe method
///   reads it without a handle. (Such a value can link a local or another
///   host's node that dies with the borrow; a host that meets every other
///   point here but keeps one across root borrows, readable through `&self`,
///   reads freed memory: review K3-4, its `StaleHost`.)
/// * `restore`'s safety does not depend on how many times `save` ran:
///   [`Spec::speculate`] calls it once per region it opens, but the host's
///   own code holds a [`SaveToken`] during `save` and could call it again.
/// * There is no commit step: when a region is kept, nothing of the host is
///   called (the `kept` callback of [`Spec::speculate_with`] is the caller's
///   code), so neither `restore` nor any other invariant of the host relies on
///   a commit having run.
/// * `Self` is not `Sync`. A [`StageCore`] is neither `Send` nor `Sync`, so a
///   host is `Sync` only through an `unsafe impl Sync`, and that impl would
///   be unsound: a handle allocates in the core's arena while another thread
///   could run the host's `&self` methods, which read the arena's header
///   (`stage().bytes_reserved()`, `save`). [`Spec`] is not `Sync`, but
///   [`Spec::host`] returns `&T`, which is `Send` for a `Sync` host; a
///   `!Send` view would not close this, since it would still dereference to
///   `&T`.
pub unsafe trait StageHost {
    /// What `save` records and `restore` reinstates; it holds the arena's
    /// mark.
    type Checkpoint;
    /// What a failed `restore` reports (a parser's scope log may have to
    /// allocate to undo itself).
    type RestoreError;

    fn stage(&self) -> &StageCore<'_>;

    /// Called once when a region opens, with the token only
    /// [`Spec::speculate`] can make.
    fn save(&self, token: SaveToken) -> Self::Checkpoint;

    /// Called once when a region fails: rewinds the arena and undoes the
    /// host's own state. The records the region allocated are in place until
    /// the implementation rewinds. The arena is rewound even when an error
    /// is returned.
    ///
    /// # Safety
    /// Only [`Spec::speculate`] calls this: `checkpoint` is the result of
    /// the `save` that opened the innermost open region of this host, that
    /// region is being abandoned, and nothing typed at its brand is used
    /// again.
    unsafe fn restore(&self, checkpoint: &Self::Checkpoint) -> Result<(), Self::RestoreError>;

    /// Leaf cleanup after a kept callback, including on a propagated error.
    fn committed(&self, _: CommitToken, _: &Self::Checkpoint) {}

    /// A `restore` failed. A region is abandoned as the C++ guard's
    /// noexcept destructor abandons it, so there is nowhere to report the
    /// failure: the host ends the process.
    fn restore_failed(error: Self::RestoreError) -> !;

    /// Called by [`Spec::root`] before it makes the handle: a root borrow of
    /// the host begins, and no handle of the host is live.
    ///
    /// A value of a root handle's brand is valid for that borrow only (a
    /// node it links may belong to another host, or be a local, that dies
    /// when the borrow ends). A host that keeps such values in state outside
    /// its checkpoint, where a later root borrow could read them, drops them
    /// here (the trait's safety section). The default keeps everything,
    /// which is right for a host that keeps none. Nothing in this module
    /// depends on what the hook does.
    #[inline(always)]
    fn rooted(&mut self) {}
}

/// The outcome of a region: keep what it allocated, or rewind it.
#[derive(Debug, PartialEq, Eq)]
pub enum Speculated<K, R> {
    Kept(K),
    Rewound(R),
}

impl<K, R> Speculated<K, R> {
    #[inline(always)]
    pub fn kept(self) -> Option<K> {
        match self {
            Self::Kept(value) => Some(value),
            Self::Rewound(_) => None,
        }
    }
}

/// A value of an enclosing brand that a region reads: the carried argument
/// of [`Spec::speculate_with`]. `At<'x>` is the value at brand `'x`, and
/// [`Carry::narrow`] gives it at a shorter brand.
///
/// Narrowing is subtyping: each impl here is the identity on a type that
/// is covariant in its brand, which the compiler checks. Any other impl is
/// safe code too, and safe code cannot make a value typed at `'i` from one
/// typed at `'o: 'i` that is not valid for `'i`; so the trait needs no seal.
/// A type that is invariant in its brand (a draft's link target, a late
/// fill, a frame) cannot have the identity impl and is not carried.
///
/// `At` has no `where Self: 'x`, as [`Liftable::At`] (review S-10): the
/// region's closure is quantified over its brand, and a carried value that
/// holds the host's lifetime would otherwise have to outlive `'static`. The
/// impls for node and slice markers take a `'static` parameter instead.
pub trait Carry {
    type At<'x>;
    fn narrow<'o: 'i, 'i>(value: Self::At<'o>) -> Self::At<'i>;
}

impl Carry for () {
    type At<'x> = ();
    #[inline(always)]
    fn narrow<'o: 'i, 'i>(value: ()) {
        value
    }
}

impl<T: 'static> Carry for LiftRefNode<T> {
    type At<'x> = crate::node::RefNode<'x, T>;
    #[inline(always)]
    fn narrow<'o: 'i, 'i>(value: crate::node::RefNode<'o, T>) -> crate::node::RefNode<'i, T> {
        value
    }
}

impl<T: 'static> Carry for LiftNode<T> {
    type At<'x> = crate::node::Node<'x, T>;
    #[inline(always)]
    fn narrow<'o: 'i, 'i>(value: crate::node::Node<'o, T>) -> crate::node::Node<'i, T> {
        value
    }
}

impl<T: 'static> Carry for LiftArenaSlice<T> {
    type At<'x> = ArenaSlice<'x, T>;
    #[inline(always)]
    fn narrow<'o: 'i, 'i>(value: ArenaSlice<'o, T>) -> ArenaSlice<'i, T> {
        value
    }
}

impl<A: Carry> Carry for Option<A> {
    type At<'x> = Option<A::At<'x>>;
    #[inline(always)]
    fn narrow<'o: 'i, 'i>(value: Option<A::At<'o>>) -> Option<A::At<'i>> {
        value.map(A::narrow)
    }
}

impl<A: Carry, B: Carry> Carry for (A, B) {
    type At<'x> = (A::At<'x>, B::At<'x>);
    #[inline(always)]
    fn narrow<'o: 'i, 'i>(value: (A::At<'o>, B::At<'o>)) -> (A::At<'i>, B::At<'i>) {
        (A::narrow(value.0), B::narrow(value.1))
    }
}

type StageBorrow<'p, 's, T> = PhantomData<(&'p mut (), fn(&'s ()) -> &'s (), fn(T) -> T)>;
/// The parser's handle to its host `T`: one pointer, exclusive for `'p`,
/// allocating `'s` data. See the module text. (`T: 's` records that the host,
/// and so every lifetime in its type, outlives the brand.)
///
/// It is invariant in the brand and in the host type: a handle is never
/// retyped to another brand, nor to a host type that subtyping relates to
/// `T` (a shorter lifetime, or a higher-ranked function type against one
/// instance of it), which could have another `StageHost` impl.
///
/// It is not `Sync` (review S-S4): a shared reference to a handle on
/// another thread could lend the arena (`arena(&self)`) while this thread
/// allocates through the same handle.
#[repr(transparent)]
pub struct Spec<'p, 's: 'p, T: 's> {
    host: &'p T,
    _brand: StageBorrow<'p, 's, T>,
    _not_sync: PhantomData<std::cell::Cell<()>>,
}

const _: () = assert!(size_of::<Spec<'static, 'static, u64>>() == size_of::<*const u8>());

impl<'s, T: 's> Deref for Spec<'_, 's, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        self.host
    }
}

impl<'p, 's: 'p, T: 's> Spec<'p, 's, T> {
    /// The handle of a host that is not being parsed yet: its brand is the
    /// exclusive borrow, during which no region is open at the start and
    /// none can stay open unseen.
    #[inline(always)]
    pub fn root(host: &'p mut T) -> Spec<'p, 'p, T>
    where
        T: StageHost,
    {
        host.stage().rooted();
        host.rooted();
        Spec {
            host,
            _brand: PhantomData,
            _not_sync: PhantomData,
        }
    }

    /// A reborrow for a callee: the same host and brand, and this handle is
    /// unusable until the callee's handle is gone.
    #[inline(always)]
    pub fn rb(&mut self) -> Spec<'_, 's, T> {
        Spec {
            host: self.host,
            _brand: PhantomData,
            _not_sync: PhantomData,
        }
    }

    /// The host, for as long as the handle's borrow.
    #[inline(always)]
    pub fn host(&self) -> &'p T {
        self.host
    }
}

impl<'p, 's: 'p, T: StageHost + 's> Spec<'p, 's, T> {
    /// The arena, lent for allocations at this handle's brand. The loan
    /// borrows the handle, so no region can open while it is in use.
    #[inline(always)]
    pub fn arena(&self) -> StageArena<'_, 's> {
        StageArena {
            // SAFETY: the core's claim keeps the arena live and reached only
            // through this module. The handle that lends it is the one usable
            // handle of its host and is borrowed by the loan, so nothing
            // allocated through the loan is rewound during `'s`: the only
            // rewinds are those of regions opened by this handle later, which
            // free only what they allocated, or of the region this handle
            // belongs to, which ends `'s`.
            inner: unsafe { DiscardArena::new(self.host.stage().arena.as_ptr()) },
            _loan: PhantomData,
        }
    }

    /// Runs `body` as a tentative region.
    ///
    /// The host state is saved and the arena marked; `body` receives the
    /// region's handle. On `Ok(Kept(value))` the region's allocations stay,
    /// `kept` runs with this handle and the checkpoint (the host's commit
    /// work), and the value is returned at this handle's brand. On
    /// `Ok(Rewound(r))` or `Err` the host state is restored, the arena is
    /// rewound to the mark and `r` or the error is returned. An error from
    /// `kept` is returned without a rewind, as a commit that throws leaves
    /// the region committed.
    #[inline(always)]
    pub fn speculate<L, R, E>(
        self,
        body: impl for<'i> FnOnce(
            Spec<'_, 'i, T>,
            Outlives<'s, 'i>,
        ) -> Result<Speculated<L::At<'i>, R>, E>,
        kept: impl FnOnce(Spec<'_, 's, T>, &T::Checkpoint) -> Result<(), E>,
    ) -> Result<Speculated<L::At<'s>, R>, E>
    where
        L: Liftable + 's,
    {
        self.speculate_with::<(), L, R, E>((), |inner, (), outer| body(inner, outer), kept)
    }

    /// [`Spec::speculate`] with values of this handle's brand handed to the
    /// region at its brand (C++: the locals of the enclosing function that a
    /// `Tentative` block reads, such as a name parsed before the guard).
    ///
    /// The region's closure cannot do this itself: its handle implies
    /// `T: 'i`, and rustc approximates the quantified `'i` by the host's
    /// lifetimes, so `'s: 'i` cannot be used in the closure body (review
    /// S-S3). Here `'i` is a concrete region of this function, where
    /// `'s: 'i` holds, and [`Carry::narrow`] is subtyping.
    #[inline(always)]
    pub fn speculate_with<C, L, R, E>(
        mut self,
        carried: C::At<'s>,
        body: impl for<'i> FnOnce(
            Spec<'_, 'i, T>,
            C::At<'i>,
            Outlives<'s, 'i>,
        ) -> Result<Speculated<L::At<'i>, R>, E>,
        kept: impl FnOnce(Spec<'_, 's, T>, &T::Checkpoint) -> Result<(), E>,
    ) -> Result<Speculated<L::At<'s>, R>, E>
    where
        C: Carry + 's,
        L: Liftable + 's,
    {
        struct Region<'h, T: StageHost> {
            host: &'h T,
            checkpoint: T::Checkpoint,
            open: bool,
            /// The region's depth in the core and the innermost mark before
            /// it opened (S-5): the core closes it at the end if the host
            /// has not.
            depth: u32,
            enclosing: usize,
        }
        impl<T: StageHost> Drop for Region<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                let open = self.open;
                let core = self.host.stage();
                if open {
                    if !core.before_restore(self.depth) {
                        return;
                    }
                    // SAFETY: the checkpoint is the save that opened this
                    // region, and every region opened since has closed (each
                    // is a nested call that has returned). Everything
                    // allocated past its mark was allocated through the
                    // region's handle or a nested one, so it is typed at the
                    // region's quantified brand or a nested one; none of it
                    // was kept, and the closure that could name that brand
                    // has returned (or is unwinding).
                    if let Err(error) = unsafe { self.host.restore(&self.checkpoint) } {
                        T::restore_failed(error);
                    }
                } else {
                    self.host
                        .committed(CommitToken { _private: () }, &self.checkpoint);
                }
                // A kept region ends after the kept callback (also when it
                // fails or panics), a rewound one after the restore.
                core.end_region(self.depth, self.enclosing);
            }
        }
        let host = self.host;
        let core = host.stage();
        let (before, enclosing) = (core.depth.get(), core.top.get());
        let checkpoint = host.save(SaveToken { _private: () });
        core.region_after_save(before);
        let mut region = Region {
            host,
            checkpoint,
            open: true,
            depth: before.wrapping_add(1),
            enclosing,
        };
        let inner = Spec {
            host,
            _brand: PhantomData,
            _not_sync: PhantomData,
        };
        match body(inner, C::narrow(carried), Outlives::new()) {
            Ok(Speculated::Kept(value)) => {
                region.open = false;
                kept(self.rb(), &region.checkpoint)?;
                // SAFETY: the region is kept: its allocations stay until a
                // rewind of an enclosing region, which ends `'s`. By the
                // module text a value typed at the quantified brand is one of
                // those allocations, or was valid for `'s` or for the host
                // already.
                Ok(Speculated::Kept(unsafe { L::lift_unchecked(value) }))
            }
            Ok(Speculated::Rewound(rewound)) => Ok(Speculated::Rewound(rewound)),
            Err(error) => Err(error),
        }
    }
}

/// The staged arena, lent by a [`Spec`] for allocations at its brand.
pub struct StageArena<'h, 's> {
    inner: DiscardArena<'s>,
    _loan: PhantomData<&'h ()>,
}

impl<'s> StageArena<'_, 's> {
    /// Scratch frames in this leaf move their own private records into
    /// the same arena. Grammar clients receive only typed allocations.
    #[inline(always)]
    pub(crate) fn as_ptr(&self) -> *mut Arena {
        self.inner.as_ptr()
    }

    /// Arena::bytes_reserved.
    #[inline(always)]
    pub fn bytes_reserved(&self) -> usize {
        self.inner.bytes_reserved()
    }

    /// One `T`, all members zero, to be filled and published.
    #[inline(always)]
    pub fn alloc_zeroed<T: Zeroed + 's>(&mut self) -> Result<DraftNode<'s, T>, BadAlloc> {
        self.inner.alloc_zeroed()
    }

    /// One `T` holding `value`, to be filled further and published.
    #[inline(always)]
    pub fn alloc_draft<T: 's>(
        &mut self,
        value: DraftVal<'s, T>,
    ) -> Result<DraftNode<'s, T>, BadAlloc> {
        self.inner.alloc_draft(value)
    }

    /// Storage for one `T`, requested now and written later: the C++ order
    /// of requests is kept where a record is allocated before its members
    /// are parsed, without writing it twice.
    #[inline(always)]
    pub fn reserve<T: 's>(&mut self) -> Result<StageSlot<'s, T>, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        // SAFETY: the loan's claim: a live arena with no reference to its
        // record during the call.
        let raw = unsafe { (*self.inner.as_ptr()).allocate(size_of::<T>(), align_of::<T>())? };
        Ok(StageSlot {
            // SAFETY: allocate returns nonnull storage.
            slot: unsafe { NonNull::new_unchecked(raw.cast::<MaybeUninit<T>>()) },
            _brand: PhantomData,
        })
    }

    /// Storage for a record that is its base and one child (a `ParenExpr`,
    /// which the C++ makes before it parses the operand): the request is
    /// made now, in the C++ order. [`ReservedWithChild::complete`] writes
    /// the child once it is parsed and lends the record as a draft at this
    /// brand; a reservation dropped instead abandons its storage, as the C++
    /// abandons the record, so a record without its child is never linked.
    #[inline(always)]
    pub fn reserve_with_child<T: crate::node::DerivedNode + 's, C>(
        &mut self,
    ) -> Result<ReservedWithChild<'s, T, C>, BadAlloc>
    where
        T::Base: Zeroed,
    {
        self.inner.reserve_derived_with_child()
    }

    /// Arena::copy_array for a `Copy` slice (one slot is requested for an
    /// empty slice, as the C++ does).
    #[inline(always)]
    pub fn copy_slice<T: Copy + 's>(
        &mut self,
        source: &[T],
    ) -> Result<ArenaSlice<'s, T>, BadAlloc> {
        self.inner.copy_copy_slice(source)
    }

    /// Arena::copy_records for `N` filled records (one request, also for
    /// none).
    ///
    /// The records are moved: the copy in the arena is the only one that can
    /// be read afterwards. A bitwise copy out of a borrowed slice would
    /// duplicate a record that owns something and can give it up through a
    /// shared reference (a `ManuallyDrop<Cell<Vec<u8>>>` has no drop glue).
    #[inline(always)]
    pub fn copy_drafts<T: 's, const N: usize>(
        &mut self,
        source: [DraftVal<'s, T>; N],
    ) -> Result<ArenaSlice<'s, T>, BadAlloc> {
        let count = crate::node::expect_u32_len(N);
        // SAFETY: the loan's claim: a live arena with no reference to its
        // record during the call; `source` is readable for `N` records and
        // disjoint from the fresh storage. Arena::copy_records' contract: T
        // has no drop glue (a DraftVal's constructors assert it), and the
        // byte copy is an independent T because it is a move: `source` is
        // forgotten below and never read again, so each arena record is the
        // only copy (the reason the borrowed bit copies of `DraftVal` were
        // removed does not arise). Each was a DraftVal<'s, T>, so its links
        // are valid for 's, the arena's brand.
        let copied = unsafe {
            (*self.inner.as_ptr())
                .copy_records(source.as_ptr().cast::<T>(), N)
                .map(|data| ArenaSlice::from_raw_parts(data, count))
        };
        // The arena holds the records now (or the request failed and they
        // are given up): the originals are neither read nor dropped again.
        std::mem::forget(source);
        copied
    }
}

impl<'s> StageArena<'_, 's> {
    /// [`Self::move_list`] for records gathered in a `Vec` (the C++
    /// `std::vector` a function fills and copies into the arena when it is
    /// not empty): no request for an empty vector, else one `copy_records`.
    /// The vector's heap growth is the caller's (`vector::push`), as the C++
    /// vector's.
    #[inline(always)]
    pub fn move_drafts<T: 's>(
        &mut self,
        drafts: Vec<DraftVal<'s, T>>,
    ) -> Result<ArenaSlice<'s, T>, BadAlloc> {
        if drafts.is_empty() {
            return Ok(ArenaSlice::empty());
        }
        let count = crate::node::expect_u32_len(drafts.len());
        // SAFETY: as in copy_drafts: a live arena with no reference to its
        // record during the call; the vector's buffer is readable for its
        // records and disjoint from the fresh storage; T has no drop glue (a
        // DraftVal's constructors assert it); and it is a move: the vector is
        // consumed here and dropping it frees only its buffer, touching no
        // record, so each arena record is the only copy. Each was a
        // DraftVal<'s, T>, so its links are valid for 's.
        unsafe {
            (*self.inner.as_ptr())
                .copy_records(drafts.as_ptr().cast::<T>(), drafts.len())
                .map(|data| ArenaSlice::from_raw_parts(data, count))
        }
    }

    /// SmallList::move_into_arena: no request for an empty list, else
    /// Arena::copy_records of its records.
    ///
    /// The list is consumed and its records have no drop glue
    /// ([`StageList::new`]), so dropping it afterwards touches no record:
    /// the copy in the arena is the only one left.
    #[inline(always)]
    pub fn move_list<T: CppDefault + 's, const N: usize>(
        &mut self,
        list: StageList<'s, T, N>,
    ) -> Result<ArenaSlice<'s, T>, BadAlloc> {
        if list.is_empty() {
            return Ok(ArenaSlice::empty());
        }
        let drafts = list.as_drafts();
        let count = crate::node::expect_u32_len(drafts.len());
        // SAFETY: as in copy_drafts: a live arena with no reference to its
        // record during the call, a readable source disjoint from the fresh
        // storage, records with no drop glue (StageList::new), and a move:
        // the list is consumed and dropping it afterwards touches no record,
        // so each arena record is the only copy. Each was pushed as a
        // DraftVal<'s, T>, so its links are valid for 's.
        unsafe {
            (*self.inner.as_ptr())
                .copy_records(drafts.as_ptr().cast::<T>(), drafts.len())
                .map(|data| ArenaSlice::from_raw_parts(data, count))
        }
    }
}

impl<'s> StageArena<'_, 's> {
    /// Arena::allocate_array: storage for `count` records (one for none, as
    /// the C++ requests), requested now and filled later, then published as
    /// one array (C++ an array requested before the calls that fill its
    /// elements, which allocate in the same arena). The C++ default-
    /// initializes the elements; here they start zeroed, and the fill
    /// overwrites them.
    #[inline(always)]
    pub fn reserve_array<T: Zeroed + 's>(
        &mut self,
        count: usize,
    ) -> Result<StageArray<'s, T>, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let len = crate::node::expect_u32_len(count);
        let actual = count.max(1);
        let size = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        // SAFETY: the loan's claim: a live arena with no reference to its
        // record during the call. The storage is fresh, aligned for T and
        // `actual` elements long; each element is written once (a zeroed
        // draft, T: Zeroed) before the slice of the first `count` is formed,
        // and nothing else addresses the storage, which stays allocated for
        // 's (the arena's brand; DraftVal is transparent over T).
        let slots = unsafe {
            let raw = (*self.inner.as_ptr())
                .allocate(size, align_of::<T>())?
                .cast::<DraftVal<'s, T>>();
            for i in 0..actual {
                raw.add(i).write(DraftVal::zeroed());
            }
            std::slice::from_raw_parts_mut(raw, count)
        };
        Ok(StageArray { slots, len })
    }

    /// Arena::copy_array of identifier links (C++ an array of `const
    /// Identifier*` copied into the arena and read as the record's links):
    /// one request, also for none, and a byte copy.
    #[inline(always)]
    pub fn copy_ident_slice<'t: 's, I: 't>(
        &mut self,
        source: &[Option<&'t I>],
    ) -> Result<ArenaSlice<'s, crate::node::OptIdent<I>>, BadAlloc> {
        let copied = self.inner.copy_copy_slice(source)?;
        // SAFETY: `Option<&I>` is a nullable pointer to `I` (the null-pointer
        // layout) and `OptIdent<I>` is transparent over `*const I`, so the
        // copied elements are valid links; each is null or an `I` that
        // outlives 't: 's, the arena's brand (OptIdent::new's contract). The
        // pointer and count are the copy's, also for none.
        Ok(unsafe { ArenaSlice::from_raw_parts(copied.as_ptr().cast(), copied.len()) })
    }
}

/// A C++ `SmallList<T, N>` of filled records that link into the tree at
/// brand `'s`: `N` records inline, the heap beyond.
///
/// The brand is a phantom, which the drop checker does not keep live: a
/// list may be dropped after the arena its records link into. That is sound
/// because dropping a list runs no code of `T` (`new` rejects a `T` with
/// drop glue), so no link is read then.
pub struct StageList<'s, T: CppDefault, const N: usize> {
    items: SmallList<T, N>,
    _brand: PhantomData<fn(&'s ()) -> &'s ()>,
}

impl<'s, T: CppDefault, const N: usize> StageList<'s, T, N> {
    #[inline(always)]
    pub fn new() -> Self {
        const { assert!(!needs_drop::<T>(), "a draft list runs no destructor") };
        Self {
            items: SmallList::new(),
            _brand: PhantomData,
        }
    }

    /// SmallList::push_back.
    #[inline(always)]
    pub fn push(&mut self, value: DraftVal<'s, T>) -> Result<(), BadAlloc> {
        self.items.push(value.into_inner())
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The records, each still a draft at the list's brand.
    #[inline(always)]
    pub fn as_drafts(&self) -> &[DraftVal<'s, T>] {
        let items = self.items.as_slice();
        // SAFETY: DraftVal<'s, T> is transparent over T, and every record
        // here was pushed as a DraftVal<'s, T>, so its links are valid for
        // 's; the list's brand is invariant.
        unsafe { std::slice::from_raw_parts(items.as_ptr().cast(), items.len()) }
    }
}

impl<T: CppDefault, const N: usize> Default for StageList<'_, T, N> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

/// Uninitialized storage for one `T` at brand `'s`. It can only be written,
/// once, with a whole record.
pub struct StageSlot<'s, T> {
    slot: NonNull<MaybeUninit<T>>,
    _brand: PhantomData<fn(&'s ()) -> &'s ()>,
}

impl<'s, T> StageSlot<'s, T> {
    /// Writes the record and returns it as a draft.
    #[inline(always)]
    pub fn fill(self, value: DraftVal<'s, T>) -> DraftNode<'s, T> {
        let slot = self.slot.cast::<DraftVal<'s, T>>();
        // SAFETY: reserve returned fresh storage of T's size and alignment at
        // brand 's that nothing else addresses; DraftVal<T> is transparent
        // over T, and this slot is consumed by the one write.
        unsafe {
            slot.as_ptr().write(value);
            DraftNode::from_ptr(slot.cast::<T>())
        }
    }
}

/// Storage for `len` records at brand `'s`, requested at once by
/// [`StageArena::reserve_array`] and filled in any order before
/// [`StageArray::publish`]. The elements start zeroed.
pub struct StageArray<'s, T> {
    slots: &'s mut [DraftVal<'s, T>],
    len: u32,
}

impl<'s, T> StageArray<'s, T> {
    /// The number of elements (the count requested).
    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.len
    }

    /// Whether the array has no element (one slot was still requested).
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Element `index`, to be written; past the end the program stops.
    #[inline(always)]
    pub fn at(&mut self, index: usize) -> &mut DraftVal<'s, T> {
        let Some(slot) = self.slots.get_mut(index) else {
            crate::node::index_out_of_bounds()
        };
        slot
    }

    /// Writes element `index` whole; past the end the program stops.
    #[inline(always)]
    pub fn set(&mut self, index: usize, value: DraftVal<'s, T>) {
        *self.at(index) = value;
    }

    /// The filled array. Its pointer is the request's, also for none.
    #[inline(always)]
    pub fn publish(self) -> ArenaSlice<'s, T> {
        let data = self.slots.as_mut_ptr().cast::<T>();
        // SAFETY: the array is consumed, so no element is written again;
        // its `len` elements are initialized records of brand 's
        // (DraftVal<'s, T> is transparent over T and vouches for links valid
        // for 's) in arena storage that stays allocated for 's.
        unsafe { ArenaSlice::from_raw_parts(data, self.len) }
    }
}

impl<'g> StageArena<'g, 'g> {
    /// Use the same draft operations for syntax built in a monotonic arena.
    /// Its brand already keeps every allocation live for 'g. No handle to
    /// a speculative region or operation that can rewind the arena is lent.
    #[inline(always)]
    pub fn from_monotonic(arena: crate::arena_h::MonotonicArena<'g>) -> Self {
        Self {
            inner: arena.as_discard_arena(),
            _loan: PhantomData,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::RefNode;
    use std::cell::Cell;

    #[derive(Clone, Copy)]
    struct Leaf {
        value: u64,
        other: u64,
    }
    impl Zeroed for Leaf {
        const ZEROED: Self = Self { value: 0, other: 0 };
    }
    impl CppDefault for Leaf {
        fn cpp_default() -> std::mem::MaybeUninit<Self> {
            std::mem::MaybeUninit::new(Self::ZEROED)
        }
    }

    /// The family of the test records below.
    #[derive(PartialEq, Eq)]
    struct HeadFam;

    /// A record with a node head: a kind tag, then the location.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Headed {
        kind: crate::derived::KindTag<HeadFam>,
        location: u32,
        payload: u64,
    }
    impl Zeroed for Headed {
        const ZEROED: Self = Self {
            kind: crate::derived::KindTag::from_raw(0),
            location: 0,
            payload: 0,
        };
    }
    impl CppDefault for Headed {
        fn cpp_default() -> std::mem::MaybeUninit<Self> {
            std::mem::MaybeUninit::new(Self::ZEROED)
        }
    }
    impl crate::node::HeadMembers for Headed {
        type Kind = crate::derived::KindTag<HeadFam>;
        const KIND: usize = std::mem::offset_of!(Headed, kind);
        const LOCATION: usize = std::mem::offset_of!(Headed, location);
    }
    impl crate::ast_node::AstNode for Headed {
        type Level = crate::ast_node::Root;
        type Base = crate::derived::KindTag<HeadFam>;
        fn base(&self) -> &crate::derived::KindTag<HeadFam> {
            &self.kind
        }
        const EXACT: crate::ast_node::AstExact<HeadFam, Self> =
            crate::ast_node::AstExact::NONE.kind::<BARE>();
    }

    /// A family over `Headed`: a small and a big record, and a kind that is
    /// published as the bare head.
    const SMALL: u8 = 1;
    const BIG: u8 = 2;
    const BARE: u8 = 3;
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Small {
        base: Headed,
        x: u8,
    }
    #[repr(C)]
    struct Big {
        base: Headed,
        data: [u64; 16],
    }
    impl Zeroed for Small {
        const ZEROED: Self = Self {
            base: Headed::ZEROED,
            x: 0,
        };
    }
    impl Zeroed for Big {
        const ZEROED: Self = Self {
            base: Headed::ZEROED,
            data: [0; 16],
        };
    }
    impl CppDefault for Small {
        fn cpp_default() -> std::mem::MaybeUninit<Self> {
            std::mem::MaybeUninit::new(Self::ZEROED)
        }
    }
    impl CppDefault for Big {
        fn cpp_default() -> std::mem::MaybeUninit<Self> {
            std::mem::MaybeUninit::new(Self::ZEROED)
        }
    }
    impl crate::derived::FamilySlot<BARE> for HeadFam {
        type Record = Headed;
    }
    impl crate::derived::FamilySlot<SMALL> for HeadFam {
        type Record = Small;
    }
    impl crate::derived::FamilySlot<BIG> for HeadFam {
        type Record = Big;
    }
    /// A record that is a head and one child, for the reservation test.
    type Wrap = crate::ast_node::WithChild<Headed, Headed>;
    const WRAP: u8 = 4;
    impl crate::derived::FamilySlot<WRAP> for HeadFam {
        type Record = Wrap;
    }
    impl crate::ast_node::WithChildKinds<HeadFam> for Wrap {
        const MATCH: crate::ast_node::AstMatch<HeadFam, Self> =
            crate::ast_node::AstMatch::NONE.kind::<WRAP>();
        const EXACT: crate::ast_node::AstExact<HeadFam, Self> =
            crate::ast_node::AstExact::NONE.kind::<WRAP>();
    }
    impl crate::ast_node::AstNode for Small {
        type Level = crate::ast_node::Extends;
        type Base = Headed;
        fn base(&self) -> &Headed {
            &self.base
        }
        const MATCH: crate::ast_node::AstMatch<HeadFam, Self> =
            crate::ast_node::AstMatch::NONE.kind::<SMALL>();
        const EXACT: crate::ast_node::AstExact<HeadFam, Self> =
            crate::ast_node::AstExact::NONE.kind::<SMALL>();
    }
    impl crate::ast_node::AstNode for Big {
        type Level = crate::ast_node::Extends;
        type Base = Headed;
        fn base(&self) -> &Headed {
            &self.base
        }
        const MATCH: crate::ast_node::AstMatch<HeadFam, Self> =
            crate::ast_node::AstMatch::NONE.kind::<BIG>();
        const EXACT: crate::ast_node::AstExact<HeadFam, Self> =
            crate::ast_node::AstExact::NONE.kind::<BIG>();
    }

    /// A record that owns a buffer, gives it up through a shared reference
    /// and has no drop glue: the shape that makes a bitwise copy out of a
    /// borrowed record a second owner.
    struct Own(std::mem::ManuallyDrop<Cell<Vec<u8>>>);
    impl CppDefault for Own {
        fn cpp_default() -> std::mem::MaybeUninit<Self> {
            std::mem::MaybeUninit::uninit()
        }
    }
    fn own<'s>(byte: u8) -> DraftVal<'s, Own> {
        DraftVal::new(Own(std::mem::ManuallyDrop::new(Cell::new(vec![byte; 16]))))
    }

    struct Host<'a> {
        core: StageCore<'a>,
        position: Cell<u32>,
        saves: Cell<u32>,
        restores: Cell<u32>,
        commits: Cell<u32>,
        roots: Cell<u32>,
    }
    // SAFETY: stage returns the one core this host owns, and restore
    // rewinds it to the mark save took.
    unsafe impl StageHost for Host<'_> {
        type Checkpoint = (u32, Mark);
        type RestoreError = ();
        fn stage(&self) -> &StageCore<'_> {
            &self.core
        }
        fn save(&self, _: SaveToken) -> (u32, Mark) {
            self.saves.set(self.saves.get() + 1);
            (self.position.get(), self.core.mark())
        }
        unsafe fn restore(&self, checkpoint: &(u32, Mark)) -> Result<(), ()> {
            self.restores.set(self.restores.get() + 1);
            self.position.set(checkpoint.0);
            // SAFETY: restore's contract: the mark of the save being undone.
            unsafe { self.core.rewind(&checkpoint.1) };
            Ok(())
        }
        fn restore_failed(_: ()) -> ! {
            unreachable!()
        }
        fn rooted(&mut self) {
            self.roots.set(self.roots.get() + 1);
        }
    }
    impl<'a> Host<'a> {
        fn new(arena: &'a mut Arena) -> Self {
            Self {
                core: StageCore::new(arena),
                position: Cell::new(0),
                saves: Cell::new(0),
                restores: Cell::new(0),
                commits: Cell::new(0),
                roots: Cell::new(0),
            }
        }
    }

    type P<'p, 's, 'a> = Spec<'p, 's, Host<'a>>;

    fn leaf<'s>(p: &P<'_, 's, '_>, value: u64) -> RefNode<'s, Leaf> {
        let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
        draft.set(|leaf| &leaf.value, value);
        draft.set(|leaf| &leaf.other, !value);
        p.position.set(p.position.get() + 1);
        draft.publish_ref()
    }

    /// Allocates enough at the handle's brand to take a fresh arena block,
    /// so that a rewind past it frees memory (Miri then reports a later
    /// read as a use after free).
    fn fill_block(p: &P<'_, '_, '_>) {
        for value in 0..2100 {
            let _ = leaf(p, value);
        }
    }

    fn committed(p: P<'_, '_, '_>, _: &(u32, Mark)) -> Result<(), ()> {
        p.commits.set(p.commits.get() + 1);
        Ok(())
    }

    #[test]
    fn kept_region_lifts_its_nodes() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let before = leaf(&p, 1);
        let kept = p
            .rb()
            .speculate::<LiftRefNode<Leaf>, (), ()>(
                |q, _| {
                    let inner = leaf(&q, 2);
                    assert_eq!(before.value, 1);
                    Ok(Speculated::Kept(inner))
                },
                committed,
            )
            .unwrap()
            .kept()
            .unwrap();
        let after = leaf(&p, 3);
        assert_eq!((before.value, kept.value, after.value), (1, 2, 3));
        assert_eq!(
            (p.saves.get(), p.restores.get(), p.commits.get()),
            (1, 0, 1)
        );
        assert_eq!(p.position.get(), 3);
    }

    /// A user value type whose brand is that of its node (step K, item C).
    #[derive(Clone, Copy)]
    struct Info<'s> {
        tag: u32,
        node: Option<RefNode<'s, Leaf>>,
    }
    struct InfoMark;
    // SAFETY: Info<'s> holds nothing of 's but a RefNode; the types differ
    // only in the brand; no drop glue.
    unsafe impl Rebrand for InfoMark {
        type At<'s> = Info<'s>;
    }

    #[test]
    fn rebranded_value_lifts_from_a_kept_region() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let kept = p
            .rb()
            .speculate::<LiftRebrand<InfoMark>, (), ()>(
                |q, _| {
                    fill_block(&q);
                    Ok(Speculated::Kept(Info {
                        tag: 7,
                        node: Some(leaf(&q, 2)),
                    }))
                },
                committed,
            )
            .unwrap()
            .kept()
            .unwrap();
        let after = leaf(&p, 3);
        assert_eq!(
            (kept.tag, kept.node.map(|n| n.value), after.value),
            (7, Some(2), 3)
        );
    }

    /// A record with late members (C++ a C identifier-list parameter, whose
    /// specifiers and declarator are written after it is linked).
    #[repr(C)]
    struct Param {
        specifiers: crate::arena_slice::ListLinkCell<Leaf>,
        declarator: crate::node::OptRefCell<Leaf>,
        location: u32,
    }
    impl Zeroed for Param {
        const ZEROED: Self = Self {
            specifiers: crate::arena_slice::ListLinkCell::none(),
            declarator: crate::node::OptRefCell::null(),
            location: 0,
        };
    }

    fn leaves<'s>(p: &P<'_, 's, '_>, values: &[u64]) -> ArenaSlice<'s, Leaf> {
        let records: Vec<Leaf> = values
            .iter()
            .map(|&value| Leaf {
                value,
                other: !value,
            })
            .collect();
        p.arena().copy_slice(&records).unwrap()
    }

    fn values(list: &[Leaf]) -> Vec<u64> {
        list.iter().map(|leaf| leaf.value).collect()
    }

    #[test]
    fn late_lists_fill_a_published_record_pass_miri() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let mut draft = p.arena().alloc_zeroed::<Param>().unwrap();
        draft.set_list_cell(|r| &r.specifiers, leaves(&p, &[1]));
        draft.set_ref_cell(|r| &r.declarator, Some(leaf(&p, 2)));
        draft.set(|r| &r.location, 40);
        let (param, late) = draft.publish_late(|r| r);
        // Reads between publication and the fill see the draft's values.
        let before = param.get().specifiers.as_slice();
        assert_eq!(values(before), vec![1]);
        assert_eq!(param.get().declarator.get().map(|d| d.value), Some(2));
        let list = leaves(&p, &[5, 6]);
        let declarator = leaf(&p, 7);
        late.fill_list(|r| &r.specifiers, list);
        late.fill_ref(|r| &r.declarator, Some(declarator));
        // The earlier view still reads the first array; the member the new.
        assert_eq!(values(before), vec![1]);
        assert_eq!(values(param.get().specifiers.as_slice()), vec![5, 6]);
        assert_eq!(param.get().specifiers.len(), 2);
        assert_eq!(param.get().declarator.get().map(|d| d.value), Some(7));
        assert_eq!(param.get().location, 40);
        // A second fill replaces the list again; the record is unchanged else.
        late.fill_list(|r| &r.specifiers, ArenaSlice::empty());
        assert!(param.get().specifiers.empty());
        assert_eq!(param.get().declarator.get().map(|d| d.value), Some(7));
    }

    /// A record whose late chain member is appended through a token (C++
    /// `collect_attributes(&specifier->attributes)` after the enum scope
    /// recorded the specifier).
    #[repr(C)]
    struct Holder {
        head: crate::node::OptRefCell<Item>,
        location: u32,
    }
    impl Zeroed for Holder {
        const ZEROED: Self = Self {
            head: crate::node::OptRefCell::null(),
            location: 0,
        };
    }
    #[repr(C)]
    struct Item {
        value: u64,
        next: crate::node::OptRefCell<Item>,
    }
    impl Zeroed for Item {
        const ZEROED: Self = Self {
            value: 0,
            next: crate::node::OptRefCell::null(),
        };
    }

    fn chain_values(mut at: Option<RefNode<'_, Item>>) -> Vec<u64> {
        let mut out = Vec::new();
        while let Some(item) = at {
            out.push(item.get().value);
            at = item.get().next.get();
        }
        out
    }

    #[test]
    fn late_record_member_fill_appends_at_the_member_pass_miri() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let mut draft = p.arena().alloc_zeroed::<Holder>().unwrap();
        draft.set(|r| &r.location, 9);
        let (holder, late) = draft.publish_late(|r| r);
        let mut tail = late.member_fill(|r| &r.head);
        assert!(tail.get().is_none());
        for value in [1, 2, 3] {
            let mut item = p.arena().alloc_zeroed::<Item>().unwrap();
            item.set(|i| &i.value, value);
            let (node, next) = item.publish_ref_late(|i| &i.next);
            tail.fill(Some(node));
            tail = next;
            // A reader of the published record sees each append at once.
            assert_eq!(chain_values(holder.get().head.get()).len(), value as usize);
        }
        assert_eq!(chain_values(holder.get().head.get()), vec![1, 2, 3]);
        // A second token for the same member stores over the first's head.
        let mut again = late.member_fill(|r| &r.head);
        let last = holder.get().head.get().and_then(|h| h.get().next.get());
        again.fill(last);
        assert_eq!(chain_values(holder.get().head.get()), vec![2, 3]);
        assert_eq!(holder.get().location, 9);
        // In a kept region, a record of the region takes the region's nodes.
        let kept = p
            .rb()
            .speculate::<LiftRefNode<Holder>, (), ()>(
                |q, _| {
                    let (inner, late) = q
                        .arena()
                        .alloc_zeroed::<Holder>()
                        .unwrap()
                        .publish_late(|r| r);
                    let mut item = q.arena().alloc_zeroed::<Item>().unwrap();
                    item.set(|i| &i.value, 8);
                    late.member_fill(|r| &r.head).fill(Some(item.publish_ref()));
                    Ok(Speculated::Kept(inner))
                },
                |_, _| Ok(()),
            )
            .unwrap()
            .kept()
            .unwrap();
        assert_eq!(chain_values(kept.get().head.get()), vec![8]);
    }

    #[test]
    fn late_record_vectors_lift_from_a_kept_region_pass_miri() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        type Kept = (
            LiftRefNode<Leaf>,
            (LiftVec<LiftRefNode<Param>>, LiftVec<LiftLateRecord<Param>>),
        );
        let (marker, (params, lates)) = p
            .rb()
            .speculate::<Kept, (), ()>(
                |q, _| {
                    fill_block(&q);
                    let mut params = Vec::new();
                    let mut lates = Vec::new();
                    for location in 0..3 {
                        let mut draft = q.arena().alloc_zeroed::<Param>().unwrap();
                        draft.set(|r| &r.location, location);
                        let (param, late) = draft.publish_late(|r| r);
                        params.push(param);
                        lates.push(late);
                    }
                    Ok(Speculated::Kept((leaf(&q, 9), (params, lates))))
                },
                committed,
            )
            .unwrap()
            .kept()
            .unwrap();
        // The region was rewound by nothing: fill the kept records with
        // arrays of the enclosing brand, in order.
        for (index, late) in lates.into_iter().enumerate() {
            let list = leaves(&p, &[index as u64, 10 + index as u64]);
            late.fill_list(|r| &r.specifiers, list);
            late.fill_ref(|r| &r.declarator, Some(marker));
        }
        fill_block(&p);
        for (index, param) in params.iter().enumerate() {
            let record = param.get();
            assert_eq!(record.location, index as u32);
            assert_eq!(
                values(record.specifiers.as_slice()),
                vec![index as u64, 10 + index as u64]
            );
            assert_eq!(record.declarator.get().map(|d| d.value), Some(9));
        }
        // A rewound region's tokens go with it.
        let rewound = p
            .rb()
            .speculate::<LiftVec<LiftLateRecord<Param>>, (), ()>(
                |q, _| {
                    let draft = q.arena().alloc_zeroed::<Param>().unwrap();
                    let (_, late) = draft.publish_late(|r| r);
                    let _kept_shape: Vec<_> = vec![late];
                    Ok(Speculated::Rewound(()))
                },
                committed,
            )
            .unwrap();
        assert!(rewound.kept().is_none());
    }

    #[test]
    fn failed_region_is_rewound_and_reused() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let before = leaf(&p, 1);
        let reserved = p.arena().bytes_reserved();
        let mut address = 0usize;
        let outcome = p
            .rb()
            .speculate::<LiftRefNode<Leaf>, u64, ()>(
                |q, _| {
                    let inner = leaf(&q, 2);
                    address = inner.as_ptr().addr();
                    // Enough to take further blocks, which the rewind frees.
                    for value in 0..4096 {
                        leaf(&q, value);
                    }
                    Ok(Speculated::Rewound(inner.value))
                },
                committed,
            )
            .unwrap();
        assert_eq!(outcome, Speculated::Rewound(2));
        assert_eq!(p.arena().bytes_reserved(), reserved);
        assert_eq!(
            (p.restores.get(), p.commits.get(), p.position.get()),
            (1, 0, 1)
        );
        let again = leaf(&p, 7);
        assert_eq!(again.as_ptr().addr(), address);
        assert_eq!((before.value, again.value), (1, 7));
    }

    #[test]
    fn error_rewinds_and_nested_regions_compose() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let reserved = p.arena().bytes_reserved();
        let failed = p.rb().speculate::<LiftRefNode<Leaf>, (), u8>(
            |q, _| {
                leaf(&q, 2);
                Err(9)
            },
            |_, _| Ok(()),
        );
        assert_eq!(failed.err(), Some(9));
        assert_eq!(p.arena().bytes_reserved(), reserved);
        assert_eq!(p.position.get(), 0);

        // inner kept, outer rewound: everything goes.
        let outcome = p
            .rb()
            .speculate::<LiftRefNode<Leaf>, u64, ()>(
                |mut q, _| {
                    let first = leaf(&q, 10);
                    let nested = q
                        .rb()
                        .speculate::<LiftRefNode<Leaf>, (), ()>(
                            |r, _| Ok(Speculated::Kept(leaf(&r, 11))),
                            committed,
                        )?
                        .kept()
                        .unwrap();
                    let last = leaf(&q, 12);
                    Ok(Speculated::Rewound(first.value + nested.value + last.value))
                },
                committed,
            )
            .unwrap();
        assert_eq!(outcome, Speculated::Rewound(33));
        assert_eq!(p.position.get(), 0);

        // inner rewound, outer kept: the outer nodes survive, in place.
        let (first, last) = p
            .rb()
            .speculate::<(LiftRefNode<Leaf>, LiftRefNode<Leaf>), (), ()>(
                |mut q, _| {
                    let first = leaf(&q, 20);
                    let nested = q.rb().speculate::<LiftRefNode<Leaf>, (), ()>(
                        |r, _| {
                            leaf(&r, 21);
                            Ok(Speculated::Rewound(()))
                        },
                        committed,
                    )?;
                    assert!(nested.kept().is_none());
                    let last = leaf(&q, 22);
                    Ok(Speculated::Kept((first, last)))
                },
                committed,
            )
            .unwrap()
            .kept()
            .unwrap();
        assert_eq!((first.value, last.value), (20, 22));
        assert_eq!(p.position.get(), 2);
    }

    #[test]
    fn reserved_slot_keeps_request_order() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let slot = p.arena().reserve::<Leaf>().unwrap();
        let child = leaf(&p, 5);
        let mut value = DraftVal::<Leaf>::zeroed();
        value.set(|leaf| &leaf.value, child.value + 1);
        let parent = slot.fill(value).publish_ref();
        assert!(parent.as_ptr().addr() < child.as_ptr().addr());
        assert_eq!((parent.value, parent.other, child.value), (6, 0, 5));
        let copied = p.arena().copy_slice(&[1u32, 2, 3]).unwrap();
        assert_eq!(copied.as_slice(), &[1, 2, 3]);
    }

    #[test]
    fn draft_lists_move_inline_and_spilled_records() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        fn record<'s>(value: u64) -> DraftVal<'s, Leaf> {
            let mut draft = DraftVal::<Leaf>::zeroed();
            draft.set(|leaf| &leaf.value, value);
            draft
        }
        // An empty list makes no request.
        let before = leaf(&p, 1);
        let empty = p.arena().move_list(StageList::<Leaf, 2>::new()).unwrap();
        let after = leaf(&p, 2);
        assert!(empty.as_slice().is_empty());
        assert_eq!(
            after.as_ptr().addr() - before.as_ptr().addr(),
            size_of::<Leaf>()
        );
        // Inline records, then records past the inline capacity.
        for count in [2u64, 5] {
            let mut list = StageList::<Leaf, 2>::new();
            assert!(list.is_empty());
            for value in 0..count {
                list.push(record(value + 10)).unwrap();
            }
            assert_eq!(list.len() as u64, count);
            let moved = p.arena().move_list(list).unwrap();
            let values: Vec<u64> = moved.as_slice().iter().map(|leaf| leaf.value).collect();
            assert_eq!(values, (10..10 + count).collect::<Vec<_>>());
        }
        // A list filled inside a region moves into the region's storage and
        // leaves with the kept value.
        let kept = p
            .rb()
            .speculate::<LiftArenaSlice<Leaf>, (), ()>(
                |q, _| {
                    let mut list = StageList::<Leaf, 2>::new();
                    for value in 0..3 {
                        list.push(record(value)).unwrap();
                    }
                    Ok(Speculated::Kept(q.arena().move_list(list).unwrap()))
                },
                committed,
            )
            .unwrap()
            .kept()
            .unwrap();
        assert_eq!(kept.as_slice().len(), 3);
        assert_eq!(kept.as_slice()[2].value, 2);
    }

    #[test]
    fn a_reserved_record_precedes_its_child_and_links_only_with_it() {
        // The C++ makes the paren, then parses its operand: the reservation
        // is the first request, the child the next, and a reservation that
        // is dropped (the operand failed) is abandoned storage.
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let after_abandoned = {
            let _abandoned = p.arena().reserve_with_child::<Wrap, Headed>().unwrap();
            p.arena().bytes_reserved()
        };
        let reserved = p.arena().reserve_with_child::<Wrap, Headed>().unwrap();
        let mut child = p.arena().alloc_zeroed::<Small>().unwrap();
        child.set_head(crate::derived::KindTag::from_raw(SMALL), 5);
        child.set(|s| &s.x, 9);
        let child = child.publish_derived().upcast();
        let mut wrap = reserved.complete(|w| &w.inner, child);
        wrap.set_head(crate::derived::KindTag::from_raw(WRAP), 3);
        let wrap = wrap.publish_derived();
        assert!(after_abandoned <= p.arena().bytes_reserved());
        assert!(wrap.as_ptr().cast::<u8>() < child.as_ptr().cast::<u8>());
        assert_eq!(wrap.base_.location, 3);
        let inner = wrap.inner.get();
        assert_eq!(inner.location, 5);
        assert_eq!(inner.cast::<Small>().x, 9);
        let head = wrap.upcast();
        assert!(head.is::<Wrap>() && !head.is::<Small>());
        // A wrap published under another kind stops the program.
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let reserved = p.arena().reserve_with_child::<Wrap, Headed>().unwrap();
            let mut wrap = reserved.complete(|w| &w.inner, child);
            wrap.set_head(crate::derived::KindTag::from_raw(SMALL), 3);
            wrap.publish_derived().inner.get().location
        }))
        .is_err();
        assert!(stopped);
    }

    #[test]
    fn set_head_writes_kind_and_location_only() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let mut value = DraftVal::<Headed>::zeroed();
        value.set(|headed| &headed.payload, u64::MAX);
        value.set_head(crate::derived::KindTag::from_raw(7), 0x0102_0304);
        let by_value = p.arena().alloc_draft(value).unwrap().publish_ref();
        assert_eq!(
            (by_value.kind.raw(), by_value.location, by_value.payload),
            (7, 0x0102_0304, u64::MAX)
        );
        // Through a draft that is already in the arena.
        let mut draft = p.arena().alloc_zeroed::<Headed>().unwrap();
        draft.set(|headed| &headed.payload, 3);
        draft.set_head(crate::derived::KindTag::from_raw(9), 11);
        let in_place = draft.publish_ref();
        assert_eq!(
            (in_place.kind.raw(), in_place.location, in_place.payload),
            (9, 11, 3)
        );
    }

    #[test]
    fn kept_hook_error_leaves_the_region_committed() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let outcome = p.rb().speculate::<LiftRefNode<Leaf>, (), u8>(
            |q, _| Ok(Speculated::Kept(leaf(&q, 2))),
            |_, _| Err(4),
        );
        assert_eq!(outcome.err(), Some(4));
        assert_eq!((p.restores.get(), p.position.get()), (0, 1));
    }

    #[test]
    fn copied_and_moved_records_have_one_owner() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let copied = p.arena().copy_drafts([own(1), own(2)]).unwrap();
        let mut list = StageList::<Own, 2>::new();
        for byte in 3..8 {
            list.push(own(byte)).unwrap();
        }
        // A buffer can be taken through the list's shared view before the
        // move; the list still holds that record, now empty.
        assert_eq!(list.as_drafts()[4].0.take(), vec![7; 16]);
        let moved = p.arena().move_list(list).unwrap();
        let mut drafts = Vec::new();
        for byte in 8..10 {
            drafts.push(own(byte));
        }
        let from_vec = p.arena().move_drafts(drafts).unwrap();
        // Every other buffer is owned by the arena's record alone: taking
        // each once frees each once.
        let mut seen = Vec::new();
        for record in copied
            .as_slice()
            .iter()
            .chain(moved.as_slice())
            .chain(from_vec.as_slice())
        {
            seen.push(record.0.take().first().copied());
        }
        assert_eq!(
            seen,
            [
                Some(1),
                Some(2),
                Some(3),
                Some(4),
                Some(5),
                Some(6),
                None,
                Some(8),
                Some(9)
            ]
        );
        assert!(p.arena().move_drafts::<Own>(Vec::new()).unwrap().is_empty());
        assert!(p.arena().copy_drafts::<Own, 0>([]).unwrap().is_empty());
        assert!(
            p.arena()
                .move_list(StageList::<Own, 2>::new())
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn zero_sized_and_over_aligned_records() {
        #[repr(align(4096))]
        #[derive(Clone, Copy)]
        struct Page(u8);
        impl Zeroed for Page {
            const ZEROED: Self = Page(0);
        }
        #[derive(Clone, Copy)]
        struct Unit;
        impl Zeroed for Unit {
            const ZEROED: Self = Unit;
        }
        fn aligned(page: RefNode<'_, Page>) -> bool {
            std::ptr::from_ref(page.get()).addr().is_multiple_of(4096)
        }
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        for round in 0..3u8 {
            let kept = p
                .rb()
                .speculate::<LiftArenaSlice<Page>, (), ()>(
                    |q, _| {
                        let unit = q.arena().reserve::<Unit>().unwrap();
                        let _: &Unit = unit.fill(DraftVal::new(Unit)).publish_ref().get();
                        let _: &Unit = q
                            .arena()
                            .alloc_zeroed::<Unit>()
                            .unwrap()
                            .publish_ref()
                            .get();
                        assert!(aligned(
                            q.arena().alloc_zeroed::<Page>().unwrap().publish_ref()
                        ));
                        let page = q.arena().reserve::<Page>().unwrap();
                        assert!(aligned(page.fill(DraftVal::new(Page(round))).publish_ref()));
                        assert_eq!(q.arena().copy_slice::<u64>(&[]).unwrap().len(), 0);
                        assert_eq!(q.arena().copy_slice(&[Unit; 5]).unwrap().len(), 5);
                        let pages = q.arena().copy_slice(&[Page(round); 3]).unwrap();
                        if round == 1 {
                            Ok(Speculated::Rewound(()))
                        } else {
                            Ok(Speculated::Kept(pages))
                        }
                    },
                    committed,
                )
                .unwrap();
            if let Speculated::Kept(pages) = kept {
                assert_eq!(pages.as_slice()[2].0, round);
            }
        }
    }

    #[test]
    fn two_hosts_with_one_brand_stay_apart() {
        fn run<'p, 'h>(mut a: P<'p, 'p, 'h>, mut b: P<'p, 'p, 'h>) -> u64 {
            // The two root handles have one type: they can be exchanged.
            std::mem::swap(&mut a, &mut b);
            let outer = leaf(&a, 1);
            let mut from_b: Vec<RefNode<'p, Leaf>> = Vec::new();
            let kept = a
                .rb()
                .speculate::<LiftRefNode<Leaf>, (), ()>(
                    |qa, _| {
                        // Inside a region of one host the other host's
                        // handle allocates at its own brand, and opens its
                        // own regions.
                        from_b.push(leaf(&b, 10));
                        let inner = b.rb().speculate::<LiftRefNode<Leaf>, (), ()>(
                            |qb, _| {
                                let _ = leaf(&qa, 100);
                                Ok(Speculated::Kept(leaf(&qb, 20)))
                            },
                            committed,
                        );
                        from_b.push(inner.unwrap().kept().unwrap());
                        let _ = b.rb().speculate::<(), (), ()>(
                            |qb, _| {
                                let _ = leaf(&qb, 30);
                                Ok(Speculated::Rewound(()))
                            },
                            committed,
                        );
                        Ok(Speculated::Kept(leaf(&qa, 2)))
                    },
                    committed,
                )
                .unwrap()
                .kept()
                .unwrap();
            let _ = a.rb().speculate::<(), (), ()>(
                |qa, _| {
                    from_b.push(leaf(&b, 40));
                    let _ = leaf(&qa, 3);
                    Ok(Speculated::Rewound(()))
                },
                committed,
            );
            let again = leaf(&a, 4);
            outer.value
                + kept.value
                + again.value
                + from_b.iter().map(|node| node.value).sum::<u64>()
        }
        let mut arena_a = Arena::new();
        let mut arena_b = Arena::new();
        let mut host_a = Host::new(&mut arena_a);
        let mut host_b = Host::new(&mut arena_b);
        let total = run(Spec::root(&mut host_a), Spec::root(&mut host_b));
        assert_eq!(total, 1 + 2 + 4 + 10 + 20 + 40);
    }

    #[test]
    fn panic_in_a_nested_region_rewinds_it() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let before = leaf(&p, 1);
        let outcome = p.rb().speculate::<LiftRefNode<Leaf>, (), ()>(
            |mut q, _| {
                let first = leaf(&q, 2);
                let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let _ = q.rb().speculate::<(), (), ()>(
                        |r, _| {
                            let _ = leaf(&r, 3);
                            panic!("inside the nested region")
                        },
                        committed,
                    );
                }));
                assert!(caught.is_err());
                // The nested region's storage is handed out again.
                let second = leaf(&q, 4);
                assert_eq!((first.value, second.value), (2, 4));
                Ok(Speculated::Kept(second))
            },
            committed,
        );
        let kept = outcome.unwrap().kept().unwrap();
        assert_eq!((before.value, kept.value), (1, 4));
        assert_eq!(
            (p.saves.get(), p.restores.get(), p.commits.get()),
            (2, 1, 1)
        );
    }

    #[test]
    fn a_head_is_checked_when_the_record_is_published() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let stopped = |attempt: &dyn Fn() -> u64| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err()
        };
        // Heads exchanged between drafts of two record types through `&mut`
        // projections.
        assert!(stopped(&|| {
            let mut small = p.arena().alloc_zeroed::<Small>().unwrap();
            let mut big = p.arena().alloc_zeroed::<Big>().unwrap();
            small.set_head(crate::derived::KindTag::from_raw(SMALL), 1);
            big.set_head(crate::derived::KindTag::from_raw(BIG), 2);
            std::mem::swap(small.sub_mut(|s| &s.base), big.sub_mut(|b| &b.base));
            small.publish_derived().upcast().cast::<Big>().data[15]
        }));
        // A foreign kind on a record and on a bare head.
        assert!(stopped(&|| {
            let mut small = p.arena().alloc_zeroed::<Small>().unwrap();
            small.set_head(crate::derived::KindTag::from_raw(BIG), 1);
            small.publish_derived().upcast().cast::<Big>().data[15]
        }));
        assert!(stopped(&|| {
            let mut head = p.arena().alloc_zeroed::<Headed>().unwrap();
            head.set_head(crate::derived::KindTag::from_raw(BIG), 1);
            head.publish_bare().cast::<Big>().data[15]
        }));
        // A published record copied by value, retagged and published again.
        let mut small = p.arena().alloc_zeroed::<Small>().unwrap();
        small.set_head(crate::derived::KindTag::from_raw(SMALL), 1);
        small.set(|s| &s.x, 7);
        let published = small.publish_derived();
        assert!(stopped(&|| {
            let mut copy = DraftVal::copy_of_node(published);
            copy.set_head(crate::derived::KindTag::from_raw(BIG), 3);
            let node = p.arena().alloc_draft(copy).unwrap().publish_derived();
            node.upcast().cast::<Big>().data[15]
        }));
        let head = published.upcast();
        assert!(head.is::<Small>() && !head.is::<Big>());
        assert_eq!(head.cast::<Small>().x, 7);
        let mut bare = p.arena().alloc_zeroed::<Headed>().unwrap();
        bare.set_head(crate::derived::KindTag::from_raw(BARE), 1);
        let bare = bare.publish_bare();
        assert!(!bare.is::<Small>() && !bare.is::<Big>());
    }

    /// A record that links to a leaf node, for the scratch-frame tests.
    struct Linked {
        tag: u64,
        leaf: crate::node::OptRef<Leaf>,
    }
    impl Zeroed for Linked {
        const ZEROED: Self = Self {
            tag: 0,
            leaf: crate::node::OptRef::null(),
        };
    }
    fn linked<'s>(tag: u64, leaf: RefNode<'s, Leaf>) -> DraftVal<'s, Linked> {
        let mut draft = DraftVal::<Linked>::zeroed();
        draft.set(|l| &l.tag, tag);
        draft.set_ref(|l| &l.leaf, Some(leaf));
        draft
    }
    fn tags(records: &[Linked]) -> Vec<(u64, u64)> {
        records
            .iter()
            .map(|l| (l.tag, l.leaf.get().map_or(0, |leaf| leaf.value)))
            .collect()
    }

    /// Review S-S3: a node of an enclosing region (whose brand is not the
    /// host's lifetime) is read and linked inside a nested region through
    /// `speculate_with`; the nested region is kept once and rewound once,
    /// then the enclosing region is rewound and its storage reused.
    #[test]
    fn nested_regions_read_carried_nodes_of_the_enclosing_region() {
        fn middle<'s>(mut p: P<'_, 's, '_>) -> RefNode<'s, Leaf> {
            let rewound =
                p.rb().speculate::<(), u64, ()>(
                    |mut q, _| {
                        let mid = leaf(&q, 10);
                        let kept = q
                            .rb()
                            .speculate_with::<LiftRefNode<Leaf>, LiftRefNode<Linked>, (), ()>(
                                mid,
                                |r, mid, _| {
                                    let link = r.arena().alloc_draft(linked(11, mid)).unwrap();
                                    Ok(Speculated::Kept(link.publish_ref()))
                                },
                                committed,
                            )
                            .unwrap()
                            .kept()
                            .unwrap();
                        let rewound = q
                        .rb()
                        .speculate_with::<(LiftRefNode<Leaf>, LiftRefNode<Linked>), (), u64, ()>(
                            (mid, kept),
                            |r, (mid, kept), _| {
                                let _ = leaf(&r, 12);
                                let link = r.arena().alloc_draft(linked(13, mid)).unwrap();
                                let link = link.publish_ref();
                                Ok(Speculated::Rewound(link.leaf.get().unwrap().value + kept.tag))
                            },
                            committed,
                        )
                        .unwrap();
                        assert_eq!(rewound, Speculated::Rewound(21));
                        assert_eq!(kept.leaf.get().unwrap().value, 10);
                        Ok(Speculated::Rewound(mid.value + leaf(&q, 14).value))
                    },
                    committed,
                );
            assert_eq!(rewound, Ok(Speculated::Rewound(24)));
            leaf(&p, 15)
        }
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let before = leaf(&p, 1);
        let after = middle(p.rb());
        assert_eq!((before.value, after.value), (1, 15));
        assert_eq!(
            (p.saves.get(), p.restores.get(), p.commits.get()),
            (3, 2, 1)
        );
    }

    #[test]
    fn record_frames_nest_across_regions_and_move_their_records() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let stack = crate::scratch_list_h::ScratchStack::<Linked>::new();
        let outer_leaf = leaf(&p, 1);
        let taken = stack.with_records(|outer| {
            outer.push(linked(10, outer_leaf)).unwrap();
            // A frame of a kept region, on the same stack above the outer one.
            let kept = p
                .rb()
                .speculate::<LiftArenaSlice<Linked>, (), ()>(
                    |q, _| {
                        let inner_leaf = leaf(&q, 2);
                        let slice = stack.with_records(|inner| {
                            inner.push(linked(20, inner_leaf)).unwrap();
                            inner.push(linked(21, inner_leaf)).unwrap();
                            assert_eq!((inner.size(), stack.len()), (2, 3));
                            inner.take(&mut q.arena()).unwrap()
                        });
                        Ok(Speculated::Kept(slice))
                    },
                    committed,
                )
                .unwrap()
                .kept()
                .unwrap();
            assert_eq!(tags(kept.as_slice()), [(20, 2), (21, 2)]);
            // A frame of a rewound region: its records go with the frame.
            let rewound = p.rb().speculate::<(), (), ()>(
                |q, _| {
                    let inner_leaf = leaf(&q, 3);
                    stack.with_records(|inner| {
                        inner.push(linked(30, inner_leaf)).unwrap();
                    });
                    Ok(Speculated::Rewound(()))
                },
                committed,
            );
            assert_eq!(rewound, Ok(Speculated::Rewound(())));
            assert_eq!((outer.size(), stack.len()), (1, 1));
            // The outer frame goes on above the nested ones.
            outer.push(linked(11, outer_leaf)).unwrap();
            outer.take(&mut p.arena()).unwrap()
        });
        assert_eq!(tags(taken.as_slice()), [(10, 1), (11, 1)]);
        assert_eq!(stack.len(), 0);
    }

    #[test]
    fn record_frame_requests_match_list_frame_take() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let stack = crate::scratch_list_h::ScratchStack::<Linked>::new();
        let l = leaf(&p, 1);
        // No request for an empty frame.
        let reserved = p.arena().bytes_reserved();
        let before = leaf(&p, 2);
        let empty = stack.with_records(|frame| frame.take(&mut p.arena()).unwrap());
        let after = leaf(&p, 3);
        assert!(empty.is_empty());
        assert_eq!(
            after.as_ptr().addr() - before.as_ptr().addr(),
            size_of::<Leaf>()
        );
        // One request of count records otherwise.
        let first = stack.with_records(|frame| {
            for tag in 0..3 {
                frame.push(linked(tag, l)).unwrap();
            }
            frame.take(&mut p.arena()).unwrap()
        });
        let next = leaf(&p, 4);
        assert_eq!(
            next.as_ptr().addr() - first.as_slice().as_ptr().addr(),
            3 * size_of::<Linked>()
        );
        assert_eq!(tags(first.as_slice()), [(0, 1), (1, 1), (2, 1)]);
        assert!(p.arena().bytes_reserved() >= reserved);
        // A frame that is taken twice gives nothing the second time.
        let (once, twice) = stack.with_records(|frame| {
            frame.push(linked(7, l)).unwrap();
            let once = frame.take(&mut p.arena()).unwrap();
            (once, frame.take(&mut p.arena()).unwrap())
        });
        assert_eq!((once.len(), twice.len()), (1, 0));
    }

    #[test]
    fn record_frames_keep_one_owner_per_record() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let stack = crate::scratch_list_h::ScratchStack::<Own>::new();
        let moved = stack.with_records(|frame| {
            for byte in 1..4 {
                frame.push(own(byte)).unwrap();
            }
            frame.take(&mut p.arena()).unwrap()
        });
        let seen: Vec<_> = moved
            .as_slice()
            .iter()
            .map(|record| record.0.take().first().copied())
            .collect();
        assert_eq!(seen, [Some(1), Some(2), Some(3)]);
        assert_eq!(stack.len(), 0);
    }

    #[test]
    fn a_panic_inside_a_record_frame_ends_it() {
        let stack = crate::scratch_list_h::ScratchStack::<u64>::new();
        stack.with_records(|outer| {
            outer.push(DraftVal::from_copy(1)).unwrap();
            let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                stack.with_records(
                    |inner: &mut crate::scratch_list_h::RecordFrame<'_, '_, u64>| {
                        inner.push(DraftVal::from_copy(2)).unwrap();
                        panic!("inside the inner frame")
                    },
                )
            }));
            assert!(caught.is_err());
            assert_eq!(stack.len(), 1);
            outer.push(DraftVal::from_copy(3)).unwrap();
            assert_eq!(outer.size(), 2);
        });
        assert_eq!(stack.len(), 0);
    }

    /// The tiling checks: each case is a sequence the C++ `ListFrame` would
    /// accept and that would hand one frame's entry to another.
    #[test]
    fn record_frames_out_of_nesting_order_are_stopped() {
        let stopped = |attempt: &dyn Fn()| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err()
        };
        let stack = crate::scratch_list_h::ScratchStack::<u64>::new();
        // An outer push above an inner frame's record.
        assert!(stopped(&|| {
            stack.with_records(|outer| {
                stack.with_records(|inner| {
                    inner.push(DraftVal::from_copy(2)).unwrap();
                    outer.push(DraftVal::from_copy(1)).unwrap();
                });
            });
        }));
        // An outer push into an inner frame that is still empty: stopped
        // when the inner frame ends.
        assert!(stopped(&|| {
            stack.with_records(|outer| {
                stack.with_records(
                    |_inner: &mut crate::scratch_list_h::RecordFrame<'_, '_, u64>| {
                        outer.push(DraftVal::from_copy(1)).unwrap();
                    },
                );
            });
        }));
        // An outer take while an inner frame holds a record.
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let leaves = crate::scratch_list_h::ScratchStack::<Leaf>::new();
        assert!(stopped(&|| {
            leaves.with_records(|outer| {
                outer.push(DraftVal::from_copy(Leaf::ZEROED)).unwrap();
                leaves.with_records(|inner| {
                    inner.push(DraftVal::from_copy(Leaf::ZEROED)).unwrap();
                    let _ = outer.take(&mut p.arena());
                });
            });
        }));
        // After each stop the stack is left as the frames that ended left it;
        // a later frame starts at its top and works.
        let later = stack.len();
        stack.with_records(|frame| {
            frame.push(DraftVal::from_copy(5)).unwrap();
            assert_eq!(stack.len(), later + 1);
        });
    }

    fn bare<'s>(p: &P<'_, 's, '_>, payload: u64) -> crate::node::Node<'s, Headed> {
        let mut draft = p.arena().alloc_zeroed::<Headed>().unwrap();
        draft.set_head(crate::derived::KindTag::from_raw(BARE), 1);
        draft.set(|h| &h.payload, payload);
        p.position.set(p.position.get() + 1);
        draft.publish_bare()
    }

    fn payloads(slice: &[crate::node::OptChild<Headed>]) -> Vec<Option<u64>> {
        slice.iter().map(|c| c.get().map(|n| n.payload)).collect()
    }

    #[test]
    fn node_and_ref_frames_round_trip() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let nodes = crate::scratch_list_h::ScratchStack::<*mut Headed>::new();
        let (a, b) = (bare(&p, 1), bare(&p, 2));
        let taken = nodes.with_nodes(|frame| {
            assert!(frame.take_opt_children(&mut p.arena()).unwrap().is_empty());
            frame.push(Some(a)).unwrap();
            frame.push(None).unwrap();
            frame.push(Some(b)).unwrap();
            assert_eq!(frame.size(), 3);
            assert_eq!(frame.get(0).map(|n| n.payload), Some(1));
            assert!(frame.get(1).is_none());
            frame.set(1, Some(b));
            assert_eq!(frame.pop().map(|n| n.map(|n| n.payload)), Some(Some(2)));
            frame.push(None).unwrap();
            frame.take_opt_children(&mut p.arena()).unwrap()
        });
        assert_eq!(payloads(taken.as_slice()), [Some(1), Some(2), None]);
        assert_eq!(nodes.len(), 0);

        let refs = crate::scratch_list_h::ScratchStack::<*mut Leaf>::new();
        let l = leaf(&p, 7);
        let taken = refs.with_refs(|frame| {
            frame.push(None).unwrap();
            frame.push(Some(l)).unwrap();
            assert_eq!(frame.get(1).map(|n| n.value), Some(7));
            frame.set(0, Some(l));
            assert!(frame.pop().is_some());
            assert!(!frame.is_empty());
            frame.take_opt_refs(&mut p.arena()).unwrap()
        });
        let values: Vec<_> = taken
            .as_slice()
            .iter()
            .map(|r| r.get().map(|n| n.value))
            .collect();
        assert_eq!(values, [Some(7)]);
    }

    #[test]
    fn node_frames_nest_across_regions() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let nodes = crate::scratch_list_h::ScratchStack::<*mut Headed>::new();
        let outer_node = bare(&p, 10);
        let taken = nodes.with_nodes(|outer| {
            outer.push(Some(outer_node)).unwrap();
            // A kept region: its frame's nodes come out at the outer brand.
            let kept = p
                .rb()
                .speculate::<LiftArenaSlice<crate::node::OptChild<Headed>>, (), ()>(
                    |q, _| {
                        let inner_node = bare(&q, 20);
                        let slice = nodes.with_nodes(|inner| {
                            inner.push(Some(inner_node)).unwrap();
                            inner.push(None).unwrap();
                            inner.take_opt_children(&mut q.arena()).unwrap()
                        });
                        Ok(Speculated::Kept(slice))
                    },
                    committed,
                )
                .unwrap()
                .kept()
                .unwrap();
            assert_eq!(payloads(kept.as_slice()), [Some(20), None]);
            // A rewound region: its frame's entries go with the frame.
            let rewound = p.rb().speculate::<(), (), ()>(
                |q, _| {
                    let inner_node = bare(&q, 30);
                    nodes.with_nodes(|inner| inner.push(Some(inner_node)).unwrap());
                    Ok(Speculated::Rewound(()))
                },
                committed,
            );
            assert_eq!(rewound, Ok(Speculated::Rewound(())));
            assert_eq!((outer.size(), nodes.len()), (1, 1));
            outer.push(Some(outer_node)).unwrap();
            outer.take_opt_children(&mut p.arena()).unwrap()
        });
        assert_eq!(payloads(taken.as_slice()), [Some(10), Some(10)]);
        assert_eq!(nodes.len(), 0);
    }

    #[test]
    fn node_frames_check_that_they_are_innermost() {
        let stopped = |attempt: &dyn Fn()| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err()
        };
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let nodes = crate::scratch_list_h::ScratchStack::<*mut Headed>::new();
        let n = bare(&p, 1);
        // An outer push while an inner frame holds an entry.
        assert!(stopped(&|| {
            nodes.with_nodes(|outer| {
                nodes.with_nodes(|inner| {
                    inner.push(Some(n)).unwrap();
                    outer.push(Some(n)).unwrap();
                });
            });
        }));
        // An outer pop below an open inner frame.
        assert!(stopped(&|| {
            nodes.with_nodes(|outer| {
                outer.push(Some(n)).unwrap();
                nodes.with_nodes(|inner| {
                    inner.push(None).unwrap();
                    let _ = outer.pop();
                });
            });
        }));
        // An outer take while an inner frame holds an entry.
        let refs = crate::scratch_list_h::ScratchStack::<*mut Leaf>::new();
        let l = leaf(&p, 1);
        assert!(stopped(&|| {
            refs.with_refs(|outer| {
                outer.push(Some(l)).unwrap();
                refs.with_refs(|inner| {
                    inner.push(Some(l)).unwrap();
                    let _ = outer.take_opt_refs(&mut p.arena());
                });
            });
        }));
        // Review H2b-F3 (d01) with node frames: an outer pop below an empty
        // inner frame passes its own check (the stack ends at its top); the
        // inner frame then holds nothing and every use of it fails its check
        // while the stack stays below its top (it would pass again if the
        // stack came back to its top: the checks keep the tiling, review K2).
        assert!(stopped(&|| {
            nodes.with_nodes(|outer| {
                outer.push(Some(n)).unwrap();
                outer.push(None).unwrap();
                nodes.with_nodes(|inner| {
                    assert!(outer.pop().is_some());
                    assert_eq!(inner.size(), 0);
                    let stops = |attempt: &mut dyn FnMut()| {
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err()
                    };
                    assert!(stops(&mut || inner.push(None).unwrap()));
                    assert!(stops(&mut || {
                        let _ = inner.pop();
                    }));
                    assert!(stops(&mut || {
                        let _ = inner.get(0);
                    }));
                });
            });
        }));
        // get and set are bounded by the frame's own count, not the stack's.
        assert!(stopped(&|| {
            nodes.with_nodes(|outer| {
                nodes.with_nodes(|inner| {
                    inner.push(Some(n)).unwrap();
                    let _ = outer.get(0);
                });
            });
        }));
        let later = nodes.len();
        nodes.with_nodes(|frame| {
            frame.push(None).unwrap();
            assert_eq!(nodes.len(), later + 1);
        });
    }

    #[test]
    fn record_frames_update_and_read_their_own_records() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let stack = crate::scratch_list_h::ScratchStack::<Linked>::new();
        let (a, b) = (leaf(&p, 1), leaf(&p, 2));
        let taken = stack.with_records(|outer| {
            assert_eq!(outer.update_last(|_| unreachable!()), None::<()>);
            assert_eq!(outer.last(|_| unreachable!()), None::<()>);
            outer.push(linked(10, a)).unwrap();
            outer.push(linked(11, a)).unwrap();
            // C++ back() and at(i) writes.
            outer.update_last(|d| d.set_ref(|l| &l.leaf, Some(b)));
            outer.update_at(0, |d| d.set(|l| &l.tag, 12));
            assert_eq!(outer.get(0, |d| d.tag), 12);
            assert_eq!(
                outer.last(|d| (d.tag, d.leaf.get().map(|l| l.value))),
                Some((11, Some(2)))
            );
            // An outer frame reads and writes its own records while an inner
            // frame of the same stack holds some (the stack does not move).
            stack.with_records(|inner| {
                inner.push(linked(20, b)).unwrap();
                outer.update_at(1, |d| d.set(|l| &l.tag, 13));
                assert_eq!(inner.last(|d| d.tag), Some(20));
                assert_eq!(outer.last(|d| d.tag), Some(13));
            });
            let past = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                outer.get(2, |_| ());
            }));
            assert!(past.is_err());
            outer.take(&mut p.arena()).unwrap()
        });
        assert_eq!(tags(taken.as_slice()), [(12, 1), (13, 2)]);
        assert_eq!(stack.len(), 0);
        let _ = p.rb();
    }

    /// The record is out of the stack while the update runs, and goes back
    /// on return and on unwind: the closure may grow the stack (moving its
    /// storage), replace the draft, or panic, and a record that gives up
    /// what it owns through a shared reference still has one owner.
    #[test]
    fn record_frame_updates_move_the_record_out_and_back() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let stack = crate::scratch_list_h::ScratchStack::<Own>::new();
        let taken = stack.with_records(|frame| {
            frame.push(own(1)).unwrap();
            frame.push(own(2)).unwrap();
            let capacity = stack.capacity();
            frame.update_at(0, |d| {
                stack.with_records(|inner| {
                    for byte in 0..64 {
                        inner.push(own(byte)).unwrap();
                    }
                    // The inner frame's end forgets its records, so give
                    // their buffers up first.
                    for index in 0..64 {
                        inner.update_at(index, |d| drop(d.0.take()));
                    }
                });
                assert!(stack.capacity() > capacity);
                // Give up the buffer through the shared reference, then
                // put a fresh one in its place.
                assert_eq!(d.0.take(), vec![1; 16]);
                d.0.set(vec![5; 16]);
            });
            // A panic after replacing the draft: the replacement goes back.
            let stolen = std::cell::Cell::new(None);
            let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                frame.update_last(|d| {
                    stolen.set(Some(std::mem::replace(d, own(7))));
                    panic!("inside the update")
                })
            }));
            assert!(caught.is_err());
            let stolen = stolen.take().unwrap();
            assert_eq!(stolen.0.take(), vec![2; 16]);
            assert_eq!(frame.last(|d| d.0.take()), Some(vec![7; 16]));
            frame.update_last(|d| d.0.set(vec![8; 16]));
            frame.take(&mut p.arena()).unwrap()
        });
        let seen: Vec<_> = taken
            .as_slice()
            .iter()
            .map(|record| record.0.take())
            .collect();
        assert_eq!(seen, [vec![5; 16], vec![8; 16]]);
        assert_eq!(stack.len(), 0);
    }

    fn children(slice: &[crate::node::Child<Headed>]) -> Vec<u64> {
        slice.iter().map(|c| c.get().payload).collect()
    }

    #[test]
    fn child_frames_take_required_children() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let nodes = crate::scratch_list_h::ScratchStack::<*mut Headed>::new();
        let (a, b) = (bare(&p, 1), bare(&p, 2));
        // No request for an empty frame.
        let before = p.arena().bytes_reserved();
        let empty = nodes.with_children(|frame| {
            assert!(frame.is_empty());
            frame.take_children(&mut p.arena()).unwrap()
        });
        assert!(empty.is_empty());
        assert_eq!(p.arena().bytes_reserved(), before);
        let taken = nodes.with_children(|outer| {
            outer.push(a).unwrap();
            // A node frame (null entries) and a kept region's child frame
            // on the same stack, above it.
            nodes.with_nodes(|inner| {
                inner.push(None).unwrap();
                inner.push(Some(b)).unwrap();
            });
            let kept = p
                .rb()
                .speculate::<LiftArenaSlice<crate::node::Child<Headed>>, (), ()>(
                    |q, _| {
                        let c = bare(&q, 3);
                        let slice = nodes.with_children(|inner| {
                            inner.push(c).unwrap();
                            inner.push(c).unwrap();
                            inner.take_children(&mut q.arena()).unwrap()
                        });
                        Ok(Speculated::Kept(slice))
                    },
                    committed,
                )
                .unwrap()
                .kept()
                .unwrap();
            assert_eq!(children(kept.as_slice()), [3, 3]);
            outer.push(b).unwrap();
            assert_eq!(outer.size(), 2);
            outer.take_children(&mut p.arena()).unwrap()
        });
        assert_eq!(children(taken.as_slice()), [1, 2]);
        assert_eq!(nodes.len(), 0);
    }

    /// A frame whose region records stay when the region is kept (the C++
    /// `ListFrame` opened inside a `Tentative` and taken after `commit()`),
    /// and go when it is not.
    #[test]
    fn record_frames_keep_a_kept_regions_records() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let stack = crate::scratch_list_h::ScratchStack::<Linked>::new();
        let outer_leaf = leaf(&p, 1);
        let (taken, order) = stack.with_records(|frame| {
            frame.push(linked(10, outer_leaf)).unwrap();
            // Rewound: the region's record goes with its frame.
            let rewound = frame.speculate_with::<_, (), (), (), ()>(
                p.rb(),
                (),
                |q, region, (), _| {
                    fill_block(&q);
                    region.push(linked(20, leaf(&q, 2))).unwrap();
                    assert_eq!(stack.len(), 2);
                    Ok(Speculated::Rewound(()))
                },
                committed,
            );
            assert_eq!(rewound, Ok(Speculated::Rewound(())));
            assert_eq!((frame.size(), stack.len()), (1, 1));
            // An error and a panic: the same.
            let failed = frame.speculate_with::<_, (), (), (), ()>(
                p.rb(),
                (),
                |q, region, (), _| {
                    region.push(linked(21, leaf(&q, 2))).unwrap();
                    Err(())
                },
                committed,
            );
            assert_eq!(failed, Err(()));
            let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = frame.speculate_with::<_, (), (), (), ()>(
                    p.rb(),
                    (),
                    |q, region, (), _| {
                        region.push(linked(22, leaf(&q, 2))).unwrap();
                        panic!("inside the region")
                    },
                    committed,
                );
            }));
            assert!(caught.is_err());
            assert_eq!((frame.size(), stack.len()), (1, 1));
            // Kept, with a nested region kept into it and one rewound, and a
            // carried node of the enclosing brand: the records stay, above
            // the frame's own, and are taken after the commit and after a
            // later request, in the C++ order.
            let commits = p.commits.get();
            let kept = frame.speculate_with::<_, LiftRefNode<Leaf>, (), (), ()>(
                p.rb(),
                outer_leaf,
                |mut q, region, carried, _| {
                    let inner_leaf = leaf(&q, 3);
                    region.push(linked(30, carried)).unwrap();
                    let nested = region.speculate_with::<_, (), (), (), ()>(
                        q.rb(),
                        (),
                        |r, nested, (), _| {
                            nested.push(linked(31, leaf(&r, 4))).unwrap();
                            Ok(Speculated::Kept(()))
                        },
                        committed,
                    );
                    assert_eq!(nested, Ok(Speculated::Kept(())));
                    let _ = region.speculate_with::<_, (), (), (), ()>(
                        q.rb(),
                        (),
                        |r, nested, (), _| {
                            nested.push(linked(32, leaf(&r, 5))).unwrap();
                            Ok(Speculated::Rewound(()))
                        },
                        committed,
                    );
                    region.update_last(|d| d.set_ref(|l| &l.leaf, Some(inner_leaf)));
                    Ok(Speculated::Kept(()))
                },
                |q, checkpoint| {
                    // The commit's own frames open above the kept records.
                    stack.with_records(|hook| {
                        hook.push(linked(40, leaf(&q, 6))).unwrap();
                    });
                    committed(q, checkpoint)
                },
            );
            assert_eq!(kept, Ok(Speculated::Kept(())));
            assert_eq!(p.commits.get(), commits + 2);
            assert_eq!((frame.size(), stack.len()), (3, 3));
            let statement = leaf(&p, 7).as_ptr() as usize;
            let slice = frame.take(&mut p.arena()).unwrap();
            let after = slice.as_slice().as_ptr() as usize > statement;
            (slice, after)
        });
        assert_eq!(tags(taken.as_slice()), [(10, 1), (30, 1), (31, 3)]);
        assert!(order);
        assert_eq!(stack.len(), 0);
    }

    #[test]
    fn a_frame_kept_with_a_region_must_be_innermost() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let mut p = Spec::root(&mut host);
        let stack = crate::scratch_list_h::ScratchStack::<u64>::new();
        stack.with_records(|outer| {
            stack.with_records(|inner| {
                inner.push(DraftVal::from_copy(1)).unwrap();
                let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let _ = outer.speculate_with::<_, (), (), (), ()>(
                        p.rb(),
                        (),
                        |_, _, (), _| unreachable!(),
                        committed,
                    );
                }));
                assert!(caught.is_err());
            });
        });
        assert_eq!(p.saves.get(), 0);
    }

    #[test]
    fn root_calls_the_host_hook_once_per_root() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        {
            let mut p = Spec::root(&mut host);
            let _ = p.rb().speculate::<(), (), ()>(
                |q, _| {
                    leaf(&q, 1);
                    Ok(Speculated::Rewound(()))
                },
                |_, _| Ok(()),
            );
            assert_eq!(p.roots.get(), 1);
        }
        let p = Spec::root(&mut host);
        assert_eq!((p.roots.get(), p.saves.get()), (2, 1));
    }

    #[test]
    fn allocated_since_names_what_a_rewind_gives_back() {
        let mut arena = Arena::new();
        let mut other = Arena::new();
        let before_any = arena.mark();
        let first = arena.allocate(8, 8).unwrap();
        let other_first = other.allocate(8, 8).unwrap();
        let foreign = other.mark();
        let core = StageCore::new(&mut arena);
        assert!(core.allocated_since(&before_any, first));
        let mark = core.mark();
        assert!(!core.allocated_since(&mark, first));
        // In the mark's block, after its cursor.
        // SAFETY: test setup: the core's arena, with no reference to it live.
        let same_block = unsafe { (*core.arena.as_ptr()).allocate(8, 8).unwrap() };
        assert!(core.allocated_since(&mark, same_block));
        // Spill into newer blocks (the first block is 16 KiB).
        let mut newest = same_block;
        for _ in 0..3 {
            // SAFETY: the test holds the sole claim to this arena and no
            // reference to the arena record is live during the allocation.
            newest = unsafe { (*core.arena.as_ptr()).allocate(20_000, 16).unwrap() };
        }
        assert!(!core.allocated_since(&mark, first));
        assert!(core.allocated_since(&mark, same_block));
        assert!(core.allocated_since(&mark, newest));
        let inner = core.mark();
        assert!(!core.allocated_since(&inner, newest));
        // Addresses that are not the arena's, and marks that are not its own,
        // are answered without a read outside its blocks.
        assert!(!core.allocated_since(&mark, std::ptr::null::<u8>()));
        assert!(!core.allocated_since(&mark, other_first));
        assert!(!core.allocated_since(&mark, &mark));
        let _ = core.allocated_since(&foreign, first);
        let _ = core.allocated_since(&foreign, other_first);
        // A mark a rewind has passed.
        // SAFETY: test setup: nothing allocated after `mark` is used again.
        unsafe { core.rewind(&mark) };
        assert!(!core.allocated_since(&mark, first));
        let _ = core.allocated_since(&inner, first);
        let _ = core.allocated_since(&inner, newest);
        drop(core);
        let _ = arena.allocate(8, 8).unwrap();
    }

    /// A host that keeps a root-brand value outside its checkpoint (the
    /// parser's pending attributes have this shape; review K3, the
    /// reviewer's PendingHost): restore drops the value when its rewind
    /// frees it, rooted when the next root borrow begins.
    struct PendingHost<'a> {
        core: StageCore<'a>,
        pending: Cell<*const Leaf>,
    }
    impl<'a> PendingHost<'a> {
        fn new(arena: &'a mut Arena) -> Self {
            Self {
                core: StageCore::new(arena),
                pending: Cell::new(std::ptr::null()),
            }
        }
        fn pending<'s>(p: &Spec<'_, 's, Self>) -> Option<RefNode<'s, Leaf>> {
            // SAFETY: every store is set_pending at the brand of a live
            // handle of this host; restore drops a value its rewind frees
            // (checked before the rewind) and rooted whatever the last root
            // borrow stored, so the value is valid at every brand a live
            // handle can have now.
            unsafe { RefNode::from_nullable(p.host().pending.get()) }
        }
        fn set_pending<'s>(p: &Spec<'_, 's, Self>, value: Option<RefNode<'s, Leaf>>) {
            p.host()
                .pending
                .set(value.map_or(std::ptr::null(), |v| v.as_ptr().cast_const()));
        }
    }
    // SAFETY: as Host; pending is private, written only by set_pending (at a
    // handle's brand) and by restore and rooted (to null), and read only by
    // pending (with a handle): the trait's bullet on root-brand values.
    unsafe impl StageHost for PendingHost<'_> {
        type Checkpoint = Mark;
        type RestoreError = ();
        fn stage(&self) -> &StageCore<'_> {
            &self.core
        }
        fn save(&self, _: SaveToken) -> Mark {
            self.core.mark()
        }
        unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
            let pending = self.pending.get();
            if !pending.is_null() && self.core.allocated_since(mark, pending) {
                self.pending.set(std::ptr::null());
            }
            // SAFETY: restore's contract: the mark of the save being undone.
            unsafe { self.core.rewind(mark) };
            Ok(())
        }
        fn restore_failed(_: ()) -> ! {
            unreachable!()
        }
        fn rooted(&mut self) {
            self.pending.set(std::ptr::null());
        }
    }

    /// The review's r94 against the honest host: a value of one root's
    /// brand (a boxed record) is freed after that root borrow; the next
    /// root reads nothing, because rooted dropped it.
    #[test]
    fn a_root_value_outside_the_checkpoint_does_not_outlive_its_root() {
        let mut arena = Arena::new();
        let mut host = PendingHost::new(&mut arena);
        let boxed = Box::new(Leaf { value: 5, other: 6 });
        {
            let p = Spec::root(&mut host);
            PendingHost::set_pending(&p, Some(RefNode::from_ref(&*boxed)));
            assert_eq!(PendingHost::pending(&p).map(|l| l.value), Some(5));
        }
        drop(boxed);
        let p = Spec::root(&mut host);
        assert!(PendingHost::pending(&p).is_none());
    }

    /// The review's r96: a second host rooted inside a region of the first,
    /// whose root brand unifies with the region's (the closure's bound
    /// propagates to the first host's lifetime, so the second host stays
    /// borrowed that long). Its node goes into the first host's cell at the
    /// region's brand; the region is rewound (restore keeps the value: not
    /// its arena), and the value is read at the root and in a later region.
    #[test]
    fn a_root_inside_a_region_unifies_with_its_brand() {
        fn store<'b>(a: &Spec<'_, 'b, PendingHost<'_>>, b: &Spec<'_, 'b, Host<'_>>, v: u64) {
            fill_block(b);
            PendingHost::set_pending(a, Some(leaf(b, v)));
        }
        let mut arena = Arena::new();
        let mut host = PendingHost::new(&mut arena);
        let mut arena_b = Arena::new();
        let mut host_b = Host::new(&mut arena_b);
        let hb = &mut host_b;
        let mut p = Spec::root(&mut host);
        let _ = p.rb().speculate::<(), (), ()>(
            |q, _| {
                for _ in 0..2100 {
                    let _ = q.arena().alloc_zeroed::<Leaf>().unwrap();
                }
                let pb = Spec::root(&mut *hb);
                store(&q, &pb, 5);
                Ok(Speculated::Rewound(()))
            },
            |_, _| Ok(()),
        );
        assert_eq!(PendingHost::pending(&p).map(|l| l.value), Some(5));
        let _ = p.rb().speculate::<(), (), ()>(
            |q, _| {
                assert_eq!(PendingHost::pending(&q).map(|l| l.value), Some(5));
                Ok(Speculated::Rewound(()))
            },
            |_, _| Ok(()),
        );
        assert_eq!(PendingHost::pending(&p).map(|l| l.value), Some(5));
    }

    #[test]
    fn reserved_array_is_requested_first_and_filled_later() {
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let mut array = p.arena().reserve_array::<Leaf>(3).unwrap();
        // A request made between the reserve and the fill lies after it.
        let later = leaf(&p, 9);
        array.set(2, DraftVal::new(Leaf { value: 3, other: 4 }));
        *array.at(0) = DraftVal::new(Leaf { value: 1, other: 2 });
        assert_eq!(array.len(), 3);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                array.at(3);
            }))
            .is_err()
        );
        let published = array.publish();
        let values: Vec<(u64, u64)> = published
            .as_slice()
            .iter()
            .map(|l| (l.value, l.other))
            .collect();
        assert_eq!(values, [(1, 2), (0, 0), (3, 4)]);
        let end = published.as_ptr() as usize + 3 * size_of::<Leaf>();
        assert!(end <= later.as_ptr() as usize);
        assert_eq!(later.get().value, 9);
        // None still requests one element, and the pointer is the request's.
        let empty = p.arena().reserve_array::<Leaf>(0).unwrap();
        assert!(empty.is_empty());
        let empty = empty.publish();
        let after = leaf(&p, 10);
        assert_eq!(empty.len(), 0);
        assert!(empty.as_ptr() as usize + size_of::<Leaf>() <= after.as_ptr() as usize);
    }

    #[test]
    fn identifier_links_are_copied_in_one_request() {
        static FIRST: Leaf = Leaf { value: 1, other: 0 };
        static SECOND: Leaf = Leaf { value: 2, other: 0 };
        let mut arena = Arena::new();
        let mut host = Host::new(&mut arena);
        let p = Spec::root(&mut host);
        let source = [Some(&FIRST), None, Some(&SECOND)];
        let links = p.arena().copy_ident_slice(&source).unwrap();
        let read: Vec<Option<u64>> = links
            .as_slice()
            .iter()
            .map(|link| link.get().map(|l| l.value))
            .collect();
        assert_eq!(read, [Some(1), None, Some(2)]);
        assert!(std::ptr::eq(links.as_slice()[0].ptr(), &FIRST));
        let empty = p.arena().copy_ident_slice::<Leaf>(&[]).unwrap();
        let after = leaf(&p, 3);
        assert_eq!(empty.len(), 0);
        assert!(!empty.as_ptr().is_null());
        assert!(empty.as_ptr() as usize + size_of::<*const Leaf>() <= after.as_ptr() as usize);
    }
}
