# Lowering

**You need to have a working lexer and parser before you can actually test
anything in this assignment.**

For this assignment, you need to implement everything under the `front::lower`
module.  You can test the compiler using the following output options (`-o` flag):
- `lir` should print the LIR in the human-readable format we used in class.
- `lir-json` should print the LIR as a JSON file.
- `source` should pretty-print the program (like `rustfmt`) based on the AST.

If you want, you can generate a `.astj` file from my compi

## New things in the repo

- There is now a `vm` binary that can run LIR programs.  So, you need to specify
  which binary you're going to run when using `cargo run`.  See the help message
  for `vm` for how to use it.
  
## Compiling to and running LIR programs

Suppose we the following C♭ program in `fact.cb`:

```
extern print_num : (int) -> int;

fn main() -> int {
  let fact: int, x: int;
  fact = 1;
  x = 10;
  while x > 0 {
    fact = fact * x;
    x = x - 1;
  }
  print_num(fact);
  return 0;
}
```

To compile it to an LIR program named `fact.lir` using your compiler, you can run:

```
cargo run --bin cflat -- fact.cb -o lir > fact.lir
```

To run the resulting program under the VM, you can run:

```
cargo run --bin vm -- fact.lir
```

The second command should result in the following output:

```
3628800
The program exited with return code 0.
```

## Externs supported by the VM

The VM supports the following external functions:
- `read_num : () -> int` reads a number from the input.  Under the VM, you need
  to explicitly give an input file to read the number from.
- `print_num : (int) -> int` prints a number to the standard output.

## Recommended steps

1. Go through the lecture notes on LIR and lowering, as well as the tablet notes.
2. Read `lir.rs` and the LIR notes side-by-side.
3. Implement the helpers in `lower.rs` (methods of the `Lower` class).
4. Implement the `lower` function (the entry point to lowering):
   1. Implement lowering for structs, externs, and global function pointers.
   2. Implement the rest of the `lower` function by calling other functions in
      the module.
5. Implement `create_cfg`.
6. Implement the simplest cases that allows you to do some testing:
   - Implement the `Return` case in `lower_stmt`.
   - Implement the `Const` case of `eval_exp`.  This will require you to pool
     constants and add `$const` instructions to the beginning of the program.
     The details of the construction are tested only by the autograder.
   - Implement the variable case of the `Val` case of `eval_exp`.
   After implementing these, you should be able to pass the first few tests.
7. Implement the rest (`lower_stmt` and `lower_exp`).  You can guide yourself
   through the test cases.
8. You will need to write lots of test cases to make sure your lowering engine
   works properly.  If you make them whole programs, you can use my compiler on
   `griffin` to calculate the expected output.  You can run the programs using
   the `vm` binary there too.

## Correctness criteria

I will test your compiler on only **semantically valid** C♭ programs from this
assignment on.  So, you can assume that all variables are defined, and
everything is well-typed, etc. (see the validation page on the website).

I will mainly test your compiler based on the correctness of each test case.
Your compiler's output has to finish within executing 1 million instructions per
test case.  This is for handling potential infinite loops in your programs.

There will be other tests checking how you generate specific instructions,
e.g. `$const`.  If you don't follow the specification for those, you'll fail
those tests.

## Test cases

You are given some basic test cases and example programs (as some of the test
cases).  The autograder will have some hidden test cases in addition to those.
There won't be any randomly-generated tests for this assignment.
