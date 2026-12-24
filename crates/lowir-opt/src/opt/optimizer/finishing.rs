//! The last passes over every function, on as many threads as there are.

use super::bit_recurrences_h::BitTablePool;
use super::lowir_instruction_h::SymbolId;
use super::lowir_program_h::{Facts, Phase, Program, SymbolKind};
use super::optimizer_cpp::finish_function;
use super::optimizer_h::{OptimizerOptions, OptimizerStats};
use crate::compat::BadAlloc;
use crate::compat::byte_string::StringError;
use crate::compat::threads::Threads;
use crate::in_turn::{Job, Needs, in_turn};

/// The instructions that keep one thread busy much longer than it takes to
/// give it its copy of the program.
const THREAD_LOAD: usize = 4096;

/// The functions tried ahead of the turn, for each thread.
const AHEAD: usize = 32;

/// How often the threads may start. A function that changes what they share
/// stops them, and each start costs a copy of the program's tables.
const STOPS: usize = 16;

/// What the last passes read about the program and leave as it is.
pub(super) struct Findings<'a> {
    pub(super) options: &'a OptimizerOptions,
    pub(super) sealed: &'a Vec<u8>,
    /// The globals that the late static initialization changed.
    pub(super) moved: Option<&'a Vec<u8>>,
}

/// What finishing a function may change besides its body.
pub(super) struct Finisher<'a> {
    pub(super) program: &'a mut Program,
    pub(super) stats: &'a mut OptimizerStats,
    pub(super) nounwind: &'a mut Vec<u8>,
    pub(super) unwritten: &'a mut Vec<u8>,
    pub(super) return_table_names: &'a mut u32,
    pub(super) bit_tables: BitTablePool,
}

impl Finisher<'_> {
    fn finish(&mut self, findings: &Findings, symbol: SymbolId) -> Result<(), StringError> {
        finish_function(
            self.program,
            symbol,
            self.stats,
            findings.options,
            (self.nounwind, self.unwritten, findings.sealed),
            findings.moved,
            (&mut self.bit_tables, self.return_table_names),
        )
    }

    /// Finishes one function of a phase. False if that has to wait for its
    /// turn; in its turn, if it failed.
    fn visit(&mut self, findings: &Findings, phase: &Phase, place: usize) -> bool {
        let begun = self.program.begin_visit(place as u32..place as u32 + 1);
        let done = begun.is_ok() && self.finish(findings, phase.symbol(place)).is_ok();
        self.program.end_visit(done, &[Facts::default()])
    }
}

/// Finishes every function of the program in the order of the symbols.
pub(super) fn finish_functions(
    mut finisher: Finisher,
    findings: &Findings,
    threads: Threads,
) -> Result<(), StringError> {
    let symbols: Vec<SymbolId> = (0..finisher.program.symbols.len() as u32)
        .filter(|&symbol| is_open(finisher.program, symbol))
        .collect();
    let mut finished = 0;
    for _ in 0..STOPS {
        let load = (symbols[finished..].iter())
            .map(|&symbol| finisher.program.body_of(symbol))
            .map(|body| body.map_or(0, |body| body.instructions.len()));
        let threads = threads.for_load(load.sum(), THREAD_LOAD);
        if threads == Threads::ONE || finished == symbols.len() {
            break;
        }
        let Some(phase) = finisher.program.divide(&symbols, false)? else {
            break;
        };
        let before = finished;
        (finisher, finished) = finish_side_by_side(finisher, findings, &phase, before, threads)?;
        finisher.program.reunite(phase, finished)?;
        if finished == before {
            // The function failed in its turn, for want of memory.
            return Err(BadAlloc.into());
        }
    }
    for &symbol in &symbols[finished..] {
        finisher.finish(findings, symbol)?;
    }
    Ok(())
}

fn is_open(program: &Program, symbol: SymbolId) -> bool {
    let symbol = &program.symbols[symbol as usize];
    symbol.kind == SymbolKind::FunctionDefinition
        && !program.functions[symbol.detail as usize].body.is_null()
}

/// Finishes the functions of the phase from place `from` on, until one has
/// changed what the threads share. Returns how many are finished then.
fn finish_side_by_side<'a>(
    finisher: Finisher<'a>,
    findings: &Findings,
    phase: &Phase,
    from: usize,
    threads: Threads,
) -> Result<(Finisher<'a>, usize), StringError> {
    for place in 0..from {
        phase.pass_over(place, Facts::default());
    }
    let copy = finisher.program.copy_for_thread()?;
    let nounwind = finisher.nounwind.clone();
    let unwritten = finisher.unwritten.clone();
    let (finisher, finished) = in_turn(
        threads,
        Needs::none(phase.visits() - from),
        AHEAD * threads.most(),
        finisher,
        &|hand| {
            // A thread that only settles needs no copy.
            let mut own = None;
            while let Some(job) = hand.next() {
                match job {
                    Job::Try(task) => {
                        let own = own.get_or_insert_with(|| {
                            Some(Copy {
                                program: copy.copy_for_thread().ok()?,
                                stats: OptimizerStats::default(),
                                nounwind: nounwind.clone(),
                                unwritten: unwritten.clone(),
                                return_table_names: 0,
                            })
                        });
                        let made = (own.as_mut())
                            .is_some_and(|own| own.finisher().visit(findings, phase, from + task));
                        hand.tried(task, made);
                    }
                    Job::Settle {
                        task,
                        main: mut finisher,
                        again,
                    } => {
                        let done = !again || finisher.visit(findings, phase, from + task);
                        if done {
                            phase.settle(from + task);
                        }
                        let go_on = !finisher.program.differs_from_copies();
                        hand.settled(task, finisher, done, go_on);
                    }
                }
            }
        },
    );
    Ok((finisher, from + finished))
}

/// A thread's own copies. The names and tables of its own that a function
/// asks for exist only in the function's turn. A thread keeps its copies,
/// and the passes' reused tables, for whichever functions it gets: what one
/// leaves there must not show in the result of another.
struct Copy {
    program: Program,
    stats: OptimizerStats,
    nounwind: Vec<u8>,
    unwritten: Vec<u8>,
    return_table_names: u32,
}

impl Copy {
    fn finisher(&mut self) -> Finisher<'_> {
        Finisher {
            program: &mut self.program,
            stats: &mut self.stats,
            nounwind: &mut self.nounwind,
            unwritten: &mut self.unwritten,
            return_table_names: &mut self.return_table_names,
            bit_tables: BitTablePool::default(),
        }
    }
}
