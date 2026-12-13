//! Translation of dev/src/sema/constant_destruction.cpp.
#![forbid(unsafe_code)]

use crate::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use crate::ast_expressions_h::Expr;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::compat::{cpp_try, vector};
use crate::constant_interpreter_h::{ConstEvalResult, ConstantInterpreter};
use crate::constant_storage_h::Destruction;
use crate::constant_values_h::{ConstPlace, ConstValueDraft, RootKind, ValueKind};
use crate::entity_records_h::{BaseClass, EntityKind, VariableEntity};
use crate::expression_facts_h::Conversion;
use crate::pointer_map_h::PointerMap;
use crate::semantic_types_h::TypeKind;
use crate::small_list_h::SmallList;
use crate::token_kind_h::TokenKind;

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(super) fn register_destruction(
        &mut self,
        place: &ConstPlace<'a>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if Analyzer::nontrivial_destruction(place.r#type().must()) {
            let storage = cpp_try!(self.class_storage());
            cpp_try!(vector::push(
                &mut storage.destructions,
                Destruction {
                    place: *place,
                    location,
                    owner: PointerMap::kMissing,
                    retained: false,
                },
            ));
        }
        Ok(())
    }

    pub(super) fn queue_temporary(
        &mut self,
        place: &ConstPlace<'a>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let len = {
            let storage = cpp_try!(self.class_storage());
            cpp_try!(vector::push(
                &mut storage.temporaries,
                Destruction {
                    place: *place,
                    location,
                    owner: PointerMap::kMissing,
                    retained: false,
                },
            ));
            storage.temporaries.len() as u32
        };
        let mut object = self.objects_.at(place.object as usize);
        object.temporary = len;
        self.objects_.set_at(place.object as usize, object);
        Ok(())
    }

    pub(super) fn forget_temporary(&mut self, place: &ConstPlace<'a>) {
        // Clearing an entry preserves the indices of every existing
        // full-expression mark. A queued object implies the storage exists.
        let mut object = self.objects_.at(place.object as usize);
        if object.temporary != 0 {
            let storage = self.storage_.get_mut().must();
            storage.temporaries[object.temporary as usize - 1]
                .place
                .root = RootKind::Null;
            object.temporary = 0;
            self.objects_.set_at(place.object as usize, object);
        }
    }

    pub(super) fn extend_local_temporary(
        &mut self,
        place: &ConstPlace<'a>,
        first: usize,
        expr: Node<'a, Expr>,
        conversion: Option<&'a Conversion>,
        owner: Option<&ConstPlace<'a>>,
    ) -> Result<(), AnalyzerFailure> {
        if place.root != RootKind::Object || place.object as usize >= self.objects_.len() {
            return Ok(());
        }
        let object = self.objects_.at(place.object as usize);
        if object.generation != place.generation
            || object.temporary as usize <= first
            || !cpp_try!(Self::binds_temporary(expr, conversion))
        {
            return Ok(());
        }
        if let Some(owner) = owner {
            self.extend_with_owner(place, first, owner)
        } else {
            self.keep_local_temporary(place, first)
        }
    }

    fn initializes_local(&self, target: &ConstPlace<'a>) -> bool {
        let first = if self.frames_.len() == self.first_frame_ {
            self.first_local_
        } else {
            self.frames_.last().unwrap().first_local
        };
        if target.root != RootKind::Object || self.locals_.len() == first {
            return false;
        }
        let local = self.locals_.last().unwrap();
        local
            .entity
            .is_some_and(|entity| entity.get().kind() == EntityKind::Variable)
            && local.place.root == RootKind::Object
            && local.place.object == target.object
            && local.place.generation == target.generation
    }

    pub(super) fn extend_with_owner(
        &mut self,
        place: &ConstPlace<'a>,
        first: usize,
        owner: &ConstPlace<'a>,
    ) -> Result<(), AnalyzerFailure> {
        if self.initializes_local(owner) {
            self.keep_local_temporary(place, first)?;
        } else if owner.root == RootKind::Object {
            let temporary = self.objects_.at(place.object as usize).temporary as usize;
            let storage = self.storage_.get_mut().must();
            storage.temporaries[temporary - 1].owner = owner.object;
            storage.has_dependent_temporaries = true;
        }
        Ok(())
    }

    fn keep_local_temporary(
        &mut self,
        place: &ConstPlace<'a>,
        first: usize,
    ) -> Result<(), AnalyzerFailure> {
        let root = self.objects_.at(place.object as usize).temporary as usize - 1;
        let mut extended = SmallList::<usize, 8>::new();

        cpp_try!(extended.push(root));
        {
            let objects = self.objects_;
            let storage = self.storage_.get_mut().must();
            storage.temporaries[root].retained = true;
            if storage.has_dependent_temporaries {
                for i in (first..root).rev() {
                    let entry = storage.temporaries[i];
                    if entry.place.root == RootKind::Null || entry.owner as usize >= objects.len() {
                        continue;
                    }
                    let owner = objects.at(entry.owner as usize).temporary as usize;
                    if owner != 0 && storage.temporaries[owner - 1].retained {
                        storage.temporaries[i].retained = true;
                        cpp_try!(extended.push(i));
                    }
                }
            }
        }
        for &index in extended.iter().rev() {
            let entry = {
                let storage = self.storage_.get_mut().must();
                storage.temporaries[index].retained = false;
                let entry = storage.temporaries[index];
                cpp_try!(vector::push(&mut storage.destructions, entry));
                entry
            };
            self.forget_temporary(&entry.place);
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn destroy_temporaries(&mut self, first: usize) -> Result<bool, AnalyzerFailure> {
        loop {
            let next = {
                let Some(storage) = self.storage_.get_mut() else {
                    break;
                };
                if storage.temporaries.len() <= first {
                    break;
                }
                storage.temporaries.pop().unwrap()
            };
            if next.place.root == RootKind::Null {
                continue;
            }
            let mut object = self.objects_.at(next.place.object as usize);
            object.temporary = 0;
            self.objects_.set_at(next.place.object as usize, object);
            if !cpp_try!(self.destroy_object(&next.place, next.location)) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn destroy_object(
        &mut self,
        place: &ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !cpp_try!(self.destroy(place, location)) {
            return Ok(false);
        }
        self.stacks_
            .generation
            .set(self.stacks_.generation.get().wrapping_add(1));
        let mut object = self.objects_.at(place.object as usize);
        object.generation = self.stacks_.generation.get();
        self.objects_.set_at(place.object as usize, object);
        Ok(true)
    }

    pub(super) fn destroy_locals(&mut self, first: usize) -> Result<bool, AnalyzerFailure> {
        let mut done = self.failure_.is_none();
        loop {
            let next = {
                let Some(storage) = self.storage_.get_mut() else {
                    break;
                };
                if !storage
                    .destructions
                    .last()
                    .is_some_and(|entry| entry.place.object as usize >= first)
                {
                    break;
                }
                storage.destructions.pop().unwrap()
            };
            if done {
                done = cpp_try!(self.destroy_object(&next.place, next.location));
            }
        }
        Ok(done)
    }

    #[inline(never)]
    pub(super) fn destroy(
        &mut self,
        place: &ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = place.r#type().must();
        if !Analyzer::nontrivial_destruction(ty) {
            return Ok(true);
        }
        if !self.analyzer_.cxx20_.get()
            || !cpp_try!(
                self.analyzer_
                    .constexpr_destructor(Analyzer::ObjectClassOf(ty), 0)
            )
        {
            return Ok(self.fail(
                location,
                Message::new(c"a non-constexpr destructor in a constant expression"),
            ));
        }
        self.run_destruction(place, location)
    }

    pub(super) fn end_lifetime(
        &mut self,
        place: &ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let view = cpp_try!(self.locate_read(place, location));
        if !view.found() {
            return Ok(false);
        }
        if self.storage_view_draft(view).kind == ValueKind::OutsideLifetime {
            return Ok(self.fail(
                location,
                Message::new(c"destruction outside an object's lifetime"),
            ));
        }
        if cpp_try!(self.locate_mut(place, location)).is_none()
            || !cpp_try!(self.destroy(place, location))
        {
            return Ok(false);
        }
        let Some(slot) = cpp_try!(self.locate_mut(place, location)) else {
            return Ok(false);
        };
        let mut outside = ConstValueDraft::zero();
        outside.kind = ValueKind::OutsideLifetime;
        outside.set_type(place.r#type());
        self.pool_set(slot, outside);
        Ok(true)
    }

    fn run_destruction(
        &mut self,
        place: &ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = place.r#type().must();
        if ty.kind == TypeKind::Array {
            let mut element = *place;
            let elem_ty = ty.element_type().must();
            element.set_type(Some(elem_ty));
            let stride = cpp_try!(self.size_of(elem_ty, location));
            for i in (0..ty.bound).rev() {
                element.offset = place.offset.wrapping_add(i.wrapping_mul(stride) as i64);
                if !cpp_try!(self.run_destruction(&element, location)) {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        let cls = ty.unqualified_type().class_entity().must();
        let Some(destructor) = cls.destructor.get() else {
            return Ok(true);
        };
        if destructor.trivial.get() {
            return Ok(true);
        }
        if !cpp_try!(self.step(location)) {
            return Ok(false);
        }
        let view = cpp_try!(self.locate_read(place, location));
        if !view.found() {
            return Ok(false);
        }
        if self.storage_view_draft(view).kind == ValueKind::OutsideLifetime {
            return Ok(self.fail(
                location,
                Message::new(c"destruction outside an object's lifetime"),
            ));
        }
        let mut object = *place;
        object.set_type(cls.base.r#type.get());
        if !destructor.implicit.get() && !destructor.defaulted.get() {
            let mut result = ConstEvalResult::zero();
            if !cpp_try!(self.invoke(destructor, Some(&object), &[], &mut result, location)) {
                return Ok(false);
            }
        }
        let mut members = SmallList::<GraphRef<'a, VariableEntity>, 8>::new();
        let mut member = if cls.key.get() != TokenKind::KW_UNION {
            cls.members.get()
        } else {
            None
        };
        while let Some(current) = member {
            let var_entity = current.variable.handle().must();
            if Analyzer::nontrivial_destruction(var_entity.get().r#type.get().must()) {
                cpp_try!(members.push(var_entity.cast::<VariableEntity>()));
            }
            member = current.next.get();
        }
        for &variable in members.iter().rev() {
            let mut member = ConstPlace::zero();
            if !cpp_try!(self.member_slot(&object, variable, &mut member, location))
                || !cpp_try!(self.run_destruction(&member, location))
            {
                return Ok(false);
            }
        }
        let mut bases = SmallList::<&'a BaseClass, 4>::new();
        let mut base = cls.bases.get();
        while let Some(current) = base {
            if Analyzer::nontrivial_destruction(current.entity().r#type.get().must()) {
                cpp_try!(bases.push(current));
            }
            base = current.next.get();
        }
        for &next in bases.iter().rev() {
            let mut base = object;
            base.set_type(next.entity().r#type.get());
            base.offset = base.offset.wrapping_add(next.offset.get() as i64);
            if !cpp_try!(self.run_destruction(&base, location)) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
