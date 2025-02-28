# Parser

**You need to have a working lexer before you can actually test anything in this
assignment.**

For this assignment, you need to implement everything under the `front::parse`
module.  You can test the compiler using the following output options (`-o` flags):
- `ast` should print the AST like a Rust data structure printed via the `Debug` trait.
- `ast-json` should print the AST as a JSON file.
- `source` should pretty-print the program (like `rustfmt`) based on the AST.

## The grammar

- See the course website for the C♭ grammar.
- See `front::ast` for how the AST is represented in Rust.

## Scope of the assignment

- My implementation is ~400 LoC.  I expect yours to take around the
  same amount.
- You need to read ~1k LoC to be familiar with the data structures and the APIs
  you are given.

## The entry point of the parser

The main function of the parser is the `parse` function, which immediately calls
`parse_program`.  `parse_program` is the entry point of your recursive-descent
parser implementation.

## Recommended steps

1. Convert the C♭ grammar to LL(1).  This is already homework.
2. Read the helpers given in `parse.rs`.
3. Read the AST definition in `ast.rs`.
4. Create parser functions for each nonterminal in your grammar, just like how
   we did in the in-class examples.  For example, to parse a `foo` and to return
   a `Foo` AST node on success, you'd create a function like:
   ```
   fn parse_foo(_parser: &mut Parser) -> Result<Foo, ParseError>
   ```
   As you factorize the grammar, you may need to return parts of an AST node
   from a parser (a `parse_...` function).  You can use tuples to return
   multiple values.
5. Implement the parsers top-down if you want to navigate building the parser
   using my tests.  If you are following this, you may need to put dummy parsers
   to make progress (e.g., have `expr` parse just a variable at first, then fill
   in later).  You can implement them bottom-up if you write your own tests.  As
   I don't know how your grammar looks, I cannot directly provide you test
   cases.
6. You will need to write lots of test cases to make sure your parser works
   properly.  If you make them whole programs, you can use my compiler on
   `griffin` to calculate the expected output.

## Correctness criteria

On a syntactically valid program, your parser must return the correct AST.
  * With the precedence and associativity rules, there is only one way to build
    the AST.
  * The parser must succeed even if the program is semantically invalid.
  
On a syntactically invalid program, your parser must return a parse error.  I
will not check if the parse error is useful or if it points to the right token
(that somewhat depends on how you factorize your grammar), but making the parse
errors useful will help you in the long run: you will write C♭ programs as test
inputs in later assignments, and your parser will parse those programs.

## Test cases

In addition to the randomly generated tests, the autograder will also have
hidden handwritten tests for this assignment.  For the hidden tests, you will
see only the name of the test as a hint.
