//! Tests for the risc-v backend

use super::*;
use crate::middle::lir;
use lir::id;

mod code_gen_tests;
mod common_tests;

// SECTION: helpers
//
// These helpers are for running the backend and for getting parts of the
// program commonly checked by the tests

// Parses given LIR program and runs initial codegen
fn initial_codegen(program_text: &str) -> Program<InfiniteRegister> {
    gen_code(
        &program_text
            .parse::<lir::Program>()
            .expect("The input program is malformed"),
    )
    .unwrap()
}

// Parses given LIR program and runs the whole backend with the given register
// allocator.
fn codegen<RegAlloc: FnOnce(Program<InfiniteRegister>) -> Program<PhysicalRegister>>(
    reg_alloc: RegAlloc,
    program_text: &str,
) -> String {
    gen_asm(&reg_alloc(initial_codegen(program_text)))
}

// Take non-comment instructions from an instruction sequence.
//
// This function is used so that adding comments in the output program does not
// affect test results.
fn take_non_comment<R: Register>(insns: &[Instruction<R>]) -> Vec<Instruction<R>> {
    insns
        .iter()
        .filter(|i| !matches!(i, Instruction::Comment(..)))
        .cloned()
        .collect()
}

// Get instructions in the entry block of the given function. This helper is
// used for tests that deal with only a single basic block.
fn entry_insns<'a, R: Register>(program: &'a Program<R>, func: &Id) -> &'a [Instruction<R>] {
    &program
        .functions
        .get(func)
        .expect("function is not defined")
        .basic_blocks[&id("entry")]
        .instructions
}
