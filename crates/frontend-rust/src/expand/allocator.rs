//! The `#[global_allocator]` attribute macro, as rustc 1.98's
//! `rustc_builtin_macros::global_allocator` expands it: the static stays,
//! and an anonymous constant after it defines the allocator shims the
//! `alloc` crate declares (`__rust_alloc`, `__rust_dealloc`,
//! `__rust_realloc`, `__rust_alloc_zeroed`), each a
//! `#[rustc_std_internal_symbol]` Rust function taking the size and a
//! typed `core::mem::Alignment` (and a `NonNull<u8>`, as declared) and
//! calling the static's `GlobalAlloc` method with
//! `Layout::from_size_alignment_unchecked`, then rustc's allocator
//! module's `__rust_alloc_error_handler` (calling alloc's default
//! `__rdl_alloc_error_handler`) and `__rust_no_alloc_shim_is_unstable_v2`.
//! Each is exported under its identifier ([`crate::lints::linkage::
//! internal_symbol`]). The generated tokens report at the attribute, as
//! the derives' do.
//!
//! [`check_graph`] then checks the whole graph as rustc's crate loader
//! does after name resolution (`CrateLoader::inject_allocator_crate`).

use super::attrs::AttrWork;
use super::derive::{at_attribute, unwrapped_entry};
use super::{ExpandError, InvPos, Pending, Session};
use crate::names::{NONE, NameError};
use crate::syntax::generated::{Grammar, ItemContext};
use crate::syntax::{ItemKind, Kind};

/// An allocator error's unit and offset, `None` for the input, and message.
pub type Misplaced = (Option<(u32, u32)>, &'static str);

const NOT_STATIC: &str = "allocators must be statics";
const NOT_FUNCTION: &str = "alloc_error_handler must be a function";
pub const MULTIPLE: &str = "cannot define multiple global allocators";
pub const REQUIRED: &str = "no global memory allocator found but one is required; link to std or add `#[global_allocator]` to a static item that implements the GlobalAlloc trait";

/// rustc's allocator checks of a whole graph's crates after name
/// resolution: a crate defines at most one global allocator (reported at
/// the second static), and a graph (always a linked program) with a
/// crate that declares `#![needs_allocator]` (alloc) has one, or a crate
/// with `#![default_lib_allocator]` (std) provides the default (reported
/// against the input). The error's unit and offset, `None` for the input.
pub fn check_graph(state: &super::State) -> Result<(), Misplaced> {
    let mut seen: Vec<u32> = Vec::new();
    for &(krate, unit, offset) in &state.allocators {
        if seen.contains(&krate) {
            return Err((Some((unit, offset)), MULTIPLE));
        }
        seen.push(krate);
    }
    let (needs, default) = (
        state.allocator_roots & 1 != 0,
        state.allocator_roots & 2 != 0,
    );
    if needs && seen.is_empty() && !default {
        return Err((None, REQUIRED));
    }
    Ok(())
}

/// rustc's `ALLOCATOR_METHODS`: the method, its marker attribute, the
/// shim's parameters after the layout's and its result.
const METHODS: [(&str, &str, &str, &str); 4] = [
    ("alloc", "rustc_allocator", "", "*mut u8"),
    ("dealloc", "rustc_deallocator", "ptr", "()"),
    ("realloc", "rustc_reallocator", "ptr", "*mut u8"),
    ("alloc_zeroed", "rustc_allocator_zeroed", "", "*mut u8"),
];

/// The anonymous constant defining the shims over static `global`.
fn shims(global: &str) -> String {
    let mut out = String::from("const _: () = {");
    for (method, marker, before, result) in METHODS {
        let mut params = String::new();
        let mut args = format!("&{global}");
        if !before.is_empty() {
            params.push_str("ptr: ::core::ptr::NonNull<u8>, ");
            args.push_str(", ptr.as_ptr()");
        }
        params.push_str("size: usize, align: ::core::mem::Alignment");
        args.push_str(", ::core::alloc::Layout::from_size_alignment_unchecked(size, align)");
        if method == "realloc" {
            params.push_str(", new_size: usize");
            args.push_str(", new_size");
        }
        out.push_str(&format!(
            " #[rustc_std_internal_symbol] #[{marker}] unsafe fn __rust_{method}({params}) -> {result} \
             {{ ::core::alloc::GlobalAlloc::{method}({args}) }}"
        ));
    }
    // The shims rustc's allocator module adds beside them: the default
    // allocation error handler's (alloc's `__rdl_alloc_error_handler`,
    // linked by its symbol) and the stability marker alloc calls.
    out.push_str(
        " unsafe extern \"Rust\" { #[rustc_std_internal_symbol] fn __rdl_alloc_error_handler(size: usize, align: usize) -> !; } \
         #[rustc_std_internal_symbol] unsafe fn __rust_alloc_error_handler(size: usize, align: usize) -> ! \
         { unsafe { __rdl_alloc_error_handler(size, align) } } \
         #[rustc_std_internal_symbol] fn __rust_no_alloc_shim_is_unstable_v2() {}",
    );
    out.push_str(" };");
    out
}

impl Session<'_> {
    /// Applies `#[global_allocator]` (bound builtin `mac`) at `w`: a static
    /// item keeps its text, followed by its shims.
    pub(super) fn apply_global_allocator(
        &mut self,
        w: &AttrWork,
        mac: u32,
    ) -> Result<(), ExpandError> {
        let file = w.ctx.file;
        let source = &self.c.krate.files[file as usize];
        let item = unwrapped_entry(&source.ast, w.outer);
        let global = match source.ast.node(item).kind {
            Kind::Item(id) if matches!(source.ast.item(id).kind, ItemKind::Static { .. }) => source
                .ast
                .item(id)
                .name
                .get()
                .map(|span| source.text[span.range()].to_owned()),
            _ => None,
        };
        let Some(global) = global else {
            return Err(self.name_error(NameError::new(file, w.attr.span.lo, NOT_STATIC)));
        };
        let at = source.ast.node(item).span.lo;
        let krate = self.c.krate.modules[w.ctx.module as usize].krate;
        self.state().allocators.push((krate, file, at));
        let id = self.record_derive(w, mac, NONE);
        self.append_derived(w, item, (&[(shims(&global), id, at_attribute(w))], false));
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

    /// Applies `#[alloc_error_handler]` (bound builtin `mac`) at `w`, as
    /// rustc's `alloc_error_handler` expansion: the function stays,
    /// followed by an anonymous constant defining `__rg_oom`, which the
    /// allocator shim's `__rust_alloc_error_handler` calls (std's
    /// `rust_oom`).
    pub(super) fn apply_alloc_error_handler(
        &mut self,
        w: &AttrWork,
        mac: u32,
    ) -> Result<(), ExpandError> {
        let file = w.ctx.file;
        let source = &self.c.krate.files[file as usize];
        let item = unwrapped_entry(&source.ast, w.outer);
        let handler = match source.ast.node(item).kind {
            Kind::Item(id) if matches!(source.ast.item(id).kind, ItemKind::Function(_)) => source
                .ast
                .item(id)
                .name
                .get()
                .map(|span| source.text[span.range()].to_owned()),
            _ => None,
        };
        let Some(handler) = handler else {
            return Err(self.name_error(NameError::new(file, w.attr.span.lo, NOT_FUNCTION)));
        };
        self.state().alloc_error_handler = true;
        let id = self.record_derive(w, mac, NONE);
        let shim = format!(
            "const _: () = {{ #[rustc_std_internal_symbol] unsafe fn __rg_oom(size: usize, align: usize) -> ! \
             {{ unsafe {{ {handler}(::core::alloc::Layout::from_size_align_unchecked(size, align)) }} }} }};"
        );
        self.append_derived(w, item, (&[(shim, id, at_attribute(w))], false));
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
