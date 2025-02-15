//! lexing for cflat.

use std::ops::Range;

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
    /// represents a contiguous series of lexing errors
    Error,
    Num,
    Id,
    Int,
    Struct,
    Nil,
    Break,
    Continue,
    Return,
    If,
    Else,
    While,
    New,
    Let,
    Extern,
    Fn,
    And,
    Or,
    Not,
    Colon,
    Semicolon,
    Comma,
    Arrow,
    Ampersand,
    Plus,
    Dash,
    Star,
    Slash,
    Equal,
    NotEq,
    Lt,
    Lte,
    Gt,
    Gte,
    Dot,
    Gets,
    OpenParen,
    CloseParen,
    OpenBracket,
    CloseBracket,
    OpenBrace,
    CloseBrace,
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

        // TODO: Add regex for matcher list
        // let matchers = [
        //     (r"\$print", Print),
        //     (r"\$read", Read),
        //     (r"\$if", If),
        //     (r"\{", LBrace),
        //     (r"\}", RBrace),
        //     (r":=", Assign),
        //     (r"\+", Plus),
        //     (r"-", Minus),
        //     (r"\*", Mul),
        //     (r"/", Div),
        //     (r"<", Lt),
        //     (r"[a-zA-Z_][a-zA-Z0-9_]*", Id),
        //     (r"[0-9]+", Num),
        // ]

        Lexer {
            input,
            pos: 0,
            whitespace: Regex::new(r"\A(?:[ \t\f\r\n\v]|(?://.*))*").unwrap(),
            matchers: todo!(),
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

        let token = Token {
            kind, text: &self.input[self.pos..(self.pos + len)]
        };

        self.pos += len;

        Some(token)
    }
}
