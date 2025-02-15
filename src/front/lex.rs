//! lexing for cflat.

use std::ops::Range;
use TokenKind::*;
use regex::Regex;

// SECTION: public interface

/// lex the input to create a token stream, using a copy of the input.
pub fn lex(input: &str) -> LexedString {
    lex_into(input.to_string())
}

/// lex the input to create a token stream, taking ownership of the input.
pub fn lex_into(input: String) -> LexedString {
    let mut _lexer = Lexer::new(&input);

    todo!()
}

/// an input string with its token stream, post-lexing.
#[derive(Clone, Debug, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize)]
pub struct LexedString {
    input: String,
    // we have to use Range<usize> as the span of the lexeme in `input` instead
    // of using &str as the lexeme directly because we can't have &str into the
    // `input` field of the same struct.
    tokens: Vec<(TokenKind, std::ops::Range<usize>)>,
}

/// an iterator over the tokens/lexemes in a LexedString. returns a sequence of
/// (Token, &str) pairs where the &str is the lexeme associated with the Token.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct LexIter<'a> {
    stream: &'a LexedString,
    index: usize,
}

/// the different kinds of tokens.
#[derive(
    Copy,
    Clone,
    Debug,
    Eq,
    PartialEq,
    PartialOrd,
    Ord,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    derive_more::Display,
)]
#[allow(missing_docs)]
pub enum TokenKind {
    #[display("error")]
    /// represents a contiguous series of lexing errors
    Error,
    #[display("num")]
    Num,
    #[display("id")]
    Id,
    #[display("int")]
    Int,
    #[display("struct")]
    Struct,
    #[display("nil")]
    Nil,
    #[display("break")]
    Break,
    #[display("continue")]
    Continue,
    #[display("return")]
    Return,
    #[display("if")]
    If,
    #[display("else")]
    Else,
    #[display("while")]
    While,
    #[display("new")]
    New,
    #[display("let")]
    Let,
    #[display("extern")]
    Extern,
    #[display("fn")]
    Fn,
    #[display("and")]
    And,
    #[display("or")]
    Or,
    #[display("not")]
    Not,
    #[display(":")]
    Colon,
    #[display(";")]
    Semicolon,
    #[display(",")]
    Comma,
    #[display("->")]
    Arrow,
    #[display("&")]
    Ampersand,
    #[display("+")]
    Plus,
    #[display("-")]
    Dash,
    #[display("*")]
    Star,
    #[display("/")]
    Slash,
    #[display("==")]
    Equal,
    #[display("!=")]
    NotEq,
    #[display("<")]
    Lt,
    #[display("<=")]
    Lte,
    #[display(">")]
    Gt,
    #[display(">=")]
    Gte,
    #[display(".")]
    Dot,
    #[display("=")]
    Gets,
    #[display("(")]
    OpenParen,
    #[display(")")]
    CloseParen,
    #[display("[")]
    OpenBracket,
    #[display("]")]
    CloseBracket,
    #[display("{{")]
    OpenBrace,
    #[display("}}")]
    CloseBrace,
    #[display("?")]
    QuestionMark,
}

// SECTION: trait impls

impl LexedString {
    /// create an iterator over the LexedString.
    pub fn iter(&self) -> LexIter<'_> {
        LexIter {
            stream: self,
            index: 0,
        }
    }

    /// number of tokens in the stream.
    pub fn len(&self) -> usize {
        self.tokens.len()
    }

    /// whether the stream is empty.
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// returns the (row, column) location of the token at the provided index.
    /// `idx` must be a valid token index.
    pub fn get_loc(&self, idx: usize) -> (usize, usize) {
        assert!(idx < self.tokens.len());
        let &std::ops::Range { start, .. } = &self.tokens[idx].1;

        let (line_start, line_num) =
            self.input
                .chars()
                .enumerate()
                .fold((0usize, 0usize), |acc, (pos, c)| {
                    if pos <= start && c == '\n' {
                        (pos + 1, acc.1 + 1)
                    } else {
                        acc
                    }
                });

        (line_num, start - line_start)
    }

    /// returns the symbol (i.e., input slice) associated with the token at
    /// index `idx` (must be a valid token index).
    pub fn get_symbol(&self, idx: usize) -> String {
        assert!(idx < self.tokens.len());
        self.input[self.tokens[idx].1.clone()].to_string()
    }
}

// allow `for` loops over &LexedString:
//
// ```
// for (tk, lexeme) in &lexed_string { ... }
// ```
impl<'a> IntoIterator for &'a LexedString {
    type Item = (TokenKind, &'a str);
    type IntoIter = LexIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

// an iterator over a LexedString returns a stream of (TokenKind, &str) pairs
// where the &str is the lexeme associated with the token.
impl<'a> Iterator for LexIter<'a> {
    type Item = (TokenKind, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.stream.tokens.len() {
            None
        } else {
            self.index += 1;
            let token = &self.stream.tokens[self.index - 1];
            Some((token.0, &self.stream.input[token.1.clone()]))
        }
    }
}

// SECTION: lexing implementation

struct Lexer<'input> {
    input: &'input str,
    pos: usize,
    // Regex matcher for whitespace and comments
    whitespace: Regex,
    // Regex matcher for each token
    matchers: Vec<(Regex, TokenKind)>,
}

impl<'input> Lexer<'input> {
    fn new(input: &'input str) -> Self {
        // Hint: use multiline regexes for C-style comments.
        // Hint: use a matcher to emit errors for unclosed comments
        let matchers = vec![
            (Regex::new(r"[0-9]+").unwrap(), Num),
            (Regex::new(r"[a-zA-Z_][a-zA-Z0-9_]*").unwrap(), Id),
            (Regex::new(r"int").unwrap(), Int),
            (Regex::new(r"struct").unwrap(), Struct),
            (Regex::new(r"nil").unwrap(), Nil),
            (Regex::new(r"break").unwrap(), Break),
            (Regex::new(r"continue").unwrap(), Continue),
            (Regex::new(r"return").unwrap(), Return),
            (Regex::new(r"if").unwrap(), If),
            (Regex::new(r"else").unwrap(), Else),
            (Regex::new(r"while").unwrap(), While),
            (Regex::new(r"new").unwrap(), New),
            (Regex::new(r"let").unwrap(), Let),
            (Regex::new(r"extern").unwrap(), Extern),
            (Regex::new(r"fn").unwrap(), Fn),
            (Regex::new(r"and").unwrap(), And),
            (Regex::new(r"or").unwrap(), Or),
            (Regex::new(r"not").unwrap(), Not),
            (Regex::new(r":").unwrap(), Colon),
            (Regex::new(r";").unwrap(), Semicolon),
            (Regex::new(r",").unwrap(), Comma),
            (Regex::new(r"->").unwrap(), Arrow),
            (Regex::new(r"&").unwrap(), Ampersand),
            (Regex::new(r"\+").unwrap(), Plus),
            (Regex::new(r"-").unwrap(), Dash),
            (Regex::new(r"\*").unwrap(), Star),
            (Regex::new(r"/").unwrap(), Slash),
            (Regex::new(r"==").unwrap(), Equal),
            (Regex::new(r"!=").unwrap(), NotEq),
            (Regex::new(r"<").unwrap(), Lt),
            (Regex::new(r"<=").unwrap(), Lte),
            (Regex::new(r">").unwrap(), Gt),
            (Regex::new(r">=").unwrap(), Gte),
            (Regex::new(r"\.").unwrap(), Dot),
            (Regex::new(r"=").unwrap(), Gets),
            (Regex::new(r"\(").unwrap(), OpenParen),
            (Regex::new(r"\)").unwrap(), CloseParen),
            (Regex::new(r"\[").unwrap(), OpenBracket),
            (Regex::new(r"\]").unwrap(), CloseBracket),
            (Regex::new(r"\{").unwrap(), OpenBrace),
            (Regex::new(r"\}").unwrap(), CloseBrace),
            (Regex::new(r"?").unwrap(), QuestionMark),
            // Checks if comment doesn't start with a /* or end with */
            (Regex::new(r"(?s)\A(?:(?!\/\*).)*?\*\/|\/\*(?:(?!\*\/).)*?$").unwrap(), Error),
        ];

        // CITE: https://stackoverflow.com/questions/406230/regular-expression-to-match-a-line-that-doesnt-contain-a-word
        Lexer {
            input,
            pos: 0,
            // Tries to match /* */, then //, then whitespace
            // (?:(?!\/\*).)*?
            // (?s)\/\*(?:(?!\*\\).)*?\*\/ -> non-capturing group that does negative lookahead (?!) so *\ is not there and matches with any chara .
            whitespace: Regex::new(r"(?s)\/\*(?:(?!\*\\).)*?\*\/|\/\/[^\n]*\n|\A[ \t\f\r\n\v]*").unwrap(),
            matchers,
        }
    }

    /// Has the lexer reached the end of input?
    pub fn end_of_input(&self) -> bool {
        self.pos == self.input.len()
    }

    // Skip comments and whitespace
    fn skip_whitespace(&mut self) {
        if let Some(m) = self.whitespace.find(&self.input[self.pos..]) {
            self.pos += m.end()
        }
    }

    /// Get the next token if possible.
    ///
    /// The return value should be:
    /// - None if there are no more tokens (reached the end of input).
    /// - Some(token) where the token is the next token.
    /// - Some(Error) if none of the recognizers work, i.e. if there is a lexer error.
    pub fn next(&mut self) -> Option<(TokenKind, Range<usize>)> {
    // pub fn next<'a>(&'a mut self) -> Option<Token<'input>> {
        // TODO: Fix function signature
        // We want to skip the whitespace before we do lexing
        self.skip_whitespace();

        if self.end_of_input() {
            return None;
        }

        // Iterative implementation
        let mut kind = Error;
        let mut len = 1;

        for (re, kind_for_re) in &self.matchers {
            if let Some(m) = re.find(&self.input[self.pos..]) {
                // If there is a match, update the default value
                kind = *kind_for_re;
                len = m.len();
                break;
            }
        }

        // TODO: Fix this stuff too
        let token = Token {
            kind, text: &self.input[self.pos..(self.pos + len)]
        };

        self.pos += len;

        Some(token)
    }
}

// /**
//  * TODO: Replace test cases here
//  * Should test:
//  *  Symbol lexemes
//  *  Block comments
//  *  Ambiguity resolution
//  *  Support for unclosed comments - Error token
//  */

// #[cfg(test)]
// mod tests {
//     use super::*;

//     // SECTION: helpers

//     // Create an id token
//     fn id(text: &str) -> Token {
//         Token { kind: Id, text }
//     }

//     // Create a num token
//     fn num(text: &str) -> Token {
//         Token { kind: Num, text }
//     }

//     // Create an error token
//     fn error(text: &str) -> Token {
//         Token { kind: Error, text }
//     }

//     // Create a token with only one lexeme (anything except id, num, error).
//     fn t(kind: TokenKind) -> Token<'static> {
//         Token {
//             kind,
//             text: match kind {
//                 Id | Num | Error => unreachable!(),
//                 Assign => ":=",
//                 Print => "$print",
//                 Read => "$read",
//                 If => "$if",
//                 LBrace => "{",
//                 RBrace => "}",
//                 Plus => "+",
//                 Minus => "-",
//                 Mul => "*",
//                 Div => "/",
//                 Lt => "<",
//             },
//         }
//     }
    

    // SECTION: tests

//     #[test]
//     fn skip_whitespace() {
//         let mut lexer = Lexer::new("foo");
//         lexer.skip_whitespace();
//         assert_eq!(lexer.pos, 0);
//         let mut lexer = Lexer::new(" \n\t  foo");
//         lexer.skip_whitespace();
//         assert_eq!(lexer.pos, 5);
//         let mut lexer = Lexer::new(" // stuff\n\t  foo ");
//         lexer.skip_whitespace();
//         assert_eq!(lexer.pos, 13);
//     }

//     #[test]
//     fn empty() {
//         assert_eq!(get_tokens(""), vec![]);
//         assert_eq!(get_tokens("  \n//hello\n"), vec![]);
//         assert_eq!(get_tokens("  \n//hi"), vec![]);
//     }

//     #[test]
//     fn single_token() {
//         let tests = [
//             ("x", vec![id("x")]),
//             ("print", vec![id("print")]),
//             ("if", vec![id("if")]),
//             ("yolo", vec![id("yolo")]),
//             ("3", vec![num("3")]),
//             ("0345678910", vec![num("0345678910")]),
//             ("%", vec![error("%")]),
//             (":=", vec![t(Assign)]),
//             ("$print", vec![t(Print)]),
//             ("$read", vec![t(Read)]),
//             ("$if", vec![t(If)]),
//             ("{", vec![t(LBrace)]),
//             ("}", vec![t(RBrace)]),
//             ("+", vec![t(Plus)]),
//             ("-", vec![t(Minus)]),
//             ("*", vec![t(Mul)]),
//             ("/", vec![t(Div)]),
//             ("<", vec![t(Lt)]),
//         ];

//         for (input, expected) in tests {
//             assert_eq!(
//                 get_tokens(input),
//                 expected,
//                 "the lexer produced the wrong results for the input {input:?}"
//             )
//         }
//     }

//     #[test]
//     fn multi_token() {
//         assert_eq!(
//             get_tokens("x$print$read$if{}+0-*$/<"),
//             vec![
//                 id("x"),
//                 t(Print),
//                 t(Read),
//                 t(If),
//                 t(LBrace),
//                 t(RBrace),
//                 t(Plus),
//                 num("0"),
//                 t(Minus),
//                 t(Mul),
//                 error("$"),
//                 t(Div),
//                 t(Lt),
//             ]
//         );
//         assert_eq!(
//             get_tokens("x yz $print $read $if { } +  0   -  //hi\n * $ read / < "),
//             vec![
//                 id("x"),
//                 id("yz"),
//                 t(Print),
//                 t(Read),
//                 t(If),
//                 t(LBrace),
//                 t(RBrace),
//                 t(Plus),
//                 num("0"),
//                 t(Minus),
//                 t(Mul),
//                 error("$"),
//                 id("read"),
//                 t(Div),
//                 t(Lt),
//             ]
//         );
//     }
// }
