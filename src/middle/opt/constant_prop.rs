//! Constant folding & propagation optimization.

use to_vec::ToVec;

use super::*;
use crate::middle::analysis::{constant_prop::*, *};
use crate::middle::lir::*;
use crate::Set;

/// The actual optimization pass.
pub fn constant_prop(mut program: Program) -> Program {
    program.functions = program
        .functions
        .iter()
        .map(|(id, f)| {
            let (pre_bb, pre_inst) = analyze(&program, id.clone());
            (id.clone(), constant_prop_func(pre_bb, pre_inst, f))
        })
        .collect();
    program
}

/// Constant propagation optimization for a single function
fn constant_prop_func(
    _pre_bb: Map<Id, Env>,
    pre_inst: Map<InstId, Env>,
    func: &Function,
) -> Function {
    let mut f = func.clone();
    // this set keeps track of the constants used by the function body, you'll
    // need it for emitting the $const instructions.
    let mut consts = Set::new();
    f.body = f
        .body
        .into_iter()
        .map(|(bb, block)| (bb, constant_prop_block(&pre_inst, block, &mut consts)))
        .collect();

    // Eg. x = $arith add _const_3 _const_4 -> x = $copy _const_7
    // So we may have to add _const_7
    todo!("Add const instructions to the entry block.");

    // Delete unreachable code
    let cfg = Cfg::new(&f);
    let mut worklist = vec![id("entry")];
    let mut seen = Set::new();
    while let Some(bb) = worklist.pop() {
        if seen.insert(bb) {
            worklist.extend(cfg.succ(&bb));
        }
    }
    f.body.retain(|bb, _| seen.contains(bb));

    f
}

// Constant propagation for a single block.
//
// The third argument keeps track of the constants used in all the blocks, so
// that we can create the `$const` instructions.
fn constant_prop_block(
    pre_inst: &Map<InstId, Env>,
    mut block: Block,
    consts: &mut Set<i64>,
) -> Block {
    // I suggest defining some helpers here

    for (i, inst) in block.insts.iter_mut().enumerate() {
        let pre = &pre_inst[&(block.lbl, i)];
        let post = &pre_inst[&(block.lbl, i + 1)];

        todo!("rewrite the current instruction");
    }

    // more helpers?

    todo!("rewrite the terminator");

    block
}
