//! Translation of dev/src/native/object/dwarf_scopes.cpp.
use super::code_location_h::CodeLocation;
use super::dwarf_bytes_h::DwarfBytes;
use super::dwarf_lines_h::{Function, Variable};
use super::dwarf_scopes_h::{DwarfScopes, Range, Scope};
use super::dwarf_types_h::{DwarfTypes, EntryTargets};
use super::flat_map_h::FlatMap;
use super::lowir_debug_info_h::{DebugFunction, DebugInfo};
use super::lowir_instruction_h::kNoId;
use super::lowir_program_h::Program;
use super::object_file_h::{R_X86_64_32, R_X86_64_64, Relocation, Section};
use crate::compat::{BadAlloc, vector};

impl<'a> DwarfScopes<'a> {
    pub fn new(
        program: &'a Program,
        function: &Function,
        variables: &'a [Variable],
        locations: &[CodeLocation],
    ) -> Result<Self, BadAlloc> {
        let debug = program.debug.get().unwrap();
        let mut result = Self {
            locals_: &debug.functions[function.symbol as usize].locals,
            index_: FlatMap::new(),
            scopes_: Vec::new(),
            next_local_: Vec::new(),
            entering_: Vec::new(),
            variables_: Vec::new(),
        };
        crate::compat::cpp_try!(vector::resize_default(&mut result.scopes_, 1));
        crate::compat::cpp_try!(vector::assign(
            &mut result.next_local_,
            result.locals_.len(),
            kNoId,
        ));
        crate::compat::cpp_try!(result.collect(debug, &debug.functions[function.symbol as usize]));
        let mut maximum = 0;
        for local in result.locals_ {
            maximum = maximum.max(local.slot.wrapping_add(1));
        }
        crate::compat::cpp_try!(vector::resize(
            &mut result.variables_,
            maximum as usize,
            None,
        ));
        for i in 0..function.variable_count {
            let variable = &variables[function.first_variable.wrapping_add(i) as usize];
            if variable.slot < maximum {
                result.variables_[variable.slot as usize] = Some(variable);
            }
        }
        crate::compat::cpp_try!(result.intervals(function, locations));
        Ok(result)
    }

    fn collect(&mut self, debug: &DebugInfo, function: &DebugFunction) -> Result<(), BadAlloc> {
        let mut id = function.first_scope;
        while id != 0 {
            let found = self
                .index_
                .find_mut(&debug.scopes[id as usize].parent)
                .copied();
            let parent = found.unwrap_or(0);
            let index = self.scopes_.len() as u32;
            crate::compat::cpp_try!(vector::push(&mut self.scopes_, Scope::default()));
            self.scopes_.last_mut().unwrap().parent = parent;
            self.scopes_.last_mut().unwrap().depth =
                self.scopes_[parent as usize].depth.wrapping_add(1);
            crate::compat::cpp_try!(self.index_.insert(&id, &index));
            id = debug.scopes[id as usize].next;
        }
        for local in self.locals_ {
            let found = self.index_.find_mut(&local.scope).copied();
            let index = found.unwrap_or(0);
            self.scopes_[index as usize].needed = true;
        }
        let mut i = self.scopes_.len() as u32;
        loop {
            i = i.wrapping_sub(1);
            if i == 0 {
                break;
            }
            if self.scopes_[i as usize].needed {
                let parent = self.scopes_[i as usize].parent;
                self.scopes_[parent as usize].needed = true;
            }
        }
        let mut i = self.scopes_.len() as u32;
        loop {
            i = i.wrapping_sub(1);
            if i == 0 {
                break;
            }
            if !self.scopes_[i as usize].needed {
                continue;
            }
            let parent = self.scopes_[i as usize].parent as usize;
            self.scopes_[i as usize].next_child = self.scopes_[parent].first_child;
            self.scopes_[parent].first_child = i;
        }
        let mut i = self.locals_.len() as u32;
        while i != 0 {
            i = i.wrapping_sub(1);
            let found = self
                .index_
                .find_mut(&self.locals_[i as usize].scope)
                .copied();
            let index = found.unwrap_or(0);
            let scope = &mut self.scopes_[index as usize];
            self.next_local_[i as usize] = scope.first_local;
            scope.first_local = i;
        }
        Ok(())
    }

    fn transition(&mut self, mut from: u32, mut to: u32, pc: u32) -> Result<(), BadAlloc> {
        self.entering_.clear();
        while from != to {
            if self.scopes_[from as usize].depth >= self.scopes_[to as usize].depth {
                let scope = &mut self.scopes_[from as usize];
                if scope.start < pc {
                    crate::compat::cpp_try!(vector::push(
                        &mut scope.ranges,
                        Range {
                            begin: scope.start,
                            end: pc,
                        },
                    ));
                }
                from = scope.parent;
            } else {
                crate::compat::cpp_try!(vector::push(&mut self.entering_, to));
                to = self.scopes_[to as usize].parent;
            }
        }
        for &id in &self.entering_ {
            self.scopes_[id as usize].start = pc;
        }
        Ok(())
    }

    fn intervals(
        &mut self,
        function: &Function,
        locations: &[CodeLocation],
    ) -> Result<(), BadAlloc> {
        let mut representative = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut representative,
            self.scopes_.len(),
            0u32,
        ));
        let mut i = 1u32;
        while (i as usize) < self.scopes_.len() {
            representative[i as usize] = if self.scopes_[i as usize].needed {
                i
            } else {
                representative[self.scopes_[i as usize].parent as usize]
            };
            i = i.wrapping_add(1);
        }
        let mut current = 0;
        for i in 0..function.count {
            let row = &locations[function.first.wrapping_add(i) as usize];
            let found = self.index_.find_mut(&row.location.scope).copied();
            let next = if let Some(value) = found {
                representative[value as usize]
            } else {
                0
            };
            if current != next {
                crate::compat::cpp_try!(self.transition(current, next, row.offset));
                current = next;
            }
        }
        crate::compat::cpp_try!(self.transition(current, 0, function.size));
        Ok(())
    }

    pub fn write(
        &mut self,
        out: &mut DwarfBytes,
        types: &mut DwarfTypes<'_>,
        targets: &mut EntryTargets<'_>,
        ranges: &mut Section,
        ranges_symbol: u32,
        function_symbol: u32,
    ) -> Result<(), BadAlloc> {
        self.entry(
            0,
            out,
            types,
            targets,
            ranges,
            (ranges_symbol, function_symbol),
        )
    }

    // The source passes the object and the information and range section ids;
    // the information relocations come in targets and the range section by
    // reference, borrowed disjointly by the line encoder.
    fn entry(
        &mut self,
        id: u32,
        out: &mut DwarfBytes,
        types: &mut DwarfTypes<'_>,
        targets: &mut EntryTargets<'_>,
        ranges: &mut Section,
        (ranges_symbol, function_symbol): (u32, u32),
    ) -> Result<(), BadAlloc> {
        if id != 0 {
            crate::compat::cpp_try!(out.uleb(8));
            let offset = ranges.bytes.len() as u32;
            crate::compat::cpp_try!(vector::push(
                targets.relocations,
                Relocation {
                    offset: out.size() as u64,
                    r#type: R_X86_64_32,
                    symbol: ranges_symbol,
                    addend: offset as i64,
                },
            ));
            crate::compat::cpp_try!(out.fixed(0, 4));
            let Section {
                bytes, relocations, ..
            } = &mut *ranges;
            let mut bytes = DwarfBytes::new(bytes);
            for range in &self.scopes_[id as usize].ranges {
                for pc in [range.begin, range.end] {
                    crate::compat::cpp_try!(vector::push(
                        relocations,
                        Relocation {
                            offset: bytes.size() as u64,
                            r#type: R_X86_64_64,
                            symbol: function_symbol,
                            addend: pc as i64,
                        },
                    ));
                    crate::compat::cpp_try!(bytes.fixed(0, 8));
                }
            }
            crate::compat::cpp_try!(bytes.fixed(0, 8));
            crate::compat::cpp_try!(bytes.fixed(0, 8));
        }
        let mut local = self.scopes_[id as usize].first_local;
        while local != kNoId {
            crate::compat::cpp_try!(types.local(
                out,
                targets,
                &self.locals_[local as usize],
                self.variables_[self.locals_[local as usize].slot as usize],
            ));
            local = self.next_local_[local as usize];
        }
        let mut child = self.scopes_[id as usize].first_child;
        while child != 0 {
            crate::compat::cpp_try!(self.entry(
                child,
                out,
                types,
                targets,
                ranges,
                (ranges_symbol, function_symbol),
            ));
            child = self.scopes_[child as usize].next_child;
        }
        if id != 0 {
            crate::compat::cpp_try!(out.uleb(0));
        }
        Ok(())
    }
}
