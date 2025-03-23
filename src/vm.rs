//! The LIR virtual machine.  It takes an LIR program as its argument and
//! runs it.
//!
//! Note: only the built-in external functions are supported, and there is no
//! garbage collection.

use crate::middle::lir::*;
use crate::types::*;
use std::collections::HashMap as Map;
use RuntimeError::*;

/// A memory allocation, represented by just its ID.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, PartialOrd, Ord)]
struct Allocation(usize);

/// Memory addresses
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
enum Address {
    /// null pointer
    Nil,
    /// addresses to a top-level heap object (pointer)
    Base(Allocation),
    /// addresses to an array element
    Elem(Allocation, usize),
    /// addresses to a field of an object
    Field(Allocation, Id),
}

/// Values in the VM.
#[derive(Debug, Clone, Eq, PartialEq)]
enum Value {
    Address(Address),
    Int(i64),
    Array(Vec<Value>),
    Struct(Map<Id, Value>),
    FnPtr(Id),
}
impl Value {
    fn get_int(&self) -> Result<i64> {
        if let Value::Int(n) = self {
            Ok(*n)
        } else {
            Err(TypeError(format!("Expected an int, got {self:?}")))
        }
    }

    fn get_addr(&self) -> Result<Address> {
        if let Value::Address(a) = self {
            Ok(*a)
        } else {
            Err(TypeError(format!("Expected an address, got {self:?}")))
        }
    }

    fn get_fn(&self) -> Result<Id> {
        if let Value::FnPtr(f) = self {
            Ok(*f)
        } else {
            Err(TypeError(format!(
                "Expected a function pointer, got {self:?}"
            )))
        }
    }
}

const NULLPTR: Value = Value::Address(Address::Nil);

/// Stack frames
#[derive(Clone)]
struct Frame<'prog> {
    env: Map<Id, Value>,
    // the current basic block
    bb: &'prog Block,
    // the current function
    func: &'prog Function,
    // index of the instruction in the basic block
    inst_idx: usize,
    // which variable in the caller to put the result in
    lhs: Option<Id>,
}

/// Evaluation errors.
#[derive(thiserror::Error, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(missing_docs)]
pub enum RuntimeError {
    #[error("tried dereferencing/accessing a dangling pointer")]
    InvalidAddress,
    #[error("invalid array allocation: tried to allocate array of size {0}")]
    InvalidAlloc(i64),
    #[error(
        "array out of bounds: tried to access the element at index {0} but the array size is {1}"
    )]
    ArrayOutOfBounds(i64, usize),
    #[error("tried accessing a non-existing struct field {0}")]
    InvalidField(Id),
    #[error("reached the end of the call stack after a $ret.")]
    MalformedStack,
    #[error("type error: {0}")]
    TypeError(String),
    #[error("undefined variable: {0}")]
    UndefinedVariable(Id),
    #[error("unknown extern: {0} : {1}")]
    UnknownExtern(Id, Type),
    #[error("read_num: input ended prematurely")]
    EndOfInput,
    #[error("the program did not finish within the requested number of instructions")]
    OutOfCompute,
}

type Result<T> = std::result::Result<T, RuntimeError>;

/// Run the program to completion.
///
/// Return the return code and the list of numbers printed to the stdout.
pub fn run(p: &Program, input: Vec<i64>, step_budget: usize) -> Result<(i64, Vec<i64>)> {
    let vm = Vm::try_new(p, input, step_budget)?;
    vm.run()
}

// Externs available for the program.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Extern {
    PrintNum,
    ReadNum,
}

impl Extern {
    fn with_id(self) -> (Id, Self) {
        match self {
            Extern::PrintNum => (id("print_num"), self),
            Extern::ReadNum => (id("read_num"), self),
        }
    }
}

impl TryFrom<(&Id, &Type)> for Extern {
    type Error = RuntimeError;

    fn try_from((func, sig): (&Id, &Type)) -> std::result::Result<Self, Self::Error> {
        let int = Type::int_ty();
        match func.as_str() {
            "print_num" if *sig == Type::fn_ty(vec![int], int) => Ok(Extern::PrintNum),
            "read_num" if *sig == Type::fn_ty(vec![], int) => Ok(Extern::ReadNum),
            _ => Err(UnknownExtern(*func, *sig)),
        }
    }
}

// The virtual machine state.
struct Vm<'prog> {
    // the program's source code
    program: &'prog Program,
    // global function pointers, as values
    funptrs: Map<Id, Value>,
    // store/heap
    heap: Map<Allocation, Value>,
    // call stack
    call_stack: Vec<Frame<'prog>>,
    // current stack frame, for easy access
    frame: Frame<'prog>,
    // next available heap address
    next_address: usize,
    // remaining input `read_num` can consume. ordered in reverse so that the
    // next input number can be popped.
    input: Vec<i64>,
    // the numbers printed via `print_num`.
    output: Vec<i64>,
    // external functions available to this program
    externs: Map<Id, Extern>,
    // the number of instructions the program is allowed to execute
    step_budget: usize,
}

impl<'prog> Vm<'prog> {
    fn try_new(program: &'prog Program, input: Vec<i64>, step_budget: usize) -> Result<Self> {
        let frame = mk_frame(program, &id("main"), vec![], Some(id("@ret")));
        let dummy_frame = frame.clone();
        let mut this = Self {
            program,
            funptrs: program
                .funptrs()
                .keys()
                .map(|f| (*f, Value::FnPtr(*f)))
                .collect(),
            heap: Map::new(),
            call_stack: Vec::new(),
            frame,
            next_address: 0,
            input,
            output: Vec::new(),
            externs: program
                .externs()
                .iter()
                .map(|p| Extern::try_from(p).map(Extern::with_id))
                .collect::<Result<_>>()?,
            step_budget,
        };

        // Add a dummy stack frame for collecting the final return value.  This
        // frame is same as main's frame except that the only local variable is @ret.
        this.call_stack.push(Frame {
            env: Map::from([(id("@ret"), Value::Int(-1))]),
            ..dummy_frame
        });

        Ok(this)
    }

    fn run(mut self) -> Result<(i64, Vec<i64>)> {
        // Run the machine until the call stack is empty
        while !self.call_stack.is_empty() {
            self.step()?;
        }

        match self.frame.env.get(&id("@ret")) {
            Some(Value::Int(r)) => Ok((*r, (self.output))),
            Some(v) => Err(TypeError(format!(
                "The program returned a non-int value: {:?}",
                v
            ))),
            None => unreachable!("Internal VM error!"),
        }
    }

    fn step(&mut self) -> Result<()> {
        if self.step_budget == 0 {
            return Err(OutOfCompute);
        }
        self.step_budget -= 1;
        if let Some(inst) = self.frame.bb.insts.get(self.frame.inst_idx) {
            self.frame.inst_idx += 1;
            self.step_inst(inst)
        } else {
            self.step_term(&self.frame.bb.term)
        }
    }

    fn lookup(&self, x: Id) -> Result<&Value> {
        self.frame
            .env
            .get(&x)
            .or_else(|| self.funptrs.get(&x))
            .or_else(|| {
                if *x == Program::NULL {
                    Some(&NULLPTR)
                } else {
                    None
                }
            })
            .ok_or(UndefinedVariable(x))
    }

    fn bind(&mut self, x: Id, v: Value) -> Result<()> {
        *self.frame.env.get_mut(&x).ok_or(UndefinedVariable(x))? = v;
        Ok(())
    }

    // Get a mutable reference to the given memory location
    fn get_heap_mut(&mut self, addr: Address) -> Result<&mut Value> {
        use Address::*;
        match addr {
            Nil => Err(InvalidAddress),
            Base(addr) => self.heap.get_mut(&addr).ok_or(InvalidAddress),
            Elem(base, idx) => {
                if let Value::Array(arr) = self.get_heap_mut(Base(base))? {
                    let size = arr.len();
                    arr.get_mut(idx).ok_or(ArrayOutOfBounds(idx as i64, size))
                } else {
                    Err(InvalidAddress)
                }
            }
            Field(base, fld) => {
                if let Value::Struct(s) = self.get_heap_mut(Base(base))? {
                    s.get_mut(&fld).ok_or(InvalidField(fld))
                } else {
                    Err(InvalidAddress)
                }
            }
        }
    }

    fn step_inst(&mut self, inst: &Inst) -> Result<()> {
        use Inst::*;
        println!("{inst:?}");
        match inst {
            AllocArray { lhs, amt, typ } => {
                let n_elem = self.lookup(*amt)?.get_int()?;
                if n_elem < 1 {
                    return Err(InvalidAlloc(n_elem));
                }
                let n_elem = n_elem as usize;
                let addr = Allocation(self.next_address);
                self.next_address += 1;
                self.heap
                    .insert(addr, Value::Array(vec![zero(self.program, *typ); n_elem]));
                self.bind(*lhs, Value::Address(Address::Base(addr)))?;
            }
            AllocSingle { lhs, typ } => {
                let addr = Allocation(self.next_address);
                self.next_address += 1;
                self.heap.insert(addr, zero(self.program, *typ));
                self.bind(*lhs, Value::Address(Address::Base(addr)))?;
            }
            Arith {
                lhs,
                aop,
                left,
                right,
            } => {
                let left = self.lookup(*left)?.get_int()?;
                let right = self.lookup(*right)?.get_int()?;
                let result = match aop {
                    ArithOp::Add => left + right,
                    ArithOp::Sub => left - right,
                    ArithOp::Mul => left * right,
                    ArithOp::Div if right == 0 => 0,
                    ArithOp::Div => left / right,
                };

                self.bind(*lhs, Value::Int(result))?;
            }
            Call { lhs, callee, args } => {
                // check if we are dealing with a built-in extern.
                match self.lookup(*callee) {
                    Ok(callee) => {
                        let callee_frame = mk_frame(
                            self.program,
                            &callee.get_fn()?,
                            args.iter()
                                .map(|x| self.lookup(*x).cloned())
                                .collect::<Result<_>>()?,
                            *lhs,
                        );
                        self.call_stack
                            .push(std::mem::replace(&mut self.frame, callee_frame));
                    }
                    Err(err) => match self.externs.get(callee) {
                        Some(Extern::ReadNum) => {
                            let n = self.input.pop().ok_or(EndOfInput)?;
                            if let Some(lhs) = lhs {
                                self.bind(*lhs, Value::Int(n))?;
                            }
                        }
                        Some(Extern::PrintNum) => {
                            if args.len() != 1 {
                                return Err(TypeError(
                                    "print_num is called with more than one number".to_string(),
                                ));
                            }
                            self.output.push(self.lookup(args[0])?.get_int()?);
                        }
                        None => return Err(err),
                    },
                }
            }
            Cmp {
                lhs,
                rop,
                left,
                right,
            } => {
                fn address_eq(lhs: &Address, rhs: &Address) -> bool {
                    match (lhs, rhs) {
                        (Address::Nil, Address::Nil) => true,
                        (Address::Base(a), Address::Base(b)) => a == b,
                        (Address::Elem(a, idx_a), Address::Elem(b, idx_b)) => {
                            a == b && idx_a == idx_b
                        }
                        (Address::Field(a, fld_a), Address::Field(b, fld_b)) => {
                            a == b && fld_a == fld_b
                        }
                        _ => false,
                    }
                }

                let result = match (self.lookup(*left)?, self.lookup(*right)?) {
                    (Value::Int(left), Value::Int(right)) => match rop {
                        RelOp::Eq => left == right,
                        RelOp::NotEq => left != right,
                        RelOp::Lt => left < right,
                        RelOp::Lte => left <= right,
                        RelOp::Gt => left > right,
                        RelOp::Gte => left >= right,
                    },
                    (Value::Address(left), Value::Address(right)) if *rop == RelOp::Eq => {
                        address_eq(left, right)
                    }
                    (Value::Address(left), Value::Address(right)) if *rop == RelOp::NotEq => {
                        !address_eq(left, right)
                    }
                    (Value::FnPtr(left), Value::FnPtr(right)) if *rop == RelOp::Eq => left == right,
                    (Value::FnPtr(left), Value::FnPtr(right)) if *rop == RelOp::NotEq => {
                        left != right
                    }
                    (Value::FnPtr(_), Value::Address(_)) | (Value::Address(_), Value::FnPtr(_))
                        if *rop == RelOp::Eq || *rop == RelOp::NotEq =>
                    {
                        *rop == RelOp::NotEq
                    }
                    (left, right) => {
                        return Err(TypeError(format!(
                            "invalid valued types for $cmp {rop}: {left:?}, {right:?}"
                        )))
                    }
                };

                self.bind(*lhs, Value::Int(result as i64))?;
            }
            Const { lhs, rhs } => self.bind(*lhs, Value::Int(*rhs))?,
            Copy { lhs, rhs } => self.bind(*lhs, self.lookup(*rhs)?.clone())?,
            Gep {
                lhs,
                src,
                idx,
                checked,
            } => {
                let idx = self.lookup(*idx)?.get_int()?;
                let Address::Base(alloc) = self.lookup(*src)?.get_addr()? else {
                    return Err(TypeError(
                        "Argument of $gep does not point to a top-level heap allocation"
                            .to_string(),
                    ));
                };

                let Value::Array(arr) = self.get_heap_mut(Address::Base(alloc))? else {
                    return Err(TypeError(
                        "Argument of $gep does not point to an array".to_string(),
                    ));
                };

                if *checked && (idx < 0 || idx as usize > arr.len()) {
                    return Err(ArrayOutOfBounds(idx, arr.len()));
                }

                self.bind(*lhs, Value::Address(Address::Elem(alloc, idx as usize)))?;
            }
            Gfp {
                lhs,
                src,
                sid: _,
                fld,
            } => {
                let Address::Base(alloc) = self.lookup(*src)?.get_addr()? else {
                    return Err(TypeError(
                        "Argument of $gfp does not point to a top-level heap allocation"
                            .to_string(),
                    ));
                };

                let Value::Struct(s) = self.get_heap_mut(Address::Base(alloc))? else {
                    return Err(TypeError(
                        "Argument of $gfp does not point to a struct".to_string(),
                    ));
                };

                if !s.contains_key(fld) {
                    return Err(TypeError(format!(
                        "Argument of $gfp does not point to a struct with the field `{fld}`"
                    )));
                }

                self.bind(*lhs, Value::Address(Address::Field(alloc, *fld)))?;
            }
            Load { lhs, src } => {
                let value = self.get_heap_mut(self.lookup(*src)?.get_addr()?)?.clone();
                self.bind(*lhs, value)?;
            }
            Store { dst, op } => {
                let value = self.lookup(*op)?.clone();
                *self.get_heap_mut(self.lookup(*dst)?.get_addr()?)? = value;
            }
        };

        Ok(())
    }

    fn step_term(&mut self, term: &Terminal) -> Result<()> {
        match term {
            Terminal::Branch { guard, tt, ff } => {
                let lbl = match self.lookup(*guard)? {
                    Value::Int(0) => ff,
                    Value::Int(_) => tt,
                    _ => {
                        return Err(RuntimeError::TypeError(
                            "non-int guard value in $branch".to_string(),
                        ))
                    }
                };
                self.frame.bb = &self.frame.func.body[lbl];
                self.frame.inst_idx = 0;
            }
            Terminal::Jump(lbl) => {
                self.frame.bb = &self.frame.func.body[lbl];
                self.frame.inst_idx = 0;
            }
            Terminal::Ret(x) => {
                let Some(mut caller) = self.call_stack.pop() else {
                    return Err(RuntimeError::MalformedStack);
                };
                if let Some(lhs) = self.frame.lhs {
                    caller.env.insert(lhs, self.frame.env[x].clone());
                }
                self.frame = caller;
            }
        }
        Ok(())
    }
}

// Create a stack frame
fn mk_frame<'prog>(
    program: &'prog Program,
    func_id: &Id,
    args: Vec<Value>,
    lhs: Option<Id>,
) -> Frame<'prog> {
    let f = &program.functions()[func_id];
    assert_eq!(f.prms().len(), args.len());
    Frame {
        env: f
            .prms()
            .iter()
            .zip(args)
            .map(|((name, _), value)| (*name, value))
            .chain(
                f.locals()
                    .iter()
                    .map(|(name, ty)| (*name, zero(program, *ty))),
            )
            .collect(),
        bb: &f.body[&id("entry")],
        inst_idx: 0,
        lhs,
        func: f,
    }
}

// Zero value for given type
fn zero(program: &Program, ty: Type) -> Value {
    use TypeI::*;
    match *ty {
        Int => Value::Int(0),
        Nil | Ptr(_) | Array(_) => Value::Address(Address::Nil),
        Struct(s) => Value::Struct(
            program.structs()[&s.interned()]
                .iter()
                .map(|(fld, typ)| (*fld, zero(program, *typ)))
                .collect(),
        ),
        Fn(..) => unreachable!("Internal VM type error"),
    }
}
