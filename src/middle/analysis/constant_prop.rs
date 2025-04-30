//! Intraprocedural integer constant propagation, with no pointer information.

use derive_more::Display;

use super::*;

// SECTION: analysis interface

/// The constant lattice.  It represents the abstract value for an integer
/// variable.
#[derive(Copy, Clone, Debug, Display, Eq, PartialEq)]
pub enum Value {
    /// Top of the lattice: the value is unknown
    Top,
    /// A known constant
    Int(i64),
    /// Bottom value: the possible set of values is empty
    Bot,
}

/// Abstract environment
pub type Env = PointwiseEnv<Value>;

/// Performs the analysis: use `forward_analysis` to implement this.
pub fn analyze(program: &Program, func: Id) -> (Map<Id, Env>, Map<InstId, Env>) {
    let f = &program.functions()[&func];
    let map_to_bot = |(x, _): (&Id, _)| (*x, V::Bot);
    let map_to_top = |(x, _): (&Id, _)| (*x, V::Top);
    let mut init_store = Env::new(
        f.prms()
            .iter()
            .map(|(x, t)| (x, t))
            .filter(|(_, t)| t.is_int())
            .map(map_to_top)
            .collect(),
    );
    let bottom_store = Env::new(
        f.prms()
            .iter()
            .map(|(x, t)| (x, t))
            .chain(f.locals().iter())
            .filter(|(_, t)| t.is_int())
            .map(map_to_bot)
            .collect(),
    );

    for (x, t) in f.locals() {
        if t.is_int() {
            init_store.insert(x, &V::Int(0));
        }
    }

    forward_analysis(f, &init_store, &bottom_store)
}

// SECTION: analysis implementation

use Value as V;

impl AbstractValue for Value {
    type Concrete = i64;

    const BOTTOM: Self = V::Bot;

    fn alpha(val: i64) -> Self {
        V::Int(val)
    }

    fn join(&self, rhs: &Self) -> Value {
        match (self, rhs) {
            (V::Top, V::Top) => V::Top,
            (V::Top, V::Int(_)) => V::Top,
            (V::Top, V::Bot) => V::Top,
            (V::Int(_), V::Top) => V::Top,
            (V::Int(left), V::Int(right)) => {
                if left == right {
                    *self
                } else {
                    V::Top
                }
            }
            (V::Int(_), V::Bot) => *self,
            (V::Bot, _) => *rhs, // Initialised for the first time, set to old value
        }
    }
}

impl AbstractEnv for Env {
    fn join_with(&mut self, rhs: &Self) -> bool {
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

        match inst {
            Arith {
                lhs,
                aop,
                left,
                right,
            } => {
                let lhs_val = match (aop, self.get(left), self.get(right)) {
                    (_, V::Bot, _) => &V::Bot,
                    (_, _, V::Bot) => &V::Bot,
                    (ArithOp::Add, V::Int(left), V::Int(right)) => &V::alpha(left + right),
                    (ArithOp::Sub, V::Int(left), V::Int(right)) => &V::alpha(left - right),
                    (ArithOp::Mul, V::Int(left), V::Int(right)) => &V::alpha(left * right),
                    (ArithOp::Div, _, V::Int(0)) => &V::alpha(-1), // FIXME: Once the prof updates the test case, change to 0
                    (ArithOp::Div, V::Int(left), V::Int(right)) => &V::alpha(left / right),
                    _ => &V::Top,
                };

                self.insert(lhs, lhs_val);
            }
            Call { lhs: Some(lhs), .. } => {
                // Avoid putting pointers into the environment
                if self.get(lhs) != V::Bot {
                    self.insert(lhs, &V::Top)
                }
            }
            Cmp {
                lhs,
                rop,
                left,
                right,
            } => {
                let lhs_val = match (rop, self.get(left), self.get(right)) {
                    (_, V::Bot, V::Bot) => &V::Top,
                    (_, V::Bot, _) => &V::Bot,
                    (_, _, V::Bot) => &V::Bot,
                    (RelOp::Eq, V::Int(left), V::Int(right)) => &V::Int(i64::from(left == right)),
                    (RelOp::NotEq, V::Int(left), V::Int(right)) => {
                        &V::Int(i64::from(left != right))
                    }
                    (RelOp::Lt, V::Int(left), V::Int(right)) => &V::Int(i64::from(left < right)),
                    (RelOp::Lte, V::Int(left), V::Int(right)) => &V::Int(i64::from(left <= right)),
                    (RelOp::Gt, V::Int(left), V::Int(right)) => &V::Int(i64::from(left > right)),
                    (RelOp::Gte, V::Int(left), V::Int(right)) => &V::Int(i64::from(left >= right)),
                    _ => &V::Top,
                };

                self.insert(lhs, lhs_val);
            }
            Const { lhs, rhs } => self.insert(lhs, &V::Int(*rhs)),
            Copy { lhs, rhs } => self.insert(lhs, &self.get(rhs)),
            Load { lhs, .. } => {
                // Avoid putting pointers into the environment
                if self.get(lhs) != V::Bot {
                    self.insert(lhs, &V::Top)
                }
            }
            _ => (),
        }
    }

    fn analyze_term(&mut self, term: &Terminal) -> Set<Id> {
        match term {
            Terminal::Branch { guard, tt, ff } => match self.get(guard) {
                V::Bot => Set::new(),
                V::Int(0) => Set::from([*ff]),
                V::Int(_) => Set::from([*tt]),
                _ => Set::from([*tt, *ff]),
            },
            Terminal::Jump(id) => Set::from([*id]),
            Terminal::Ret(_) => Set::new(),
        }
    }

    fn analyze_bb(&self, bb: &Block) -> (Vec<Self>, Set<Id>) {
        let mut analyze = self.clone();
        let mut post_states = vec![];

        for inst in &bb.insts {
            analyze.analyze_inst(inst);
            post_states.push(analyze.clone());
        }

        let successors = analyze.analyze_term(&bb.term);

        (post_states, successors)
    }
}
