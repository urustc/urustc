//! Validation only. Member setup isolates the frozen header's inline behavior;
//! it is not an implementation or certification of the pending cpp constructor.
#![allow(dead_code, non_snake_case, non_upper_case_globals, unused_imports)]
use urc_driver::compat;

use macro_expander_h::macro_expander_cpp;
use urc_driver::compat::byte_string::ByteString;
use urc_driver::{
    arena_h, identifier_table_h, macro_definition_h, pp_token_h, preprocess_error_h,
    preprocessor_names_h, source_buffer_h, source_files_h, telemetry_h, token_spelling_h,
};
use urc_driver::{
    gnu_builtins_h, pp_lexer_h, pp_token_cursor_h, source_language_h, target_model_h,
    text_literal_h, token_kind_h,
};
#[path = "../../frontend-cpp/src/preprocess/macro/hide_sets/storage.rs"]
mod hide_sets_cpp;
#[path = "../../frontend-cpp/src/preprocess/macro/hide_sets.rs"]
mod hide_sets_h;
#[path = "../../frontend-cpp/src/preprocess/macro"]
mod macro_expander_h {
    include!("../../frontend-cpp/src/preprocess/macro/macro_expander.rs");

    #[path = "macro_expander/expansion.rs"]
    pub mod macro_expander_cpp;

    pub(crate) mod observer {
        use crate::*;

        fn state(s: &MacroExpander<'_, '_>) -> u64 {
            let shared = s.state_;
            let mut h = 0;
            for value in [
                s.pending_spacing_ as u64,
                shared.counter.get(),
                shared.serial.get() as u64,
                s.building_serial_ as u64,
                s.building_chain_ as u64,
                s.read_serial_ as u64,
                s.read_chain_ as u64,
                s.read_root_ as u64,
                s.read_disabled_ as u64,
                s.building_head_.origin() as u64,
                s.current_.origin() as u64,
            ] {
                h = mix(h, value);
            }
            macro_rules! shapes { ($($field:ident),*) => { $(h = shape(h, s.$field.len(), s.$field.capacity());)* }; }
            shapes!(
                contexts_,
                context_tokens_,
                argument_tokens_,
                argument_links_,
                link_stack_,
                argument_bounds_,
                invocations_,
                expanded_tokens_,
                expanded_bounds_,
                scratch_
            );
            h = mix(h, s.hide_sets_.size() as u64);
            #[cfg(not(feature = "telemetry-off"))]
            {
                let c = &shared.counters.get();
                for value in [
                    c.invocations,
                    c.produced_tokens,
                    c.argument_tokens,
                    c.argument_expansions,
                    c.nested_collections,
                    c.pastes,
                    c.stringizes,
                    c.raw_operands_hidden,
                    c.peak_contexts,
                    c.peak_context_tokens,
                    c.peak_invocations,
                ] {
                    h = mix(h, value);
                }
            }
            h
        }

        fn report_layout() {
            macro_rules! layout {
                ($ty:ty, $($field:ident),*) => {{
                    print!("L {} {} {}", stringify!($ty), size_of::<$ty>(), align_of::<$ty>());
                    $(print!(" {}", offset_of!($ty, $field));)*
                    println!();
                }};
            }
            layout!(ExpansionContext, chain, root, previous_open);
            layout!(BarrierContext, outer, disabled_top, disabled_root);
            assert_eq!(size_of::<ContextState>(), size_of::<ExpansionContext>());
            layout!(
                Context, begin, cursor, end, serial, r#macro, disabled, inherited, state
            );
            layout!(
                Arguments,
                count,
                bounds,
                expanded,
                token_mark,
                expanded_mark,
                disabled,
                outer,
                disabled_top,
                disabled_root
            );
            layout!(Nesting, parent, chain);
            layout!(
                Invocation,
                r#macro,
                head,
                nesting,
                list_disabled,
                inherited,
                arguments,
                argument,
                pending_spacing
            );
            layout!(
                MacroExpansionCounters,
                invocations,
                produced_tokens,
                argument_tokens,
                argument_expansions,
                nested_collections,
                pastes,
                stringizes,
                raw_operands_hidden,
                peak_contexts,
                peak_context_tokens,
                peak_invocations
            );
            let defaults = MacroExpansionCounters::default();
            print!("D");
            #[cfg(not(feature = "telemetry-off"))]
            for value in [
                defaults.invocations,
                defaults.produced_tokens,
                defaults.argument_tokens,
                defaults.argument_expansions,
                defaults.nested_collections,
                defaults.pastes,
                defaults.stringizes,
                defaults.raw_operands_hidden,
                defaults.peak_contexts,
                defaults.peak_context_tokens,
                defaults.peak_invocations,
            ] {
                print!(" {value}");
            }
            #[cfg(feature = "telemetry-off")]
            let _ = defaults;
            println!();
        }
        pub(crate) fn run() {
            report_layout();
            let mut storage = arena_h::MonotonicArenaStorage::new();
            let arena = storage.monotonic();
            let identifiers = identifier_table_h::IdentifierTable::new(arena).unwrap();
            let unused = arena
                .alloc_node(identifier_table_h::Identifier::from_static(c"", 0, 0, 0, 0))
                .unwrap();
            let names = preprocessor_names_h::PreprocessorNames {
                defined: unused,
                va_args: unused,
                pragma_operator: unused,
                has_cpp_attribute: unused,
                has_attribute: unused,
                file: unused,
                line: unused,
                counter: unused,
            };
            let environment = Environment {
                base: ExpansionEnvironmentBase,
            };
            let _inputs = [
                Input {
                    identity: 1,
                    base: ExpansionInputBase,
                },
                Input {
                    identity: 2,
                    base: ExpansionInputBase,
                },
            ];
            let mut building_head = token();
            building_head.set_origin(41);
            let mut current = token();
            current.set_origin(43);
            let mut counters = MacroExpansionCounters::default();
            #[cfg(not(feature = "telemetry-off"))]
            {
                counters.invocations = 2;
                counters.produced_tokens = 3;
                counters.argument_tokens = 4;
                counters.argument_expansions = 5;
                counters.nested_collections = 6;
                counters.pastes = 7;
                counters.stringizes = 8;
                counters.raw_operands_hidden = 9;
                counters.peak_contexts = 10;
                counters.peak_context_tokens = 11;
                counters.peak_invocations = 12;
            }
            #[cfg(feature = "telemetry-off")]
            {
                counters.invocations.assign(2);
                counters.produced_tokens.assign(3);
                counters.argument_tokens.assign(4);
                counters.argument_expansions.assign(5);
                counters.nested_collections.assign(6);
                counters.pastes.assign(7);
                counters.stringizes.assign(8);
                counters.raw_operands_hidden.assign(9);
                counters.peak_contexts.assign(10);
                counters.peak_context_tokens.assign(11);
                counters.peak_invocations.assign(12);
            }
            let shared = MacroExpansionState {
                counters: MacroExpansionCounterCells::new(counters),
                counter: std::cell::Cell::new(u64::MAX),
                binding_revision: std::cell::Cell::new(0),
                serial: std::cell::Cell::new(u32::MAX),
            };
            let macro_name = arena
                .alloc_node(identifier_table_h::Identifier::from_static(c"", 0, 0, 0, 0))
                .unwrap();
            let definition = urc_driver::macro_definition_cpp::MakeBuiltinMacro(
                arena,
                macro_name,
                BuiltinMacro::None,
            )
            .unwrap();
            let mut s = MacroExpander {
                arena_: arena,
                identifiers_: &identifiers,
                names_: &names,
                environment_: &environment,
                controlling_expression_: false,
                embed_operand_: false,
                binary_exponents_: false,
                digit_separators_: false,
                hosted_recursion_: false,
                conditional_escapes_: false,
                assembler_: false,
                unicode_literal_prefixes_: true,
                c_edition_: urc_driver::source_language_h::CEdition::C17,
                digraphs_: true,
                cxx_edition_: 11,
                pending_spacing_: 1,
                building_head_: building_head,
                building_serial_: 17,
                building_chain_: 19,
                building_can_share_: false,
                building_has_shared_: false,
                read_serial_: 23,
                read_chain_: 29,
                read_root_: 31,
                read_disabled_: 37,
                current_: current,
                state_: &shared,
                scratch_: ByteString::from_bytes(&[b'x'; 40]).unwrap(),
                shared_tokens_: Vec::new(),
                shared_reads_: Vec::new(),
                materialized_tokens_: Vec::new(),
                expanded_bounds_: buffer(29, 0),
                expanded_tokens_: buffer(23, token()),
                invocations_: buffer(19, invocation(definition.as_ref())),
                argument_bounds_: buffer(17, 0),
                link_stack_: buffer(13, 0),
                argument_links_: buffer(11, 0),
                argument_tokens_: buffer(7, token()),
                context_tokens_: buffer(5, token()),
                contexts_: buffer(3, context()),
                hide_sets_: hide_sets_h::HideSets::new().unwrap(),
            };
            let mut expansion = context();
            expansion.r#macro = Some(definition.as_ref());
            expansion.state = ContextState::from_expansion(ExpansionContext {
                chain: 47,
                root: 53,
                previous_open: 59,
            });
            s.contexts_[0] = expansion;
            let mut barrier = context();
            barrier.state = ContextState::from_barrier(BarrierContext {
                outer: 61,
                disabled_top: 67,
                disabled_root: 71,
            });
            let initial = state(&s);
            let original_counters = ptr::from_ref(&s.state_.counters);
            println!("I {initial} {}", MacroExpander::kTopProbe);
            let mut data = String::new();
            io::stdin().read_to_string(&mut data).unwrap();
            for row in data.lines() {
                let mut words = row.split_whitespace();
                let op = words.next().unwrap();
                let mut number = || words.next().unwrap().parse::<u32>().unwrap();
                let (a, b, c) = (number(), number(), number());
                WATCH.store(true, Ordering::SeqCst);
                let mut same = false;
                let answer = match op {
                    "P" => {
                        let mut head = token();
                        head.set_flags(a as u8);
                        head.set_origin(b);
                        MacroExpander::passes_disabled(&head, c) as u64
                    }
                    "O" => {
                        definition.name().macro_open_serial.set(a);
                        s.in_open_chain(definition.name(), b) as u64
                    }
                    "H" => {
                        s.set_hosted_recursion(a != 0);
                        s.hosted_recursion_ as u64
                    }
                    "S" => {
                        s.set_controlling_expression(b != 0);
                        s.set_binary_exponents(c != 0);
                        same = true;
                        s.controlling_expression_ as u64 + 2 * s.binary_exponents_ as u64
                    }
                    "T" | "U" => {
                        if op == "U" {
                            (if a != 0 {
                                &mut s.context_tokens_
                            } else {
                                &mut s.argument_tokens_
                            })
                            .resize((b % 4) as usize, token());
                        }
                        let selected = s.tokens_of(if a != 0 { &expansion } else { &barrier });
                        same = ptr::eq(
                            selected,
                            if a != 0 {
                                &s.context_tokens_
                            } else {
                                &s.argument_tokens_
                            },
                        );
                        selected.len() as u64
                    }
                    _ => panic!("unknown operation"),
                };
                let fingerprint = state(&s);
                let counter_alias = ptr::eq(original_counters, &s.state_.counters);
                WATCH.store(false, Ordering::SeqCst);
                println!(
                    "{op} {answer} {} {fingerprint} {} {}",
                    same as u8,
                    counter_alias as u8,
                    ALLOCATIONS.load(Ordering::SeqCst)
                );
            }
            let mut index = 1;
            macro_rules! label {
                ($field:expr) => {{
                    LABELS[index].store($field.as_ptr().addr(), Ordering::SeqCst);
                    index += 1;
                }};
            }
            label!(s.scratch_.as_bytes());
            label!(s.expanded_bounds_);
            label!(s.expanded_tokens_);
            label!(s.invocations_);
            label!(s.argument_bounds_);
            label!(s.link_stack_);
            label!(s.argument_links_);
            label!(s.argument_tokens_);
            label!(s.context_tokens_);
            label!(s.contexts_);
            label!(s.hide_sets_.index_nodes_.borrow());
            label!(s.hide_sets_.slots_);
            label!(s.hide_sets_.nodes_);
            assert_eq!(index, 14);
            WATCH.store(true, Ordering::SeqCst);
            drop(s);
            WATCH.store(false, Ordering::SeqCst);
            println!(
                "X {} {}",
                TRACE.load(Ordering::SeqCst),
                ALLOCATIONS.load(Ordering::SeqCst)
            );
        }
    }
}
use macro_definition_h::{BuiltinMacro, MacroDefinition};
use macro_expander_h::*;
use pp_token_h::*;
use std::alloc::Layout;
use std::io::{self, Read};
use std::mem::{align_of, offset_of, size_of};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
static WATCH: AtomicBool = AtomicBool::new(false);
static TRACE: AtomicU64 = AtomicU64::new(0);
static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static LABELS: [AtomicUsize; 32] = [const { AtomicUsize::new(0) }; 32];
struct ProbePolicy;
impl AllocationPolicy for ProbePolicy {
    fn allocate(_layout: Layout) -> bool {
        if WATCH.load(Ordering::SeqCst) {
            ALLOCATIONS.fetch_add(1, Ordering::SeqCst);
        }
        true
    }
    fn deallocate(pointer: *mut u8, _layout: Layout) {
        if WATCH.load(Ordering::SeqCst) {
            for (i, label) in LABELS.iter().enumerate() {
                if label.load(Ordering::SeqCst) == pointer.addr() {
                    TRACE.store(
                        mix(TRACE.load(Ordering::SeqCst), i as u64),
                        Ordering::SeqCst,
                    );
                }
            }
        }
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy> = ProbeAllocator::new();
fn mix(mut hash: u64, mut value: u64) -> u64 {
    for _ in 0..8 {
        hash = (hash ^ (value & 255)).wrapping_mul(1099511628211);
        value >>= 8;
    }
    hash
}
struct Input {
    identity: u8,
    base: ExpansionInputBase,
}
impl<'a> ExpansionInput<'a> for Input {
    fn next(&mut self) -> Result<&StablePPToken<'a>, ExpansionFailure> {
        panic!("set_input must not demand input")
    }
    fn next_header_operand(&mut self) -> Result<&StablePPToken<'a>, ExpansionFailure> {
        panic!("set_input must not demand a header operand")
    }
    fn peek(&mut self) -> Result<&StablePPToken<'a>, ExpansionFailure> {
        panic!("set_input must not peek input")
    }
}
struct Environment {
    base: ExpansionEnvironmentBase,
}
// The separately bound observer exception uses the same conversion as the
// production allocator-failure bridge.
impl From<compat::BadAlloc> for ExpansionFailure {
    fn from(value: compat::BadAlloc) -> Self {
        Self::Allocation(value)
    }
}

impl<'a> ExpansionEnvironment<'a> for Environment {
    fn base_file_literal(&self) -> Result<&'a [u8], ExpansionFailure> {
        unreachable!("this observer does not install the base-file builtin")
    }

    fn has_embed(
        &self,
        _: macro_expander_cpp::StableEmbedTokens<'_, 'a>,
        _: u32,
    ) -> Result<u32, ExpansionFailure> {
        unreachable!("this observer does not install the embed builtin")
    }

    fn check_variadic_omission(
        &self,
        _: &StablePPToken<'a>,
        _: u32,
    ) -> Result<(), ExpansionFailure> {
        panic!("unexpected environment demand")
    }
    fn continue_macro_arguments(&self) -> Result<bool, ExpansionFailure> {
        panic!("unexpected environment demand")
    }
    fn presumed_line(&self, _: u32) -> Result<u64, ExpansionFailure> {
        panic!("unexpected environment demand")
    }
    fn presumed_file_literal(&self, _: u32) -> Result<&'a [u8], ExpansionFailure> {
        panic!("unexpected environment demand")
    }
    fn can_include(&self, _: &ByteString, _: bool, _: bool) -> Result<bool, ExpansionFailure> {
        panic!("unexpected environment demand")
    }
    fn has_feature(&self, _: &[u8], _: u32, _: bool) -> Result<bool, ExpansionFailure> {
        panic!("unexpected environment demand")
    }
}
fn token<'a>() -> StablePPToken<'a> {
    StablePPToken::new(
        PPTokenHead {
            kind: PPTokenKind::WhitespaceSequence,
            flags: 0,
            punctuator: 0,
            spelling_flags: 0,
            begin: 0,
            end: 0,
        },
        b"",
        None,
        0,
        0,
    )
}
fn context<'a>() -> Context<'a> {
    Context {
        has_shared: false,
        begin: 0,
        cursor: 0,
        end: 0,
        serial: 0,
        r#macro: None,
        disabled: 0,
        inherited: 0,
        state: ContextState::from_barrier(BarrierContext {
            outer: 0,
            disabled_top: 0,
            disabled_root: 0,
        }),
    }
}
fn invocation<'a>(definition: &'a MacroDefinition) -> Invocation<'a> {
    Invocation {
        r#macro: definition,
        head: token(),
        nesting: Nesting {
            parent: 0,
            chain: 0,
        },
        list_disabled: 0,
        inherited: 0,
        arguments: Arguments {
            count: 0,
            bounds: 0,
            expanded: 0,
            token_mark: 0,
            expanded_mark: 0,
            disabled: 0,
            outer: 0,
            disabled_top: 0,
            disabled_root: 0,
        },
        argument: 0,
        replacement: 0,
        pending_spacing: 0,
    }
}
fn buffer<T: Clone>(capacity: usize, value: T) -> Vec<T> {
    let mut result = Vec::new();
    result.try_reserve_exact(capacity).unwrap();
    result.push(value);
    result
}
fn shape(h: u64, size: usize, capacity: usize) -> u64 {
    mix(mix(h, size as u64), capacity as u64)
}

fn main() {
    macro_expander_h::observer::run();
}
