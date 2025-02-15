//! Basic lexer tests.

use cflat::front::lex::*;
use expect_test::{expect, Expect};
use itertools::Itertools;
use to_vec::ToVec;
use TokenKind::*;


// To avoid repeating the pattern `assert_eq!(lex(code).iter().to_vec(), ...)`.
// Doing this as a function is trickier due to lifetimes.
//
// check_lexer_output!(code, expected value, ...) is equivalent to
//
// assert_eq!(lex(code).iter().to_vec(), expected value, ...)
macro_rules! check_lexer_output {
    ($input:expr, $expected:expr $(, $($arg:tt)+)?) => {
        assert_eq!(lex($input).iter().to_vec(), $expected $(, $($arg)+)?);
    }
}

// To use expect for snapshot testing
fn check_lexer_output_as_str(input: &str, expect: Expect) {
    expect.assert_eq(&lex(input).iter().map(|(tk, text)| format!("{tk}: {text}")).join("\n"));
}

#[test]
fn lex_empty_string() {
    check_lexer_output!("", vec![]);
}

#[test]
fn lex_single_token() {
    check_lexer_output!(
        "1", vec!
        [(Num, "1"),]
    );

    check_lexer_output!(
        "x", vec!
        [(Id, "x"),]
    );

    check_lexer_output!(
        "yolo", vec!
        [(Id, "yolo"),]
    );

    check_lexer_output!(
        "ifwhile", vec!
        [(Id, "ifwhile")]
    );

    check_lexer_output!(
        "int", vec!
        [(Int, "int"),]
    );

    check_lexer_output!(
        "struct", vec!
        [(Struct, "struct"),]
    );

    check_lexer_output!(
        "nil", vec!
        [(Nil, "nil"),]
    );

    check_lexer_output!(
        "break", vec!
        [(Break, "break"),]
    );

    check_lexer_output!(
        "continue", vec!
        [(Continue, "continue"),]
    );

    check_lexer_output!(
        "return", vec!
        [(Return, "return"),]
    );

    check_lexer_output!(
        "if", vec!
        [(If, "if"),]
    );

    check_lexer_output!(
        "else", vec!
        [(Else, "else"),]
    );

    check_lexer_output!(
        "while", vec!
        [(While, "while"),]
    );

    check_lexer_output!(
        "new", vec!
        [(New, "new"),]
    );

    check_lexer_output!(
        "let", vec!
        [(Let, "let"),]
    );

    check_lexer_output!(
        "extern", vec!
        [(Extern, "extern"),]
    );

    check_lexer_output!(
        "fn", vec!
        [(Fn, "fn"),]
    );

    check_lexer_output!(
        "and", vec!
        [
            (And, "and")
        ]
    );

    check_lexer_output!(
        "or", vec!
        [
            (Or, "or")
        ]
    );

    check_lexer_output!(
        "not", vec!
        [
            (Not, "not")
        ]
    );

    check_lexer_output!(
        ":", vec!
        [
            (Colon, ":")
        ]
    );

    check_lexer_output!(
        ";", vec!
        [(Semicolon, ";"),]
    );

    check_lexer_output!(
        ",", vec!
        [(Comma, ","),]
    );

    check_lexer_output!(
        "->", vec!
        [
            (Arrow, "->"),
        ]
    );

    check_lexer_output!(
        "&", vec!
        [
            (Ampersand, "&")
        ]
    );

    check_lexer_output!(
        "+", vec!
        [
            (Plus, "+")
        ]
    );

    check_lexer_output!(
        "-", vec!
        [
            (Dash, "-"),
        ]
    );

    check_lexer_output!(
        "*", vec!
        [
            (Star, "*"),
        ]
    );

    check_lexer_output!(
        "/", vec!
        [
            (Slash, "/")
        ]
    );

    check_lexer_output!(
        "==", vec!
        [(Equal, "=="),]
    );

    check_lexer_output!(
        "!=", vec!
        [(NotEq, "!="),]
    );

    check_lexer_output!(
        "<", vec!
        [
            (Lt, "<"),
        ]
    );

    check_lexer_output!(
        "<=", vec!
        [
            (Lte, "<="),
        ]
    );

    check_lexer_output!(
        ">", vec!
        [
            (Gt, ">"),
        ]
    );

    check_lexer_output!(
        ">=", vec!
        [
            (Gte, ">="),
        ]
    );

    check_lexer_output!(
        ".", vec!
        [
            (Dot, "."),
        ]
    );

    check_lexer_output!(
        "=", vec!
        [
            (Gets, "="),
        ]
    );

    check_lexer_output!(
        "(", vec!
        [
            (OpenParen, "("),
        ]
    );

    check_lexer_output!(
        ")", vec!
        [
            (CloseParen, ")"),
        ]
    );

    check_lexer_output!(
        "[", vec!
        [
            (OpenBracket, "["),
        ]
    );

    check_lexer_output!(
        "]", vec!
        [
            (CloseBracket, "]"),
        ]
    );

    check_lexer_output!(
        "{", vec!
        [
            (OpenBrace, "{"),
        ]
    );

    check_lexer_output!(
        "}", vec!
        [
            (CloseBrace, "}")
        ]
    );
}

#[test]
fn lex_space() {
    check_lexer_output!("hello world", vec![(Id, "hello"), (Id, "world")]);
    check_lexer_output!(r"
fn   foo
{
}

  ", vec![(Fn, "fn"), (Id, "foo"), 
            (OpenBrace, "{"),
            (CloseBrace, "}")]);
}


#[test]
fn lex_comments() {
    check_lexer_output!("hello//\nworld", vec![(Id, "hello"), (Id, "world")]);
    check_lexer_output!(r"
fn   foo // hello int
{/*
*/}
//

/* foo bar baz */
  ", vec![(Fn, "fn"), (Id, "foo"), 
            (OpenBrace, "{"),
            (CloseBrace, "}")]);
}

#[test]
fn lex_error_test() {
    check_lexer_output!("@^%%foo", vec![(Error, "@"), (Error, "^"), (Error, "%"), (Error, "%"), (Id, "foo")]);
    check_lexer_output!("hello//\nworld//foo", vec![(Id, "hello"), (Id, "world"), (Error, "//foo")]);
    check_lexer_output!("hello//\nworld/*foo * /", vec![(Id, "hello"), (Id, "world"), (Error, "/*foo * /")]);
}

#[test]
fn lex_small_program() {
    // this program is not well-formed but it should not have any errors during lexing
    check_lexer_output_as_str(r"
// a small program

struct rat {
  den: int,
  div: int
}

extern print_int : (int) -> int;

fn main fn () int -> {
  0 let x : & +/if)(for[andor]>>=<=<!====return return while else;;break continue not
}
", expect![[r#"
    Struct: struct
    Id: rat
    OpenBrace: {
    Id: den
    Colon: :
    Int: int
    Comma: ,
    Id: div
    Colon: :
    Int: int
    CloseBrace: }
    Extern: extern
    Id: print_int
    Colon: :
    OpenParen: (
    Int: int
    CloseParen: )
    Arrow: ->
    Int: int
    Semicolon: ;
    Fn: fn
    Id: main
    Fn: fn
    OpenParen: (
    CloseParen: )
    Int: int
    Arrow: ->
    OpenBrace: {
    Num: 0
    Let: let
    Id: x
    Colon: :
    Ampersand: &
    Plus: +
    Slash: /
    If: if
    CloseParen: )
    OpenParen: (
    Id: for
    OpenBracket: [
    Id: andor
    CloseBracket: ]
    Gt: >
    Gte: >=
    Lte: <=
    Lt: <
    NotEq: !=
    Equal: ==
    Gets: =
    Return: return
    Return: return
    While: while
    Else: else
    Semicolon: ;
    Semicolon: ;
    Break: break
    Continue: continue
    Not: not
    CloseBrace: }"#]]);
}
