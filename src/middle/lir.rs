//! low-level intermediate representation (LIR). enforces the following
//! invariants (i.e., an LIR node cannot be constructed unless the invariants
//! are true):
//!
//! - Programs are well-typed
//! - struct fields and function parameters/locals do not have struct or
//!   function types
//! - externs have function types
//! - no duplicate names amongst struct, externs, and functions
//! - each global function pointer has the same name as a function, and there is
//!   no "main" function pointer
//! - no duplicate names amonst function parameters/locals
//! - functions contain an `entry` block
//! - all branch/jump targets are valid blocks
//! - Program::functions/Function::body map keys match the names of the objects
//!   they refer to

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
use to_vec::ToVec;

mod cfg_dump_impl;
pub use cfg_dump_impl::*;

// note that we re-export Type for convenience.
pub use crate::types::Type;

use crate::{Map, Set};

// LIR identifiers don't have the restrictions of cflat identifiers.
pub type Id = internment::Intern<String>;

/// create an Id from a &str.
pub fn id(name: &str) -> Id {
    Id::new(name.to_string())
}

/// a program in LIR format. must be constructed with Program::try_new().
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct Program {
    /// global function pointers (one per function, except main)
    funptrs: Map<Id, Type>,
    /// user-defined struct types
    structs: Map<Id, Map<Id, Type>>,
    /// external function declarations
    externs: Map<Id, Type>,
    /// user-defined functions
    pub(super) functions: Map<Id, Function>,
}

/// function definition. must be constructed with Function::try_new().
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct Function {
    /// function name
    pub name: Id,
    /// parameters
    prms: Vec<(Id, Type)>,
    /// return type
    pub rettyp: Type,
    /// local variables
    pub(super) locals: Map<Id, Type>,
    /// function body (a CFG)
    pub body: Map<Id, Block>,
}

/// basic block.
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct Block {
    /// block label
    pub lbl: Id,
    /// instructions
    pub insts: Vec<Inst>,
    /// terminal instruction
    pub term: Terminal,
}

/// non-terminal instructions.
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
#[allow(missing_docs)]
pub enum Inst {
    /// allocate an array
    AllocArray { lhs: Id, amt: Id, typ: Type },
    /// allocate a single object
    AllocSingle { lhs: Id, typ: Type },
    /// integer arithmetic
    Arith {
        lhs: Id,
        aop: ArithOp,
        left: Id,
        right: Id,
    },
    /// function call
    Call {
        lhs: Option<Id>,
        callee: Id,
        args: Vec<Id>,
    },
    /// integer or pointer comparison
    Cmp {
        lhs: Id,
        rop: RelOp,
        left: Id,
        right: Id,
    },
    /// assign a constant to a variable
    Const { lhs: Id, rhs: i64 },
    /// copy a variable
    Copy { lhs: Id, rhs: Id },
    /// get-element-pointer (index into an array)
    Gep {
        lhs: Id,
        src: Id,
        idx: Id,
        checked: bool,
    },
    /// get-field-pointer (index into a struct)
    Gfp { lhs: Id, src: Id, sid: Id, fld: Id },
    /// load from a pointer
    Load { lhs: Id, src: Id },
    /// store through a pointer
    Store { dst: Id, op: Id },
}

/// terminal instructions.
#[derive(
    Copy,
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
#[allow(missing_docs)]
pub enum Terminal {
    /// branch to block `tt` or `ff` depending on value of `guard`
    Branch { guard: Id, tt: Id, ff: Id },
    /// jump to the given block
    Jump(Id),
    /// return with the given value
    Ret(Id),
}

/// arithmetic operation.
#[derive(
    Copy,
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
pub enum ArithOp {
    /// addition
    Add,
    /// subtraction
    Sub,
    /// multiplication
    Mul,
    /// division
    Div,
}

/// relational operation.
#[derive(
    Copy,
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
pub enum RelOp {
    /// equals
    Eq,
    /// not equals
    #[variantly(rename = "neq")]
    NotEq,
    /// less than
    Lt,
    /// less than or equal to
    Lte,
    /// greater than
    Gt,
    /// greater than or equal to
    Gte,
}

// SECTION: LIR validation error

/// possible LIR invariant violations.
#[derive(thiserror::Error, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(missing_docs)]
pub enum LirError {
    #[error("struct fields cannot have function/struct type ({0}::{1} : {2})")]
    InvalidStructType(Id, Id, Type),
    #[error("externs must have function type ({0}: {1})")]
    InvalidExternType(Id, Type),
    #[error("locals/parameters cannot have function/struct type ({0}::{1} : {2})")]
    InvalidLocalType(Id, Id, Type),
    #[error("no duplicate names amongst struct, externs, and functions ({0})")]
    DuplicateToplevelNames(Id),
    #[error("global function ptrs must have the same name as a function that isn't `main` ({0})")]
    InvalidGlobalFunctionPtr(Id),
    #[error("no duplicate names amonst function parameters/locals ({0}::{1})")]
    DuplicateLocalNames(Id, Id),
    #[error("invalid map key (key `{0}` refers to object named `{1}`)")]
    InvalidMapKey(Id, Id),
    #[error("invalid branch target (function `{0}` block `{1}`)")]
    InvalidBranchTarget(Id, Id),
    #[error("function with no entry block ({0})")]
    NoEntryBlock(Id),
    #[error("type error in function `{1}` block `{2}` index {3}: {0}")]
    TypeError(String, Id, Id, usize),
}

// SECTION: enforcing LIR invariants

// The template code does not enforce invariants but you can implement them in
// the struct below.  If you do so and use `try_new` everywhere, then you are
// guaranteed to have a valid LIR program as an input.

impl Program {
    /// the name for a null pointer.
    pub const NULL: &str = "__NULL";

    /// create a Program, enforcing the required invariants.
    pub fn try_new(
        funptrs: Map<Id, Type>,
        structs: Map<Id, Map<Id, Type>>,
        externs: Map<Id, Type>,
        functions: Map<Id, Function>,
    ) -> Result<Self, LirError> {
        Program::check_names(&funptrs, &structs, &externs, &functions)?;
        Program::check_structs(&structs)?;
        Program::check_externs(&externs)?;
        Program::check_functions(&functions)?;

        let prog = Program {
            funptrs,
            structs,
            externs,
            functions,
        };

        typecheck(&prog)?;

        Ok(prog)
    }

    /// getter for funptrs field.
    pub fn funptrs(&self) -> &Map<Id, Type> {
        &self.funptrs
    }

    /// getter for structs field.
    pub fn structs(&self) -> &Map<Id, Map<Id, Type>> {
        &self.structs
    }

    /// getter for externs field.
    pub fn externs(&self) -> &Map<Id, Type> {
        &self.externs
    }

    /// getter for functions field.
    pub fn functions(&self) -> &Map<Id, Function> {
        &self.functions
    }

    // no duplicate names amongst global function pointers, structs, externs,
    // and functions.
    fn check_names(
        funptrs: &Map<Id, Type>,
        structs: &Map<Id, Map<Id, Type>>,
        externs: &Map<Id, Type>,
        functions: &Map<Id, Function>,
    ) -> Result<(), LirError> {
        let mut names = Set::new();
        if let Some(id) = structs
            .keys()
            .chain(externs.keys())
            .chain(functions.keys())
            .find(|&name| !names.insert(name))
            .copied()
        {
            return Err(LirError::DuplicateToplevelNames(id));
        }

        for fp in funptrs.keys() {
            if !functions.contains_key(fp) || &**fp == "main" {
                return Err(LirError::InvalidGlobalFunctionPtr(*fp));
            }
        }

        Ok(())
    }

    // all struct fields have valid types.
    fn check_structs(structs: &Map<Id, Map<Id, Type>>) -> Result<(), LirError> {
        for (name, flds) in structs {
            for (fld, typ) in flds {
                if typ.is_fn() || typ.is_struct() {
                    return Err(LirError::InvalidStructType(*name, *fld, *typ));
                }
            }
        }
        Ok(())
    }

    // all externs have Fn type.
    fn check_externs(externs: &Map<Id, Type>) -> Result<(), LirError> {
        if let Some((name, typ)) = externs
            .iter()
            .find(|(_, typ)| !typ.is_fn())
            .map(|(&id, &t)| (id, t))
        {
            Err(LirError::InvalidExternType(name, typ))
        } else {
            Ok(())
        }
    }

    // `functions` keys match the name of the referenced function.
    fn check_functions(functions: &Map<Id, Function>) -> Result<(), LirError> {
        if let Some((key, val)) = functions
            .iter()
            .find(|(&id, f)| id != f.name)
            .map(|(&id, f)| (id, f.name))
        {
            Err(LirError::InvalidMapKey(key, val))
        } else {
            Ok(())
        }
    }
}

impl Function {
    /// create a Function, enforcing the required invariants.
    pub fn try_new(
        name: Id,
        prms: Vec<(Id, Type)>,
        rettyp: Type,
        locals: Map<Id, Type>,
        body: Map<Id, Block>,
    ) -> Result<Self, LirError> {
        // If you want, you can enforce the following invariants:
        //
        // - no duplicate names amongst parameters and locals.
        // - there is at most one return statement.
        // - parameters/locals don't have invalid types.
        // - `body` keys match the name of the referenced basic block.
        // - all jump/branch targets exist.
        // - `body` contains an `entry` block.

        Ok(Function {
            name,
            prms,
            rettyp,
            locals,
            body,
        })
    }

    /// getter for prms field.
    pub fn prms(&self) -> &[(Id, Type)] {
        &self.prms
    }

    /// getter for locals field.
    pub fn locals(&self) -> &Map<Id, Type> {
        &self.locals
    }

    // generate a fresh label based on `base`.
    #[allow(dead_code)] // remove this after you use this function.
    fn fresh_lbl(&self, _base: &str) -> Id {
        todo!()
    }

    // generate a fresh variable name based on `base`.
    #[allow(dead_code)] // remove this after you use this function.
    fn fresh_var(&self, _base: &str) -> Id {
        todo!()
    }
}

fn typecheck(_prog: &Program) -> Result<(), LirError> {
    // if you want, you can implement the type checker here.
    Ok(())
}

// SECTION: Display (human readable/writable version of LIR)

impl Display for Program {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        for (fp, typ) in self.funptrs() {
            writeln!(f, "funptr {fp}: {typ}")?;
        }

        if !self.funptrs().is_empty() {
            writeln!(f)?;
        }

        for (sid, flds) in self.structs() {
            writeln!(
                f,
                "struct {sid} {{\n{}\n}}",
                flds.iter()
                    .map(|(fld, typ)| format!("  {fld}: {typ}"))
                    .join("\n")
            )?;
            writeln!(f)?;
        }

        for (fid, typ) in self.externs() {
            writeln!(f, "extern {fid}: {typ}")?;
        }

        if !self.externs().is_empty() {
            writeln!(f)?;
        }

        writeln!(f, "{}", self.functions().values().join("\n\n"))?;

        Ok(())
    }
}

impl Display for Function {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(
            f,
            "fn {}({}) -> {} {{\n{}{}}}",
            self.name,
            self.prms()
                .iter()
                .map(|(x, t)| format!("{x}:{t}"))
                .join(", "),
            self.rettyp,
            if !self.locals.is_empty() {
                format!(
                    "let {}\n\n",
                    self.locals()
                        .iter()
                        .map(|(x, t)| format!("{x}:{t}"))
                        .join(", ")
                )
            } else {
                "".to_string()
            },
            self.body.values().join("\n")
        )?;
        Ok(())
    }
}

impl Display for Block {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(
            f,
            "{}:\n{}  {}\n",
            self.lbl,
            if self.insts.is_empty() {
                "".to_string()
            } else {
                format!("  {}\n", self.insts.iter().join("\n  "))
            },
            self.term
        )?;
        Ok(())
    }
}

impl Display for Inst {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let s = match self {
            Inst::AllocArray { lhs, amt, typ } => format!("{lhs} = $alloc_array {amt} {typ}"),
            Inst::AllocSingle { lhs, typ } => format!("{lhs} = $alloc_single {typ}"),
            Inst::Arith {
                lhs,
                aop,
                left,
                right,
            } => format!("{lhs} = $arith {aop} {left} {right}"),
            Inst::Call { lhs, callee, args } => format!(
                "{}$call {callee}({})",
                match lhs {
                    Some(x) => format!("{x} = "),
                    None => "".to_string(),
                },
                args.iter().join(", ")
            ),
            Inst::Cmp {
                lhs,
                rop,
                left,
                right,
            } => format!("{lhs} = $cmp {rop} {left} {right}"),
            Inst::Const { lhs, rhs } => format!("{lhs} = $const {rhs}"),
            Inst::Copy { lhs, rhs } => format!("{lhs} = $copy {rhs}"),
            Inst::Gep {
                lhs,
                src,
                idx,
                checked,
            } => format!("{lhs} = $gep {src} {idx} [{checked}]"),
            Inst::Gfp { lhs, src, sid, fld } => format!("{lhs} = $gfp {src} {sid}::{fld}"),
            Inst::Load { lhs, src } => format!("{lhs} = $load {src}"),
            Inst::Store { dst, op } => format!("$store {dst} {op}"),
        };
        write!(f, "{s}")?;
        Ok(())
    }
}

impl Display for Terminal {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let s = match self {
            Terminal::Branch { guard, tt, ff } => format!("$branch {guard} {tt} {ff}"),
            Terminal::Jump(tgt) => format!("$jump {tgt}"),
            Terminal::Ret(e) => format!("$ret {e}"),
        };
        write!(f, "{s}")?;
        Ok(())
    }
}

impl Display for ArithOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let sym = match self {
            ArithOp::Add => "add",
            ArithOp::Sub => "sub",
            ArithOp::Mul => "mul",
            ArithOp::Div => "div",
        };
        write!(f, "{sym}")?;
        Ok(())
    }
}

impl Display for RelOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let sym = match self {
            RelOp::Eq => "eq",
            RelOp::NotEq => "ne",
            RelOp::Lt => "lt",
            RelOp::Lte => "lte",
            RelOp::Gt => "gt",
            RelOp::Gte => "gte",
        };
        write!(f, "{sym}")?;
        Ok(())
    }
}

// SECTION: parsing the Display version of LIR

/// possible LIR parsing errors.
#[derive(thiserror::Error, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(missing_docs)]
pub enum LirParseError {
    #[error(transparent)]
    LirErr(LirError),
    #[error("syntax error: {0}")]
    Syntax(String),
}

impl FromStr for Program {
    type Err = LirParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        LirParser::parse(Rule::program, s)
            .map_err(|e| LirParseError::Syntax(format!("{e}")))
            .map(|mut ptree| create_program(ptree.next().unwrap()))?
    }
}

impl FromStr for Function {
    type Err = LirParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        LirParser::parse(Rule::function_def, s)
            .map_err(|e| LirParseError::Syntax(format!("{e}")))
            .map(|mut ptree| create_function(ptree.next().unwrap()))?
    }
}

impl FromStr for Block {
    type Err = LirParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        LirParser::parse(Rule::block, s)
            .map_err(|e| LirParseError::Syntax(format!("{e}")))
            .map(|mut ptree| create_block(ptree.next().unwrap()))?
    }
}

impl FromStr for Inst {
    type Err = LirParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        LirParser::parse(Rule::inst, s)
            .map_err(|e| LirParseError::Syntax(format!("{e}")))
            .map(|mut ptree| create_inst(ptree.next().unwrap()))?
    }
}

impl FromStr for Terminal {
    type Err = LirParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        LirParser::parse(Rule::terminal, s)
            .map_err(|e| LirParseError::Syntax(format!("{e}")))
            .map(|mut ptree| create_term(ptree.next().unwrap()))
    }
}

impl FromStr for ArithOp {
    type Err = LirParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        LirParser::parse(Rule::aop, s)
            .map_err(|e| LirParseError::Syntax(format!("{e}")))
            .and_then(|mut ptree| create_aop(ptree.next().unwrap()))
    }
}

impl FromStr for RelOp {
    type Err = LirParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        LirParser::parse(Rule::rop, s)
            .map_err(|e| LirParseError::Syntax(format!("{e}")))
            .and_then(|mut ptree| create_rop(ptree.next().unwrap()))
    }
}

#[derive(pest_derive::Parser)]
#[grammar_inline = r#"
WHITESPACE = _{ " " | "\t" }
COMMENT = _{ "//" ~ (!NEWLINE ~ ANY)* ~ &NEWLINE }

program = { SOI ~ (funptr_decl | struct_def | extern_decl | function_def)+ ~ EOI }

funptr_decl = { NEWLINE* ~ "funptr" ~ decl ~ NEWLINE* }

extern_decl = { NEWLINE* ~ "extern" ~ decl ~ NEWLINE* }

struct_def = { NEWLINE* ~ "struct" ~ id ~ "{" ~ NEWLINE* ~ (decl ~ NEWLINE*)+ ~ "}" ~ NEWLINE* }

function_def = { NEWLINE* ~ "fn" ~ id ~ "(" ~ (decl ~ ("," ~ decl)*)? ~ ")" ~ "->" ~ type ~ "{" ~ body_def ~ "}" ~ NEWLINE* }

body_def = { let? ~ block+ }
let = { NEWLINE* ~ "let" ~ decl ~ ("," ~ decl)* ~ NEWLINE* }
block = { NEWLINE* ~ id ~ ":" ~ NEWLINE* ~ inst* ~ terminal ~ NEWLINE* }

inst = { NEWLINE* ~ (alloc_array | alloc_single | arith | call | cmp | cnst | copy | gep | gfp | load | store) ~ NEWLINE* }
alloc_array = { id ~ "=" ~ "$alloc_array" ~ id ~ type }
alloc_single = { id ~ "=" ~ "$alloc_single" ~ type }
arith = { id ~ "=" ~ "$arith" ~ aop ~ id ~ id }
call = { call_lhs? ~ "$call" ~ id ~ "(" ~ (id ~ ("," ~ id)*)? ~ ")" }
call_lhs = { id ~ "=" }
cmp = { id ~ "=" ~ "$cmp" ~ rop ~ id ~ id }
cnst = { id ~ "=" ~ "$const" ~ num }
copy = { id ~ "=" ~ "$copy" ~ id }
gep = { id ~ "=" ~ "$gep" ~ id ~ id ~ "[" ~ boolean ~ "]" }
boolean = { "true" | "false" }
gfp = { id ~ "=" ~ "$gfp" ~ id ~ id ~ "::" ~ id }
load = { id ~ "=" ~ "$load" ~ id }
store = { "$store" ~ id ~ id }

aop = { "add" | "sub" | "mul" | "div" }
rop = { "eq" | "ne" | "lte" | "lt" | "gte" | "gt" }

terminal = { NEWLINE* ~ (branch | jump | ret) ~ NEWLINE* }
branch = { "$branch" ~ id ~ id ~ id }
jump = { "$jump" ~ id }
ret = { "$ret" ~ id }

type = { "int" | id | func_type | ptr_type | array_type }
func_type = { "(" ~ (type ~ ("," ~ type)*)? ~ ")" ~ "->" ~ type }
ptr_type = { "&" ~ type }
array_type = { "[" ~ type ~ "]" }

decl = { id ~ ":" ~ type }

id = @{ ((("@" | "_")+ ~ ASCII_ALPHANUMERIC) | ASCII_ALPHA) ~ ("_" | "." | ASCII_ALPHANUMERIC)* }

num = @{ "-"? ~ ASCII_DIGIT+ }
"#]
struct LirParser;

fn create_program(ptree: Pair<Rule>) -> Result<Program, LirParseError> {
    assert_eq!(ptree.as_rule(), Rule::program);

    // program = { SOI ~ (funptr_decl | struct_def | extern_decl | function_def)+ ~ EOI }
    let inner = ptree.into_inner();

    let mut funptrs = Map::new();
    let mut structs = Map::new();
    let mut externs = Map::new();
    let mut functions = Map::new();

    for pt in inner {
        match pt.as_rule() {
            // funptr_decl = { NEWLINE* ~ "funptr" ~ decl ~ NEWLINE* }
            Rule::funptr_decl => {
                let (x, typ) = create_decl(pt.into_inner().next().unwrap())?;
                if funptrs.insert(x, typ).is_some() {
                    return Err(LirParseError::Syntax(format!(
                        "duplicate global function pointer name ({x})"
                    )));
                }
            }

            // struct_def = { NEWLINE* ~ "struct" ~ id ~ "{" ~ NEWLINE* ~ (decl ~ NEWLINE*)+ ~ "}" ~ NEWLINE* }
            Rule::struct_def => {
                let mut inner = pt.into_inner();
                let sid = id(inner.next().unwrap().as_str());
                if structs.contains_key(&sid) {
                    return Err(LirParseError::Syntax(format!(
                        "duplicate struct name ({sid})"
                    )));
                }
                let mut flds = Map::new();
                for decl in inner {
                    let (x, typ) = create_decl(decl)?;
                    if flds.insert(x, typ).is_some() {
                        return Err(LirParseError::Syntax(format!(
                            "duplicate struct field name ({sid}::{x})"
                        )));
                    }
                }
                structs.insert(sid, flds);
            }

            // extern_decl = { NEWLINE* ~ "extern" ~ decl ~ NEWLINE* }
            Rule::extern_decl => {
                let (x, typ) = create_decl(pt.into_inner().next().unwrap())?;
                if externs.insert(x, typ).is_some() {
                    return Err(LirParseError::Syntax(format!(
                        "duplicate extern name ({x})"
                    )));
                }
            }

            Rule::function_def => {
                let f = create_function(pt)?;
                let name = f.name;
                if functions.insert(name, f).is_some() {
                    return Err(LirParseError::Syntax(format!(
                        "duplicate function name ({name})"
                    )));
                }
            }

            Rule::EOI => (),

            _ => unreachable!(),
        }
    }

    Program::try_new(funptrs, structs, externs, functions).map_err(LirParseError::LirErr)
}

fn create_function(ptree: Pair<Rule>) -> Result<Function, LirParseError> {
    assert_eq!(ptree.as_rule(), Rule::function_def);

    // function_def = { "fn" ~ id ~ "(" ~ (decl ~ ("," ~ decl)*)? ~ ")" ~ "->" ~ typ ~ "{" ~ body_def ~ "}" }
    let mut inner = ptree.into_inner();

    // function name.
    let name = id(inner.next().unwrap().as_str());

    // function parameters.
    let mut prms = vec![];
    for decl in inner.take_while_ref(|pt| pt.as_rule() == Rule::decl) {
        prms.push(create_decl(decl)?);
    }

    // function return type.
    let rettyp = inner
        .next()
        .unwrap()
        .as_str()
        .parse()
        .map_err(LirParseError::Syntax)?;

    // body_def = { let? ~ block+ }
    let mut inner = inner.next().unwrap().into_inner();

    // get local declarations if they exist.
    let locals = match inner
        .take_while_ref(|pt| pt.as_rule() == Rule::r#let)
        .next()
    {
        // let = { NEWLINE* ~ "let" ~ decl ~ ("," ~ decl)* ~ NEWLINE* }
        Some(pt) => Map::from_iter(
            pt.into_inner()
                .map(create_decl)
                .collect::<Result<Vec<_>, _>>()?,
        ),
        None => Map::new(),
    };

    // get basic blocks.
    let mut body = Map::new();
    for bb in inner {
        let block = create_block(bb)?;
        let lbl = block.lbl;
        if body.insert(lbl, block).is_some() {
            return Err(LirParseError::Syntax(format!(
                "duplicate basic block label ({})",
                lbl
            )));
        }
    }

    Function::try_new(name, prms, rettyp, locals, body).map_err(LirParseError::LirErr)
}

fn create_block(ptree: Pair<Rule>) -> Result<Block, LirParseError> {
    assert_eq!(ptree.as_rule(), Rule::block);

    // block = { id ~ ":" ~ NEWLINE* ~ inst* ~ terminal }
    let mut inner = ptree.into_inner();

    // get block label.
    let lbl = id(inner.next().unwrap().as_str());

    // flip tokens to get final terminal.
    let mut inner_rev = inner.rev();
    let term = create_term(inner_rev.next().unwrap());

    // re-flip tokens to get the instructions.
    let insts = inner_rev
        .rev()
        .map(create_inst)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Block { lbl, insts, term })
}

fn create_inst(ptree: Pair<Rule>) -> Result<Inst, LirParseError> {
    assert_eq!(ptree.as_rule(), Rule::inst);

    let inner = ptree.into_inner().next().unwrap();
    match inner.as_rule() {
        // alloc_array = { id ~ "=" ~ "$alloc_array" ~ id ~ type }
        Rule::alloc_array => {
            let mut inner = inner.into_inner();
            Ok(Inst::AllocArray {
                lhs: id(inner.next().unwrap().as_str()),
                amt: id(inner.next().unwrap().as_str()),
                typ: inner
                    .next()
                    .unwrap()
                    .as_str()
                    .parse()
                    .map_err(LirParseError::Syntax)?,
            })
        }
        // alloc_single = { id ~ "=" ~ "$alloc_single" ~ typ }
        Rule::alloc_single => {
            let mut inner = inner.into_inner();
            Ok(Inst::AllocSingle {
                lhs: id(inner.next().unwrap().as_str()),
                typ: inner
                    .next()
                    .unwrap()
                    .as_str()
                    .parse()
                    .map_err(LirParseError::Syntax)?,
            })
        }
        // arith = { id ~ "=" ~ "$arith" ~ aop ~ id ~ id }
        Rule::arith => {
            let mut inner = inner.into_inner();
            Ok(Inst::Arith {
                lhs: id(inner.next().unwrap().as_str()),
                aop: create_aop(inner.next().unwrap())?,
                left: id(inner.next().unwrap().as_str()),
                right: id(inner.next().unwrap().as_str()),
            })
        }
        // call = { call_lhs? ~ "$call" ~ id ~ "(" ~ (id ~ ("," ~ id)*)? ~ ")" }
        // call_lhs = { id ~ "=" }
        Rule::call => {
            let mut inner = inner.into_inner();

            // left-hand side of call.
            let lhs = inner
                .take_while_ref(|pt| pt.as_rule() == Rule::call_lhs)
                .next()
                .map(|pt| id(pt.into_inner().next().unwrap().as_str()));

            // callee identifier.
            let callee = id(inner.next().unwrap().as_str());

            // call arguments.
            let args = inner.map(|arg| id(arg.as_str())).collect();

            Ok(Inst::Call { lhs, callee, args })
        }
        // cmp = { id ~ "=" ~ "$cmp" ~ rop ~ id ~ id }
        Rule::cmp => {
            let mut inner = inner.into_inner();
            Ok(Inst::Cmp {
                lhs: id(inner.next().unwrap().as_str()),
                rop: create_rop(inner.next().unwrap())?,
                left: id(inner.next().unwrap().as_str()),
                right: id(inner.next().unwrap().as_str()),
            })
        }
        // cnst = { id ~ "=" "$const$ ~ num }
        Rule::cnst => {
            let mut inner = inner.into_inner();
            Ok(Inst::Const {
                lhs: id(inner.next().unwrap().as_str()),
                rhs: inner
                    .next()
                    .unwrap()
                    .as_str()
                    .parse()
                    .map_err(|e| LirParseError::Syntax(format!("{e}")))?,
            })
        }
        // copy = { id ~ "=" ~ "$copy" ~ id }
        Rule::copy => {
            let mut inner = inner.into_inner();
            Ok(Inst::Copy {
                lhs: id(inner.next().unwrap().as_str()),
                rhs: id(inner.next().unwrap().as_str()),
            })
        }
        // gep = { id ~ "=" ~ "$gep" ~ id ~ id ~ "[" ~ boolean ~ "]" }
        // boolean = { "true" | "false" }
        Rule::gep => {
            let mut inner = inner.into_inner();
            Ok(Inst::Gep {
                lhs: id(inner.next().unwrap().as_str()),
                src: id(inner.next().unwrap().as_str()),
                idx: id(inner.next().unwrap().as_str()),
                checked: inner.next().unwrap().as_str() == "true",
            })
        }
        // gfp = { id ~ "=" ~ "$gfp" ~ id ~ id ~ "::" ~ id }
        Rule::gfp => {
            let mut inner = inner.into_inner();
            Ok(Inst::Gfp {
                lhs: id(inner.next().unwrap().as_str()),
                src: id(inner.next().unwrap().as_str()),
                sid: id(inner.next().unwrap().as_str()),
                fld: id(inner.next().unwrap().as_str()),
            })
        }
        // load = { id ~ "=" ~ "$load" ~ id }
        Rule::load => {
            let mut inner = inner.into_inner();
            Ok(Inst::Load {
                lhs: id(inner.next().unwrap().as_str()),
                src: id(inner.next().unwrap().as_str()),
            })
        }
        // store = { "$store" ~ id ~ id }
        Rule::store => {
            let mut inner = inner.into_inner();
            Ok(Inst::Store {
                dst: id(inner.next().unwrap().as_str()),
                op: id(inner.next().unwrap().as_str()),
            })
        }
        _ => unreachable!(),
    }
}

fn create_term(ptree: Pair<Rule>) -> Terminal {
    assert_eq!(ptree.as_rule(), Rule::terminal);

    let inner = ptree.into_inner().next().unwrap();
    match inner.as_rule() {
        // branch = { "$branch" ~ id ~ id ~ id }
        Rule::branch => {
            let mut inner = inner.into_inner();
            Terminal::Branch {
                guard: id(inner.next().unwrap().as_str()),
                tt: id(inner.next().unwrap().as_str()),
                ff: id(inner.next().unwrap().as_str()),
            }
        }
        // jump = { "$jump" ~ id }
        Rule::jump => Terminal::Jump(id(inner.into_inner().next().unwrap().as_str())),
        // ret = { "$ret" ~ id }
        Rule::ret => Terminal::Ret(id(inner.into_inner().next().unwrap().as_str())),
        _ => unreachable!(),
    }
}

fn create_aop(ptree: Pair<Rule>) -> Result<ArithOp, LirParseError> {
    assert_eq!(ptree.as_rule(), Rule::aop);
    match ptree.as_str() {
        "add" => Ok(ArithOp::Add),
        "sub" => Ok(ArithOp::Sub),
        "mul" => Ok(ArithOp::Mul),
        "div" => Ok(ArithOp::Div),
        _ => Err(LirParseError::Syntax(format!(
            "unknown arithmetic operator {}",
            ptree.as_str()
        ))),
    }
}

fn create_rop(ptree: Pair<Rule>) -> Result<RelOp, LirParseError> {
    assert_eq!(ptree.as_rule(), Rule::rop);
    match ptree.as_str() {
        "eq" => Ok(RelOp::Eq),
        "ne" => Ok(RelOp::NotEq),
        "lt" => Ok(RelOp::Lt),
        "lte" => Ok(RelOp::Lte),
        "gt" => Ok(RelOp::Gt),
        "gte" => Ok(RelOp::Gte),
        _ => Err(LirParseError::Syntax(format!(
            "unknown relational operator {}",
            ptree.as_str()
        ))),
    }
}

fn create_decl(ptree: Pair<Rule>) -> Result<(Id, Type), LirParseError> {
    assert_eq!(ptree.as_rule(), Rule::decl);

    // decl = { id ~ ":" ~ typ }
    let mut inner = ptree.into_inner();

    let id = id(inner.next().unwrap().as_str());
    let typ = inner
        .next()
        .unwrap()
        .as_str()
        .parse()
        .map_err(LirParseError::Syntax)?;

    Ok((id, typ))
}
