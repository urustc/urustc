//! Native bodies in function order. The frontend can finish each set
//! of vectors as soon as the procedure has its ABI. Symbol spelling,
//! liveness and the parameter types of forward calls settle later.
use super::Encoder;
use super::body::Scratch;
use super::values::{self, Ctx};
use crate::lowered::refs::Ref;
use crate::lowered::{CallAbi, CallSite, FnAbi, Program, Sym, Ty};
use std::ops::Range;
use urc_lowir::lowir_assembly_builder_h::asm_model_h::FunctionUnwind;
use urc_lowir::lowir_assembly_functions_cpp::retain_assembly_function;
use urc_lowir::lowir_assembly_h::AssemblyGlobal;
use urc_lowir::lowir_builder_h::BodyParts;
use urc_lowir::lowir_types_h::ValueKind;

/// The only uses requiring information about the unit. Their order
/// determines the order of first mentions, as in the public reader.
pub(super) enum Patch {
    Field(u32, u8, Ref),
    Pool(u32, Ref),
    Call(u32, Sym),
    Signature(u32, u32),
}

/// Only the indirect signature survives. The call's operands and
/// variadic argument facts are already in the shared body.
struct Signature {
    params: Range<u32>,
    abi: FnAbi,
    noreturn: bool,
}

pub(super) struct BodyWriter<'a> {
    pub p: &'a Program,
    pub body: &'a mut Scratch,
    pub patches: &'a mut Vec<Patch>,
    signatures: &'a mut Vec<Signature>,
}

impl BodyWriter<'_> {
    pub(super) fn indirect(&mut self, at: u32, site: CallSite, abi: Option<CallAbi>) {
        let count = abi.map_or(site.count, |a| a.fixed);
        let id = self.signatures.len() as u32;
        self.signatures.push(Signature {
            params: site.sig..site.sig + count,
            abi: FnAbi {
                objs: abi.map_or(0, |a| a.objs),
                ret: abi.and_then(|a| a.ret),
                variadic: abi.is_some_and(|a| a.variadic),
            },
            noreturn: site.noreturn,
        });
        self.patches.push(Patch::Signature(at, id));
    }
}

struct Ready {
    index: usize,
    blocks: u32,
    parts: BodyParts,
    patches: Range<usize>,
}

/// One set of temporary numbering tables for the whole lowering pass.
/// Patches and signatures are flat to avoid allocating them per function.
#[derive(Default)]
pub(crate) struct Bodies {
    scratch: Scratch,
    first: usize,
    functions: Vec<Ready>,
    modules: Vec<Ready>,
    patches: Vec<Patch>,
    signatures: Vec<Signature>,
}

impl Bodies {
    pub(super) fn take(p: &mut Program) -> Self {
        let mut bodies = match p.native.take() {
            Some(bodies) => *bodies,
            None => {
                // A simultaneous text request kept the function records
                // until the listing was written. Use the same writer.
                let mut bodies = Self::default();
                bodies.collect(p);
                bodies
            }
        };
        bodies.scratch = Scratch::default();
        bodies
    }

    /// A source core may omit unsupported procedures and their users.
    /// Every symbol reference already has exactly one pending binding.
    pub(crate) fn references(&self, uses: &mut Vec<(Ref, u32)>) {
        for ready in &self.functions {
            for patch in &self.patches[ready.patches.clone()] {
                let name = match *patch {
                    Patch::Field(_, _, name) | Patch::Pool(_, name) => name,
                    Patch::Call(_, sym) => Ref::Sym(sym),
                    Patch::Signature(..) => continue,
                };
                uses.push((name, ready.index as u32));
            }
        }
    }

    fn collect(&mut self, p: &Program) {
        let mut writer = BodyWriter {
            p,
            body: &mut self.scratch,
            patches: &mut self.patches,
            signatures: &mut self.signatures,
        };
        for index in self.modules.len()..p.assembly_globals.len() {
            let first = writer.patches.len();
            let parts = writer.assembly(p.assembly_globals[index], None);
            self.modules.push(Ready {
                index,
                blocks: 0,
                parts,
                patches: first..writer.patches.len(),
            });
        }
        for index in self.first..p.functions.len() {
            let f = &p.functions[index];
            let first = writer.patches.len();
            let (blocks, parts) = if !f.declare {
                writer.body(f)
            } else if let Some(&u) = p.assembly_functions.get(&(index as u32)) {
                (1, writer.assembly(u, Some(f.param_count)))
            } else {
                continue;
            };
            self.functions.push(Ready {
                index,
                blocks,
                parts,
                patches: first..writer.patches.len(),
            });
        }
        self.first = p.functions.len();
    }
}

impl Program {
    /// At a procedure boundary all block, instruction and call indices
    /// are local to the completed work. The signature and data tables
    /// remain readable until the unit's headers and metadata are final.
    pub(crate) fn finish_bodies(&mut self) {
        let Some(mut native) = self.native.take() else {
            return;
        };
        let start = native.first;
        native.collect(self);
        // Slot types follow the parameters and any indirect signatures.
        // Reuse a trailing run without moving any signature indices.
        if let Some(f) = self.functions[start..].last()
            && !f.declare
            && (f.slots + f.slot_count) as usize == self.types.len()
        {
            self.types.truncate(f.slots as usize);
        }
        self.native = Some(native);
        self.insts.clear();
        self.blocks.clear();
        self.args.clear();
        self.calls.clear();
        self.objs.clear();
        self.lits.clear();
        self.atomics.clear();
        self.call_abis.clear();
        self.tail_classes.clear();
    }
}

impl Encoder<'_, '_, '_> {
    /// Apply just the sparse uses. IDs are allocated after filtering and
    /// in the same order as a reader encounters the surviving definitions.
    fn bind(
        &mut self,
        mut ready: Ready,
        patches: &[Patch],
        signatures: &[Signature],
    ) -> Result<BodyParts, String> {
        let parts = &mut ready.parts;
        for patch in &patches[ready.patches] {
            match *patch {
                Patch::Field(at, lane, name) => {
                    parts.instructions[at as usize].ops[lane as usize].index =
                        self.reference(name)?;
                }
                Patch::Pool(at, name) => {
                    parts.operands[at as usize].index = self.reference(name)?;
                }
                Patch::Call(at, callee) => {
                    parts.instructions[at as usize].ops[0].index = self.symbol(callee)?;
                    let params = self.callee_params(callee)?;
                    arguments(parts, at, params);
                }
                Patch::Signature(at, id) => {
                    let Signature {
                        params,
                        abi,
                        noreturn,
                    } = &signatures[id as usize];
                    let stated = (params.start, params.end - params.start);
                    let params = &self.p.types[params.start as usize..params.end as usize];
                    arguments(parts, at, params);
                    let inst = &mut parts.instructions[at as usize];
                    let facts = (abi.variadic, *noreturn, abi.ret);
                    let first = self.parameters(params, abi.objs)?;
                    self.param_facts(first, stated);
                    let signature = self.signature(first, inst.r#type, facts, (false, false))?;
                    inst.immediate = i64::from(signature);
                }
            }
        }
        Ok(ready.parts)
    }

    fn reference(&mut self, name: Ref) -> Result<u32, String> {
        match name {
            Ref::Data(id) => self.datum(id),
            Ref::Sym(sym) => self.symbol(sym),
        }
    }

    pub(super) fn definitions(&mut self, bodies: Bodies) -> Result<(), String> {
        let Bodies {
            functions,
            modules,
            patches,
            signatures,
            ..
        } = bodies;
        let mut functions = functions.into_iter().peekable();
        let p = self.p;
        for (at, function) in p.functions.iter().enumerate() {
            let body = functions.next_if(|body| body.index == at);
            if p.dead_functions.contains_key(&(at as u32)) {
                continue;
            }
            let symbol = self.function(function)?;
            if let Some(ready) = body {
                let blocks = ready.blocks;
                let parts = self.bind(ready, &patches, &signatures)?;
                self.commit(symbol, blocks, parts)?;
                if function.declare {
                    retain_assembly_function(&mut self.program, symbol, FunctionUnwind::None)
                        .map_err(super::memory)?;
                }
            }
        }
        for module in modules {
            let definition = p.assembly_globals[module.index].asm;
            let parts = self.bind(module, &patches, &signatures)?;
            let Some(assembly) = self.program.assembly.get_mut() else {
                return Err(String::from("module assembly names no template"));
            };
            assembly.globals.push(AssemblyGlobal {
                definition,
                arguments: parts.operands,
                literals: parts.literals,
            });
        }
        Ok(())
    }
}

/// A call literal is read wide, then converted according to the callee's
/// parameter type. A forward call need not know that type when it is built.
fn arguments(parts: &mut BodyParts, at: u32, params: &[Ty]) {
    let call = &parts.instructions[at as usize];
    let first = call.extra_first as usize;
    let operands = &mut parts.operands[first..first + call.extra_count as usize];
    for (arg, &param) in operands.iter_mut().zip(params) {
        if matches!(param, Ty::F32 | Ty::F64)
            && matches!(arg.kind, ValueKind::Integer | ValueKind::Float)
        {
            let bits = &mut parts.literals[arg.index as usize];
            let read = (arg.kind, arg.float_kind, *bits);
            (arg.kind, arg.float_kind, *bits) = values::float_argument(read, Ctx::of(param));
        }
    }
}
