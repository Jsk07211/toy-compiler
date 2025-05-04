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

    // println!("defs: {reaching_defs:#?}");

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
        self.live_defs.extend(&rhs.live_defs);

        // Check if new elements were added from the union
        size != self.live_defs.len()
    }

    fn analyze_inst(&mut self, inst: &Inst) {
        use Inst::*;

        let id = self.curr_inst_id.as_ref().unwrap();
        let reaching_defs = &self.reaching_defs.as_ref()[id];

        let mut uses = match inst {
            AllocArray { amt, .. } => vec![amt],
            Arith { left, right, .. } => vec![left, right],
            Call { args, .. } => args.iter().by_ref().collect(),
            Cmp { left, right, .. } => vec![left, right],
            Copy { rhs, .. } => vec![rhs],
            Gep { src, idx, .. } => vec![src, idx],
            Gfp { src, .. } => vec![src],
            Load { lhs, src } => vec![lhs, src],
            Store { dst, op } => vec![dst, op],
            _ => vec![],
        };

        // see if the current instruction is useful
        let curr_inst_is_alive =
            self.live_defs.contains(id) || inst.is_store() || inst.is_gep() || inst.is_call();

        if !curr_inst_is_alive {
            uses.clear();
        }

        // pre = (post ∖ DEF) ∪ USE
        self.live_defs.remove(id);
        self.live_defs
            .extend(uses.into_iter().flat_map(|x| reaching_defs.get(x).0));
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

        analyze.curr_inst_id = Some((bb.lbl, bb.insts.len()));
        analyze.analyze_term(&bb.term);

        let mut pre_states = vec![analyze.clone()];

        for (line, inst) in bb.insts.iter().enumerate().rev() {
            analyze.curr_inst_id = Some((bb.lbl, line));
            analyze.analyze_inst(inst);
            pre_states.push(analyze.clone());
        }

        // Analyzed in reverse, restore order
        pre_states.reverse();

        (pre_states, Set::new())
    }
}
