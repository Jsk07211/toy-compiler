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
            AllocArray { amt, .. } => {
                def_set.insert(*id);
                use_set.extend(reaching_defs.get(amt).0);
            }
            Arith { left, right, .. } => {
                def_set.insert(*id);
                use_set.extend(reaching_defs.get(left).0);
                use_set.extend(reaching_defs.get(right).0);
            }
            Call { lhs, args, .. } => {
                if lhs.is_some() {
                    def_set.insert(*id);
                }

                for arg in args {
                    use_set.extend(reaching_defs.get(arg).0);
                }
            }
            Cmp { left, right, .. } => {
                def_set.insert(*id);
                use_set.extend(reaching_defs.get(left).0);
                use_set.extend(reaching_defs.get(right).0);
            }
            Copy { rhs, .. } => {
                def_set.insert(*id);
                use_set.extend(reaching_defs.get(rhs).0);
            }
            Gep { src, idx, .. } => {
                def_set.insert(*id);
                use_set.extend(reaching_defs.get(src).0);
                use_set.extend(reaching_defs.get(idx).0);
            }
            Gfp { src, .. } => {
                def_set.insert(*id);
                use_set.extend(reaching_defs.get(src).0);
            }
            Load { lhs, src } => {
                use_set.extend(reaching_defs.get(lhs).0);
                use_set.extend(reaching_defs.get(src).0);
            }
            Store { dst, op } => {
                use_set.extend(reaching_defs.get(dst).0);
                use_set.extend(reaching_defs.get(op).0);
            }
            _ => {
                def_set.insert(*id);
            }
        }

        // see if the current instruction is useful
        let curr_inst_is_alive = def_set.is_subset(&self.live_defs)
            || inst.is_store()
            || inst.is_gep()
            || inst.is_call();

        if !curr_inst_is_alive {
            use_set.clear();
        }

        // pre = (post ∖ DEF) ∪ USE
        self.live_defs = self.live_defs.intersection(&def_set).copied().collect();
        self.live_defs = self.live_defs.union(&use_set).copied().collect();

        println!("live defs: {:?}", self.live_defs);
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
        let mut analyze = self.clone();
        let mut pre_states = vec![];

        for (line, inst) in bb.insts.iter().enumerate() {
            analyze.curr_inst_id = Some((bb.lbl, line));
            analyze.analyze_inst(inst);
            pre_states.push(analyze.clone());
        }

        analyze.curr_inst_id = Some((bb.lbl, bb.insts.len()));
        let successors = analyze.analyze_term(&bb.term);

        (pre_states, successors)
    }
}
