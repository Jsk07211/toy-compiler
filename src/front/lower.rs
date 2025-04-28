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
pub fn lower(prog: ast::Program<Validated>) -> lir::Program {
    // Initialize the lowering context
    let mut low = Lower::new();

    lower_structs(&mut low, prog.structs());
    lower_externs(&mut low, prog.externs());
    lower_funptrs(&mut low, prog.functions());

    let functions: Map<lir::Id, lir::Function> = prog
        .functions()
        .iter()
        .map(|function| (id(&function.name), lower_function(&mut low, function)))
        .collect();

    lir::Program::try_new(low.funptrs, low.structs, low.externs, functions)
        .expect("invalid program")
}

// SECTION: lowering utilities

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

    /// reset per-function lowering information.
    fn perfun_reset(&mut self) {
        self.prms = vec![];
        self.locals = Map::new();
        self.tv = vec![];
        self.const_insts = vec![];
        self.fresh_vars = Map::new();
        self.fresh_ctr = 0;
        self.bb_ctr = 0;
    }

    /// add an instruction to the translation vector.
    fn emit_inst(&mut self, inst: Inst) {
        self.tv.push(TvEntry::Inst(inst));
    }

    /// add a terminal instruction to the translation vector.
    fn emit_term(&mut self, term: Terminal) {
        self.tv.push(TvEntry::Term(term));
    }

    /// add a label to the translation vector.
    fn emit_lbl(&mut self, lbl: lir::Id) {
        self.tv.push(TvEntry::Label(lbl));
    }

    /// shared implementation behind fresh_non_inner and fresh_inner.  generates
    /// a fresh variable for the given type and flag for whether it is an inner
    /// variable, re-using a previously-created fresh variable if possible.
    ///
    /// do not call this function directly, use `fresh_inner()` or
    /// `fresh_non_inner()`.
    fn fresh_impl(&mut self, typ: Type, is_inner: bool) -> lir::Id {
        if let Some(list) = self.fresh_vars.get_mut(&(typ, is_inner)) {
            if let Some(var) = list.pop() {
                // Free var of correct type available for reuse
                return var;
            }
        }

        self.fresh_ctr += 1;
        let prefix = if is_inner { "inner" } else { "tmp" };
        id(&format!("_{prefix}{}", self.fresh_ctr))
    }

    /// generate a fresh variable of the given type (re-using a previously
    /// created fresh variable if possible).  the created variable cannot be used
    /// for inner pointers.
    fn fresh_non_inner(&mut self, typ: &Type) -> lir::Id {
        self.fresh_impl(*typ, false)
    }

    /// generate a fresh variable of the given type (re-using a previously
    /// created fresh variable if possible).  the created variable cannot be used
    /// for non-inner pointers.
    fn fresh_inner(&mut self, typ: &Type) -> lir::Id {
        self.fresh_impl(*typ, true)
    }

    /// release previously created fresh variables back to the available pool for
    /// future calls to the `fresh()` family of functions. for convenience the
    /// arguments can include user-defined program variables as well as variables
    /// created by the `fresh()` family of functions, but only the last set are
    /// considered released.
    fn release(&mut self, vars: &[lir::Id]) {
        // at end of each statement, call release()
        // eg. x = 1 + 2; x = 3 + 4;
        // call release at end of x = 1 + 2; (uses _tmp1 to 1+2) so _tmp1 can now store 3+4
        for var in vars.iter() {
            if !var.starts_with("_tmp") && !var.starts_with("_inner") {
                // User-defined functions are not added to the map
                // Const vars will be reused in a function and should not be released
                continue;
            }

            let key = (self.type_of(var), var.starts_with("_inner"));
            if let Some(fresh_vec) = self.fresh_vars.get_mut(&key) {
                if !fresh_vec.contains(var) {
                    // Only add if var has not been released yet
                    fresh_vec.push(*var);
                }
            } else {
                let fresh_vec = vec![*var];
                self.fresh_vars.insert(key, fresh_vec);
            }
        }
    }

    /// return a fresh basic block label.
    fn label(&mut self) -> lir::Id {
        self.bb_ctr += 1;
        lir::id(&("lbl".to_string() + &self.bb_ctr.to_string()))
    }

    /// return the type of variable `x`.
    fn type_of(&self, x: &lir::Id) -> Type {
        // If not local var, could be function ptr, so we look up in functions
        if let Some(&typ) = self.locals.get(x) {
            typ
        } else {
            for (id, typ) in self.prms.iter() {
                if id == x {
                    return *typ;
                }
            }

            if let Some(&typ) = self.funptrs.get(x) {
                typ
            } else {
                *self.externs.get(x).expect("expected extern")
            }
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
        if &*function.name != "main" {
            // Only non-main functions are global function pointers
            low.funptrs.insert(
                id(&function.name),
                Type::ptr_ty(Type::fn_ty(
                    function.prms().iter().map(|prm| prm.typ).collect(),
                    function.rettyp,
                )),
            );
        }
    }
}

/// for each function in a program, lower stmts
fn lower_function(low: &mut Lower, function: &Function) -> lir::Function {
    // Mark beginning of function
    low.emit_lbl(id("entry"));
    low.locals = function
        .locals()
        .iter()
        .map(|decl| (id(&decl.name), decl.typ))
        .collect();

    low.prms = function
        .prms()
        .iter()
        .map(|decl| (id(&decl.name), decl.typ))
        .collect();

    // We do not begin in a loop, so no loop info is provided
    lower_stmts(low, &function.stmts, None);

    // Create blocks from tv
    low.const_insts.sort();
    let body = create_cfg(&low.const_insts, &low.tv);

    // Create function
    let func = lir::Function::try_new(
        id(&function.name),
        low.prms.clone(),
        function.rettyp,
        low.locals.clone(),
        body,
    )
    .expect("invalid function");

    // Clear lower
    low.perfun_reset();

    func
}

/// for each stmt in an array of stmts, lower stmt
fn lower_stmts(low: &mut Lower, stmts: &[Stmt], loop_info: Option<(lir::Id, lir::Id)>) {
    for stmt in stmts {
        lower_stmt(low, stmt, loop_info);
    }
}

/// Lowers a statement
///
/// Note: _loop_info keeps track of the header & exit labels for the innermost
/// loop we're in.
///
/// Returns id of a variable where value is stored or converging label
fn lower_stmt(low: &mut Lower, stmt: &Stmt, loop_info: Option<(lir::Id, lir::Id)>) -> lir::Id {
    let res = match stmt {
        Stmt::Assign(lval, rval) => {
            match lval {
                ast::Place::Id(identifier) => {
                    let lhs = id(identifier);
                    let rhs = lower_exp(low, rval);

                    low.emit_inst(Inst::Copy { lhs, rhs });
                    low.release(&[rhs]);

                    lhs
                }
                ast::Place::Deref(exp) => {
                    // Assigning to deref location
                    let dst = lower_exp(low, exp);

                    // Create temp operand
                    let op = lower_exp(low, rval);

                    // Store value of op into dst
                    low.emit_inst(Inst::Store { dst, op });
                    low.release(&[op]);

                    dst
                }
                ast::Place::ArrayAccess { array, idx } => {
                    // Writing to array location
                    // Calculate the pointer to the element
                    let dst = lower_exp(low, array);
                    let dst_type = low.type_of(&dst);

                    // Pointer arithmetic operation
                    let idx = lower_exp(low, idx);

                    // Create temp operand
                    let op = lower_exp(low, rval);

                    // Get type of array element
                    let elem_type = dst_type.deref_ty().expect("expected type of array element");
                    let elp_type = Type::ptr_ty(elem_type);
                    let elp = low.fresh_inner(&elp_type);

                    low.locals.insert(elp, elp_type);

                    low.emit_inst(Inst::Gep {
                        lhs: elp,
                        src: dst,
                        idx,
                        checked: true,
                    });
                    low.release(&[dst, idx]);

                    low.emit_inst(Inst::Store { dst: elp, op });
                    low.release(&[elp, op]);

                    elp
                }
                ast::Place::FieldAccess { ptr, field } => {
                    // Writing to field location
                    // Calculate the pointer to the element
                    let dst = lower_exp(low, ptr);
                    let mut dst_type = low.type_of(&dst);

                    // Get id of struct
                    if dst_type.is_ptr() {
                        dst_type = dst_type.deref_ty().expect("expected struct type");
                    }
                    let sid = id(&dst_type.struct_id().expect("expected valid struct id"));

                    // Get field id and type
                    let fld = id(field);
                    let fld_type = low.structs[&sid][&fld];

                    // Create temp operand
                    let op = lower_exp(low, rval);

                    // Get element pointer
                    let elp_type = Type::ptr_ty(fld_type);
                    let elp = low.fresh_inner(&elp_type);
                    low.locals.insert(elp, elp_type);

                    low.emit_inst(Inst::Gfp {
                        lhs: elp,
                        src: dst,
                        sid,
                        fld,
                    });
                    low.release(&[dst, sid, fld]);

                    low.emit_inst(Inst::Store { dst: elp, op });
                    low.release(&[elp, op]);

                    elp
                }
            }
        }
        Stmt::Call(func) => {
            let callee = lower_exp(low, &func.callee);
            let args: Vec<_> = func.args.iter().map(|arg| lower_exp(low, arg)).collect();

            low.emit_inst(Inst::Call {
                lhs: None,
                callee,
                args: args.clone(),
            });
            low.release(&args);

            callee
        }
        Stmt::If { guard, tt, ff } => {
            let guard = lower_exp(low, guard);
            let lbl_tt = low.label();
            let lbl_ff = low.label();
            let lbl_join = low.label();

            low.emit_term(Terminal::Branch {
                guard,
                tt: lbl_tt,
                ff: lbl_ff,
            });

            low.release(&[guard]);

            // Check if branches diverge
            let tt_diverge = is_divergent(tt);
            let ff_diverge = is_divergent(ff);

            low.emit_lbl(lbl_tt);
            lower_stmts(low, tt, loop_info);

            if !tt_diverge {
                // Does not diverge; generate jump to join
                low.emit_term(Terminal::Jump(lbl_join));
            }

            low.emit_lbl(lbl_ff);
            lower_stmts(low, ff, loop_info);

            if !ff_diverge {
                // Does not diverge; generate jump to join
                low.emit_term(Terminal::Jump(lbl_join));
            }

            if !tt_diverge || !ff_diverge {
                // At least one branch jumps to join; generate join label
                low.emit_lbl(lbl_join);
            }

            lbl_join
        }
        Stmt::While(guard, body) => {
            let lbl_head = low.label();
            let lbl_body = low.label();
            let lbl_exit = low.label();

            low.emit_term(Terminal::Jump(lbl_head));
            low.emit_lbl(lbl_head);

            let guard = lower_exp(low, guard);

            low.emit_term(Terminal::Branch {
                guard,
                tt: lbl_body,
                ff: lbl_exit,
            });

            low.release(&[guard]);

            let body_diverges = is_divergent(body);
            low.emit_lbl(lbl_body);
            lower_stmts(low, body, Some((lbl_head, lbl_exit)));

            if !body_diverges {
                low.emit_term(Terminal::Jump(lbl_head));
            }

            // False branch will always exist, so we can always generate this label
            low.emit_lbl(lbl_exit);

            lbl_exit
        }
        Stmt::Break => {
            // Has loop info because break is only called in loop
            let lbl_exit = loop_info.expect("break is only called inside a loop").1;
            // Jump to exit (exits loop)
            low.emit_term(Terminal::Jump(lbl_exit));

            lbl_exit
        }
        Stmt::Continue => {
            // Has loop info because break is only called in loop
            let lbl_head = loop_info.expect("continue is only called inside a loop").0;
            // Jump to head (skips to start new loop)
            low.emit_term(Terminal::Jump(lbl_head));

            lbl_head
        }
        Stmt::Return(e) => {
            let ret = lower_exp(low, e);
            low.emit_term(Terminal::Ret(ret));

            ret
        }
    };

    res
}

/// Branch is divergent if its
fn is_divergent(stmts: &[Stmt]) -> bool {
    let mut diverges = false;

    for stmt in stmts {
        diverges = matches!(stmt, Stmt::Break | Stmt::Continue | Stmt::Return(_));

        if diverges {
            break;
        }
    }

    diverges
}

/// Lower subexpr to operands and emits instructions to compute
/// current expression's results from subexpr resultss
///
/// Returns id of variable holding result of this expression
fn lower_exp(low: &mut Lower, e: &Exp) -> lir::Id {
    match &**e {
        ast::ExpI::Val(place) => {
            match place {
                ast::Place::Id(identifier) => id(identifier),
                // For these cases, assign the values to a temp value and return id of tmp
                // Eg: _tmp1 = $load y; x = $copy _tmp1;
                ast::Place::Deref(exp) => {
                    // Getting value of deref location
                    let src = lower_exp(low, exp);
                    let typ = low.type_of(&src).deref_ty().expect("expected deref ptr");

                    // Creating temp to store value at deref location
                    let lhs = low.fresh_non_inner(&typ);

                    low.locals.insert(lhs, typ);
                    low.emit_inst(Inst::Load { lhs, src });

                    lhs
                }
                ast::Place::ArrayAccess { array, idx } => {
                    // Reading from array location
                    // Calculate the pointer to the element
                    let src = lower_exp(low, array);
                    let src_type = low.type_of(&src);

                    // Pointer arithmetic operation
                    let idx = lower_exp(low, idx);

                    // Get type of array element
                    let elem_type = src_type.deref_ty().expect("expected type of array element");

                    // Get element pointer
                    let elp_type = Type::ptr_ty(elem_type);
                    let elp = low.fresh_inner(&elp_type);
                    low.locals.insert(elp, elp_type);

                    low.emit_inst(Inst::Gep {
                        lhs: elp,
                        src,
                        idx,
                        checked: true,
                    });
                    low.release(&[src, idx]);

                    // Contains element referenced by pointer
                    let lhs = low.fresh_non_inner(&elem_type);
                    low.locals.insert(lhs, elem_type);
                    low.emit_inst(Inst::Load { lhs, src: elp });
                    low.release(&[elp]);

                    lhs
                }
                ast::Place::FieldAccess { ptr, field } => {
                    // Reading from field location
                    // Calculate the pointer to the element
                    let src = lower_exp(low, ptr);
                    let mut src_type = low.type_of(&src);

                    // Get id of struct
                    if src_type.is_ptr() {
                        src_type = src_type.deref_ty().expect("expected struct type");
                    }

                    let sid = id(&src_type.struct_id().expect("expected valid struct id"));

                    // Get field id and type
                    let fld = id(field);
                    let fld_type = low.structs[&sid][&fld];

                    // Get element pointer
                    let elp_type = Type::ptr_ty(fld_type);
                    let elp = low.fresh_inner(&elp_type);

                    low.locals.insert(elp, elp_type);

                    low.emit_inst(Inst::Gfp {
                        lhs: elp,
                        src,
                        sid,
                        fld,
                    });
                    low.release(&[src, sid, fld]);

                    // Contains element referenced by pointer
                    let lhs = low.fresh_non_inner(&fld_type);
                    low.locals.insert(lhs, fld_type);
                    low.emit_inst(Inst::Load { lhs, src: elp });
                    low.release(&[elp]);

                    lhs
                }
            }
        }
        ast::ExpI::Num(n) => {
            let rhs = n.val();
            let lhs = id(&format!("_const_{}", rhs));

            if low.locals.insert(lhs, Type::int_ty()).is_none() {
                low.const_insts.push(Inst::Const { lhs, rhs });
            }

            lhs
        } // Numbers are constants
        ast::ExpI::Nil => id("__NULL"),
        ast::ExpI::Select { guard, tt, ff } => {
            let guard = lower_exp(low, guard);
            let tt = lower_exp(low, tt);
            let ff = lower_exp(low, ff);
            handle_select(low, guard, tt, ff)
        }
        ast::ExpI::UnOp(op, right) => {
            let lhs = id("_const_0");

            if low.locals.insert(lhs, Type::int_ty()).is_none() {
                low.const_insts.push(Inst::Const { lhs, rhs: 0 });
            }

            let rhs = lower_exp(low, right);

            match op {
                ast::UnaryOp::Neg => handle_arith(low, lir::ArithOp::Sub, lhs, rhs),
                ast::UnaryOp::Not => handle_cmp(low, lir::RelOp::Eq, lhs, rhs),
            }
        }
        ast::ExpI::BinOp { op, left, right } => {
            let lhs = lower_exp(low, left);
            let rhs = lower_exp(low, right);

            match op {
                ast::BinaryOp::Add => handle_arith(low, lir::ArithOp::Add, lhs, rhs),
                ast::BinaryOp::Sub => handle_arith(low, lir::ArithOp::Sub, lhs, rhs),
                ast::BinaryOp::Mul => handle_arith(low, lir::ArithOp::Mul, lhs, rhs),
                ast::BinaryOp::Div => handle_arith(low, lir::ArithOp::Div, lhs, rhs),
                ast::BinaryOp::And => handle_select(low, lhs, rhs, lhs), // If lhs is false, ret lhs
                ast::BinaryOp::Or => handle_select(low, lhs, lhs, rhs),  // If lhs is false, ret rhs
                ast::BinaryOp::Eq => handle_cmp(low, lir::RelOp::Eq, lhs, rhs),
                ast::BinaryOp::NotEq => handle_cmp(low, lir::RelOp::NotEq, lhs, rhs),
                ast::BinaryOp::Lt => handle_cmp(low, lir::RelOp::Lt, lhs, rhs),
                ast::BinaryOp::Lte => handle_cmp(low, lir::RelOp::Lte, lhs, rhs),
                ast::BinaryOp::Gt => handle_cmp(low, lir::RelOp::Gt, lhs, rhs),
                ast::BinaryOp::Gte => handle_cmp(low, lir::RelOp::Gte, lhs, rhs),
            }
        }
        ast::ExpI::NewSingle(typ) => {
            let lhs_typ = Type::ptr_ty(*typ);
            let lhs = low.fresh_non_inner(&lhs_typ);
            low.locals.insert(lhs, lhs_typ);
            low.emit_inst(Inst::AllocSingle { lhs, typ: *typ });

            lhs
        }
        ast::ExpI::NewArray(typ, amt) => {
            let arr_type = Type::array_ty(*typ);
            let lhs = low.fresh_non_inner(&arr_type);
            let amt = lower_exp(low, amt);
            low.locals.insert(lhs, arr_type);
            low.emit_inst(Inst::AllocArray {
                lhs,
                amt,
                typ: *typ,
            });
            low.release(&[amt]);

            lhs
        }
        ast::ExpI::Call(func) => {
            let callee = lower_exp(low, &func.callee);
            let args: Vec<_> = func.args.iter().map(|arg| lower_exp(low, arg)).collect();

            // Contains return value of function call
            let mut rettyp = low.type_of(&callee);

            if rettyp.is_ptr() {
                // Only funptrs need to be deref
                rettyp = rettyp.deref_ty().expect("expected function pointer");
            }

            rettyp = rettyp.ret_ty().expect("expected function with return type");

            let lhs = low.fresh_non_inner(&rettyp);

            low.locals.insert(lhs, rettyp);
            low.emit_inst(Inst::Call {
                lhs: Some(lhs),
                callee,
                args: args.clone(),
            });
            low.release(&args);

            lhs
        }
    }
}

/// Generates instructions for select-like operations.
/// This function does not handle for diverging branches.
///
/// Returns id of variable that holds the result of select
fn handle_select(low: &mut Lower, guard: lir::Id, tt: lir::Id, ff: lir::Id) -> lir::Id {
    let lbl_tt = low.label();
    let lbl_ff = low.label();
    let lbl_join = low.label();

    low.emit_term(Terminal::Branch {
        guard,
        tt: lbl_tt,
        ff: lbl_ff,
    });
    low.release(&[guard]);

    // Temp for retval of both branches (both branches should have same type)
    let branch_typ = low.type_of(&tt);
    let lhs = low.fresh_non_inner(&branch_typ);
    low.locals.insert(lhs, branch_typ);

    // True branch block
    low.emit_lbl(lbl_tt);
    low.emit_inst(Inst::Copy { lhs, rhs: tt });
    low.release(&[tt]);
    low.emit_term(Terminal::Jump(lbl_join));

    // False branch block
    low.emit_lbl(lbl_ff);
    low.emit_inst(Inst::Copy { lhs, rhs: ff });
    low.release(&[ff]);
    low.emit_term(Terminal::Jump(lbl_join));

    low.emit_lbl(lbl_join);

    lhs
}

/// Generates instructions for arithmetic operations
///
/// Returns id of variable that holds the result of the arith
fn handle_arith(low: &mut Lower, aop: lir::ArithOp, left: lir::Id, right: lir::Id) -> lir::Id {
    let typ = Type::int_ty();
    let lhs = low.fresh_non_inner(&typ);
    low.locals.insert(lhs, typ);
    low.emit_inst(Inst::Arith {
        lhs,
        aop,
        left,
        right,
    });

    low.release(&[left, right]);

    lhs
}

/// Generates instructions for comparator operations
///
/// Returns id of variable that holds the result of the comparison
fn handle_cmp(low: &mut Lower, rop: lir::RelOp, left: lir::Id, right: lir::Id) -> lir::Id {
    let typ = Type::int_ty();
    let lhs = low.fresh_non_inner(&typ);
    low.locals.insert(lhs, typ);
    low.emit_inst(Inst::Cmp {
        lhs,
        rop,
        left,
        right,
    });

    low.release(&[left, right]);

    lhs
}

/// Convert the translation vector to a CFG by recognizing each block.
///
/// Parameters:
///
/// const_insts: Instructions to initialize the locals for constants.
///
/// tv: The translation vector for the whole function.
fn create_cfg(const_insts: &[Inst], tv: &[TvEntry]) -> Map<lir::Id, lir::Block> {
    // Sentinel value for block names.  Use this for the names of the blocks we
    // don't know yet.
    let sentinel = lir::id("__SENTINEL__");

    // create an initially empty basic block (using a sentinel for the terminal
    // because we don't know what it will be).
    let init_block = |lbl: lir::Id| lir::Block {
        lbl,
        insts: const_insts.to_vec(), // Initialise all consts first
        term: Terminal::Jump(sentinel),
    };

    // this will be filled in with the final CFG.
    let mut cfg = Map::new();

    // the current basic block we're creating (initialized to a fake block
    // because it has to refer to something).
    let bb = &mut init_block(lir::id("__SENTINEL__"));

    // whether we're in the middle of a valid block.
    let mut in_block = false;

    for entry in tv {
        match entry {
            TvEntry::Inst(inst) if in_block => {
                // Terminal has not been reached, can continue adding
                bb.insts.push(inst.clone());
            }
            &TvEntry::Term(term) if in_block => {
                in_block = false;
                bb.term = term;
                cfg.insert(bb.lbl, bb.clone());

                // Clear out old instructions from previous block
                bb.insts.clear();
            }
            &TvEntry::Label(lbl) => {
                assert!(!in_block);
                in_block = true;

                bb.lbl = lbl;
            }
            _ => (),
        }
    }

    // DFS to mark reachable blocks
    // Stack of block ids to visit, beginning with entry
    let entry: lir::Id = id("entry");
    let mut stack: Vec<lir::Id> = vec![entry];
    // Set of reachable blocks
    let mut reachable: Set<lir::Id> = Set::new();
    reachable.insert(entry);

    while let Some(bb_id) = stack.pop() {
        if let Some(bb) = cfg.get(&bb_id) {
            stack.push(bb_id);

            let to_visit = match bb.term {
                Terminal::Branch { guard: _, tt, ff } => vec![tt, ff],
                Terminal::Jump(intern) => vec![intern],
                Terminal::Ret(intern) => vec![intern],
            };

            let mut flag = true;

            for &visit in to_visit.iter() {
                if reachable.insert(visit) {
                    stack.push(visit);
                    flag = false;
                }
            }

            if flag {
                // Finished with block, can remove off stack
                stack.pop();
            }
        }
    }

    // Remove unreachable blocks from cfg
    cfg.retain(|bb_id, _| reachable.contains(bb_id));

    cfg
}
