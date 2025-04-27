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
        Value(todo!())
    }
}

impl AbstractEnv for Env {
    fn join_with(&mut self, rhs: &Self, _block: &Id) -> bool {
        let mut changed = false;
        todo!("this is pretty much same as const prop");
        changed
    }

    fn analyze_inst(&mut self, inst: &Inst) {
        use Inst::*;
        todo!()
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
        todo!("this is same as const prop")
    }
}
