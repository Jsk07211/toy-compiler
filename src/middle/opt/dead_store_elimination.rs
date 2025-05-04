//! Dead store elimination.

use super::*;

use crate::middle::analysis::{liveness::*, *};
use crate::middle::lir::*;
use crate::Set;

/// The actual optimization pass.
pub fn dead_store_elim(mut program: Program) -> Program {
    program.functions = program
        .functions
        .iter()
        .map(|(id, f)| {
            let (post_bb, post_inst) = analyze(&program, id.clone());
            (id.clone(), dse_func(post_bb, post_inst, f))
        })
        .collect();
    program
}

/// Dead store elimination for a single function
fn dse_func(_post_bb: Map<Id, Env>, post_inst: Map<InstId, Env>, func: &Function) -> Function {
    // todo!("remove unused variables")

    let mut func = func.clone();

    // dead store elimination
    for block in func.body.values_mut() {
        use Inst::*;

        block.insts = std::mem::take(&mut block.insts)
            .into_iter()
            .enumerate()
            .filter(|(i, inst)| {
                let inst_id = (block.lbl, *i);
                todo!("check if this variable is a dead store, keep it if it is not")
            })
            .map(|(_, inst)| inst)
            .collect();
    }

    // Eg. x = $arith add _const_3 _const_4 -> x = $copy _const_7
    // So we could remove _const_3 and _const_4
    let live_vars = live_vars(&func);
    todo!("remove variables that are not mentioned in the body");

    func
}

// Return variables that are mentioned anywhere in the function body
fn live_vars(func: &Function) -> Set<Id> {
    fn vars_in_inst(i: &Inst) -> Vec<&Id> {
        use Inst::*;

        match i {
            AllocArray { lhs, amt, .. } => vec![lhs, amt],
            AllocSingle { lhs, .. } => vec![lhs],
            Arith {
                lhs, left, right, ..
            } => vec![lhs, left, right],
            Call { lhs, args, .. } => {
                let mut vars: Vec<&Id> = args.iter().collect();

                if let Some(lhs) = lhs {
                    vars.push(lhs);
                }

                vars
            }
            Cmp {
                lhs, left, right, ..
            } => vec![lhs, left, right],
            Const { lhs, .. } => vec![lhs],
            Copy { lhs, rhs } => vec![lhs, rhs],
            Gep { lhs, src, idx, .. } => vec![lhs, src, idx],
            Gfp { lhs, src, .. } => vec![lhs, src],
            Load { lhs, src } => vec![lhs, src],
            Store { dst, op } => vec![dst, op],
        }
    }

    fn vars_in_term(t: &Terminal) -> Option<&Id> {
        use Terminal::*;

        match t {
            Branch { guard, .. } => Some(guard),
            Ret(exp) => Some(exp),
            _ => None,
        }
    }

    let mut vars: Set<Id> = Set::new();
    for bb in func.body.values() {
        for inst in &bb.insts {
            vars.extend(vars_in_inst(inst));
        }

        if let Some(var) = vars_in_term(&bb.term) {
            vars.insert(*var);
        }
    }

    vars
}
