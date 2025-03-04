//! parsing for cflat: an LL(1) recursive descent parser.

use crate::{
    front::{
        ast::*,
        lex::{LexIter, LexedString, TokenKind as Tk},
    },
    utils::Unvalidated,
};

// SECTION: public interface

/// parse the given lexed string into a Program.
pub fn parse(stream: &LexedString) -> Result<Program<Unvalidated>, String> {
    let mut parser = Parser::new(stream).map_err(|e| explain_err(stream, e))?;
    parse_program(&mut parser).map_err(|e| explain_err(stream, e))
}

// SECTION: parser functionality

// utilities for traversing the token stream and creating errors.

/// possible parsing errors.
#[derive(thiserror::Error, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(
    dead_code,
    reason = "Remove this when you add parser code that emits all the cases"
)]
enum ParseError {
    #[error("empty token stream, nothing to parse")]
    EmptyTokenStream,
    #[error("error token present in token stream at index {0}")]
    ErrorInTokenStream(usize),
    #[error("unexpected token at index {0}")]
    UnexpectedToken(usize),
    #[error("unexpected end of token stream")]
    UnexpectedEndOfTokenStream,
    #[error("left-hand side of assignment must be an lval, starting at token {0}")]
    InvalidAssignLhs(usize),
    #[error("standalone expressions must be function calls, starting at token {0}")]
    InvalidStandaloneExp(usize),
    #[error("invalid i64 number {1} at token {0}")]
    InvalidI64(usize, String),
    #[error(transparent)]
    AstError(#[from] AstError),
}

fn explain_err(stream: &LexedString, err: ParseError) -> String {
    match err {
        ParseError::EmptyTokenStream => "empty input".to_string(),
        ParseError::ErrorInTokenStream(idx) => {
            let (row, col) = stream.get_loc(idx);
            format!(
                "invalid characters '{}' at row {row} column {col}",
                stream.get_symbol(idx)
            )
        }
        ParseError::UnexpectedToken(idx) => {
            let (row, col) = stream.get_loc(idx);
            format!(
                "unexpected symbol '{}' at row {row} column {col}",
                stream.get_symbol(idx)
            )
        }
        ParseError::UnexpectedEndOfTokenStream => "unexpected end of input".to_string(),
        ParseError::InvalidAssignLhs(idx) => {
            let (row, col) = stream.get_loc(idx);
            format!(
                "invalid left-hand side of assignment '{}' starting at row {row} column {col}",
                stream.get_symbol(idx)
            )
        }
        ParseError::InvalidStandaloneExp(idx) => {
            let (row, col) = stream.get_loc(idx);
            format!(
                "invalid standalone expression '{}' starting at row {row} column {col}",
                stream.get_symbol(idx)
            )
        }
        ParseError::InvalidI64(idx, n) => {
            let (row, col) = stream.get_loc(idx);
            format!("invalid i64 number {n} at row {row} column {col}")
        }
        ParseError::AstError(ast_err) => format!("{ast_err}"),
    }
}

#[derive(Clone, Debug)]
struct Parser<'a>(std::iter::Peekable<std::iter::Enumerate<LexIter<'a>>>);

#[allow(dead_code, reason = "Remove this when you use the parser helpers")]
impl<'a> Parser<'a> {
    fn new(stream: &'a LexedString) -> Result<Self, ParseError> {
        if stream.is_empty() {
            Err(ParseError::EmptyTokenStream)
        } else if let Some(index) = stream.iter().position(|(tk, _)| tk == Tk::Error) {
            Err(ParseError::ErrorInTokenStream(index))
        } else {
            Ok(Self(stream.iter().enumerate().peekable()))
        }
    }

    // TODO: Create a next function

    // if the next token is `tk` advances the iterator and returns true,
    // otherwise returns false (including when there are no more tokens).
    fn eat(&mut self, tk: Tk) -> bool {
        if self.next_is(tk) {
            self.0.next();
            true
        } else {
            false
        }
    }

    // returns an Ok(lx) or Err result depending on whether the next token is
    // `tk`, advancing the iterator on an Ok result; `lx` is the lexeme
    // associated with the expected token.
    fn expect(&mut self, tk: Tk) -> Result<&str, ParseError> {
        if self.next_is(tk) {
            let Some((_, (_, lx))) = self.0.next() else {
                return Err(ParseError::EmptyTokenStream);
            };
            Ok(lx)
        } else {
            Err(ParseError::UnexpectedToken(self.get_idx().unwrap()))
        }
    }

    // returns an Ok(tk, lx) or Err result depending on whether the next token
    // is contained in `tks`, advancing the iterator on an Ok result; `tk` is
    // the actual token matched and `lx` is the associated lexeme.
    fn expect_one_of(&mut self, tks: &[Tk]) -> Result<(Tk, &str), ParseError> {
        let kind = self.peek_one_of(tks)?;
        Ok((kind, self.expect(kind).unwrap()))
    }

    // returns the next token without advancing the iterator, or an error if
    // there is no next token.
    fn peek(&mut self) -> Result<Tk, ParseError> {
        self.0
            .peek()
            .map(|&(_, (kind, _))| kind)
            .ok_or(ParseError::EmptyTokenStream)
    }

    // Extension of peek: Check if next token is what I want without consuming it
    fn next_is(&mut self, tk: Tk) -> bool {
        self.peek().map(|kind| tk == kind).unwrap_or(false)
    }

    // returns the next token without advancing the iterator if it is contained
    // in `tks`, or an error if the next token is not in `tks` or there is no
    // next token.
    fn peek_one_of(&mut self, tks: &[Tk]) -> Result<Tk, ParseError> {
        let kind = self.peek()?;
        if tks.contains(&kind) {
            Ok(kind)
        } else {
            // Can unwrap because peek checks for end of stream
            Err(ParseError::UnexpectedToken(self.get_idx().unwrap()))
        }
    }

    // returns whether the token stream is empty.
    fn is_empty(&mut self) -> bool {
        self.0.peek().is_none()
    }

    // return the current token index, unless we're at the end of the token
    // stream.
    fn get_idx(&mut self) -> Option<usize> {
        self.0.peek().map(|&(idx, _)| idx)
    }
}

// SECTION: your own parsing functions for the LL(1) grammar you built

// This is the template for the parser for the `program` nonterminal.
fn parse_program(parser: &mut Parser) -> Result<Program<Unvalidated>, ParseError> {
    let mut stmts = vec![];

    while !parser.is_empty() {
        stmts.push(parse_stmt(parser)?);
    }
    todo!()
}

fn parse_stmt(parser: &mut Parser) -> Result<Stmt, ParseError> {
    let token = parser.peek()?;

    // Ref ast.rs to see stmt retvals
    match token {
        // Call(FunCall)
        Tk::Fn => todo!(),
        Tk::If => Ok(Stmt::If {
            guard: parse_exp(parser)?,
            tt: parse_block(parser)?,
            ff: parse_block(parser)?,
        }),
        Tk::While => Ok(Stmt::While(parse_exp(parser)?, parse_block(parser)?)),
        Tk::Break => Ok(Stmt::Break),
        Tk::Continue => Ok(Stmt::Continue),
        Tk::Return => Ok(Stmt::Return(parse_exp(parser)?)),
        // TODO: Figure out how to parse expr I guess? These would be assignment statements
        // set the value at Place to the value of Exp
        // Assign(Place, Exp)
        _ => todo!(),
    }

    // Peek here
    // if not exp, consume token and figure out next steps
    // else, call parse exp?
}

// TODO: Change retval; should return exp
// Ref ast.rs to see exp retvals
fn parse_exp(_parser: &mut Parser) -> Result<Exp, ParseError> {
    todo!()
}

fn parse_block(_parser: &mut Parser) -> Result<Vec<Stmt>, ParseError> {
    todo!()
}
