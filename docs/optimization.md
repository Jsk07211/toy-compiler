# Optimization

**You need to have a working compiler for autograder tests.  The local tests do
not depend on other assignments.**

For this assignment, you need to implement the following analyses and
optimizations:
- Constant propagation optimization, which needs:
  - Constant propagation analysis.
- Dead store elimination, which needs the following analyses:
  - Reaching definitions, and
  - Liveness.

## New things in the repo

- There is a new binary named `analyze`.  It allows you to run the analysis of
  your choice and print the results.  I will upload my solution for this to
  griffin by Monday.
- There are two modules under `middle`:
  - `analysis` module contains all analyses and some basic tests.
  - `opt` module contains all optimizations and some basic tests.
  
## Running analyses

See previous assignments for using `cargo run`.

You can run an analysis via: `cargo run --bin analyze -- my_program.lir
analysis_name`.  Run the `analyze` binary to see the analysis names.

## Running optimizations

Your compiler now takes a `-O` flag for optimizations.  You can give it multiple
times to run multiple optimization passes in a row.  For example, the following
command runs the front end, then constant propagation, then dead store
elimination, and then the backend:

```
cargo run --bin cflat -- foo.cb -O const-prop -O dse
```

You will most likely input and output only LIR files for most tests, in which
case only the LIR parser and the optmization passes are run.
  
## Outputting the control flow graph

If you give `dot` as the output format, then the compiler will use your
implementation of `Cfg::new` to output the CFG as a graph.  You need to install
Graphviz to turn this graph to a PDF (graphviz is already installed on
`griffin`, and you can install it easily on Linux or macOS from the usual
package repositories).  Here is an example invocation:

```
# run your compiler
cargo run --bin cflat -- test.lir -o dot > test.dot
# run graphviz to convert the .dot file to .pdf
dot -Tpdf test.dot -o test.pdf
```

In this example, the control flow graph is ultimately outputted to a file named
`test.pdf` that you can view using your usual PDF reader.

**The forward edges are solid black, the back edges are dashed gray in the
graph.**

## Recommended steps

First, understand the whole assignment.

1. Go through the lecture notes and do the exercises.
2. Familiarize yourself with the project structure.
3. Read `analysis.rs`.
4. Look at the entry point of each optimization and one of the analyses.

Then, I recommend the following order:
- You need to implement `Cfg::new` first.  **There are no test cases, just print
  the CFG out on a few test programs to make sure you got it right.**  See "how
  to run your compiler" for how to output the `.dot` files for the CFG once you
  implement `Cfg::new`.
- `forward_analysis`
- constant propagation analysis
  (although this is potentially the longest, it could be the most intuitive).
- reaching definitions analysis.
- liveness analysis.
- Implement optimizations:
   - dead store elimination: this is a much simpler optimization to implement.
   - constant propagation.

## Helpers available to you

- `alpha` is the function you can use to create an abstract value from a
  constant value.
- There are lots of helpers to cover in `analysis.rs`.  Please go through them.
- Specifically, `Cfg` class allows you to navigate basic blocks in the control
  flow graph.  You need to implement `Cfg::new` first.

## Abstract domain operations

In all assignments except inlining, you need to implement some analyses.  All of
these analyses have a common structure:

- `join_with` implements the join operation of the lattice. `a.join_with(b);`
  computes the assignment `a = a ⊔ b` effectively.  The implementation of this
  function is similar among different domains.
- `analyze_inst` implements the action of an instruction (computing post state
  from the pre state, or vice versa).
- `analyze_term` implements the action of an instruction (computing post state
  from the pre state, or vice versa).
- `analyze_bb` uses `analyze_inst` and `analyze_term`.  **There are only 2
  possible implementations for analyze_bb: one for all forward analyses, and the
  other for all backward analyses.**
  
## Constant lattice

See the in-class exercise and lecture notes for the exact operations.

For each instruction:
- get the values of the operands from the pre state.
- update the left-hand side in the post state.

For the following instructions, the left-hand side/destination should always be
⊤ (if the `lhs` is an int):
- `$call` family of instructions
- `$load`

In the initial state for entry, all **integer-typed** locals are mapped to 0,
and all **integer-typed** parameters are mapped to ⊤.  The analysis does not
carry around non-integers, so you can safely ignore any instructions that
produce non-integer values.

### Arithmetic & comparison operations:

- if one of the inputs is ⊥, the result is ⊥.
- if one of the inputs is ⊤ (and neither input is ⊥), the result is ⊥.
- otherwise, do the operation over constants.
- **Division by constant zero results in -1.**
  
## Reaching definitions lattice

- Lattice elements are sets of instruction IDs (where each value is defined)
  **for each variable**.
- The join operation is set union.
- The initial state maps all variables to empty set.

For each instruction:
- update the definition set of the left-hand side.
  
## Liveness lattice

- **This is a backward analysis.**
- Lattice elements are sets of instruction IDs (where each value is defined).
  **There is only one set as the whole state at a program point.**
- The join operation is set union.
- The initial state is the empty set.

For each instruction:
- get the post state.
- remove the definition for the current instruction (the variable on the
  left-hand side of `=`).
- add the reaching definitions for all operands of the current instruction.

Caution:
- `$store` does not define a variable, and uses all its arguments.

## Tips & gotchas

Getting started with the DFA framework is a bit daunting at first.  You need to
implement a whole domain and `forward_analysis` before you can get any results.
I recommend starting with `join_with`, then working through the `analyze_XXX`
methods.  Then, you can implement `forward_analysis`.

I recommend thoroughly testing an analysis pass before moving on to the analysis
that uses it, or to the optimization.

`join_with` does the exact same thing on all pointwise environments (so its
implementation is the same for constant propagation and reaching definitions).

`collapsed_eq!` is just like `assert_eq!` but it ignores whitespace.

## Test cases

You are given some basic test cases and example programs (as some of the test
cases).  The autograder will have more tests including end-to-end tests.  All
tests will check if the LIR code produced by your optimizations (or facts
calculated by your analyses) are identical to the reference implementation.
