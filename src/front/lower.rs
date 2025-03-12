//! lower the AST to LIR.
use crate::{
    front::ast::{self, Decl, Exp, Function, Stmt, Struct},
    middle::lir::{self, id, Inst, Terminal},
    types::Type,
    utils::Validated,
    Map, Set,
};

// SECTION: public interface

/// translate a valid AST into LIR format.
pub fn lower(prog: ast::Program<Validated>) -> Result<lir::Program, lir::LirError> {
    // Initialize the lowering context
    let mut low = Lower::new();

    lower_structs(&mut low, prog.structs());
    lower_externs(&mut low, prog.externs());
    lower_funptrs(&mut low, prog.functions());

    let mut functions: Map<lir::Id, lir::Function> = Map::new();

    for function in prog.functions() {
        functions.insert(id(&*function.name), lower_function(&mut low, function)?);
    }

    // 4. lower each function.
    // 5. create the lir::Program object.
    lir::Program::try_new(low.funptrs, low.structs, low.externs, functions) 
}

// SECTION: lowering utilities

#[allow(dead_code)] // remove after you implement this module
struct Lower {
    funptrs: Map<lir::Id, Type>,
    structs: Map<lir::Id, Map<lir::Id, Type>>,
    externs: Map<lir::Id, Type>,
    prms: Vec<(lir::Id, Type)>,
    locals: Map<lir::Id, Type>,
    // translation vector
    tv: Vec<TvEntry>,
    // for initializing constants
    const_insts: Vec<Inst>,
    // for re-using fresh locals.  The second element of the key is whether
    // the local is used for an inner pointer.
    fresh_vars: Map<(Type, bool), Vec<lir::Id>>,
    // for creating fresh locals
    fresh_ctr: i64,
    // for creating fresh block labels
    bb_ctr: i64,
}

#[allow(dead_code)] // remove after you implement this module
impl Lower {
    fn new() -> Self {
        Lower {
            funptrs: Map::new(),
            structs: Map::new(),
            externs: Map::new(),
            prms: vec![],
            locals: Map::new(),
            tv: vec![],
            const_insts: vec![],
            fresh_vars: Map::new(),
            fresh_ctr: 0,
            bb_ctr: 0,
        }
    }

    // reset per-function lowering information.
    fn perfun_reset(&mut self) {
        self.prms = vec![];
        self.locals = Map::new();
        self.tv = vec![];
        self.const_insts = vec![];
        self.fresh_vars = Map::new();
        self.fresh_ctr = 0;
        self.bb_ctr = 0;
    }

    // add an instruction to the translation vector.
    fn emit_inst(&mut self, inst: Inst) {
        self.tv.push(TvEntry::Inst(inst));
    }

    // add a terminal instruction to the translation vector.
    fn emit_term(&mut self, term: Terminal) {
        self.tv.push(TvEntry::Term(term));
    }

    // add a label to the translation vector.
    fn emit_lbl(&mut self, lbl: lir::Id) {
        self.tv.push(TvEntry::Label(lbl));
    }

    // shared implementation behind fresh_non_inner and fresh_inner.  generates
    // a fresh variable for the given type and flag for whether it is an inner
    // variable, re-using a previously-created fresh variable if possible.
    //
    // do not call this function directly, use `fresh_inner()` or
    // `fresh_non_inner()`.
    fn fresh_impl(&mut self, typ: Type, is_inner: bool) -> lir::Id {
        if let Some(list) = self.fresh_vars.get_mut(&(typ, is_inner)) {
            if let Some(var) = list.pop() {
                // Free var of correct type available for reuse
                return var;
            }
        }

        self.fresh_ctr += 1;
        let name = (if is_inner { "_inner_" } else { "_tmp_" }).to_string() + &self.fresh_ctr.to_string();
        id(&name)
    }

    // generate a fresh variable of the given type (re-using a previously
    // created fresh variable if possible).  the created variable cannot be used
    // for inner pointers.
    fn fresh_non_inner(&mut self, typ: &Type) -> lir::Id {
        self.fresh_impl(*typ, false)
    }

    // generate a fresh variable of the given type (re-using a previously
    // created fresh variable if possible).  the created variable cannot be used
    // for non-inner pointers.
    fn fresh_inner(&mut self, typ: &Type) -> lir::Id {
        self.fresh_impl(*typ, true)
    }

    // release previously created fresh variables back to the available pool for
    // future calls to the `fresh()` family of functions. for convenience the
    // arguments can include user-defined program variables as well as variables
    // created by the `fresh()` family of functions, but only the last set are
    // considered released.
    fn release(&mut self, vars: &[lir::Id]) {
        // at end of each statement, call release()
        // eg. x = 1 + 2; x = 3 + 4;
        // call release at end of x = 1 + 2; (uses _tmp1 to store 1+2) so _tmp1 can now store 3+4
        for var in vars.iter() {
            let key = (self.type_of(var), var.starts_with("_inner_"));
            if let Some(fresh_vec) = self.fresh_vars.get(&key) {
                fresh_vec.push(*var);
            }
        }
    }

    // return a fresh basic block label.
    fn label(&mut self) -> lir::Id {
        self.bb_ctr += 1;
        lir::id(&("lbl".to_string() + &self.bb_ctr.to_string()))
    }

    // return the type of variable `x`.
    fn type_of(&self, x: &lir::Id) -> Type {
        // If not local var, could be function ptr, so we look up in functions
        if let Some(typ) = self.locals.get(x) {
            *typ
        } if let Some(typ) = self.funptrs.get(x) {
            *typ
        }
    }
}

// We use a translation vector as an intermediate step; an entry can be a Lir
// instruction, terminal, or basic block label.
#[derive(Clone, Debug, derive_more::Display)]
enum TvEntry {
    Inst(lir::Inst),
    Term(lir::Terminal),
    Label(lir::Id),
}

// SECTION: lowering implementation

#[allow(
    dead_code,
    reason = "You haven't implemented the parts of lowering using this"
)]

/// struct_def = { NEWLINE* ~ "struct" ~ id ~ "{" ~ NEWLINE* ~ (decl ~ NEWLINE*)+ ~ "}" ~ NEWLINE* }
fn lower_structs(low: &mut Lower, structs: &Set<Struct>) {
    // Outer loop for side effects, for loop preferred over lazy map
    for def in structs.iter() {
        low.structs.insert(
            id(&def.name),
            def.fields()
                .iter()
                .map(|decl| (id(&decl.name), decl.typ))
                .collect::<Map<lir::Id, Type>>(),
        );
    }
}

/// extern_decl = { NEWLINE* ~ "extern" ~ decl ~ NEWLINE* }
fn lower_externs(low: &mut Lower, decls: &Set<Decl>) {
    for decl in decls.iter() {
        low.externs.insert(id(&decl.name), decl.typ);
    }
}

/// funptr_decl = { NEWLINE* ~ "funptr" ~ decl ~ NEWLINE* }
///
/// global function pointers (one per function, except main)
fn lower_funptrs(low: &mut Lower, functions: &Set<Function>) {
    for function in functions.iter() {
        if *function.name != "main".to_string() {
            // Only non-main functions are global function pointers
            low.funptrs.insert(
                id(&*function.name),
                Type::fn_ty(
                    function.prms().iter().map(|prm| prm.typ).collect(),
                    function.rettyp,
                ),
            );
        }
    }
}

/// for each function in a program, lower stmts
fn lower_function(low: &mut Lower, function: &Function) -> Result<lir::Function, lir::LirError> {
        let name = function.name;
        let prms = function.prms();
        let rettyp = function.rettyp;
        let locals = function.locals();

        // Mark beginning of function
        low.emit_lbl("entry");

        // We do not begin in a loop, so no loop info is provided
        lower_stmts(low, function.stmts.as_array(), None);

        // Create blocks from tv
        let body = create_cfg(low.const_insts.as_array(), low.tv.as_array());

        // Clear lower
        low.perfun_reset();

        // Create function
        lir::Function::try_new(name, prms, rettyp, locals, body)
}

fn lower_stmts(low: &mut Lower, stmts: &[Stmt], loop_info: Option<(lir::Id, lir::Id)>) {
    for stmt in stmts {
        lower_stmt(low, stmt, loop_info);
    }
}

// Note: _loop_info keeps track of the header & exit labels for the innermost
// loop we're in.
#[allow(
    dead_code,
    reason = "You haven't implemented the parts of lowering using this"
)]
fn lower_stmt(low: &mut Lower, stmt: &Stmt, _loop_info: Option<(lir::Id, lir::Id)>) -> lir::Id {
    match stmt {
        Stmt::Assign(_, _) => todo!(),
        Stmt::Call(_) => todo!(),
        Stmt::If { .. } => todo!(),
        Stmt::While(_, _) => todo!(),
        Stmt::Break => todo!(),
        Stmt::Continue => todo!(),
        Stmt::Return(e) => {
            let ret = lower_exp(low, e);
            low.emit_term(Terminal::Ret(ret));
            ret
        },
    }
}

#[allow(
    dead_code,
    reason = "You haven't implemented the parts of lowering using this"
)]
fn lower_exp(low: &mut Lower, e: &Exp) -> lir::Id {
    match &**e {
        ast::ExpI::Val(place) => todo!(),
        ast::ExpI::Num(rhs) => {
            let lhs = id(&rhs.to_string());
            low.emit_inst(Inst::Const { lhs, rhs });
            lhs
        },   // Numbers are constants
        ast::ExpI::Nil => todo!(),
        ast::ExpI::Select { .. } => todo!(),
        ast::ExpI::UnOp(_, _) => todo!(),
        ast::ExpI::BinOp { .. } => todo!(),
        ast::ExpI::NewSingle(_) => todo!(),
        ast::ExpI::NewArray(_, _) => todo!(),
        ast::ExpI::Call(_) => todo!(),
    }
}

// Convert the translation vector to a CFG by recognizing each block.
//
// Parameters:
//
// const_insts: Instructions to initialize the locals for constants.
// tv: The translation vector for the whole function.
#[allow(
    dead_code,
    reason = "You haven't implemented the parts of lowering using this"
)]
fn create_cfg(_const_insts: &[Inst], tv: &[TvEntry]) -> Map<lir::Id, lir::Block> {
    // Sentinel value for block names.  Use this for the names of the blocks we
    // don't know yet.
    let sentinel = lir::id("__SENTINEL__");

    // create an initially empty basic block (using a sentinel for the terminal
    // because we don't know what it will be).
    let init_block = |lbl: lir::Id| lir::Block {
        lbl,
        insts: vec![],
        term: Terminal::Jump(sentinel),
    };

    // this will be filled in with the final CFG.
    let cfg = Map::new();

    // the current basic block we're creating (initialized to a fake block
    // because it has to refer to something).
    let _bb = &mut init_block(lir::id("__SENTINEL__"));

    // whether we're in the middle of a valid block.
    let mut _in_block = false;

    for entry in tv {
        match entry {
            TvEntry::Inst(_inst) if _in_block => {
                _bb.insts.push(_inst);
            },
            &TvEntry::Term(_term) if _in_block => {
                _bb.term = _term;
            },
            &TvEntry::Label(_lbl) => {
                assert!(!_in_block);
                _in_block = true;

                _bb.lbl = _lbl;
            }
            _ => (),
        }
    }

    // todo: find and remove unreachable blocks.

    cfg
}
