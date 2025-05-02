//! Analyses for LIR code.
//!
//!
//! This module defines the overall data flow analysis framework.  See
//! submodules for specific analyses.

use to_vec::ToVec;

use crate::middle::lir::*;
use crate::{Map, Set};
use std::collections::VecDeque;
use std::fmt::Display;

pub mod constant_prop;
pub mod liveness;
pub mod reaching_defs;

#[cfg(test)]
mod tests;

/// Inst IDs: this is just a combination of the basic block ID and the
/// index of the instruction in the block.
pub type InstId = (Id, usize);

/// The control-flow graph *for a function* (abstracted so that we can easily
/// get successors and predecessors and also perform forward analyses on the
/// actual cfg or backwards analyses by reversing the edges to get a backwards
/// cfg).
///
/// Some analyses may use a more refined set of successor edges.
#[derive(Clone, Debug)]
pub struct Cfg {
    /// The entry block
    pub entry: Id,
    /// The exit blocks (blocks with `$ret` instructions).
    pub exits: Set<Id>,
    succ_edges: Map<Id, Set<Id>>,
    pred_edges: Map<Id, Set<Id>>,
}

impl Cfg {
    /// construct a Cfg from the given function's basic blocks.
    pub fn new(function: &Function) -> Self {
        let entry = id("entry");
        let exits = function
            .body
            .iter()
            .filter(|(_, block)| block.term.is_ret())
            .map(|(&id, _)| id)
            .collect();

        let mut succ_edges: Map<Id, Set<Id>> = Map::new();

        // TODO: Will there be any other kinds of nodes without predecessors? Probably not?
        // entry will never have a predecessor
        let mut pred_edges: Map<Id, Set<Id>> = Map::from([(entry, Set::new())]);

        for (&id, bb) in &function.body {
            let successors = match bb.term {
                Terminal::Branch { tt, ff, .. } => Set::from([tt, ff]),
                Terminal::Jump(next) => Set::from([next]),
                Terminal::Ret(_) => Set::new(),
            };

            for succ in &successors {
                if let Some(pred_set) = pred_edges.get_mut(succ) {
                    // Successor has multiple predecessors
                    pred_set.insert(id);
                } else {
                    // First time encountering successor block
                    pred_edges.insert(*succ, Set::from([id]));
                }
            }

            // Each id is only visited once;
            // no need to check if id has been added to succ_edges
            succ_edges.insert(id, successors);
        }

        Cfg {
            entry,
            exits,
            succ_edges,
            pred_edges,
        }
    }

    /// an iterator over the successor edges of bb.
    pub fn succ(&self, bb: &Id) -> impl Iterator<Item = &Id> {
        self.succ_edges[bb].iter()
    }

    /// an iterator over the predecessor edges of bb.
    pub fn pred(&self, bb: &Id) -> impl Iterator<Item = &Id> {
        self.pred_edges[bb].iter()
    }
}

/// An abstract value from an abstract lattice.
///
/// Any abstract domain for a variable implements this.
pub trait AbstractValue: Clone + Display + Eq + PartialEq {
    /// The concrete values we're abstracting.
    ///
    /// This is a generic type, basically.
    type Concrete;

    /// The bottom value of the join semi-lattice.
    const BOTTOM: Self;

    /// The abstraction of a concrete value.
    fn alpha(val: Self::Concrete) -> Self;

    /// The join of two abstract values.
    fn join(&self, rhs: &Self) -> Self;
}

/// The abstract environment (the abstract state) used for any dfa.  It needs to
/// know how to combine with other stores and how to modify itself when
/// processing an instruction or terminal.
pub trait AbstractEnv: Clone {
    /// compute self = self ⊔ rhs
    ///
    /// `block` is the basic block self belongs to.
    ///
    /// Return whether the block has changed as the result of this operation.
    fn join_with(&mut self, rhs: &Self) -> bool;

    /// Transfer function for instructions.  Emulates what an instruction would
    /// do.  Note that this function changes the current state!
    fn analyze_inst(&mut self, inst: &Inst);

    /// Transfer function for terminals.  Emulates what a terminal would do.
    /// Note that this function changes the current state!
    ///
    /// The function also returns the set of successor edges for forward
    /// analyses.  Backward analyses should return an empty set of successors.
    fn analyze_term(&mut self, inst: &Terminal) -> Set<Id>;

    /// Transfer function for basic blocks.
    ///
    /// If this environment is part of a forward analysis, `self` is the pre
    /// state for the basic block, and this function should return all the post
    /// states for all instructions and the terminal in the block.
    ///
    /// If this environment is part of a backward analysis, `self` is the post
    /// state for the basic block, and this function should return all the pre
    /// states for all instructions and the terminal in the block.
    ///
    /// The function also returns the set of successor edges for forward
    /// analyses.  Backward analyses should return an empty set of successors.
    fn analyze_bb(&self, bb: &Block) -> (Vec<Self>, Set<Id>);
}

/// An abstract environment built as a pointwise extension of the abstract
/// domain `A`.  It is a map from variables to abstract values.
///
/// To use this in an analysis, we need to provide the abstract domain `A` for
/// each variable.
#[derive(Clone, Debug)]
pub struct PointwiseEnv<A: AbstractValue> {
    /// Abstract value of each variable.
    pub values: Map<Id, A>,
    /// The instruction that's currently analyzed.  Needed for some analyses.
    pub curr_inst: Option<InstId>,
}

impl<A: AbstractValue> PointwiseEnv<A> {
    fn new(values: Map<Id, A>) -> Self {
        Self {
            values,
            curr_inst: None,
        }
    }

    /// get the value of a variable, or bottom if it isn't present.
    pub fn get(&self, key: &Id) -> A {
        self.values.get(key).unwrap_or(&A::BOTTOM).clone()
    }

    // insert a value for a variable.
    fn insert(&mut self, key: &Id, val: &A) {
        self.values.insert(key.clone(), val.clone());
    }
}

impl<A: AbstractValue> Display for PointwiseEnv<A> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let str = self.values.iter().fold("".to_string(), |acc, (var, val)| {
            if *val == A::BOTTOM {
                acc
            } else {
                format!("{acc}{var} -> {val}\n")
            }
        });
        write!(f, "{str}")
    }
}

// SECTION: intraprocedural dataflow analysis framework

/// Analyze the given function.  Assumes that the function is from a valid
/// program.
///
/// This function starts from the entry, end performs a forward analysis.  It
/// returns:
///
/// (1) the pre state for each basic block
/// (2) the pre state for each instruction
///
/// bottom_state is the bottom value for the abstract state `A`.  You should use
/// it as the starting state for the analysis.
///
/// Hint: You can compute (1) first, then process each block only once to compute
/// (2).
pub fn forward_analysis<A: AbstractEnv>(
    f: &Function,
    entry_state: &A,
    bottom_state: &A,
) -> (Map<Id, A>, Map<InstId, A>) {
    // 1. Create an initial solution that maps entry block → entry state.
    let entry = id("entry");
    let mut pre_insns: Map<InstId, A> = Map::new();
    let mut pre_bbs = Map::from([(entry, entry_state.clone())]);

    // 2. Create a worklist containing entry.
    let mut worklist = vec![entry];

    // 3. Implement the worklist algorithm.
    // Can be either DFS or BFS
    while let Some(bb_id) = worklist.pop() {
        let bb = &f.body[&bb_id];
        let pre_state = pre_bbs[&bb_id].clone();
        let (post_states, successors) = pre_state.analyze_bb(bb);
        let post_term = post_states.last().unwrap_or(&pre_state);

        for next in successors {
            let seen = pre_bbs.contains_key(&next);
            let pre_next = pre_bbs.entry(next).or_insert(bottom_state.clone());

            if pre_next.join_with(post_term) || !seen {
                worklist.push(next);
            }
        }

        // 4. Compute per-instruction pre states.
        let mut pre_states = vec![pre_state];
        pre_states.extend(post_states);

        pre_insns.extend(
            pre_states
                .into_iter()
                .enumerate()
                .map(|(line, state)| ((bb_id, line), state))
                .collect::<Vec<_>>(),
        );
    }

    (pre_bbs, pre_insns)
}

/// Analyze the given function.  Assumes that the function is from a valid
/// program.
///
/// This function starts from the exit block in the CFG (which may have a name
/// other than "exit"), end performs a backward analysis.  It returns:
///
/// (1) the post state for each basic block
/// (2) the post state for each instruction
///
/// bottom_state is the bottom value for the abstract state `A`.  You should use
/// it as the starting state for the analysis.
///
/// Hint: You can compute (1) first, then process each block only once to compute
/// (2).
pub fn backward_analysis<A: AbstractEnv + Display>(
    f: &Function,
    cfg: &Cfg,
    exit_state: &A,
    bottom_state: &A,
) -> (Map<Id, A>, Map<InstId, A>) {
    // 1. Create an initial solution that maps exit block → exit state.
    let mut post_insns: Map<InstId, A> = Map::new();
    let mut post_bbs: Map<Id, A> = cfg
        .exits
        .iter()
        .map(|exit| (*exit, exit_state.clone()))
        .collect();

    // 2. Create a worklist containing exit.
    let mut worklist = cfg.exits.clone().into_iter().to_vec();

    // 3. Implement the worklist algorithm.
    while let Some(bb_id) = worklist.pop() {
        let bb = &f.body[&bb_id];
        let post_state = post_bbs[&bb_id].clone();
        let (pre_states, predecessors) = post_state.analyze_bb(bb);
        let pre_entry = pre_states.first().unwrap_or(&post_state);

        for prev in predecessors {
            let seen = post_bbs.contains_key(&prev);
            let post_prev = post_bbs.entry(prev).or_insert(bottom_state.clone());

            if post_prev.join_with(pre_entry) || !seen {
                worklist.push(prev);
            }
        }

        // 4. Compute per-instruction post states.
        let mut post_states = vec![];
        post_states.extend(pre_states);
        post_states.push(exit_state.clone());

        post_insns.extend(
            post_states
                .into_iter()
                .enumerate()
                .map(|(line, state)| ((bb_id, line), state))
                .collect::<Vec<_>>(),
        );
    }

    (post_bbs, post_insns)
}
