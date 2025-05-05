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

fn get_const_name(n: i64) -> Id {
    if n < 0 {
        id(&format!("_const_neg_{}", n.abs()))
    } else {
        id(&format!("_const_{n}"))
    }
}

/// Constant propagation optimization for a single function
fn constant_prop_func(
    _pre_bb: Map<Id, Env>,
    pre_inst: Map<InstId, Env>,
    func: &Function,
) -> Function {
    let mut f = func.clone();

    // println!("{:?}: {:?}", f.name, f.body);

    // this set keeps track of the constants used by the function body, you'll
    // need it for emitting the $const instructions.
    let mut consts = Set::new();
    f.body = f
        .body
        .into_iter()
        .map(|(bb, block)| (bb, constant_prop_block(&pre_inst, block, &mut consts)))
        .collect();

    // -- FIXME: This entire portion of code is so poorly written --
    let const_locals: Map<Id, Type> = consts
        .iter()
        .map(|&n| (get_const_name(n), Type::int_ty()))
        .collect();
    f.locals.extend(const_locals);

    let const_insts: Vec<Inst> = consts
        .iter()
        .map(|&n| Inst::Const {
            lhs: get_const_name(n),
            rhs: n,
        })
        .collect();

    let bb = f.body.get_mut(&id("entry")).unwrap();
    let insts: Vec<Inst> = bb
        .insts
        .iter()
        .filter(|inst| inst.is_not_const())
        .cloned()
        .collect();
    bb.insts = const_insts;
    bb.insts.extend(insts);
    // -- END FIXME --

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
    /// Checks lhs of inst. If ```σ'[x] = n```, replace inst with const n.
    /// const insts are ignored because they will be removed later.
    ///
    /// This function directly manipulates inst.
    fn replace_inst(inst: &mut Inst, post: &PointwiseEnv<Value>, consts: &mut Set<i64>) {
        use Inst::*;

        let lhs = match inst {
            AllocArray { lhs, .. } => Some(lhs),
            AllocSingle { lhs, .. } => Some(lhs),
            Arith { lhs, .. } => Some(lhs),
            Call { lhs: Some(lhs), .. } => Some(lhs),
            Cmp { lhs, .. } => Some(lhs),
            Copy { lhs, .. } => Some(lhs),
            Gep { lhs, .. } => Some(lhs),
            Gfp { lhs, .. } => Some(lhs),
            Load { lhs, .. } => Some(lhs),
            _ => None,
        };

        if let Some(lhs) = lhs {
            if let Value::Int(n) = post.get(lhs) {
                *inst = Inst::Copy {
                    lhs: *lhs,
                    rhs: get_const_name(n),
                };
                consts.insert(n);
            }
        }
    }

    /// Updates label to a _n label if value is a const n. Also adds const to consts.
    fn update_value(val_id: &mut Id, pre: &PointwiseEnv<Value>, consts: &mut Set<i64>) {
        if let Value::Int(val) = pre.get(val_id) {
            *val_id = get_const_name(val);
            consts.insert(val);
        }
    }

    /// Checks args of an inst. If ```σ[arg] = n```, update inst with const n instead of arg.
    ///
    /// This function directly manipulates inst.
    fn update_inst(inst: &mut Inst, pre: &PointwiseEnv<Value>, consts: &mut Set<i64>) {
        use Inst::*;

        match inst {
            AllocArray { amt, .. } => {
                update_value(amt, pre, consts);
            }
            Arith { left, right, .. } => {
                update_value(left, pre, consts);
                update_value(right, pre, consts);
            }
            Call { args, .. } => {
                for arg in args {
                    update_value(arg, pre, consts);
                }
            }
            Cmp { left, right, .. } => {
                update_value(left, pre, consts);
                update_value(right, pre, consts);
            }
            // Const { lhs, rhs } => todo!(),
            // Copy { lhs, rhs } => todo!(),
            Gep { idx, .. } => {
                update_value(idx, pre, consts);
            }
            // Gfp { lhs, src, sid, fld } => todo!(),
            // Load { lhs, src } => todo!(),
            // Store { dst, op } => todo!(),
            _ => (),
        }
    }

    fn replace_term(term: Terminal, pre: &PointwiseEnv<Value>, consts: &mut Set<i64>) -> Terminal {
        match term {
            Terminal::Branch { guard, tt, ff } => match pre.get(&guard) {
                Value::Top => term,
                Value::Int(0) => Terminal::Jump(ff),
                _ => Terminal::Jump(tt),
            },
            Terminal::Ret(exp) => {
                if let Value::Int(n) = pre.get(&exp) {
                    consts.insert(n);
                    Terminal::Ret(get_const_name(n))
                } else {
                    term
                }
            }
            _ => term,
        }
    }

    for (i, inst) in block.insts.iter_mut().enumerate() {
        let pre = &pre_inst[&(block.lbl, i)];
        let post = &pre_inst[&(block.lbl, i + 1)];

        replace_inst(inst, post, consts);
        update_inst(inst, pre, consts);
    }

    block.term = replace_term(
        block.term,
        &pre_inst[&(block.lbl, block.insts.len())],
        consts,
    );

    block
}
