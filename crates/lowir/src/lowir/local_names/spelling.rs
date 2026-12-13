//! Translation of dev/src/lowir/local_names.cpp.

use super::flat_map_h::FlatMap;
use super::lowir_instruction_h::{BlockId, SlotId, TempId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind, TempKind};
use super::lowir_local_names_h::{LocalNames, NameHash, Taken};
use super::lowir_name_table_h::{NameId, NameTable};
use super::lowir_program_h::{FunctionBody, Program, Signature};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::vector;

const kBlockStems: [&[u8]; 185] = [
    b"",
    b"if_then",
    b"if_else",
    b"if_end",
    b"while_cond",
    b"while_body",
    b"while_end",
    b"do_body",
    b"do_cond",
    b"do_end",
    b"for_cond",
    b"for_body",
    b"for_iter",
    b"for_end",
    b"switch_dispatch",
    b"switch_case",
    b"switch_default",
    b"switch_end",
    b"goto",
    b"block",
    b"unreachable",
    b"cond_true_cleanup",
    b"cond_false_cleanup",
    b"land_rhs",
    b"land_short",
    b"land_end",
    b"lor_rhs",
    b"lor_short",
    b"lor_end",
    b"cond_then",
    b"cond_else",
    b"cond_end",
    b"condaddr_then",
    b"condaddr_else",
    b"condaddr_end",
    b"condobj_then",
    b"condobj_else",
    b"condobj_end",
    b"discard_cond_then",
    b"discard_cond_else",
    b"discard_cond_end",
    b"basecast_null",
    b"basecast_adjust",
    b"basecast_end",
    b"member_pointer_virtual",
    b"member_pointer_direct",
    b"member_pointer_end",
    b"null_member_cond",
    b"null_member_body",
    b"null_member_end",
    b"dyn_cast_scan",
    b"dyn_cast_found",
    b"dyn_cast_fail",
    b"dyn_cast_end",
    b"typeid_scan",
    b"typeid_fail",
    b"atomic_retry",
    b"atomic_done",
    b"order_weak",
    b"order_seq_cst",
    b"order_end",
    b"new_init",
    b"new_end",
    b"array_new_length_valid",
    b"array_new_length_invalid",
    b"array_new_ctor_cond",
    b"array_new_ctor_body",
    b"array_new_ctor_end",
    b"array_new_ctor_cleanup",
    b"array_new_ctor_cont",
    b"array_new_ctor_resume",
    b"array_new_ctor_cleanup_cond",
    b"array_new_ctor_cleanup_body",
    b"zeroinit_cond",
    b"zeroinit_body",
    b"zeroinit_end",
    b"array_dtor_cond",
    b"array_dtor_body",
    b"array_dtor_end",
    b"delete_nonnull",
    b"delete_end",
    b"array_delete_nonnull",
    b"array_delete_end",
    b"array_delete_dtor_cond",
    b"array_delete_dtor_body",
    b"array_delete_dtor_end",
    b"conditional_temporary_destroy",
    b"conditional_temporary_done",
    b"ref_destroy",
    b"ref_destroy_done",
    b"constructor_array_cond",
    b"constructor_array_body",
    b"constructor_array_end",
    b"constructor_array_cleanup",
    b"constructor_array_cleanup_body",
    b"constructor_array_resume",
    b"destructor_array_cond",
    b"destructor_array_body",
    b"destructor_array_end",
    b"destructor_array_cleanup",
    b"destructor_array_cleanup_body",
    b"destructor_array_resume",
    b"copy_array_cond",
    b"copy_array_body",
    b"copy_array_end",
    b"copy_array_cleanup",
    b"assign_array_cond",
    b"assign_array_body",
    b"assign_array_end",
    b"construction_array_cleanup",
    b"construction_array_cleanup_body",
    b"construction_array_cleanup_end",
    b"initlist_constructor_cleanup",
    b"initlist_constructor_end",
    b"initlist_constructor_cleanup_condition",
    b"initlist_constructor_cleanup_body",
    b"initlist_constructor_resume",
    b"local_static_ready",
    b"local_static_init",
    b"local_static_ctor_run",
    b"local_static_ctor_done",
    b"local_static_destroy",
    b"local_static_fini_next",
    b"call_unwind_dispatch",
    b"call_unwind_end",
    b"throw_alloc_unwind_end",
    b"cleanup_action",
    b"cleanup_resume",
    b"construction_cleanup",
    b"return_cleanup_action",
    b"return_cleanup_terminal",
    b"return_cleanup_exit",
    b"conditional_cleanup_dispatch",
    b"conditional_cleanup_route",
    b"conditional_cleanup_resume",
    b"conditional_cleanup_landing",
    b"lexical_cleanup_dispatch",
    b"lexical_cleanup_terminate",
    b"lexical_unwind",
    b"try_end",
    b"catch_dispatch",
    b"catch_entry",
    b"catch_body",
    b"catch_next",
    b"catch_cleanup",
    b"function_exception_landing",
    b"function_exception_action",
    b"function_exception_resume",
    b"constructor_cleanup",
    b"constructor_cleanup_entry",
    b"destructor_cleanup",
    b"destructor_cleanup_entry",
    b"destructor_end",
    b"destructor_suffix_cleanup",
    b"destructor_suffix_next",
    b"destructor_return_epilogue",
    b"return_null",
    b"adjust_return",
    b"complex_nan",
    b"complex_recompute",
    b"complex_by_d",
    b"complex_by_c",
    b"complex_end",
    b"vector_take",
    b"vector_join",
    b"vector_unordered",
    b"vector_masked_copy",
    b"vector_masked_copy_lane",
    b"vector_masked_copy_end",
    b"inline_entry",
    b"inline_cont",
    b"inline_copy",
    b"split",
    b"thread",
    b"loop_preheader",
    b"loop_copy",
    b"loop_exit",
    b"fill_fast",
    b"fill_sized",
    b"fill_same",
    b"wide_loop",
    b"wide_tail",
    b"unrolled",
    b"dead",
    b"unrolled",
];
const _: () = assert!(kBlockStems.len() == BlockKind::Count.0 as usize);

const kSlotStems: [&[u8]; 67] = [
    b"",
    b"cond",
    b"land",
    b"lor",
    b"condaddr",
    b"argobj",
    b"retobj",
    b"retref",
    b"arg",
    b"argarr",
    b"call",
    b"callobj",
    b"refcall",
    b"lifetime",
    b"refarg",
    b"tmpobj",
    b"tmpref",
    b"arraytmp",
    b"baseobj",
    b"classvalue",
    b"stmtobj",
    b"catch",
    b"function_exception",
    b"throw_alloc",
    b"initlist",
    b"discard",
    b"discardarr",
    b"cleanup_return",
    b"basecast",
    b"member_pointer_callee",
    b"dyn_cast",
    b"array_new_index",
    b"array_new_size",
    b"zeroinit_offset",
    b"array_dtor_index",
    b"array_delete_index",
    b"constructor_array_index",
    b"destructor_array_index",
    b"destructor_progress",
    b"copy_array_index",
    b"assign_array_index",
    b"initlist_constructor_index",
    b"atomic_arg",
    b"atomic_expected",
    b"atomic_result",
    b"catch_pointer",
    b"catch_value",
    b"floating_signbit",
    b"null_member_element",
    b"null_member_index",
    b"__anonymous_union_storage",
    b"complex",
    b"vector",
    b"soft_float",
    b"bits",
    b"asm",
    b"retmerge",
    b"retmergeobj",
    b"aggregate",
    b"field",
    b"phi",
    b"demote",
    b"wide",
    b"inlined",
    b"",
    b"",
    b"",
];
const _: () = assert!(kSlotStems.len() == SlotKind::Count.0 as usize);

// Whether a name is t and a decimal without leading zeros.
fn temporary_spelling(names: &NameTable, name: NameId) -> bool {
    let text = names.spelling_bytes(name);
    let length = names.length(name);
    if length < 2 || text[0] != b't' || text[1] == b'0' {
        return false;
    }
    for i in 1..length {
        if text[i as usize] < b'0' || text[i as usize] > b'9' {
            return false;
        }
    }
    true
}

fn append_number(out: &mut ByteString, mut value: u64) -> Result<(), StringError> {
    let mut digits = [0u8; 24];
    let mut count = 0;
    loop {
        digits[count] = b'0' + (value % 10) as u8;
        count += 1;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    while count > 0 {
        count -= 1;
        crate::compat::cpp_try!(out.push_back(digits[count]));
    }
    Ok(())
}

pub fn block_kind_stem(kind: BlockKind) -> &'static [u8] {
    kBlockStems[kind.0 as usize]
}
pub fn slot_kind_stem(kind: SlotKind) -> &'static [u8] {
    kSlotStems[kind.0 as usize]
}

impl<'a> LocalNames<'a> {
    // Explicit disjoint member arguments avoid borrowing all of self while a
    // Taken member is mutable. These are the same source member operations.
    fn collect(program: &Program, taken: &mut Taken, name: NameId) -> Result<(), StringError> {
        let length = program.names.length(name);
        let last = if length == 0 {
            0
        } else {
            program.names.spelling_bytes(name)[(length - 1) as usize]
        };
        if !(last.is_ascii_digit() || last == b'_') {
            return Ok(());
        }
        if !taken.any {
            taken.any = true;
            crate::compat::cpp_try!(taken.names.clear());
        }
        if taken.names.find(&name).is_null() {
            crate::compat::cpp_try!(taken.names.insert(&name, &1));
        }
        Ok(())
    }

    fn taken(program: &Program, taken: &mut Taken, spelling: &ByteString) -> bool {
        if !taken.any {
            return false;
        }
        let name = program.names.find_bytes(spelling.as_bytes());
        name != 0 && !taken.names.find(&name).is_null()
    }

    fn unique(
        program: &Program,
        scratch: &mut ByteString,
        out: &mut ByteString,
        taken: &mut Taken,
    ) -> Result<(), StringError> {
        while Self::taken(program, taken, scratch) {
            crate::compat::cpp_try!(scratch.push_back(b'_'));
        }
        crate::compat::cpp_try!(out.append(scratch.as_bytes()));
        Ok(())
    }

    pub fn reset(&mut self, body: &'a FunctionBody) -> Result<(), StringError> {
        self.body_ = Some(body);
        self.blocks_.any = false;
        self.values_.any = false;
        let program = self.program_;
        for temp in &body.temps {
            if temp.name != 0 && temp.kind == TempKind::Plain {
                crate::compat::cpp_try!(Self::collect(program, &mut self.values_, temp.name,));
            }
        }
        for slot in &body.slots {
            if slot.name != 0 && slot.kind == SlotKind::Plain {
                crate::compat::cpp_try!(Self::collect(program, &mut self.values_, slot.name,));
            }
        }
        for block in &body.blocks {
            if block.name != 0 && block.kind == BlockKind::Plain {
                crate::compat::cpp_try!(Self::collect(program, &mut self.blocks_, block.name,));
            }
        }
        crate::compat::cpp_try!(self.ordinals(body));
        Ok(())
    }

    fn ordinals(&mut self, body: &FunctionBody) -> Result<(), StringError> {
        let program = self.program_;
        crate::compat::cpp_try!(vector::assign(
            &mut self.slot_ordinals_,
            body.slots.len(),
            0,
        ));
        let mut generated = 0u32;
        let mut range_for = 0u32;
        let mut shadows = false;
        let mut s = 0u32;
        while (s as usize) < body.slots.len() {
            let slot = &body.slots[s as usize];
            if slot.kind == SlotKind::Plain {
                s = s.wrapping_add(1);
                continue;
            }
            if slot.kind <= SlotKind::LastGenerated {
                loop {
                    generated = generated.wrapping_add(1);
                    self.slot_ordinals_[s as usize] = generated;
                    if !self.values_.any {
                        break;
                    }
                    if slot.name != 0 {
                        crate::compat::cpp_try!(
                            self.scratch_
                                .assign(program.names.spelling_bytes(slot.name))
                        );
                    } else {
                        crate::compat::cpp_try!(self.scratch_.assign(slot_kind_stem(slot.kind)));
                    }
                    crate::compat::cpp_try!(self.scratch_.append(b"__"));
                    crate::compat::cpp_try!(append_number(&mut self.scratch_, generated as u64,));
                    if !Self::taken(program, &mut self.values_, &self.scratch_) {
                        break;
                    }
                }
            } else if slot.kind == SlotKind::RangeFor {
                range_for = range_for.wrapping_add(1);
                self.slot_ordinals_[s as usize] = range_for;
            } else if slot.kind == SlotKind::Shadow {
                shadows = true;
            }
            s = s.wrapping_add(1);
        }
        if shadows {
            let mut counts = FlatMap::<NameId, u32, NameHash>::new();
            let mut s = 0u32;
            while (s as usize) < body.slots.len() {
                let slot = &body.slots[s as usize];
                if slot.name == 0 || (slot.kind != SlotKind::Plain && slot.kind != SlotKind::Shadow)
                {
                    s = s.wrapping_add(1);
                    continue;
                }
                let count = counts.find_mut(&slot.name).map(|count| {
                    *count = count.wrapping_add(1);
                    *count
                });
                if count.is_none() {
                    crate::compat::cpp_try!(counts.insert(&slot.name, &1));
                }
                if slot.kind == SlotKind::Shadow {
                    self.slot_ordinals_[s as usize] = count.unwrap_or(1);
                }
                s = s.wrapping_add(1);
            }
        }
        self.temp_ordinals_.clear();
        if !self.values_.any {
            return Ok(());
        }
        let mut reserved = false;
        let mut t = 0u32;
        while (t as usize) < body.temps.len() && !reserved {
            reserved = body.temps[t as usize].name != 0
                && body.temps[t as usize].kind == TempKind::Plain
                && temporary_spelling(&program.names, body.temps[t as usize].name);
            t = t.wrapping_add(1);
        }
        let mut s = 0u32;
        while (s as usize) < body.slots.len() && !reserved {
            reserved = body.slots[s as usize].kind == SlotKind::Plain
                && body.slots[s as usize].name != 0
                && temporary_spelling(&program.names, body.slots[s as usize].name);
            s = s.wrapping_add(1);
        }
        if !reserved {
            return Ok(());
        }
        crate::compat::cpp_try!(vector::assign(
            &mut self.temp_ordinals_,
            body.temps.len(),
            0,
        ));
        let mut ordinal = 0u32;
        let mut t = body.parameter_count;
        while (t as usize) < body.temps.len() {
            loop {
                ordinal = ordinal.wrapping_add(1);
                crate::compat::cpp_try!(self.scratch_.assign(b"t"));
                crate::compat::cpp_try!(append_number(&mut self.scratch_, ordinal as u64));
                if !Self::taken(program, &mut self.values_, &self.scratch_) {
                    break;
                }
            }
            self.temp_ordinals_[t as usize] = ordinal;
            t = t.wrapping_add(1);
        }
        Ok(())
    }

    pub fn boundary_parameter(
        &mut self,
        out: &mut ByteString,
        signature: &Signature,
        index: u32,
    ) -> Result<(), StringError> {
        let program = self.program_;
        let parameters = program.parameter_list(signature);
        let name = parameters[index as usize].name;
        if name != 0 {
            crate::compat::cpp_try!(out.append(program.names.spelling_bytes(name)));
            return Ok(());
        }
        let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"arg"));
        crate::compat::cpp_try!(append_number(&mut spelling, index as u64));
        let mut taken = true;
        while taken {
            taken = false;
            let mut i = 0;
            while i < signature.parameter_count && !taken {
                let name = parameters[i as usize].name;
                taken = name != 0 && program.names.length(name) as usize == spelling.len() && {
                    // C++ compares with strlen here, unlike the length-counted
                    // append above.
                    let text = program.names.spelling_cstr(name);
                    spelling.as_bytes() == text.to_bytes()
                };
                i += 1;
            }
            if taken {
                crate::compat::cpp_try!(spelling.push_back(b'_'));
            }
        }
        crate::compat::cpp_try!(out.append(spelling.as_bytes()));
        Ok(())
    }

    pub fn temp(&mut self, out: &mut ByteString, temp: TempId) -> Result<(), StringError> {
        let (program, body) = (
            self.program_,
            self.body_.expect("LocalNames::reset selects a body"),
        );
        let entity = &body.temps[temp as usize];
        if entity.name != 0 && entity.kind == TempKind::Plain {
            crate::compat::cpp_try!(out.append(program.names.spelling_bytes(entity.name)));
            return Ok(());
        }
        if temp < body.parameter_count {
            crate::compat::cpp_try!(self.scratch_.assign(b"__param"));
            crate::compat::cpp_try!(append_number(&mut self.scratch_, temp as u64));
            crate::compat::cpp_try!(Self::unique(
                program,
                &mut self.scratch_,
                out,
                &mut self.values_,
            ));
            return Ok(());
        }
        let ordinal = if self.temp_ordinals_.is_empty() {
            temp.wrapping_sub(body.parameter_count).wrapping_add(1)
        } else {
            self.temp_ordinals_[temp as usize]
        };
        if entity.name == 0 {
            crate::compat::cpp_try!(out.push_back(b't'));
            crate::compat::cpp_try!(append_number(out, ordinal as u64));
            return Ok(());
        }
        crate::compat::cpp_try!(
            self.scratch_
                .assign(program.names.spelling_bytes(entity.name))
        );
        crate::compat::cpp_try!(self.scratch_.push_back(b'_'));
        crate::compat::cpp_try!(append_number(&mut self.scratch_, ordinal as u64));
        crate::compat::cpp_try!(Self::unique(
            program,
            &mut self.scratch_,
            out,
            &mut self.values_,
        ));
        Ok(())
    }

    pub fn slot(&mut self, out: &mut ByteString, id: SlotId) -> Result<(), StringError> {
        let (program, body) = (
            self.program_,
            self.body_.expect("LocalNames::reset selects a body"),
        );
        let slot = &body.slots[id as usize];
        if slot.kind == SlotKind::Plain && slot.name != 0 {
            crate::compat::cpp_try!(out.append(program.names.spelling_bytes(slot.name)));
            return Ok(());
        }
        if slot.kind == SlotKind::Plain {
            self.scratch_.erase_suffix(0);
            crate::compat::cpp_try!(append_number(&mut self.scratch_, id as u64));
            crate::compat::cpp_try!(Self::unique(
                program,
                &mut self.scratch_,
                out,
                &mut self.values_,
            ));
            return Ok(());
        }
        if slot.kind <= SlotKind::LastGenerated {
            if slot.name != 0 {
                crate::compat::cpp_try!(
                    self.scratch_
                        .assign(program.names.spelling_bytes(slot.name))
                );
            } else {
                crate::compat::cpp_try!(self.scratch_.assign(slot_kind_stem(slot.kind)));
            }
            crate::compat::cpp_try!(self.scratch_.append(b"__"));
        } else if slot.kind == SlotKind::Parameter {
            crate::compat::cpp_try!(self.scratch_.assign(b"__param"));
        } else {
            crate::compat::cpp_try!(
                self.scratch_
                    .assign(program.names.spelling_bytes(slot.name))
            );
            if slot.kind == SlotKind::Shadow {
                crate::compat::cpp_try!(self.scratch_.append(b"__shadow"));
            }
        }
        crate::compat::cpp_try!(append_number(
            &mut self.scratch_,
            if slot.kind == SlotKind::Parameter {
                slot.index as u32
            } else {
                self.slot_ordinals_[id as usize]
            } as u64,
        ));
        crate::compat::cpp_try!(Self::unique(
            program,
            &mut self.scratch_,
            out,
            &mut self.values_,
        ));
        Ok(())
    }

    pub fn block(&mut self, out: &mut ByteString, id: BlockId) -> Result<(), StringError> {
        let (program, body) = (
            self.program_,
            self.body_.expect("LocalNames::reset selects a body"),
        );
        let block = &body.blocks[id as usize];
        if block.kind == BlockKind::Plain && block.name != 0 {
            crate::compat::cpp_try!(out.append(program.names.spelling_bytes(block.name)));
            return Ok(());
        }
        if block.name != 0 {
            crate::compat::cpp_try!(
                self.scratch_
                    .assign(program.names.spelling_bytes(block.name))
            );
        } else {
            crate::compat::cpp_try!(self.scratch_.assign(block_kind_stem(block.kind)));
        }
        if block.kind != BlockKind::Plain {
            crate::compat::cpp_try!(self.scratch_.push_back(b'_'));
        }
        crate::compat::cpp_try!(append_number(&mut self.scratch_, id as u64));
        crate::compat::cpp_try!(Self::unique(
            program,
            &mut self.scratch_,
            out,
            &mut self.blocks_,
        ));
        Ok(())
    }
}
