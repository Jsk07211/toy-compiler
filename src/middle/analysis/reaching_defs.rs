//! Intraprocedural reaching definitions analysis.

use super::*;

// SECTION: analysis interface

/// The powerset lattice.  It represents the definitions
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Value(pub Set<InstId>);

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{")?;
        self.0
            .iter()
            .try_for_each(|(bb, n)| write!(f, "{bb}.{n}, "))?;
        write!(f, "}}")
    }
}

/// Abstract environment
pub type Env = PointwiseEnv<Value>;

/// Performs the analysis: use `forward_analysis` to implement this.
pub fn analyze(program: &Program, func: Id) -> (Map<Id, Env>, Map<InstId, Env>) {
    let f = &program.functions()[&func];

    let init_store = Env::new(Map::new());

    forward_analysis(f, &init_store, &init_store)
}

// SECTION: analysis implementation

impl AbstractValue for Value {
    type Concrete = InstId;

    const BOTTOM: Self = Value(Set::new());

    fn alpha(def: InstId) -> Self {
        Value(Set::from([def]))
    }

    fn join(&self, rhs: &Self) -> Value {
        // FIXME: I just took their unions?
        Value(self.0.union(&rhs.0).copied().collect())
    }
}

impl AbstractEnv for Env {
    fn join_with(&mut self, rhs: &Self) -> bool {
        // todo!("this is pretty much same as const prop");
        let mut changed = false;

        for (id, prev_val) in &rhs.values {
            let curr_val = &self.get(id);
            let new_val = &curr_val.join(prev_val);

            if new_val != &self.get(id) {
                changed = true;
                self.insert(id, new_val);
            }
        }

        changed
    }

    fn analyze_inst(&mut self, inst: &Inst) {
        use Inst::*;
        todo!()
        // match inst {
        //     AllocArray { lhs, amt, typ } => todo!(),
        //     AllocSingle { lhs, typ } => todo!(),
        //     Arith {
        //         lhs,
        //         aop,
        //         left,
        //         right,
        //     } => todo!(),
        //     Call {
        //         lhs: Some(lhs),
        //         callee,
        //         args,
        //     } => todo!(),
        //     Cmp {
        //         lhs,
        //         rop,
        //         left,
        //         right,
        //     } => todo!(),
        //     Const { lhs, rhs } => todo!(),
        //     Copy { lhs, rhs } => todo!(),
        //     Gep {
        //         lhs,
        //         src,
        //         idx,
        //         checked,
        //     } => todo!(),
        //     Gfp { lhs, src, sid, fld } => todo!(),
        //     Load { lhs, src } => todo!(),
        //     _ => (),
        // }
    }

    fn analyze_term(&mut self, term: &Terminal) -> Set<Id> {
        // terminals have no effect for reaching defs
        match term {
            Terminal::Branch { guard: _, tt, ff } => Set::from([*tt, *ff]),
            Terminal::Jump(id) => Set::from([*id]),
            Terminal::Ret(_) => Set::new(),
        }
    }

    fn analyze_bb(&self, bb: &Block) -> (Vec<Self>, Set<Id>) {
        use Inst::*;

        let mut analyze = self.clone();
        let mut post_states = vec![];

        for (line, inst) in bb.insts.iter().enumerate() {
            // FIXME: Do I need to call analyze_inst?
            // analyze.analyze_inst(inst);

            let assignment = match inst {
                AllocArray { lhs, .. } => Some(lhs),
                AllocSingle { lhs, .. } => Some(lhs),
                Arith { lhs, .. } => Some(lhs),
                Call { lhs: Some(lhs), .. } => Some(lhs),
                Cmp { lhs, .. } => Some(lhs),
                Const { lhs, .. } => Some(lhs),
                Copy { lhs, .. } => Some(lhs),
                Gep { lhs, .. } => Some(lhs),
                Gfp { lhs, .. } => Some(lhs),
                Load { lhs, .. } => Some(lhs),
                _ => None,
            };

            if let Some(lhs) = assignment {
                analyze.insert(lhs, &Value::alpha((bb.lbl, line)));
            }

            post_states.push(analyze.clone());
        }

        let successors = analyze.analyze_term(&bb.term);

        (post_states, successors)
    }
}
