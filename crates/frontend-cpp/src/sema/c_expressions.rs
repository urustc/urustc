//! Translation of dev/src/sema/c_expressions.cpp.
#![forbid(unsafe_code)]

use super::analyzer_expressions_cpp::c_selection::{Association, Selection, SelectionType};
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_expressions_h::SelectionKind;
use super::conversions_h::IsIntegralOrUnscopedEnum;
use super::expression_facts_h::ExprFacts;
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::integral_arithmetic_h::IsIntegralType;
use super::pointer_map_h::PointerMap;
use super::semantic_types_h::{RefQualifier, Type, TypeKind};
use super::small_list_h::SmallList;
use crate::compat::node::Must as _;
use crate::compat::owned::Owned;
use crate::compat::{BadAlloc, CppDefault, cpp_try, vector};
use std::mem::MaybeUninit;
use std::ptr;

#[derive(Clone, Copy)]
struct CompatibilityFacts {
    family: u64,
    flexible: bool,
    listed: bool,
}

#[derive(Clone, Copy)]
struct Entry<'call, 'id> {
    ty: SelectionType<'call, 'id>,
    previous: u32,
    previous_flexible: u32,
}

#[derive(Clone, Copy)]
struct Family {
    last: u32,
    last_flexible: u32,
}

impl CppDefault for SelectionType<'_, '_> {
    // As for the original pointer type, vacant SmallList slots are unwritten.
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for CompatibilityFacts {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for Family {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::new(Self {
            last: PointerMap::kMissing,
            last_flexible: PointerMap::kMissing,
        })
    }
}

// std::hash for a pointer and uint64_t passes their numeric value to FlatMap.
#[derive(Default)]
struct IdentityHash;

impl FlatMapHash<*const Type> for IdentityHash {
    fn hash(&self, key: &*const Type) -> u64 {
        key.addr() as u64
    }
}

impl FlatMapHash<u64> for IdentityHash {
    fn hash(&self, key: &u64) -> u64 {
        *key
    }
}

struct GenericAssociationIndex<'call, 'id> {
    // Rust drops fields in declaration order. Keep the C++ release order.
    c23_: bool,
    entries_: Vec<Entry<'call, 'id>>,
    families_: FlatMap<u64, Family, IdentityHash>,
    types_: FlatMap<*const Type, CompatibilityFacts, IdentityHash>,
}

impl<'call, 'id> GenericAssociationIndex<'call, 'id> {
    fn new(c23: bool) -> Self {
        Self {
            types_: FlatMap::new(),
            families_: FlatMap::new(),
            entries_: Vec::new(),
            c23_: c23,
        }
    }

    // The slot is borrowed only after the recursive computation returns.
    // On a hit the single lookup supplies the value directly. On a miss
    // insertion and slot reacquisition keep the original probe sequence.
    fn with_facts<R>(
        types: &mut FlatMap<*const Type, CompatibilityFacts, IdentityHash>,
        ty: SelectionType<'call, 'id>,
        c23: bool,
        use_facts: impl FnOnce(&mut CompatibilityFacts) -> R,
    ) -> Result<R, BadAlloc> {
        let ty = ty.canonical();
        let identity = ptr::from_ref(ty.record());
        if let Some(saved) = types.find_mut(&identity) {
            return Ok(use_facts(saved));
        }
        let computed = Self::compute_facts(types, ty, c23)?;
        types.insert(&identity, &computed)?;
        Ok(use_facts(types.find_mut(&identity).must()))
    }

    fn compute_facts(
        types: &mut FlatMap<*const Type, CompatibilityFacts, IdentityHash>,
        ty: SelectionType<'call, 'id>,
        c23: bool,
    ) -> Result<CompatibilityFacts, BadAlloc> {
        let record = ty.record();
        let enumeration = record.kind == TypeKind::Enum;
        if enumeration || (record.kind == TypeKind::Fundamental && IsIntegralType(record)) {
            return Ok(CompatibilityFacts {
                family: 0x80 | u64::from(record.cv),
                flexible: enumeration,
                listed: false,
            });
        }
        if c23 && record.kind == TypeKind::Class {
            let class = record.unqualified_type().class_entity().must();
            if !class.anonymous.get() {
                return Ok(CompatibilityFacts {
                    family: (class.base.name.get().addr() as u64)
                        .wrapping_mul(0x517cc1b727220a95)
                        .wrapping_add(u64::from(record.cv)),
                    flexible: true,
                    listed: false,
                });
            }
        }
        if !matches!(
            record.kind,
            TypeKind::Array | TypeKind::Pointer | TypeKind::Function
        ) {
            return Ok(CompatibilityFacts {
                family: u64::from(record.hash()),
                flexible: false,
                listed: false,
            });
        }
        let element = Self::with_facts(types, ty.element(), c23, |facts| *facts)?;
        let family = element
            .family
            .wrapping_mul(0x517cc1b727220a95)
            .wrapping_add(u64::from(record.kind.0) << 8)
            .wrapping_add(u64::from(record.cv));
        let mut result = CompatibilityFacts {
            family,
            flexible: element.flexible,
            listed: false,
        };
        if record.kind == TypeKind::Array {
            result.flexible =
                result.flexible || !record.has_array_bound() || record.runtime_array();
        }
        if record.kind == TypeKind::Function {
            result.flexible = result.flexible
                || record.c_unprototyped()
                || !record.owner.is_null()
                || record.function_cv != 0
                || record.r#ref != RefQualifier::None;
            let mut i = 0;
            while i < record.param_count() && !result.flexible {
                result.flexible =
                    Self::with_facts(types, ty.unqualified_parameter(i as usize), c23, |facts| {
                        facts.flexible
                    })?;
                i += 1;
            }
        }
        Ok(result)
    }

    fn insert(
        &mut self,
        ty: SelectionType<'call, 'id>,
        selection: &Selection<'call, '_, 'id>,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = ty.canonical();
        let entries = &mut self.entries_;
        let families = &mut self.families_;
        Self::with_facts(&mut self.types_, ty, self.c23_, |profile| {
            if profile.listed {
                return Ok(false);
            }
            let family = if let Some(family) = families.find_mut(&profile.family) {
                family
            } else {
                families.insert(
                    &profile.family,
                    &Family {
                        last: PointerMap::kMissing,
                        last_flexible: PointerMap::kMissing,
                    },
                )?;
                families.find_mut(&profile.family).must()
            };
            let mut next = if profile.flexible {
                family.last
            } else {
                family.last_flexible
            };
            while next != PointerMap::kMissing {
                let earlier = &entries[next as usize];
                if selection.compatible(earlier.ty, ty)? {
                    return Ok(false);
                }
                next = if profile.flexible {
                    earlier.previous
                } else {
                    earlier.previous_flexible
                };
            }
            let index = entries.len() as u32;
            vector::push(
                entries,
                Entry {
                    ty,
                    previous: family.last,
                    previous_flexible: family.last_flexible,
                },
            )?;
            profile.listed = true;
            family.last = index;
            if profile.flexible {
                family.last_flexible = index;
            }
            Ok(true)
        })?
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn selection_expression<'call, 'id>(
        &self,
        demand: Selection<'call, 'a, 'id>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let selection = demand.syntax();
        if selection.selection == SelectionKind::Choose {
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_add(1));
            let control = cpp_try!(demand.type_control());
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_sub(1));
            let Some(control) = control else {
                return Ok(None);
            };
            let ty = control.written_type();
            let condition = if ty.is_some_and(IsIntegralOrUnscopedEnum) {
                cpp_try!(demand.condition())
            } else {
                None
            };
            let Some(choose_then) = condition else {
                return Err(Self::error(
                    self,
                    selection.control.get().must().location,
                    Message::new(c"__builtin_choose_expr requires an integer constant condition"),
                ));
            };
            self.unevaluated_.set(
                self.unevaluated_
                    .get()
                    .wrapping_add(u32::from(!choose_then)),
            );
            let then_facts = cpp_try!(demand.type_arm(true));
            self.unevaluated_.set(
                self.unevaluated_
                    .get()
                    .wrapping_sub(u32::from(!choose_then)),
            );
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_add(u32::from(choose_then)));
            let else_facts = cpp_try!(demand.type_arm(false));
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_sub(u32::from(choose_then)));
            let (Some(then_facts), Some(else_facts)) = (then_facts, else_facts) else {
                return Ok(None);
            };
            return Ok(Some(demand.publish_arm(if choose_then {
                then_facts
            } else {
                else_facts
            })));
        }

        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_add(1));
        let Some(control) = cpp_try!(demand.type_control()) else {
            return Ok(None);
        };
        if control.written_type().is_none() {
            return Err(Self::error(
                self,
                selection.control.get().must().location,
                Message::new(c"generic controlling expression has no type"),
            ));
        }
        let ty = cpp_try!(demand.decay_control(control));
        let mut selected: Option<Association<'call, 'id>> = None;
        let mut fallback: Option<Association<'call, 'id>> = None;
        const SHORT_LIST: usize = 8;
        let mut associations = SmallList::<SelectionType<'call, 'id>, SHORT_LIST>::new();
        let mut index = if demand.association_count() as usize > SHORT_LIST {
            Some(cpp_try!(Owned::try_new_with(|| {
                Ok::<_, BadAlloc>(GenericAssociationIndex::new(self.c23_.get()))
            })))
        } else {
            None
        };
        for association in demand.associations() {
            if !association.has_written_type() {
                if fallback.is_some() {
                    return Err(Self::error(
                        self,
                        selection.base_.location,
                        Message::new(c"more than one default generic association"),
                    ));
                }
                fallback = Some(association).filter(|row| row.has_expression());
            } else {
                let candidate = cpp_try!(demand.type_association(association));
                if !cpp_try!(demand.complete_object(candidate)) {
                    return Err(Self::error(
                        self,
                        association.written_location(),
                        Message::new(c"generic association requires a complete object type"),
                    ));
                }
                if let Some(index) = &mut index {
                    if !cpp_try!(index.get_mut().insert(candidate, &demand)) {
                        return Err(Self::error(
                            self,
                            association.written_location(),
                            Message::new(c"compatible types in two generic associations"),
                        ));
                    }
                } else {
                    for &previous in &associations {
                        if cpp_try!(demand.compatible(previous, candidate)) {
                            return Err(Self::error(
                                self,
                                association.written_location(),
                                Message::new(c"compatible types in two generic associations"),
                            ));
                        }
                    }
                    cpp_try!(associations.push(candidate));
                }
                if cpp_try!(demand.compatible(ty, candidate)) {
                    if selected.is_some() {
                        return Err(Self::error(
                            self,
                            selection.control.get().must().location,
                            Message::new(
                                c"generic controlling expression matches more than one association",
                            ),
                        ));
                    }
                    selected = Some(association).filter(|row| row.has_expression());
                }
            }
            match cpp_try!(demand.type_value(association)) {
                None => return Ok(None),
                Some(false) => {
                    return Err(Self::error(
                        self,
                        association.expression_location(),
                        Message::new(c"generic association requires an expression with a type"),
                    ));
                }
                Some(true) => {}
            }
        }
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_sub(1));
        let Some(facts) = demand.publish_association(selected.or(fallback)) else {
            return Err(Self::error(
                self,
                selection.base_.location,
                Message::new(c"no matching generic association and no default"),
            ));
        };
        Ok(Some(facts))
    }
}
