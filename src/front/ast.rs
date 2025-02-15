//! cflat abstract syntax tree data structure. enforces the following invariants
//! (i.e., an AST node cannot be constructed unless the invariants are true):
//!
//! - externs must have function type
//! - no duplicate names amongst struct, externs, and functions
//! - no duplicate names amongst struct fields
//! - no duplicate names amongst function parameters/locals
//! - identifiers must be syntactically valid
//! - num values must be non-negative
//!
//! using the `unchecked_insert_*` functions can create an Ast that does not
//! obey the invariants; this is so that we can create ungrammatical Asts for
//! parser test case generation.

use itertools::Itertools;
use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    marker::PhantomData,
    str::FromStr,
};
use to_vec::ToVec;

// note that we re-export Type for convenience.
pub use crate::types::Type;

use crate::{
    front::typecheck,
    utils::{Unvalidated, Validated, Validity},
    Set,
};

use super::{lex::lex, parse::parse};

/// a cflat program. must be constructed with Program::try_new().
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct Program<V: Validity> {
    /// user-defined struct types
    structs: Set<Struct>,
    /// external function declarations
    externs: Set<Decl>,
    /// user-defined functions
    functions: Set<Function>,
    /// tracking validity of the program
    phantom: PhantomData<V>,
}

/// identifier declaration.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct Decl {
    /// the name being declared
    pub name: Identifier,
    /// the type of that name
    pub typ: Type,
}

/// struct type declaration. must be constructed with Struct::try_new().
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
    /// the struct type name
    pub name: Identifier,
    /// the struct fields and their types
    fields: Set<Decl>,
}

/// function definition. must be constructed with Function::try_new().
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct Function {
    /// function name
    pub name: Identifier,
    /// parameters
    prms: Vec<Decl>,
    /// return type
    pub rettyp: Type,
    /// local variables
    locals: Set<Decl>,
    /// function body
    pub stmts: Vec<Stmt>,
}

/// statement.
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[allow(missing_docs)]
pub enum Stmt {
    /// set the value at Place to the value of Exp
    Assign(Place, Exp),
    /// function call
    Call(FunCall),
    /// conditional
    If {
        guard: Exp,
        tt: Vec<Stmt>,
        ff: Vec<Stmt>,
    },
    /// while loop
    While(Exp, Vec<Stmt>),
    /// break out of the enclosing While or For loop
    Break,
    /// skip to the next iteration of the enclosing While or For loop
    Continue,
    /// return from the enclosing function
    Return(Exp),
}

/// possible expressions.
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[allow(missing_docs)]
pub enum ExpI {
    /// the value referred to by a given place
    Val(Place),
    /// 64-bit signed integer
    Num(NonNegative),
    /// null pointer value
    Nil,
    /// ternary conditional: `guard ? tt : ff`
    Select { guard: Exp, tt: Exp, ff: Exp },
    /// unary operation
    UnOp(UnaryOp, Exp),
    /// binary operation
    BinOp { op: BinaryOp, left: Exp, right: Exp },
    /// allocate a single object
    NewSingle(Type),
    /// allocate an array of objects of the specified length
    NewArray(Type, Exp),
    /// function call
    Call(FunCall),
}

/// all expressions are interned to avoid duplication. we implement the Deref
/// trait to give access to the underlying ExpI (skipping through the Intern<>
/// wrapper).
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
pub struct Exp(internment::Intern<ExpI>);

/// function call (shared between Stmt and Exp).
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct FunCall {
    /// evaluates to the function being called
    pub callee: Exp,
    /// the call arguments
    pub args: Vec<Exp>,
}

/// place (aka lvalue); the location a value is stored.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[allow(missing_docs)]
pub enum Place {
    /// a variable
    Id(Identifier),
    /// pointer dereference
    Deref(Exp),
    /// array access
    ArrayAccess { array: Exp, idx: Exp },
    /// struct field access
    FieldAccess { ptr: Exp, field: Identifier },
}

/// unary operations.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum UnaryOp {
    /// integer negation
    Neg,
    /// logical negation on integers (0 = false, otherwise true)
    Not,
}

/// binary operations.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum BinaryOp {
    /// integer signed addition
    Add,
    /// integer signed subtraction
    Sub,
    /// integer signed multiplication
    Mul,
    /// integer signed division
    Div,
    /// logical conjunction on integers (0 = false, otherwise true)
    And,
    /// logical disjunction on integers (0 = false, otherwise true)
    Or,
    /// integer, pointer, array (reference) equality
    Eq,
    /// integer, pointer, array (reference) disequality
    NotEq,
    /// integer comparison: <
    Lt,
    /// integer comparison: <=
    Lte,
    /// integer comparison: >
    Gt,
    /// integer comparison: >=
    Gte,
}

/// valid identifiers. we implement the Deref trait to give access to the
/// underlying String (skipping through the Intern<> wrapper). must be
/// constructed with Identifier::try_new().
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
#[allow(missing_docs)]
pub struct Identifier(internment::Intern<String>);

/// non-negative integers. must be constructed with NonNegative::try_new().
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
    derive_more::From,
)]
#[allow(missing_docs)]
pub struct NonNegative(i64);

// SECTION: AST validation error

/// possible AST invariant violations.
#[derive(thiserror::Error, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(missing_docs)]
pub enum AstError {
    #[error("externs must have function type ({0})")]
    IncorrectExternType(Decl),
    #[error("no duplicate names amongst struct, externs, and functions ({0})")]
    DuplicateToplevelNames(Identifier),
    #[error("no duplicate names amongst function parameters/locals ({0})")]
    DuplicateLocalNames(Identifier),
    #[error("no duplicate names amongst struct fields ({0})")]
    DuplicateStructFields(Identifier),
    #[error("identifier {0} is not syntactically valid")]
    InvalidIdentifier(String),
    #[error("number {0} is not non-negative")]
    NegativeNum(i64),
}

// SECTION: enforcing AST invariants

// we only allow Program, Struct, Function, Identifier, and NonNegative nodes to
// be created using the try_new() associated functions so that we can enforce
// the invariants described by ast::AstError. Programs can only be created as
// Unvalidated; the only way to get a Program<Validated> is to call the
// validate() method on a Program<Unvalidated>.

impl<V: Validity> Program<V> {
    /// getter for structs field.
    pub fn structs(&self) -> &Set<Struct> {
        &self.structs
    }

    /// getter for externs field.
    pub fn externs(&self) -> &Set<Decl> {
        &self.externs
    }

    /// getter for functions field.
    pub fn functions(&self) -> &Set<Function> {
        &self.functions
    }
}

impl Program<Validated> {
    /// downgrade a validated program into an unvalidated program.
    pub fn unvalidate(self) -> Program<Unvalidated> {
        Program::try_new(self.structs, self.externs, self.functions).unwrap()
    }
}

impl Program<Unvalidated> {
    /// create a Program, enforcing the required invariants.
    pub fn try_new(
        structs: Set<Struct>,
        externs: Set<Decl>,
        functions: Set<Function>,
    ) -> Result<Self, AstError> {
        Program::check_names(&structs, &externs, &functions)?;
        Program::check_externs(&externs)?;

        Ok(Program {
            structs,
            externs,
            functions,
            phantom: PhantomData,
        })
    }

    /// adds a function to the program, returning an error if the new function
    /// violates the required program invariants (and does not add the new
    /// function in that case).
    pub fn try_add_function(&mut self, fun: Function) -> Result<(), AstError> {
        let mut funs = self.functions.clone();
        funs.insert(fun.clone());
        Program::check_names(&self.structs, &self.externs, &funs)?;
        self.functions.insert(fun);
        Ok(())
    }

    /// adds a function to the program, replacing any existing function of the
    /// same name, returning an error if the new function violates the required
    /// program invariants (and does not add the function in that case).
    pub fn add_or_replace_function(&mut self, fun: Function) -> Result<(), AstError> {
        self.functions.retain(|f| f.name != fun.name);
        self.try_add_function(fun)
    }

    /// typecheck the program and return a validated program or an error.
    pub fn validate(
        self,
    ) -> Result<Program<Validated>, (Program<Unvalidated>, typecheck::TypeError)> {
        match typecheck::typecheck(&self) {
            Ok(_) => Ok(Program::<Validated> {
                structs: self.structs,
                externs: self.externs,
                functions: self.functions,
                phantom: PhantomData,
            }),
            Err(te) => Err((self, te)),
        }
    }

    /// removes the function with the given name from the program.
    pub fn remove_function(&mut self, name: Identifier) {
        self.functions.retain(|f| f.name != name);
    }

    /// removes the given extern from the program.
    pub fn remove_extern(&mut self, ex: Decl) {
        self.externs.remove(&ex);
    }

    /// removes the struct with the given name from the program.
    pub fn remove_struct(&mut self, name: Identifier) {
        self.structs.retain(|st| st.name != name);
    }

    /// inserts the given function into the program without checking the Ast
    /// invariants.
    pub fn unchecked_insert_function(&mut self, fun: Function) {
        self.functions.insert(fun);
    }

    /// inserts the given extern into the program without checking the Ast
    /// invariants.
    pub fn unchecked_insert_extern(&mut self, ex: Decl) {
        self.externs.insert(ex);
    }

    /// inserts the given struct into the program without checking the Ast
    /// invariants.
    pub fn unchecked_insert_struct(&mut self, st: Struct) {
        self.structs.insert(st);
    }

    // no duplicate names amongst structs, externs, and functions.
    fn check_names(
        structs: &Set<Struct>,
        externs: &Set<Decl>,
        functions: &Set<Function>,
    ) -> Result<(), AstError> {
        let mut names = Set::new();
        if let Some(name) = structs
            .iter()
            .map(|s| &s.name)
            .chain(externs.iter().map(|d| &d.name))
            .chain(functions.iter().map(|f| &f.name))
            .find(|&name| !names.insert(name))
            .copied()
        {
            Err(AstError::DuplicateToplevelNames(name))
        } else {
            Ok(())
        }
    }

    // all externs have Fn type.
    fn check_externs(externs: &Set<Decl>) -> Result<(), AstError> {
        if let Some(decl) = externs
            .iter()
            .find(|Decl { typ, .. }| !typ.is_fn())
            .copied()
        {
            Err(AstError::IncorrectExternType(decl))
        } else {
            Ok(())
        }
    }
}

impl Struct {
    /// create a Struct, enforcing the required invariants.
    pub fn try_new(name: Identifier, fields: Set<Decl>) -> Result<Self, AstError> {
        Struct::check_names(&fields)?;
        Ok(Struct { name, fields })
    }

    /// create a Struct wiithout checking the required invariants.
    pub fn unchecked_new(name: Identifier, fields: Set<Decl>) -> Self {
        Struct { name, fields }
    }

    /// getter for fields field.
    pub fn fields(&self) -> &Set<Decl> {
        &self.fields
    }

    /// adds a field to the struct, returning an error if the fields now violate
    /// the required program invariants (and does not add the new field in that
    /// case).
    pub fn add_field(&mut self, fld: Decl) -> Result<(), AstError> {
        let mut new_flds = self.fields.clone();
        new_flds.insert(fld);
        Struct::check_names(&new_flds)?;
        self.fields = new_flds;
        Ok(())
    }

    // no duplicate names amongst struct fields.
    fn check_names(fields: &Set<Decl>) -> Result<(), AstError> {
        let mut names = Set::new();
        if let Some(name) = fields
            .iter()
            .find(|d| !names.insert(&d.name))
            .map(|d| d.name)
        {
            Err(AstError::DuplicateStructFields(name))
        } else {
            Ok(())
        }
    }
}

impl Function {
    /// create a Function, enforcing the required invariants.
    pub fn try_new(
        name: Identifier,
        prms: Vec<Decl>,
        rettyp: Type,
        locals: Set<Decl>,
        stmts: Vec<Stmt>,
    ) -> Result<Self, AstError> {
        Function::check_names(&prms, &locals)?;
        Ok(Function {
            name,
            prms,
            rettyp,
            locals,
            stmts,
        })
    }

    /// getter for prms field.
    pub fn prms(&self) -> &[Decl] {
        &self.prms
    }

    /// getter for locals field.
    pub fn locals(&self) -> &Set<Decl> {
        &self.locals
    }

    /// adds locals to the function, returning an error if the locals violate
    /// the required program invariants (and does not add the new locals in that
    /// case).
    pub fn add_locals(&mut self, locals: &[Decl]) -> Result<(), AstError> {
        let mut new_locals: Set<Decl> = locals.iter().cloned().collect();
        new_locals.extend(self.locals.iter());
        Function::check_names(&self.prms, &new_locals)?;
        self.locals = new_locals;
        Ok(())
    }

    /// remove the given local; no effect if `x` is not a local.
    pub fn remove_local(&mut self, x: &Decl) {
        self.locals.retain(|d| d != x);
    }

    /// insert the given decl into the function's locals, without checking the
    /// Ast invariants.
    pub fn unchecked_insert_local(&mut self, x: Decl) {
        self.locals.insert(x);
    }

    /// insert the given decl into the function's parameters, without checking
    /// the Ast invariants.
    pub fn unchecked_insert_param(&mut self, x: Decl) {
        self.prms.push(x);
    }

    /// replace the parameter `old` the `new` in the function's parameters,
    /// without checking the Ast invariants. `old` must exist in the parameters.
    pub fn unchecked_replace_param(&mut self, old: &Decl, new: Decl) {
        if let Some(idx) = self.prms.iter().position(|d| d == old) {
            self.prms[idx] = new;
        } else {
            panic!("parameter does not exist");
        }
    }

    /// computes function type.
    pub fn fn_type(&self) -> Type {
        Type::fn_ty(
            self.prms.iter().map(|&Decl { typ, .. }| typ).to_vec(),
            self.rettyp,
        )
    }

    // no duplicate names amongst parameters and locals.
    fn check_names(prms: &[Decl], locals: &Set<Decl>) -> Result<(), AstError> {
        let mut names = Set::new();
        if let Some(name) = prms
            .iter()
            .map(|d| &d.name)
            .chain(locals.iter().map(|d| &d.name))
            .find(|&name| !names.insert(name))
            .copied()
        {
            Err(AstError::DuplicateLocalNames(name))
        } else {
            Ok(())
        }
    }
}

impl Identifier {
    /// create a new Identifier, enforcing the required invariants.
    pub fn try_new(name: &str) -> Result<Self, AstError> {
        Identifier::try_into(name.to_string())
    }

    /// create a new Identifier, enforcing the required invariants.
    pub fn try_into(name: String) -> Result<Self, AstError> {
        // the regex for valid identifiers.
        static RE_IDENTIFIERS: std::sync::LazyLock<regex::Regex> =
            std::sync::LazyLock::new(|| regex::Regex::new(r"^[a-zA-Z]([a-zA-Z0-9_])*$").unwrap());

        if RE_IDENTIFIERS.is_match(&name) {
            Ok(Identifier(internment::Intern::new(name)))
        } else {
            Err(AstError::InvalidIdentifier(name))
        }
    }

    /// create a new Identifier without checking the required invariants.
    pub fn new_unchecked(name: &str) -> Self {
        Identifier(internment::Intern::new(name.to_string()))
    }

    /// return the interned string for this identifier.
    pub fn interned(&self) -> internment::Intern<String> {
        self.0
    }

    /// return the identifier as a string reference.
    pub fn str(&self) -> &str {
        &self.0
    }
}

impl std::ops::Deref for Identifier {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl NonNegative {
    /// create a new NonNegative, enforcing the required invariants.
    pub fn try_new(n: i64) -> Result<Self, AstError> {
        if n >= 0 {
            Ok(NonNegative(n))
        } else {
            Err(AstError::NegativeNum(n))
        }
    }

    /// get the value of the non-negative integer.
    pub fn val(&self) -> i64 {
        self.0
    }
}

// SECTION: abstracting Exp internment

// we'd like to hide the use of internment to make things more ergonomic and
// allow for switching out different internment schemes more easily.

impl Exp {
    /// create Exp(_).
    pub fn new(e: ExpI) -> Self {
        Exp(internment::Intern::new(e))
    }

    /// create Exp(ExpI::Val(_)).
    pub fn val(p: Place) -> Self {
        Exp::new(ExpI::Val(p))
    }

    /// create Exp(ExpI::Val(Place::Id(_))).
    pub fn id(id: Identifier) -> Self {
        Exp::new(ExpI::Val(Place::Id(id)))
    }

    /// create Exp(ExpI::Val(Place::Id(Identifier(_)))).
    pub fn id_str(id: &str) -> Result<Self, AstError> {
        Ok(Exp::new(ExpI::Val(Place::id_str(id)?)))
    }

    /// create an identifier Exp without verifying that the name is a valid
    /// Identifier.
    pub fn id_str_unchecked(id: &str) -> Self {
        Exp::new(ExpI::Val(Place::id_str_unchecked(id)))
    }

    /// create Exp(ExpI::Val(Place::Deref(_))).
    pub fn deref(ptr: Exp) -> Self {
        Exp::new(ExpI::Val(Place::Deref(ptr)))
    }

    /// create Exp(ExpI::Val(Place::ArrayAccess(_,_))).
    pub fn array_access(array: Exp, idx: Exp) -> Self {
        Exp::new(ExpI::Val(Place::ArrayAccess { array, idx }))
    }

    /// create Exp(ExpI::Val(Place::FieldAccess(_,_))).
    pub fn field(ptr: Exp, field: Identifier) -> Self {
        Exp::new(ExpI::Val(Place::FieldAccess { ptr, field }))
    }

    /// create Exp(ExpI::Num(_)).
    pub fn num(n: NonNegative) -> Self {
        Exp::new(ExpI::Num(n))
    }

    /// create Exp(ExpI::Num(NonNegative(_))).
    pub fn num_int(n: i64) -> Result<Self, AstError> {
        Ok(Exp::new(ExpI::Num(NonNegative::try_new(n)?)))
    }

    /// create Exp(ExpI::Nil).
    pub fn nil() -> Self {
        Exp::new(ExpI::Nil)
    }

    /// create Exp(ExpI::Select(_,_,_)).
    pub fn select(guard: Exp, tt: Exp, ff: Exp) -> Self {
        Exp::new(ExpI::Select { guard, tt, ff })
    }

    /// create Exp(ExpI::UnOp(_,_)).
    pub fn unop(op: UnaryOp, e: Exp) -> Self {
        Exp::new(ExpI::UnOp(op, e))
    }

    /// create Exp(ExpI::BinOp(_,_,_)).
    pub fn binop(op: BinaryOp, left: Exp, right: Exp) -> Self {
        Exp::new(ExpI::BinOp { op, left, right })
    }

    /// create Exp(ExpI::NewSingle(_)).
    pub fn new_single(t: Type) -> Self {
        Exp::new(ExpI::NewSingle(t))
    }

    /// create Exp(ExpI::NewArray(_,_)).
    pub fn new_array(t: Type, amt: Exp) -> Self {
        Exp::new(ExpI::NewArray(t, amt))
    }

    /// create Exp(ExpI::Call(_)).
    pub fn call(fcall: FunCall) -> Self {
        Exp::new(ExpI::Call(fcall))
    }
}

impl std::ops::Deref for Exp {
    type Target = ExpI;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Place {
    /// create a Place::Id(Identifier(_)).
    pub fn id_str(id: &str) -> Result<Self, AstError> {
        Ok(Place::Id(Identifier::try_new(id)?))
    }

    /// create an identifier Place without varifying that the name is a valid
    /// Identifier.
    pub fn id_str_unchecked(id: &str) -> Self {
        Place::Id(Identifier::new_unchecked(id))
    }
}

// SECTION: Display (output as cflat source code)

// helper function to format items using standard or alternate displays,
// depending on the value of `alt`.
fn format<T: Display>(x: T, alt: bool) -> String {
    if !alt {
        format!("{x}")
    } else {
        format!("{x:#}")
    }
}

impl<V: Validity> Display for Program<V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        self.structs
            .iter()
            .for_each(|st| writeln!(f, "{}\n", format(st, f.alternate())).unwrap());

        self.externs
            .iter()
            .for_each(|d| writeln!(f, "extern {};", format(d, f.alternate())).unwrap());

        write!(
            f,
            "{}",
            if !self.structs.is_empty() || !self.externs.is_empty() {
                "\n"
            } else {
                ""
            }
        )?;

        writeln!(
            f,
            "{}",
            self.functions
                .iter()
                .map(|fun| format(fun, f.alternate()))
                .join("\n\n")
        )
    }
}

impl Display for Decl {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(
            f,
            "{}: {}",
            format(self.name, f.alternate()),
            format(self.typ, f.alternate())
        )
    }
}

impl Display for Struct {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(
            f,
            "struct {} {{\n{}\n}}",
            format(self.name, f.alternate()),
            self.fields
                .iter()
                .map(|d| format!("  {}", format(d, f.alternate())))
                .join(",\n")
        )
    }
}

impl Display for Function {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        writeln!(
            f,
            "fn {}({}) -> {} {{",
            format(self.name, f.alternate()),
            self.prms
                .iter()
                .map(|d| format(d, f.alternate()))
                .join(", "),
            format(self.rettyp, f.alternate())
        )?;

        if !self.locals.is_empty() {
            writeln!(
                f,
                "  let {};\n",
                self.locals
                    .iter()
                    .map(|d| format(d, f.alternate()))
                    .join(", ")
            )?;
        }

        write!(
            f,
            "{}}}",
            add_indent(
                &self
                    .stmts
                    .iter()
                    .map(|s| format(s, f.alternate()))
                    .join("\n")
            )
        )
    }
}

impl Display for Stmt {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Stmt::Assign(lhs, rhs) => write!(
                f,
                "{} = {};",
                format(lhs, f.alternate()),
                format(rhs, f.alternate())
            )?,
            Stmt::Call(call) => write!(f, "{};", format(call, f.alternate()))?,
            Stmt::If { guard, tt, ff } => {
                write!(
                    f,
                    "if {} {{\n{}}}",
                    format(guard, f.alternate()),
                    add_indent(&tt.iter().map(|s| format(s, f.alternate())).join("\n"))
                )?;
                if !ff.is_empty() {
                    write!(
                        f,
                        " else {{\n{}}}",
                        add_indent(&ff.iter().map(|s| format(s, f.alternate())).join("\n"))
                    )?;
                }
            }
            Stmt::While(g, body) => write!(
                f,
                "while {} {{\n{}}}",
                format(g, f.alternate()),
                add_indent(&body.iter().map(|s| format(s, f.alternate())).join("\n"))
            )?,
            Stmt::Break => write!(f, "break;")?,
            Stmt::Continue => write!(f, "continue;")?,
            Stmt::Return(e) => write!(f, "return {};", format(e, f.alternate()))?,
        }
        Ok(())
    }
}

// by default uses minimal parentheses (i.e., only if the parentheses are
// required to establish precedence); use the alternate format specifier to
// always use parentheses even when they aren't needed. for example:
// `println!("{}", expi)` uses minimal parentheses and `println!("{:#}, expi)`
// always uses parentheses.
impl Display for ExpI {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            ExpI::Val(p) => write!(f, "{}", format(p, f.alternate()))?,
            ExpI::Num(n) => write!(f, "{}", format(n, f.alternate()))?,
            ExpI::Nil => write!(f, "nil")?,
            ExpI::Select { guard, tt, ff } => {
                if f.alternate() {
                    write!(
                        f,
                        "({} ? {} : {})",
                        format(guard, true),
                        format(tt, true),
                        format(ff, true)
                    )?
                } else {
                    let tt_str = if tt.precedence() <= self.precedence() {
                        format!("({tt})")
                    } else {
                        format!("{tt}")
                    };
                    let ff_str = if ff.precedence() <= self.precedence() {
                        format!("({ff})")
                    } else {
                        format!("{ff}")
                    };
                    write!(f, "{guard} ? {tt_str} : {ff_str}")?
                }
            }
            ExpI::UnOp(op, e) => {
                if f.alternate() {
                    match op {
                        UnaryOp::Neg => write!(f, "{}{}", format(op, true), format(e, true))?,
                        UnaryOp::Not => write!(f, "{} {}", format(op, true), format(e, true))?,
                    }
                } else {
                    let e_str = if e.precedence() < self.precedence() {
                        format!("({e})")
                    } else {
                        format!("{e}")
                    };
                    match op {
                        UnaryOp::Neg => write!(f, "{op}{e_str}")?,
                        UnaryOp::Not => write!(f, "{op} {e_str}")?,
                    }
                }
            }
            ExpI::BinOp { op, left, right } => {
                if f.alternate() {
                    write!(
                        f,
                        "({} {} {})",
                        format(left, true),
                        format(op, true),
                        format(right, true)
                    )?
                } else {
                    let left_str = if left.precedence() < self.precedence() {
                        format!("({left})")
                    } else {
                        format!("{left}")
                    };
                    let right_str = if right.precedence() <= self.precedence() {
                        format!("({right})")
                    } else {
                        format!("{right}")
                    };
                    write!(f, "{left_str} {op} {right_str}")?;
                }
            }
            ExpI::NewSingle(t) => {
                if f.alternate() {
                    write!(f, "(new {})", format(t, true))?
                } else {
                    write!(f, "new {t}")?
                }
            }
            ExpI::NewArray(t, e) => write!(
                f,
                "[{}; {}]",
                format(t, f.alternate()),
                format(e, f.alternate())
            )?,
            ExpI::Call(call) => write!(f, "{}", format(call, f.alternate()))?,
        }
        Ok(())
    }
}

// helpers for Display of ExpI, specifically for figuring out when to use parentheses.
impl ExpI {
    // map an ExpI to a precedence level (greater means higher precedence).
    fn precedence(&self) -> i64 {
        match self {
            ExpI::Val(p) => p.precedence(),
            ExpI::Select { .. } => 1,
            ExpI::UnOp(_, _) => 6,
            ExpI::BinOp { op, .. } => match op {
                BinaryOp::Add | BinaryOp::Sub => 4,
                BinaryOp::Mul | BinaryOp::Div => 5,
                BinaryOp::And | BinaryOp::Or => 2,
                _ => 3,
            },
            ExpI::NewSingle(_) => 7,
            _ => 8,
        }
    }
}

impl Display for FunCall {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(
            f,
            "{}({})",
            if !f.alternate() && matches!(*(self.callee), ExpI::Select { .. }) {
                format!("({})", self.callee)
            } else {
                format(self.callee, f.alternate())
            },
            self.args
                .iter()
                .map(|e| format(e, f.alternate()))
                .join(", ")
        )?;
        Ok(())
    }
}

impl Display for Place {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Place::Id(id) => write!(f, "{id}")?,
            Place::Deref(e) => {
                if f.alternate() {
                    write!(f, "{}.*", format(e, true))?
                } else {
                    let deref_str = if e.precedence() < self.precedence() {
                        format!("({e})")
                    } else {
                        format!("{e}")
                    };
                    write!(f, "{deref_str}.*")?
                }
            }
            Place::ArrayAccess { array, idx } => {
                if f.alternate() {
                    write!(f, "{}[{}]", format(array, true), format(idx, true))?;
                } else {
                    let array_str = if array.precedence() < self.precedence() {
                        format!("({array})")
                    } else {
                        format!("{array}")
                    };
                    write!(f, "{array_str}[{idx}]")?;
                }
            }
            Place::FieldAccess { ptr, field } => {
                if f.alternate() {
                    write!(f, "{}.{}", format(ptr, true), format(field, true))?;
                } else {
                    let ptr_str = if ptr.precedence() < self.precedence() {
                        format!("({ptr})")
                    } else {
                        format!("{ptr}")
                    };
                    write!(f, "{ptr_str}.{field}")?;
                }
            }
        }
        Ok(())
    }
}

// helpers for Display of Place, specifically for figuring out when to use parentheses.
impl Place {
    // map a Place to a precedence level (greater means higher precedence).
    fn precedence(&self) -> i64 {
        match self {
            Place::ArrayAccess { .. } | Place::FieldAccess { .. } => 7,
            _ => 8,
        }
    }
}

impl Display for UnaryOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            UnaryOp::Neg => write!(f, "-")?,
            UnaryOp::Not => write!(f, "not")?,
        }
        Ok(())
    }
}

impl Display for BinaryOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            BinaryOp::Add => write!(f, "+")?,
            BinaryOp::Sub => write!(f, "-")?,
            BinaryOp::Mul => write!(f, "*")?,
            BinaryOp::Div => write!(f, "/")?,
            BinaryOp::And => write!(f, "and")?,
            BinaryOp::Or => write!(f, "or")?,
            BinaryOp::Eq => write!(f, "==")?,
            BinaryOp::NotEq => write!(f, "!=")?,
            BinaryOp::Lt => write!(f, "<")?,
            BinaryOp::Lte => write!(f, "<=")?,
            BinaryOp::Gt => write!(f, ">")?,
            BinaryOp::Gte => write!(f, ">=")?,
        }
        Ok(())
    }
}

// add indentation to each line of `s`.
fn add_indent(s: &str) -> String {
    let mut out = "".to_string();
    for line in s.lines() {
        out.push_str("  ");
        out.push_str(line);
        out.push('\n');
    }
    out
}

// SECTION: Debug (output as a data structure)

// we'll use the default derived Debug format to output the AST as a data
// structure, except we want to hide the use of internment, the Identifier
// newtype, and the NonNegative newtype because they are private implementation
// details. To do this, we need to implement our own Debug traits for those data
// types. It could be argued that we should define our own printer instead of
// using Debug in this way, but Debug does 99% of what we want already.

// ignore the Exp newtype and internment::Intern<> wrapper and use the Debug
// implementation of the underlying ExpI.
impl std::fmt::Debug for Exp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        std::fmt::Debug::fmt(&*(self.0), f)
    }
}

// ignore the Identifier newtype and use the Debug implementation of the
// underlying String.
impl std::fmt::Debug for Identifier {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        std::fmt::Debug::fmt(&self.0, f)
    }
}

// ignore the NonNegative newtype and use the Debug implementation of the
// underlying i64.
impl std::fmt::Debug for NonNegative {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        std::fmt::Debug::fmt(&self.0, f)
    }
}

// SECTION: parsing source code

impl FromStr for Program<Unvalidated> {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse(&lex(s))
    }
}
