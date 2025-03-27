//! The 64-bit RISCV (RV64G) backend.
//!
//! The backend is separated into three 3 phases to allow plugging in different
//! register allocators easily.  The three phases are:
//!
//! 1. Initial code generation (instruction selection).  This is implemented in
//!    the [code_gen] module.
//! 2. Register allocation.  This is implemented in the [reg_alloc] module.
//! 3. Outputting the assembly code.  This is implemented in the [asm_out].
//!
//! In each phase, the code for each function is represented as:
//!
//! 1. An infinite-register, control flow graph representation that is similar
//!    to `middle::lir`.  One big difference is in how the terminal
//!    instructions are handled: they are translated into a sequence of regular
//!    backend instructions (mainly because instructions like
//!    `middle::lir::CallDirect` need to be represented as multiple
//!    instructions in the backend to implement the relevant calling convention).
//!    This design is deliberately chosen to allow translating analysis results
//!    from the LIR when doing register allocation.
//!
//!    See the [code_gen] module for how this representation is generated.
//! 2. A finite-register, CFG representation. See the [reg_alloc] module for how
//!    this representation is generated.
//! 3. A linear sequence-of-instructions representation. See the [asm_out]
//!    module for how this representation is generated.
//!
//! Representations 1 and 2 are implemented by having the backend representation
//! parametric over the register type (the [Register] type parameter in
//! [Program]).
//!
//! Generation of representation 1 is done in phase 1 (`code_gen`).  It handles:
//!
//! - Instruction selection.
//! - Mapping address-taken variables to the stack.
//! - Codifying the calling convention.
//!
//! Also, this phase assumes that the input LIR is *not in SSA form* (it does
//! not handle the phi instructions).
//!
//! Translation of representation 1 to representation 2 deals with register
//! allocation.  This phase also emits additional load/store instructions
//! and adjusts the used stack space.
//!
//! Translation to representation 3 walks the basic block graph and emits
//! a linear sequence of instructions.
//!
//! # Design decisions
//!
//! We use RV64G ABI (called *risc-v* or *riscv* henceforth), so the rest of the
//! documentation focuses on what this ABI looks like.  This ABI is used by
//! Linux on contemporary 64-bit RISC-V CPUs, and by the RISC-V proxy kernel.
//!
//! See <https://riscv.org/wp-content/uploads/2015/01/riscv-calling.pdf> for the
//! ABI specification.
//!
//! Our treatment of the ABI is simpler because of the following design decisions:
//! - All our primitives are 64 bits so we don't need to deal with words < 8 bytes.
//! - We never put aggregates on the stack (or pass them between functions) so we
//!   don't need to handle large return values.
//!
//! # Call stack frame
//!
//! In risc-v, the stack grows down (from higher memory addresses to lower memory
//! addresses).  Also, the stack is always 2-word-aligned.  This means that each
//! stack frame begins at a 128-bit (16-Byte) aligned memory location.
//!
//! Suppose our `main` function calls a function `foo` which calls another
//! function `bar`.  Stack frames look like the following:
//!
//! ```txt
//!
//!   +------+
//!   | main |
//!   +------+
//!   | foo  |
//!   +------+
//!   | bar  |
//!   +------+
//! ```
//!
//! Here, the frame of `main` is at a higher memory address than the frame of
//! `foo`.  If we zoom into a single function's frame, we see how it interacts
//! with the function that called it (the caller):
//!
//! ```txt
//!
//!   High memory addresses
//!
//!   +------------------------------+
//!   | Previous stack frame         |
//!   | (belongs to the caller)      |
//!   |       ...                    |
//!   +------------------------------+
//!   | Caller-saved registers       |
//!   +------------------------------+
//!   | Argument data                |
//!   |                              | <- Current Frame Pointer (fp)
//!   +------------------------------+
//!   | Return address               |
//!   +------------------------------+
//!   | Saved frame pointer          |
//!   +------------------------------+
//!   | GC-info                      |
//!   | (only for the GC assignment) |
//!   +------------------------------+
//!   | Local variables              |
//!   +------------------------------+
//!   | Callee-saved registers       |
//!   |------------------------------|
//!   | Caller-saved registers       |
//!   |                              | <- Stack Pointer (sp)
//!   +------------------------------+
//!
//!   Low memory addresses
//! ```
//!
//! - The current stack frame is between what fp and sp point to.
//!
//! - The caller saves registers designated as caller-saved, and puts some of
//!   the arguments on the stack before making the call (see the calling
//!   convention below).
//!
//! - *NOTE:* `fp` and `s0` correspond to the same physical register, so our
//!   compiler never uses s0 to simplify reasoning about register allocation.
//!
//! # Calling convention
//!
//! The calling convention here is a simplified version of the full calling
//! convention.  Specifically, we do not handle passing floating point values.
//!
//! 1. The caller saves caller-saved registers (by pushing them to the stack).
//! 2. The caller places the argument values to the registers and the stack (see
//!    argument handling below).
//!    - At this point, the stack pointer points to argument #9 if there are > 8
//!      arguments.
//!    - Codegen is responsible for calculating the amount of stack space needed
//!      for each call.
//! 3. The caller executes the `jal` or `jalr` instruction, which saves the
//!    return address to the given register and jumps to the callee.
//! 4. The callee creates a new stack frame
//!    - This is done by saving the caller's frame pointer and the return
//!      address, then moving the stack pointer to the frame pointer.
//!    - After this point, the frame pointer should point to the saved frame
//!      pointer.
//! 5. The callee reserves the stack space for locals, saved registers and call
//!    data (if the callee itself is going to make any calls).
//! 6. The callee saves callee-saved registers (except the frame pointer and the
//!    stack pointer).
//!    - This is done by the register allocator.
//! 7. The callee code is executed, then callee puts the return value to a0 (or
//!    a1:a0, see below).
//! 8. The callee restores callee-saved registers (first general-purpose
//!    registers, then the frame pointer and the stack pointer).
//!    - This is done by the register allocator.
//! 9. The callee jumps back to the caller by jumping to the saved return
//!    address.
//! 10. The caller frees the space allocated for arguments (this is done by
//!     updating the stack pointer).
//! 11. The caller restores caller-saved registers.
//! 12. The caller puts the return value to the lhs of the call instruction.
//!
//! ## Argument-passing
//!
//! The first 8 arguments are passed via registers (see argument registers
//! below), remaining arguments are pushed to the stack right-to-left (so, 9th
//! argument is next to the return address on the stack).
//!
//! ### First 8 arguments
//!
//! These arguments are passed by value if they fit in a register (the argument
//! is 1 word large), otherwise they are passed by reference and the argument
//! register points to the location of the argument.  So, for each of the first
//! 8 arguments, the caller goes through the following procedure:
//!
//! - If the argument fits in a register, the caller puts it in the argument
//!   register.
//! - If the argument does not fit in a register, the caller allocates space for
//!   it on the stack, copies the argument value to the stack, and saves the
//!   location of the argument on the argument register.
//!
//! ## Passing return values
//!
//! Functions in CFlat return a single word. So, we ignore all other parts of
//! the RISC-V ABI.  The return value is passed through a0.
//!
//! # Registers
//!
//! ## Caller-saved registers
//!
//! These registers need to be saved by the caller before executing the `call`
//! instruction (if they are used by the caller).
//!
//! - ra (return address), t0--t7 (temporary registers), a0--a7 (argument
//!   registers).
//!
//! We already save `ra` at function prologue and the backend is designed so
//! that the temporary registers don't need to persist across calls so only the
//! argument registers need to be saved.
//!
//! ## Callee-saved registers
//!
//! These registers need to be saved by the callee at function entry if they are
//! used by the callee.
//!
//! - fp (a.k.a. s0) and sp are the frame pointer and the stack pointer
//!   respectively.
//! - s1--s11 are general-purpose callee-saved registers.  They are used only by
//!   non-trivial register allocators.
//!
//! ## Reservation of temporary registers
//!
//! - code_gen is permitted to use t0--t3 as long as their use don't span calls
//!   (and, ideally LIR instructions).
//! - t4 and t5 are reserved for register allocation.
//! - t6 is not used.
#![allow(dead_code)]

pub mod asm_out;
pub mod code_gen;
pub mod reg_alloc;
pub mod validate;

pub use asm_out::gen_asm;
pub use code_gen::gen_code;

#[cfg(test)]
mod tests;

use derive_more::Display;
use std::collections::BTreeMap as Map;
use std::marker::PhantomData;

use crate::middle::lir::Id;
use crate::utils::*;

use validate::ValidationError;

use InfiniteRegister::Physical;
use Location::*;
use Memory::*;

/// Word and pointer size for this processor
const WORD_SIZE: i32 = 8;
const LOG2_WORD_SIZE: i32 = 3;

/// The name of the GC initializer
const GC_INIT_FN: &str = "_cflat_init_gc";

/// The name of the allocation function provided by the runtime
const ALLOC_FN: &str = "_cflat_alloc";

/// Marker trait for register types.
pub trait Register: Copy + std::fmt::Display {
    /// The zero register
    fn zero() -> Self;
    /// The return address register
    fn ra() -> Self;
}

/// Registers for the infinite-register RISC-V machine.
///
/// Although the [Physical] case encompasses all physical registers, s1--s11
/// should not be used by it.  They are reserved for the register allocator.
#[derive(Clone, Copy, Debug, Display, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub enum InfiniteRegister {
    /// A general-purpose virtual register
    #[display("virtual{}", _0)]
    Virtual(u32),
    /// Named registers that are used for temporaries, calling convention, stack
    /// manipulation, etc.
    #[display("{}", _0)]
    Physical(PhysicalRegister),
}

impl Register for InfiniteRegister {
    fn zero() -> Self {
        InfiniteRegister::Physical(PhysicalRegister::Zero)
    }
    fn ra() -> Self {
        InfiniteRegister::Physical(PhysicalRegister::Ra)
    }
}

// Argument registers used in the RISC-V ABI
static ARG_REGISTERS: [InfiniteRegister; 8] = {
    use PhysicalRegister::*;
    [
        Physical(A0),
        Physical(A1),
        Physical(A2),
        Physical(A3),
        Physical(A4),
        Physical(A5),
        Physical(A6),
        Physical(A7),
    ]
};

/// Registers for the actual risc-v machine, in the order in the register file.
#[derive(Clone, Copy, Debug, Display, Eq, Hash, PartialEq, PartialOrd, Ord)]
#[allow(missing_docs)]
pub enum PhysicalRegister {
    #[display("zero")]
    Zero,
    #[display("ra")]
    Ra,
    #[display("sp")]
    Sp,
    #[display("gp")]
    Gp,
    #[display("tp")]
    Tp,
    #[display("t0")]
    T0,
    #[display("t1")]
    T1,
    #[display("t2")]
    T2,
    #[display("fp")]
    Fp,
    #[display("s1")]
    S1,
    #[display("a0")]
    A0,
    #[display("a1")]
    A1,
    #[display("a2")]
    A2,
    #[display("a3")]
    A3,
    #[display("a4")]
    A4,
    #[display("a5")]
    A5,
    #[display("a6")]
    A6,
    #[display("a7")]
    A7,
    #[display("s2")]
    S2,
    #[display("s3")]
    S3,
    #[display("s4")]
    S4,
    #[display("s5")]
    S5,
    #[display("s6")]
    S6,
    #[display("s7")]
    S7,
    #[display("s8")]
    S8,
    #[display("s9")]
    S9,
    #[display("s10")]
    S10,
    #[display("s11")]
    S11,
    #[display("t3")]
    T3,
    #[display("t4")]
    T4,
    #[display("t5")]
    T5,
    #[display("t6")]
    T6,
}

impl Register for PhysicalRegister {
    fn zero() -> Self {
        PhysicalRegister::Zero
    }
    fn ra() -> Self {
        PhysicalRegister::Ra
    }
}

/// Memory locations that RISC-V instructions can access to.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Display)]
enum Memory<R: Register> {
    /// A memory location whose value is in the given register + offset
    #[display("{}({})", _1, _0)]
    Mem(R, i32),
    /// A global variable with offset.  Effectively, this address is calculated
    /// via an offset from the PC, but we represent it as if it is an absolute
    /// value we can store to keep the backend simple until final assembly-out
    /// step.
    #[display("{}(global#{})", offset, index)]
    Global {
        /// This is an index into the vector globals in [Program].  Using an
        /// index here allows deriving the [Copy] trait.
        index: usize,
        offset: i32,
    },
}

impl<R: Register> Memory<R> {
    /// Return registers that are used to describe this location.
    pub fn used_registers(&self) -> Option<R> {
        match self {
            Mem(r, _offset) => Some(*r),
            Global { .. } => None,
        }
    }

    /// Get a memory location with given offset from this location.
    pub fn offset(&self, offset: i32) -> Memory<R> {
        match *self {
            Mem(r, off) => Mem(r, off + offset),
            Global { index, offset: off } => Global {
                index,
                offset: off + offset,
            },
        }
    }
}
/// Locations (both memory and register) that RISC-V instructions can access to.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Location<R: Register> {
    /// A memory location
    MemoryL(Memory<R>),
    Reg(R),
}

impl<R: Register> Location<R> {
    /// Return registers that are used to describe this location.
    pub fn used_registers(&self) -> Option<R> {
        match self {
            MemoryL(m) => m.used_registers(),
            Reg(r) => Some(*r),
        }
    }

    pub fn get_memory(&self) -> Option<&Memory<R>> {
        match self {
            MemoryL(m) => Some(m),
            Reg(_) => None,
        }
    }

    /// Get a memory location with given offset from this location.
    pub fn offset(&self, offset: i32) -> Location<R> {
        match self {
            Reg(_) if offset == 0 => *self,
            Reg(_) => {
                unimplemented!("internal error: tried to take non-zero offset from a register")
            }
            MemoryL(m) => MemoryL(m.offset(offset)),
        }
    }
}

/// A RISC-V instruction that is parametric over the register type.
#[derive(Clone, Eq, PartialEq, Debug)]
enum Instruction<R: Register> {
    /// Load address
    La { dst: R, src: Memory<R> },
    /// Load 64-bits from memory
    Ld { dst: R, src: Memory<R> },
    /// Store 64-bits to memory
    Sd { dst: Memory<R>, src: R },
    /// Load immediate value.
    Li { dst: R, imm: i64 },
    /// Basic arithmetic operations between two registers: addition,
    /// subtraction, multiplication, division, and bit operations.  See
    /// [ArithOp] for supported operations.
    Arith { op: ArithOp, dst: R, lhs: R, rhs: R },
    /// Basic arithmetic operations between a register and an immediate:
    /// addition, subtraction, multiplication, division, and bit operations.
    /// See [ArithOp] for supported operations.
    ///
    /// These instructions are decomposed to `li` followed by r-type arithmetic
    /// instructions later.
    ArithI {
        op: ArithOp,
        dst: R,
        lhs: R,
        rhs: i32,
    },
    /// Jump to a label (a fixed memory address).  This emits just a `jal`
    /// instruction that stores the instruction pointer and jumps to the target.
    /// The rest of the program is responsible for implementing the correct
    /// function call protocol when using this instruction for calls.
    Jal { dst: R, target: JumpTarget }, // can also be used for jumps
    /// Jump to an address stored in a memory location.  This emits just a
    /// `jalr` instruction that stores the instruction pointer and jumps to the
    /// target.  The rest of the program is responsible for implementing the
    /// correct function call protocol when using this instruction for calls and
    /// returns.
    Jalr { dst: R, target: R },
    /// Branch based on a comparison
    Branch {
        cond: Condition,
        lhs: R,
        rhs: R,
        target: JumpTarget,
    },
    /// Pseudo-ops seqz, snez, sltz, sgtz, ... :
    /// dst = 1 if lhs cond 0, otherwise dst = 0.
    SCmpZ { dst: R, lhs: R, cond: Condition },
    /// In-line comments in the output for debugging
    Comment(String),
}

impl<R: Register> Instruction<R> {
    /// Return the registers used by this instruction.
    pub fn used_registers(&self) -> Vec<R> {
        use Instruction::*;

        match self {
            La { dst, src } => Some(*dst).into_iter().chain(src.used_registers()).collect(),
            Ld { dst, src } => Some(*dst).into_iter().chain(src.used_registers()).collect(),
            Sd { dst, src } => dst.used_registers().into_iter().chain(Some(*src)).collect(),
            Arith {
                op: _,
                dst,
                lhs,
                rhs,
            } => vec![*dst, *lhs, *rhs],
            ArithI {
                op: _,
                dst,
                lhs,
                rhs: _,
            } => vec![*dst, *lhs],
            Li { dst, .. } => vec![*dst],
            Jalr { target, dst } => vec![*target, *dst],
            Jal { target: _, dst } => vec![*dst],
            Branch {
                cond: _,
                target: _,
                lhs,
                rhs,
            } => vec![*lhs, *rhs],
            SCmpZ { dst, lhs, cond: _ } => vec![*lhs, *dst],
            Comment(_) => vec![],
        }
    }

    /// Create a jump instruction that does not save the return address.
    pub fn jump(target: JumpTarget) -> Instruction<R> {
        Instruction::Jal {
            dst: R::zero(),
            target,
        }
    }

    /// Create a jump instruction that emulates a direct call using the ra
    /// register for the return address.
    pub fn call(callee: Id) -> Instruction<R> {
        Instruction::Jal {
            dst: R::ra(),
            target: JumpTarget::Global(callee),
        }
    }

    /// Create an instruction that moves values between registers.
    pub fn mov(dst: R, src: R) -> Instruction<R> {
        Instruction::ArithI {
            op: ArithOp::Add,
            dst,
            lhs: src,
            rhs: 0,
        }
    }

    /// Generate a single load instruction from given location to the given
    /// register.  This should generate a move if the source is also a register.
    fn read(dst: R, src: Location<R>) -> Self {
        match src {
            Reg(r) => Self::mov(dst, r),
            MemoryL(src) => Self::Ld { dst, src },
        }
    }

    /// Generate a single load instruction from given location to the given
    /// register.  This should generate a move if the source is also a register.
    fn write(dst: Location<R>, src: R) -> Self {
        match dst {
            Reg(r) => Self::mov(r, src),
            MemoryL(dst) => Self::Sd { dst, src },
        }
    }
}

impl<R: Register> std::fmt::Display for Instruction<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Instruction::*;

        let target_to_string = |target: &JumpTarget| match target {
            JumpTarget::Local(target) => format!("{target} # local, basic block"),
            JumpTarget::Global(target) => format!("{target} # global, function"),
        };

        match self {
            La { dst, src } => write!(f, "la {dst}, {src}"),
            Ld { dst, src } => write!(f, "ld {dst}, {src}"),
            Sd { dst, src } => write!(f, "sd {src}, {dst}"),
            Li { dst, imm } => write!(f, "li {dst}, {imm}"),
            Arith { op, dst, lhs, rhs } => write!(f, "{op} {dst}, {lhs}, {rhs}"),
            ArithI { op, dst, lhs, rhs } => write!(f, "{op}i {dst}, {lhs}, {rhs}"),
            Jal { dst, target } => write!(f, "jal {dst}, {}", target_to_string(target)),
            Jalr { dst, target } => write!(f, "jalr {dst}, {target}"),
            Branch {
                cond,
                lhs,
                rhs,
                target,
            } => {
                let target = target_to_string(target);
                write!(f, "b{cond} {lhs}, {rhs}, {target}")
            }
            SCmpZ { dst, lhs, cond } => write!(f, "s{cond}z {dst}, {lhs}"),
            Comment(s) => write!(f, "# {s:?}"),
        }
    }
}

/// Conditions for branching
#[derive(Copy, Clone, Eq, PartialEq, Debug, Display)]
enum Condition {
    #[display("eq")]
    Equal,
    #[display("ne")]
    NotEqual,
    #[display("lt")]
    Less,
    #[display("le")]
    LessEq,
    #[display("gt")]
    Greater,
    #[display("ge")]
    GreaterEq,
}

/// Arithmetic operations used in the `Arith` family of instructions.
#[derive(Copy, Clone, Eq, PartialEq, Debug, Display)]
enum ArithOp {
    #[display("add")]
    Add,
    #[display("sub")]
    Sub,
    #[display("mul")]
    Mul,
    #[display("div")]
    Div,
    /// Set if less than given immediate. dst = 1 if lhs < rhs, otherwise dst = 0.
    #[display("slt")]
    Slt,
    #[display("and")]
    And,
    #[display("or")]
    Or,
    #[display("xor")]
    Xor,
    #[display("srl")]
    Srl,
    #[display("sra")]
    Sra,
    #[display("sll")]
    Sll,
}

/// Jump targets.
#[derive(Clone, Eq, PartialEq, Debug, Copy)]
enum JumpTarget {
    /// A local jump target in the same function.  These target names are
    /// mangled in the final assembly code so that basic block names in each
    /// function are independent from others.
    Local(Id),
    /// A global jump target.  These targets are used for jumping to global
    /// error handling code.
    Global(Id),
}

struct BasicBlock<R: Register> {
    id: Id,
    instructions: Vec<Instruction<R>>,
}

struct Function<R: Register> {
    id: Id,
    basic_blocks: Map<Id, BasicBlock<R>>,
    /// Stack space used by this function (except for calls, see below).
    stack_space: i32,
    /// Maximum stack space calls from this function.  If you calculate this
    /// correctly, then you don't need to update `sp` when making a function
    /// call.
    stack_space_needed_for_calls: i32,
    /// Callee-saved registers used by this function.  This is used for
    /// generating register save/restore code in function prologue/epilogue.
    used_registers: Vec<R>,
}

/// A backend program.
///
/// This type is polymorphic over the register type `R` to allow virtual
/// registers only before register allocation.
pub struct Program<R: Register, V: Validity = Validated> {
    functions: Map<Id, Function<R>>,
    phantom: PhantomData<V>,
}

impl Program<InfiniteRegister, Unvalidated> {
    fn validate(self) -> Result<Program<InfiniteRegister, Validated>, Vec<ValidationError>> {
        let errors = validate::validate(&self);
        if errors.is_empty() {
            Ok(Program {
                functions: self.functions,
                phantom: PhantomData,
            })
        } else {
            Err(errors)
        }
    }
}
