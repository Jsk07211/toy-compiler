//! cflat type definitions.

// annoyingly, we have to put this here to disable the missing_docs warning for
// the macro-generated stuff created by pest_derive; there's no way to disable
// that warning locally.
#![allow(missing_docs)]

use itertools::Itertools;
use pest::{iterators::Pair, Parser};
use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    str::FromStr,
};

use crate::front::ast::{AstError, Identifier};

// SECTION: type definitions

/// possible types.
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    variantly::Variantly,
)]
pub enum TypeI {
    /// 64-bit signed integers
    Int,
    /// null pointers
    Nil,
    /// structs (denoted by their identifier)
    #[variantly(rename = "struct_typ")]
    Struct(Identifier),
    /// functions (first-order): parameter types and return type
    #[variantly(rename = "fn_typ")]
    Fn(Vec<Type>, Type),
    /// pointers
    Ptr(Type),
    /// arrays (can only contain integers, pointers, or arrays)
    Array(Type),
}

/// all types are interned to avoid duplication. we implement the Deref trait to
/// give access to the underlying TypeI (skipping through the Intern<> wrapper).
#[derive(
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    derive_more::Display,
)]
pub struct Type(internment::Intern<TypeI>);

// SECTION: abstracting Type internment

// we'd like to hide the use of internment to make things more ergonomic and
// allow for switching out different internment schemes more easily.

impl Type {
    /// create a new Type from a TypeI. all Types should be created using this
    /// interface.
    pub fn new(t: TypeI) -> Self {
        Type(internment::Intern::new(t))
    }

    /// create an Int.
    pub fn int_ty() -> Self {
        Type::new(TypeI::Int)
    }

    /// create a Nil.
    pub fn nil_ty() -> Self {
        Type::new(TypeI::Nil)
    }

    /// create a Struct(_).
    pub fn struct_ty(id: &str) -> Result<Self, AstError> {
        Ok(Type::new(TypeI::Struct(Identifier::try_new(id)?)))
    }

    /// create an Fn(_,_).
    pub fn fn_ty(prms: Vec<Type>, ret: Type) -> Self {
        Type::new(TypeI::Fn(prms, ret))
    }

    /// create a Ptr(_).
    pub fn ptr_ty(t: Type) -> Self {
        Type::new(TypeI::Ptr(t))
    }

    /// create an Array(_).
    pub fn array_ty(t: Type) -> Self {
        Type::new(TypeI::Array(t))
    }

    /// returns whether the type is int.
    pub fn is_int(&self) -> bool {
        matches!(**self, TypeI::Int)
    }

    /// returns whether the type is nil.
    pub fn is_nil(&self) -> bool {
        matches!(**self, TypeI::Nil)
    }

    /// returns whether the type is a struct.
    pub fn is_struct(&self) -> bool {
        matches!(**self, TypeI::Struct(_))
    }

    /// returns whether the type is a function.
    pub fn is_fn(&self) -> bool {
        matches!(**self, TypeI::Fn(_, _))
    }

    /// returns whether the type is a pointer.
    pub fn is_ptr(&self) -> bool {
        matches!(**self, TypeI::Ptr(_))
    }

    /// returns whether the type is an array.
    pub fn is_array(&self) -> bool {
        matches!(**self, TypeI::Array(_))
    }

    /// returns the type referenced by a Ptr or Array type, or None if this type
    /// is neither.
    pub fn deref_ty(&self) -> Option<Type> {
        match *self.0 {
            TypeI::Array(t) | TypeI::Ptr(t) => Some(t),
            _ => None,
        }
    }

    /// returns the return type of a Fn type, or None if this type is not Fn.
    pub fn ret_ty(&self) -> Option<Type> {
        match *self.0 {
            TypeI::Fn(_, rt) => Some(rt),
            _ => None,
        }
    }

    /// returns the parameter types of a Fn type, or None if this type is not
    /// Fn.
    pub fn prm_ty(&self) -> Option<&Vec<Type>> {
        match &*self.0 {
            TypeI::Fn(prm, _) => Some(prm),
            _ => None,
        }
    }

    /// returns the id of a struct, or None if this type is not a struct type.
    pub fn struct_id(&self) -> Option<Identifier> {
        match *self.0 {
            TypeI::Struct(id) => Some(id),
            _ => None,
        }
    }
}

impl std::ops::Deref for Type {
    type Target = TypeI;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

// SECTION: Display (output as cflat source code)

impl Display for TypeI {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let out = match self {
            TypeI::Int => "int".to_string(),
            TypeI::Nil => "nil".to_string(),
            TypeI::Struct(id) => id.to_string(),
            TypeI::Fn(prms, rt) => format!("({}) -> {rt}", prms.iter().join(", ")),
            TypeI::Ptr(t) => format!("&{t}"),
            TypeI::Array(t) => format!("[{t}]"),
        };
        write!(f, "{out}")?;
        Ok(())
    }
}

// SECTION: Debug (output as a data structure)

// we'll use the default derived Debug format to output types as a data
// structure, except we want to hide the use of internment because it is a
// private implementation detail. To do this, we need to implement our own Debug
// trait. It could be argued that we should define our own printer instead of
// using Debug in this way, but Debug does 99% of what we want already.

// ignore the Type newtype and internment::Intern<> wrapper and use the Debug
// implementation of the underlying TypeI.
impl std::fmt::Debug for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        std::fmt::Debug::fmt(&*(self.0), f)
    }
}

// SECTION: parse from string

impl FromStr for Type {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        TypeParser::parse(Rule::r#type, s)
            .map_err(|e| format!("{e}"))
            .map(|mut ptree| create_typ(ptree.next().unwrap()))?
    }
}

#[derive(pest_derive::Parser)]
#[grammar_inline = r#"
WHITESPACE = _{ " " | "\t" }
COMMENT = _{ "//" ~ (!NEWLINE ~ ANY)* ~ &NEWLINE }

type = { "int" | id | func_type | ptr_type | array_type }
func_type = { "(" ~ (type ~("," ~ type)*)? ~ ")" ~ "->" ~ type }
ptr_type = { "&" ~ type }
array_type = { "[" ~ type ~ "]" }

id = @{ ((("@" | "_")+ ~ ASCII_ALPHANUMERIC) | ASCII_ALPHA) ~ ("_" | "." | ASCII_ALPHANUMERIC)* }
"#]
struct TypeParser;

fn create_typ(ptree: Pair<Rule>) -> Result<Type, String> {
    assert_eq!(ptree.as_rule(), Rule::r#type);
    let str = ptree.as_str();

    if str == "int" {
        return Ok(Type::int_ty());
    }

    let inner = ptree.into_inner().next().unwrap();

    match inner.as_rule() {
        Rule::id => Type::struct_ty(str).map_err(|e| format!("{e}")),

        Rule::func_type => {
            let mut all_typs = inner.into_inner().rev();
            let ret = create_typ(all_typs.next().unwrap())?;
            let prms = all_typs
                .rev()
                .map(create_typ)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Type::fn_ty(prms, ret))
        }

        Rule::ptr_type => Ok(Type::ptr_ty(create_typ(
            inner.into_inner().next().unwrap(),
        )?)),

        Rule::array_type => Ok(Type::array_ty(create_typ(
            inner.into_inner().next().unwrap(),
        )?)),

        _ => unreachable!(),
    }
}
