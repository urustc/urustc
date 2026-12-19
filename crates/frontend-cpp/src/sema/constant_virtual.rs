//! C++20 virtual calls during constant evaluation. Resolve only the
//! inheritance path that reaches the given base subobject.
use super::ConstantInterpreter;
use crate::analyzer_h::{AnalyzerFailure, Message};
use crate::compat::node::Must as _;
use crate::constant_values_h::{ConstPlace, RootKind, ValueKind, kPastEnd};
use crate::entity_records_h::ClassEntity;
use crate::function_records_h::FunctionEntity;
use crate::semantic_types_h::{Type, TypeKind};
use std::ptr;

type Dispatch<'a> = (&'a FunctionEntity, &'a ClassEntity, i64);

impl<'a> ConstantInterpreter<'_, 'a> {
    pub(super) fn virtual_target(
        &mut self,
        function: &'a FunctionEntity,
        object: &mut ConstPlace<'a>,
        location: u32,
    ) -> Result<Option<&'a FunctionEntity>, AnalyzerFailure> {
        if !self.cxx20_ {
            self.fail(
                location,
                Message::new(c"a virtual function call in a constant expression"),
            );
            return Ok(None);
        }
        if matches!(object.root, RootKind::Unknown | RootKind::Parameter)
            || object.flags & kPastEnd != 0
        {
            self.fail(
                location,
                Message::new(c"a virtual call with unknown dynamic type"),
            );
            return Ok(None);
        }
        let Some(root) = self.root_type(object, location)? else {
            return Ok(None);
        };
        let view = self.locate_read(object, location)?;
        if !view.found() || self.storage_view_draft(view).kind == ValueKind::OutsideLifetime {
            self.fail(
                location,
                Message::new(c"a virtual call outside the object's lifetime"),
            );
            return Ok(None);
        }
        let ty = object.r#type().must();
        let home = ty.unqualified_type().class_entity().must();
        let mut target = None;
        // During a base constructor or destructor its own subobject is
        // the most derived one for calls on this inheritance path.
        for i in (self.first_frame_..self.frames_.len()).rev() {
            let frame = self.frames_.at(i);
            if !frame.has_this
                || !frame
                    .function
                    .is_some_and(|f| f.constructor.get() || f.destructor.get())
            {
                continue;
            }
            let place = frame.self_place;
            if place.root == object.root
                && place.object == object.object
                && place.generation == object.generation
                && place.entity().raw_addr() == object.entity().raw_addr()
            {
                target = self.virtual_path(
                    place.r#type().must(),
                    object.offset - place.offset,
                    home,
                    function,
                    0,
                )?;
                if target.is_some() {
                    break;
                }
            }
        }
        if target.is_none() {
            target = self.virtual_path(root, object.offset, home, function, 0)?;
        }
        let Some((selected, owner, adjust)) = target else {
            self.fail(
                location,
                Message::new(c"a virtual call with unknown dynamic type"),
            );
            return Ok(None);
        };
        object.offset -= adjust;
        object.set_type(Some(
            self.analyzer_
                .types_
                .qualified(owner.base.r#type.get().must(), ty.cv)?,
        ));
        Ok(Some(selected))
    }

    fn virtual_path(
        &mut self,
        ty: &'a Type,
        offset: i64,
        home: &'a ClassEntity,
        function: &'a FunctionEntity,
        depth: u32,
    ) -> Result<Option<Dispatch<'a>>, AnalyzerFailure> {
        if offset < 0 || self.subobjects_too_deep(depth) {
            return Ok(None);
        }
        if ty.kind == TypeKind::Array {
            let elem = ty.element_type().must();
            let stride = self.size_of(elem, 0)?;
            if stride == 0 || offset as u64 / stride >= ty.bound {
                return Ok(None);
            }
            return self.virtual_path(elem, offset % stride as i64, home, function, depth + 1);
        }
        let Some(cls) = ty.unqualified_type().class_entity() else {
            return Ok(None);
        };
        if ptr::eq(cls, home) && offset == 0 {
            return Ok(Some((function, home, 0)));
        }
        let mut base = cls.bases.get();
        while let Some(edge) = base {
            let parent = edge.class();
            let start = edge.offset.get() as i64;
            if offset >= start
                && offset - start < parent.size.get() as i64
                && let Some(found) = self.virtual_path(
                    parent.base.r#type.get().must(),
                    offset - start,
                    home,
                    function,
                    depth + 1,
                )?
            {
                if let Some(overrider) = self.analyzer_.declared_overrider(cls, function) {
                    return Ok(Some((overrider.as_ref(), cls, offset)));
                }
                return Ok(Some(found));
            }
            base = edge.next.get();
        }
        // A member begins a new complete object for virtual dispatch.
        let mut start = 0;
        if let Some(field) = self.member_at(cls, offset, &mut start)? {
            let member = field.variable.get().must().r#type.get().must();
            return self.virtual_path(member, offset - start, home, function, depth + 1);
        }
        Ok(None)
    }
}
