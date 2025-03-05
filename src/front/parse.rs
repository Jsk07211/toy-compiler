//! parsing for cflat: an LL(1) recursive descent parser.

use std::{collections::BTreeSet, ops::Deref};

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

#[allow(dead_code)]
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

    /// Gets kind of next token and advances the iterator
    fn next(&mut self) -> Result<Tk, ParseError> {
        let tk = self.peek()?;
        self.0.next();
        Ok(tk)
    }

    /// if the next token is `tk` advances the iterator and returns true,
    /// otherwise returns false (including when there are no more tokens).
    fn eat(&mut self, tk: Tk) -> bool {
        if self.next_is(tk) {
            self.0.next();
            true
        } else {
            false
        }
    }

    /// returns an Ok(lx) or Err result depending on whether the next token is
    /// `tk`, advancing the iterator on an Ok result; `lx` is the lexeme
    /// associated with the expected token.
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

    /// returns an Ok(tk, lx) or Err result depending on whether the next token
    /// is contained in `tks`, advancing the iterator on an Ok result; `tk` is
    /// the actual token matched and `lx` is the associated lexeme.
    fn expect_one_of(&mut self, tks: &[Tk]) -> Result<(Tk, &str), ParseError> {
        let kind = self.peek_one_of(tks)?;
        Ok((kind, self.expect(kind).unwrap()))
    }

    /// returns the next token without advancing the iterator, or an error if
    /// there is no next token.
    fn peek(&mut self) -> Result<Tk, ParseError> {
        self.0
            .peek()
            .map(|&(_, (kind, _))| kind)
            .ok_or(ParseError::EmptyTokenStream)
    }

    /// Extension of peek: Check if next token is what I want without consuming it
    fn next_is(&mut self, tk: Tk) -> bool {
        self.peek().map(|kind| tk == kind).unwrap_or(false)
    }

    /// Check if next token is in `tks` without advancing
    fn next_is_one_of(&mut self, tks: &[Tk]) -> bool {
        let kind = self.peek();
        kind.is_ok() && tks.contains(&kind.unwrap())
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

    /// returns whether the token stream is empty.
    fn is_empty(&mut self) -> bool {
        self.0.peek().is_none()
    }

    /// return the current token index, unless we're at the end of the token
    /// stream.
    fn get_idx(&mut self) -> Option<usize> {
        self.0.peek().map(|&(idx, _)| idx)
    }
}

// SECTION: your own parsing functions for the LL(1) grammar you built

// This is the template for the parser for the `program` nonterminal.
fn parse_program(parser: &mut Parser) -> Result<Program<Unvalidated>, ParseError> {
    // TODO: Fix this shit
    let mut structs = BTreeSet::new();
    let mut externs = BTreeSet::new();
    let mut functions = BTreeSet::new();

    while !parser.is_empty() {
        let token = parser.expect_one_of(&[Tk::Struct, Tk::Extern, Tk::Fn])?;
        match token.0 {
            Tk::Struct => {
                structs.insert(parse_struct(parser)?);
            }
            Tk::Extern => {
                externs.insert(parse_extern(parser)?);
            }
            Tk::Fn => {
                functions.insert(parse_function(parser)?);
            }
            _ => (), // Figure out how to throw errors?
        }
    }

    Ok(Program::try_new(structs, externs, functions)?)
}

fn parse_struct(parser: &mut Parser) -> Result<Struct, ParseError> {
    Ok(Struct::try_new(
        Identifier::try_new(parser.expect(Tk::Id)?)?,
        get_list_decl(parser, (Tk::OpenBrace, Tk::CloseBrace))?,
    )?)
}

fn parse_extern(parser: &mut Parser) -> Result<Decl, ParseError> {
    let name = Identifier::try_new(parser.expect(Tk::Id)?)?;
    parser.expect(Tk::Colon)?;
    let typ = get_fn_type(parser)?;
    parser.expect(Tk::Semicolon)?;

    Ok(Decl { name, typ })
}

fn parse_function(parser: &mut Parser) -> Result<Function, ParseError> {
    let name = Identifier::try_new(parser.expect(Tk::Id)?)?;
    let prms: Vec<Decl> = get_list_decl(parser, (Tk::OpenParen, Tk::CloseParen))?
        .into_iter()
        .collect();
    parser.expect(Tk::Arrow)?;
    let rettyp = parse_type(parser)?;

    let mut locals: BTreeSet<Decl> = BTreeSet::new();
    let mut stmts: Vec<Stmt> = vec![];

    parser.expect(Tk::OpenBrace)?;

    while !parser.eat(Tk::CloseBrace) {
        if parser.eat(Tk::Let) {
            while !parser.eat(Tk::Semicolon) {
                locals.insert(parse_decl(parser)?);

                while parser.eat(Tk::Comma) {
                    locals.insert(parse_decl(parser)?);
                }
            }
        } else {
            stmts.push(parse_stmt(parser)?);
        }
    }

    Ok(Function::try_new(name, prms, rettyp, locals, stmts)?)
}

fn parse_decl(parser: &mut Parser) -> Result<Decl, ParseError> {
    let name = Identifier::try_new(parser.expect(Tk::Id)?)?;
    parser.expect(Tk::Colon)?;
    let typ = parse_type(parser)?;

    Ok(Decl { name, typ })
}

fn get_list_decl(parser: &mut Parser, delims: (Tk, Tk)) -> Result<BTreeSet<Decl>, ParseError> {
    let mut decls = BTreeSet::new();

    parser.expect(delims.0)?; // Immediately fails if it does not start with correct delimiter

    while !parser.eat(delims.1) {
        decls.insert(parse_decl(parser)?);

        while parser.eat(Tk::Comma) {
            decls.insert(parse_decl(parser)?);
        }
    }

    Ok(decls)
}

fn parse_type(parser: &mut Parser) -> Result<Type, ParseError> {
    if parser.next_is(Tk::OpenParen) {
        return get_fn_type(parser);
    }

    let token = parser.expect_one_of(&[Tk::Int, Tk::Id, Tk::Ampersand, Tk::OpenBracket])?;

    match token.0 {
        Tk::Int => Ok(Type::int_ty()),
        Tk::Id => Ok(Type::struct_ty(&Identifier::try_new(token.1)?)?),
        Tk::Ampersand => Ok(Type::ptr_ty(parse_type(parser)?)),
        Tk::OpenBracket => {
            let typ = parse_type(parser)?;
            parser.expect(Tk::CloseBracket)?;
            Ok(Type::array_ty(typ))
        }
        _ => Err(ParseError::UnexpectedToken(parser.get_idx().unwrap())),
    }
}

/// Gets types of function parameters
///
/// Returns an error if structure of `(` LIST(type) `)` `->` type is not met
///
/// TODO: See if I can reuse this for getting functions? And then just match out the fields?
fn get_fn_type(parser: &mut Parser) -> Result<Type, ParseError> {
    parser.expect(Tk::OpenParen)?;
    let prms = get_list_types(parser)?;
    parser.expect(Tk::Arrow)?;
    let ret = parse_type(parser)?;
    Ok(Type::fn_ty(prms, ret))
}

fn get_list_types(parser: &mut Parser) -> Result<Vec<Type>, ParseError> {
    let mut types = vec![];

    if !parser.next_is(Tk::CloseParen) {
        types.push(parse_type(parser)?);

        while parser.eat(Tk::Comma) {
            types.push(parse_type(parser)?);
        }
    }
    parser.expect(Tk::CloseParen)?;

    Ok(types)
}

fn parse_stmt(parser: &mut Parser) -> Result<Stmt, ParseError> {
    let token = parser.peek()?;

    let stmt = match token {
        Tk::If => {
            parser.next()?;
            let guard = parse_exp(parser)?;
            let tt = parse_block(parser)?;
            let mut ff = vec![];

            if parser.eat(Tk::Else) {
                ff = parse_block(parser)?;
            }

            Stmt::If { guard, tt, ff }
        }
        Tk::While => {
            parser.next()?;
            Stmt::While(parse_exp(parser)?, parse_block(parser)?)
        }
        Tk::Break => {
            parser.next()?;
            parser.expect(Tk::Semicolon)?;
            Stmt::Break
        }
        Tk::Continue => {
            parser.next()?;
            parser.expect(Tk::Semicolon)?;
            Stmt::Continue
        }
        Tk::Return => {
            parser.next()?;
            let ret = parse_exp(parser)?;
            parser.expect(Tk::Semicolon)?;
            Stmt::Return(ret)
        }
        // TODO: Figure out how to parse expr I guess? These would be assignment statements
        // set the value at Place to the value of Exp
        // Assign(Place, Exp)
        // Call(FunCall)
        _ => assign_call(parser)?,
    };

    Ok(stmt)
}

/// Determines if statement is an assignment or a call
fn assign_call(parser: &mut Parser) -> Result<Stmt, ParseError> {
    let exp = parse_exp(parser)?;

    if parser.eat(Tk::Gets) {
        if let ExpI::Val(place) = *exp {
            let value = parse_exp(parser)?;
            parser.expect(Tk::Semicolon)?;
            return Ok(Stmt::Assign(place, value));
        } else {
            return Err(ParseError::InvalidAssignLhs(parser.get_idx().unwrap()));
        }
    }

    if let ExpI::Call(fun) = (*exp).clone() {
        parser.expect(Tk::Semicolon)?;
        Ok(Stmt::Call(fun))
    } else {
        Err(ParseError::InvalidStandaloneExp(parser.get_idx().unwrap()))
    }
}

fn get_list_args(parser: &mut Parser) -> Result<Vec<Exp>, ParseError> {
    let mut args = vec![];

    if !parser.next_is(Tk::CloseParen) {
        args.push(parse_exp(parser)?);

        while parser.eat(Tk::Comma) {
            args.push(parse_exp(parser)?);
        }
    }
    parser.expect(Tk::CloseParen)?;

    Ok(args)
}

fn parse_block(parser: &mut Parser) -> Result<Vec<Stmt>, ParseError> {
    let mut stmts = vec![];

    parser.expect(Tk::OpenBrace)?;
    while !parser.eat(Tk::CloseBrace) {
        stmts.push(parse_stmt(parser)?);
    }

    Ok(stmts)
}

/// exp ::= logical_op (`?` logical_op `:` logical_op)*
fn parse_exp(parser: &mut Parser) -> Result<Exp, ParseError> {
    let logical_op = parse_logical_op(parser)?;

    if parser.eat(Tk::QuestionMark) {
        let tt = parse_logical_op(parser)?;
        parser.expect(Tk::Colon)?;
        let ff = parse_logical_op(parser)?;

        let mut exp = Exp::select(logical_op, tt, ff);

        while parser.eat(Tk::QuestionMark) {
            let tt = parse_logical_op(parser)?;
            parser.expect(Tk::Colon)?;
            let ff = parse_logical_op(parser)?;
            exp = Exp::select(exp, tt, ff);
        }

        return Ok(exp);
    }

    Ok(logical_op)
}

/// logical_op ::= cmp_op ((`and`|`or`) cmp_op)*
fn parse_logical_op(parser: &mut Parser) -> Result<Exp, ParseError> {
    let cmp_op = parse_cmp_op(parser)?;

    if parser.next_is_one_of(&[Tk::And, Tk::Or]) {
        // Check that next token is definitely an op
        // Right associative
        return Ok(Exp::binop(
            get_binop(parser)?,
            cmp_op,
            parse_logical_op(parser)?,
        ));
    }

    Ok(cmp_op)
}

/// cmp_op ::= add_sub ((`==`|`!=`|`<`|`<=`|`>`|`>=`) add_sub)*
fn parse_cmp_op(parser: &mut Parser) -> Result<Exp, ParseError> {
    let add_sub = parse_add_sub(parser)?;
    // TODO: See if I can recursively call parse_logical_op? Or if I have to somehow do a while loop
    // check FIRST(foo) and FOLLOW(foo*)
    // while next elemOf FIRST(foo) { consume foo; build AST }
    // OR
    // while next !elemOf FOLLOW(foo) { consume foo; build AST }

    if parser.next_is_one_of(&[Tk::Equal, Tk::NotEq, Tk::Lt, Tk::Lte, Tk::Gt, Tk::Gte]) {
        let op = get_binop(parser)?;
        let right = parse_add_sub(parser)?;

        let mut exp = Exp::binop(op, add_sub, right);

        while parser.next_is_one_of(&[Tk::Equal, Tk::NotEq, Tk::Lt, Tk::Lte, Tk::Gt, Tk::Gte]) {
            let op = get_binop(parser)?;
            let right = parse_add_sub(parser)?;

            exp = Exp::binop(op, exp, right);
        }

        return Ok(exp);
    }

    Ok(add_sub)
}

/// add_sub ::= div_mul ((`+`|`-`) div_mul)*
fn parse_add_sub(parser: &mut Parser) -> Result<Exp, ParseError> {
    let div_mul = parse_div_mul(parser)?;

    if parser.next_is_one_of(&[Tk::Plus, Tk::Dash]) {
        let op = get_binop(parser)?;
        let right = parse_div_mul(parser)?;

        let mut exp = Exp::binop(op, div_mul, right);

        while parser.next_is_one_of(&[Tk::Plus, Tk::Dash]) {
            let op = get_binop(parser)?;
            let right = parse_div_mul(parser)?;

            exp = Exp::binop(op, exp, right);
        }

        return Ok(exp);
    }

    Ok(div_mul)
}

/// div_mul ::= unop ((`*`|`/`) unop)*
fn parse_div_mul(parser: &mut Parser) -> Result<Exp, ParseError> {
    let unop = parse_unop(parser)?;

    if parser.next_is_one_of(&[Tk::Star, Tk::Slash]) {
        let op = get_binop(parser)?;
        let right = parse_unop(parser)?;

        let mut exp = Exp::binop(op, unop, right);

        while parser.next_is_one_of(&[Tk::Star, Tk::Slash]) {
            let op = get_binop(parser)?;
            let right = parse_unop(parser)?;

            exp = Exp::binop(op, exp, right);
        }

        return Ok(exp);
    }

    Ok(unop)
}

/// unop ::= ((`-`|`not`))* postfix_op
fn parse_unop(parser: &mut Parser) -> Result<Exp, ParseError> {
    if parser.next_is_one_of(&[Tk::Dash, Tk::Not]) {
        // Definitely not handling the kleene star correctly
        return Ok(Exp::unop(get_unop(parser)?, parse_unop(parser)?));
    }

    parse_postfix_op(parser)
}

/// postfix_op ::= base index*
fn parse_postfix_op(parser: &mut Parser) -> Result<Exp, ParseError> {
    let base = parse_base(parser)?;

    // TODO: Change this to a while
    if parser.next_is_one_of(&[Tk::OpenParen, Tk::OpenBracket, Tk::Dot]) {
        let mut exp = parse_index(parser, base)?;

        while parser.next_is_one_of(&[Tk::OpenParen, Tk::OpenBracket, Tk::Dot]) {
            exp = parse_index(parser, exp)?;
        }

        return Ok(exp);
    }

    Ok(base)
}

/// base ::= id | num | `nil` | `new` type | `[` type `;` exp `]` | `(` exp `)`
fn parse_base(parser: &mut Parser) -> Result<Exp, ParseError> {
    let token = parser.peek()?;

    match token {
        Tk::Id => Ok(Exp::id_str(parser.expect(token)?)?),
        Tk::Num => Ok(Exp::num_int(parser.expect(token)?.parse::<i64>().unwrap())?),
        Tk::Nil => {
            parser.next()?;
            Ok(Exp::nil())
        }
        Tk::New => {
            parser.next()?;
            Ok(Exp::new_single(parse_type(parser)?))
        }
        Tk::OpenBracket => {
            parser.next()?;
            let t = parse_type(parser)?;
            parser.expect(Tk::Semicolon)?;
            let amt = parse_exp(parser)?;
            parser.expect(Tk::CloseBracket)?;

            Ok(Exp::new_array(t, amt))
        }
        Tk::OpenParen => {
            parser.next()?;
            let exp = parse_exp(parser)?;
            parser.expect(Tk::CloseParen)?;

            Ok(exp)
        }
        _ => Err(ParseError::UnexpectedToken(parser.get_idx().unwrap())),
    }
}

fn parse_index(parser: &mut Parser, base: Exp) -> Result<Exp, ParseError> {
    let token = parser.next()?;

    match token {
        Tk::OpenParen => {
            let args = get_list_args(parser)?;
            Ok(Exp::call(FunCall { callee: base, args }))
        }
        Tk::OpenBracket => {
            let idx = parse_exp(parser)?;
            parser.expect(Tk::CloseBracket)?;
            Ok(Exp::array_access(base, idx))
        }
        Tk::Dot => {
            if parser.eat(Tk::Star) {
                Ok(Exp::deref(base))
            } else {
                let field = Identifier::try_new(parser.expect(Tk::Id)?)?;
                Ok(Exp::field(base, field))
            }
        }
        _ => Err(ParseError::UnexpectedToken(parser.get_idx().unwrap())),
    }
}

fn get_binop(parser: &mut Parser) -> Result<BinaryOp, ParseError> {
    let token = parser.next()?;

    match token {
        Tk::And => Ok(BinaryOp::And),
        Tk::Or => Ok(BinaryOp::Or),
        Tk::Plus => Ok(BinaryOp::Add),
        Tk::Dash => Ok(BinaryOp::Sub),
        Tk::Star => Ok(BinaryOp::Mul),
        Tk::Slash => Ok(BinaryOp::Div),
        Tk::Equal => Ok(BinaryOp::Eq),
        Tk::NotEq => Ok(BinaryOp::NotEq),
        Tk::Lt => Ok(BinaryOp::Lt),
        Tk::Lte => Ok(BinaryOp::Lte),
        Tk::Gt => Ok(BinaryOp::Gt),
        Tk::Gte => Ok(BinaryOp::Gte),
        _ => Err(ParseError::UnexpectedToken(parser.get_idx().unwrap())),
    }
}

fn get_unop(parser: &mut Parser) -> Result<UnaryOp, ParseError> {
    let token = parser.next()?;

    match token {
        Tk::Dash => Ok(UnaryOp::Neg),
        Tk::Not => Ok(UnaryOp::Not),
        _ => Err(ParseError::UnexpectedToken(parser.get_idx().unwrap())),
    }
}
