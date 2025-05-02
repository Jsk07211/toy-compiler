//! Intraprocedural liveness analysis.
//!
//! Remember that this is a backwards analysis!

use std::rc::Rc;

use super::*;

// SECTION: analysis interface

/// The abstract environment.
#[derive(Clone, Debug)]
pub struct Env {
    // Result of reaching definitions analysis (pre sets).
    //
    // You should treat the `Rc` object just like a `Box` you cannot modify.
    reaching_defs: Rc<Map<InstId, super::reaching_defs::Env>>,
    /// the result of this analysis
    pub live_defs: Set<InstId>,
    curr_inst_id: Option<InstId>,
}

impl Display for Env {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{")?;
        self.live_defs
            .iter()
            .try_for_each(|(bb, n)| write!(f, "{bb}.{n}, "))?;
        write!(f, "}}")
    }
}

/// Performs the analysis: use `backward_analysis` to implement this.
pub fn analyze(program: &Program, func: Id) -> (Map<Id, Env>, Map<InstId, Env>) {
    let reaching_defs = Rc::new(super::reaching_defs::analyze(program, func.clone()).1);
    let f = &program.functions()[&func];

    let bottom = Env {
        reaching_defs,
        live_defs: Set::new(),
        curr_inst_id: None,
    };

    backward_analysis(f, &Cfg::new(f), &bottom, &bottom)
}

// SECTION: analysis implementation

impl AbstractEnv for Env {
    fn join_with(&mut self, rhs: &Self) -> bool {
        let size = self.live_defs.len();
        self.live_defs = self.live_defs.union(&rhs.live_defs).copied().collect();

        // Check if new elements were added from the union
        size == self.live_defs.len()
    }

    fn analyze_inst(&mut self, inst: &Inst) {
        use Inst::*;

        let id = self.curr_inst_id.as_ref().unwrap();
        let reaching_defs = &self.reaching_defs.as_ref()[id];

        let mut def_set = Set::new();
        let mut use_set = Set::new();

        match inst {
            AllocArray { lhs, amt, .. } => {
                def_set.insert(lhs);
                use_set.insert(amt);
            }
            AllocSingle { lhs, .. } => {
                def_set.insert(lhs);
            }
            Arith {
                lhs, left, right, ..
            } => {
                def_set.insert(lhs);
                use_set.extend([left, right]);
            }
            Call { lhs, args, .. } => {
                if let Some(lhs) = lhs {
                    def_set.insert(lhs);
                }

                use_set.extend(args);
            }
            Cmp {
                lhs, left, right, ..
            } => {
                def_set.insert(lhs);
                use_set.extend([left, right]);
            }
            Const { lhs, .. } => {
                def_set.insert(lhs);
            }
            Copy { lhs, rhs } => {
                def_set.insert(lhs);
                use_set.insert(rhs);
            }
            Gep { lhs, src, idx, .. } => {
                def_set.insert(lhs);
                use_set.extend([src, idx]);
            }
            Gfp { lhs, src, .. } => {
                def_set.insert(lhs);
                use_set.insert(src);
            }
            Load { lhs, src } => {
                use_set.extend([lhs, src]);
            }
            Store { dst, op } => {
                use_set.extend([dst, op]);
            }
        }

        // see if the current instruction is useful
        // An instruction is useful if one of the following is true:
        // The value it defines is alive: DEF ⊆ post.
        // It has observable side effects:
        //     It is a $store instruction.
        //         It writes to a memory address that could be accessed from outside the function.
        //     It is a $gep instruction with bounds checking.
        //         This is because bounds checking can fail, and out-of-bounds array access should crash the program. Removing $gep instructions would mean that out-of-bounds access becomes undefined behavior (it'd either crash the program or never gets executed).
        //     It is a $call instruction. The callee may perform effects like printing to the console.
        //     It is a terminal.
        let curr_inst_is_alive = todo!();

        todo!("calculate DEF and USE, and then update pre using DEF and USE sets")
    }

    fn analyze_term(&mut self, term: &Terminal) -> Set<Id> {
        use Terminal::*;

        let uses = match term.clone() {
            Branch { guard, .. } => vec![guard],
            Ret(op) => vec![op],
            Jump(_) => vec![],
        };

        let id = self.curr_inst_id.as_ref().unwrap();
        let reaching_defs = &self.reaching_defs.as_ref()[id];

        self.live_defs.remove(id);
        self.live_defs
            .extend(uses.into_iter().flat_map(|x| reaching_defs.get(&x).0));
        Set::new()
    }

    fn analyze_bb(&self, bb: &Block) -> (Vec<Self>, Set<Id>) {
        todo!("the second return value can be just an empty set")
    }
}
