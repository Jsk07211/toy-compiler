//! type-checking Programs.

use crate::{
    front::ast::*,
    utils::Unvalidated,
};

// SECTION: public interface

/// typecheck a program and return unit on success or an error on failure.
pub fn typecheck(_prog: &Program<Unvalidated>) -> Result<(), TypeError> {
    // The template version of the compiler does not do any type checking.  I
    // will give you well-typed programs for lowering and later assignments.
    Ok(())
}

/// possible type errors, corresponding to the typing rule that failed (typing
/// rules that cannot fail are not included).
#[derive(
    thiserror::Error, derive_more::Display, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[allow(missing_docs)]
pub enum TypeError {
    Id(String),
    Deref(String),
    ArrayAccess(String),
    FieldAccess(String),
    Select(String),
    Unop(String),
    EqNotEq(String),
    BinopRest(String),
    NewSingle(String),
    NewArray(String),
    CallExp(String),
    Assign(String),
    If(String),
    While(String),
    Break(String),
    Continue(String),
    Return(String),
    Struct(String),
    Function(String),
    Program(String),
}
