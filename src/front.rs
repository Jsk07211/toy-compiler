//! cflat front-end.

pub mod ast;
pub mod lex;
pub mod lower;
pub mod parse;
pub mod typecheck;

#[cfg(test)]
mod tests;
