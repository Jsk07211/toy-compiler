# Lexer

For this assignment, you need to implement everything under the `front::lex`
module.  You can test the compiler using the `-o tokens` flag.

When you are done, the compiler should be able to print each lexeme on its own
line after lexing the whole input.

My implementation (for the parts you need to fill in) is ~90 lines of code.  So,
I expect this to be the smallest assignment among the compiler assignments.

## Lexemes, whitespace, comments

See the C♭ syntax page on the course website for all the lexemes and the regexes
for non-literal lexemes as well as whitespace and comments.

### Names of symbol lexemes


| Lexeme | Token        |
|--------|--------------|
| `:`    | Colon        |
| `;`    | Semicolon    |
| `,`    | Comma        |
| `->`   | Arrow        |
| `&`    | Ampersand    |
| `+`    | Plus         |
| `-`    | Dash         |
| `*`    | Star         |
| `/`    | Slash        |
| `==`   | Equal        |
| `!=`   | NotEq        |
| `<`    | Lt           |
| `<=`   | Lte          |
| `>`    | Gt           |
| `>=`   | Gte          |
| `.`    | Dot          |
| `=`    | Gets         |
| `(`    | OpenParen    |
| `)`    | CloseParen   |
| `[`    | OpenBracket  |
| `]`    | CloseBracket |
| `{`    | OpenBrace    |
| `}`    | CloseBrace   |
| `?`    | QuestionMark |


## Tips

Here is the rough order of implementation I suggest:

1. Port over the structure from the smol lexer.
   - If you missed that lecture, first implement a lexer for 1 symbol, then extend it to multiple symbols with whitespace support.
2. Add support for block comments.
3. Add ambiguity resolution.
4. Add support for handling unclosed comments.

## Differences from the in-class lexer

The C♭ lexer is closer to a real-world programming language and it has a few
other differences from the smol lexer:
- You need to resolve ambiguity using the strategies discussed in class.
- Unclosed comments should result in an error token.
- We now have C-style block comments (`/* ... */`).

For C-style comments, I recommend using the non-greedy repetition operator from
the `regex` library.

Especially for unclosed comments, I recommend using regex101.com for some
experimentation.  Make sure you set the regex syntax to Rust if you use that
website.
