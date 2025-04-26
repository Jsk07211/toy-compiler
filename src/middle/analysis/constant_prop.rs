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
    type Concrete = i32;

    const BOTTOM: Self = V::Bot;

    fn alpha(val: i32) -> Self {
        V::Int(val as i64)
    }

    fn join(&self, rhs: &Self) -> Value {
        todo!()
    }
}

impl AbstractEnv for Env {
    fn join_with(&mut self, rhs: &Self, _block: &Id) -> bool {
        let mut changed = false;
        todo!();
        changed
    }

    fn analyze_inst(&mut self, inst: &Inst) {
        use Inst::*;

        match inst {
            AllocArray { lhs, amt, typ } => todo!(),
            AllocSingle { lhs, typ } => todo!(),
            Arith {
                lhs,
                aop,
                left,
                right,
            } => todo!(),
            Call { lhs, callee, args } => todo!(),
            Cmp {
                lhs,
                rop,
                left,
                right,
            } => todo!(),
            Const { lhs, rhs } => todo!(),
            Copy { lhs, rhs } => todo!(),
            Gep {
                lhs,
                src,
                idx,
                checked,
            } => todo!(),
            Gfp { lhs, src, sid, fld } => todo!(),
            Load { lhs, src } => todo!(),
            Store { dst, op } => todo!(),
        }
    }

    fn analyze_term(&mut self, term: &Terminal) -> Set<Id> {
        match term {
            Terminal::Branch { guard, tt, ff } => todo!("simplify the branch if possible"),
            Terminal::Jump(id) => Set::from([*id]),
            Terminal::Ret(_) => Set::new(),
        }
    }

    fn analyze_bb(&self, bb: &Block) -> (Vec<Self>, Set<Id>) {
        todo!()
    }
}
