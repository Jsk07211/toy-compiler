//! lexing for cflat.
use regex::Regex;
use std::ops::Range;
use TokenKind::*;

// SECTION: public interface

/// lex the input to create a token stream, using a copy of the input.
pub fn lex(input: &str) -> LexedString {
    lex_into(input.to_string())
}

/// lex the input to create a token stream, taking ownership of the input.
pub fn lex_into(input: String) -> LexedString {
    println!("\nStarting new lexer!\n");
    let mut lexer = Lexer::new(&input);

    let mut tokens = Vec::new();
    while let Some(token) = lexer.next() {
        println!("token: {}", input.get(token.1.clone()).unwrap());
        tokens.push(token);
    }

    LexedString {
        input,
        tokens,
    }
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

        // Matchers are sorted by priority (Low -> High)
        let matchers = [
            (r"[a-zA-Z_][a-zA-Z0-9_]*", Id),
            (r"[0-9]+", Num),
            (r"int", Int),
            (r"struct", Struct),
            (r"nil", Nil),
            (r"break", Break),
            (r"continue", Continue),
            (r"return", Return),
            (r"if", If),
            (r"else", Else),
            (r"while", While),
            (r"new", New),
            (r"let", Let),
            (r"extern", Extern),
            (r"fn", Fn),
            (r"and", And),
            (r"or", Or),
            (r"not", Not),
            (r":", Colon),
            (r";", Semicolon),
            (r",", Comma),
            (r"->", Arrow),
            (r"&", Ampersand),
            (r"\+", Plus),
            (r"-", Dash),
            (r"\*", Star),
            (r"/", Slash),
            (r"==", Equal),
            (r"!=", NotEq),
            (r"<", Lt),
            (r"<=", Lte),
            (r">", Gt),
            (r">=", Gte),
            (r"\.", Dot),
            (r"=", Gets),
            (r"\(", OpenParen),
            (r"\)", CloseParen),
            (r"\[", OpenBracket),
            (r"\]", CloseBracket),
            (r"\{", OpenBrace),
            (r"\}", CloseBrace),
            (r"\?", QuestionMark),
        ]
        .into_iter()
        .map(|(re, kind)| (Regex::new(&format!(r"\A{re}")).unwrap(), kind))
        .collect::<Vec<_>>();

        // CITE: https://stackoverflow.com/questions/406230/regular-expression-to-match-a-line-that-doesnt-contain-a-word
        Lexer {
            input,
            pos: 0,
            // Tries to match /**/, then //, then whitespace
            whitespace: Regex::new(r"(?s)/\*.*?\*/|//[^\n]*\n|\A[ \t\f\r\n\v]*").unwrap(),
            matchers,
        }
    }

    /// Has the lexer reached the end of input?
    pub fn end_of_input(&self) -> bool {
        self.pos == self.input.len()
    }

    // Skip comments and whitespace
    fn skip_whitespace(&mut self) {
        while let Some(m) = self.whitespace.find(&self.input[self.pos..]) {
            if m.end() == 0 {
                // When we reach a token
                break;
            }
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
                if m.len() >= len {
                    // Priority to longest string
                    // In case of a length tie, matchers are arranged by priority
                    kind = *kind_for_re;
                    len = m.len();
                }
            }
        }

        let token = Some((kind, Range { start: self.pos, end: self.pos + len }));
        println!("{:?}", token);

        self.pos += len;

        token
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn testing() {
        let input = r"
        fn   foo // hello int
        {/*
        */}
        //
        
        /* foo bar baz */
          ";
        
        // cargo test testing -- --nocapture to see print
        for token in lex(input).iter() {
            println!("{:?}, {}", token.0, token.1);
        }
    }
}