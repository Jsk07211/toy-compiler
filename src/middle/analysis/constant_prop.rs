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
            (Value::Bot, _) => Value::Bot,
            (_, Value::Bot) => Value::Bot,
            (Value::Top, _) => Value::Top,
            (_, Value::Top) => Value::Top,
            (Value::Int(x), Value::Int(y)) => {
                if x == y {
                    *rhs
                } else {
                    Value::Top
                }
            }
        }
    }
}

impl AbstractEnv for Env {
    fn join_with(&mut self, rhs: &Self) -> bool {
        let mut changed = false;

        for (id, val) in &rhs.values {
            if val != &self.get(id) {
                changed = true;
                self.insert(id, val);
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
                    (_, Value::Bot, _) => &Value::Bot,
                    (_, _, Value::Bot) => &Value::Bot,
                    (ArithOp::Add, Value::Int(left), Value::Int(right)) => {
                        &Value::alpha(left + right)
                    }
                    (ArithOp::Sub, Value::Int(left), Value::Int(right)) => {
                        &Value::alpha(left - right)
                    }
                    (ArithOp::Mul, Value::Int(left), Value::Int(right)) => {
                        &Value::alpha(left * right)
                    }
                    (ArithOp::Div, Value::Int(left), Value::Int(right)) => {
                        &Value::alpha(left / right)
                    }
                    (ArithOp::Div, _, Value::Int(0)) => &Value::alpha(0),
                    (ArithOp::Div, Value::Int(0), _) => &Value::alpha(0),
                    _ => &Value::Top,
                };

                self.insert(lhs, lhs_val);
            }
            Call { lhs: Some(lhs), .. } => self.insert(lhs, &Value::Top),
            Cmp {
                lhs,
                rop,
                left,
                right,
            } => {
                let lhs_val = match (rop, self.get(left), self.get(right)) {
                    (_, Value::Bot, _) => &Value::Bot,
                    (_, _, Value::Bot) => &Value::Bot,
                    (RelOp::Eq, Value::Int(left), Value::Int(right)) => {
                        &Value::Int(i64::from(left == right))
                    }
                    (RelOp::NotEq, Value::Int(left), Value::Int(right)) => {
                        &Value::Int(i64::from(left != right))
                    }
                    (RelOp::Lt, Value::Int(left), Value::Int(right)) => {
                        &Value::Int(i64::from(left < right))
                    }
                    (RelOp::Lte, Value::Int(left), Value::Int(right)) => {
                        &Value::Int(i64::from(left <= right))
                    }
                    (RelOp::Gt, Value::Int(left), Value::Int(right)) => {
                        &Value::Int(i64::from(left > right))
                    }
                    (RelOp::Gte, Value::Int(left), Value::Int(right)) => {
                        &Value::Int(i64::from(left >= right))
                    }
                    _ => &Value::Top,
                };

                self.insert(lhs, lhs_val);
            }
            Const { lhs, rhs } => self.insert(lhs, &Value::alpha(*rhs)),
            Copy { lhs, rhs } => self.insert(lhs, &self.get(rhs)),
            Load { lhs, .. } => self.insert(lhs, &Value::Top),
            _ => (),
        }
    }

    fn analyze_term(&mut self, term: &Terminal) -> Set<Id> {
        match term {
            Terminal::Branch { guard, tt, ff } => match self.get(guard) {
                Value::Bot => Set::new(),
                Value::Int(0) => Set::from([*ff]),
                Value::Int(1) => Set::from([*tt]),
                _ => Set::from([*tt, *ff]),
            },
            Terminal::Jump(id) => Set::from([*id]),
            Terminal::Ret(_) => Set::new(),
        }
    }

    fn analyze_bb(&self, bb: &Block) -> (Vec<Self>, Set<Id>) {
        todo!()
    }
}
