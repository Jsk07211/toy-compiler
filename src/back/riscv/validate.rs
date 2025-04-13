//! RISC-V assembly validation.
use crate::middle::lir::id;

use super::*;
use std::collections::BTreeSet as Set;

use PhysicalRegister::*;
use ValidationError::*;

/// Backend program validation errors.
#[derive(Clone, Debug)]
pub enum ValidationError {
    /// Used a register reserved for register allocation.
    InvalidRegister(PhysicalRegister),
    /// Called the GC initializer in a program that needs register allocation.  The argument is the
    /// name of the caller.
    CalledGCInit(Id),
    /// An illegal instruction.
    #[allow(private_interfaces)]
    IllegalInstruction(Instruction<InfiniteRegister>),
}

impl Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InvalidRegister(r) => write!(f, "Used register {r} reserved for register allocation"),
            CalledGCInit(caller) => write!(f, "Called {GC_INIT_FN} from {caller}"),
            IllegalInstruction(insn) => write!(f, "Illegal instruction: {insn}"),
        }
    }
}

/// Validate the program before register allocation.
pub fn validate(program: &Program<InfiniteRegister, Unvalidated>) -> Vec<ValidationError> {
    let mut errors = check_registers(program);
    // errors.extend(check_gc_calls(program));
    errors.extend(check_illegal_instructions(program));
    errors
}

/// Check if the program uses any physical registers that are reserved for the
/// register allocator.
fn check_registers(program: &Program<InfiniteRegister, Unvalidated>) -> Vec<ValidationError> {
    let mut invalid_registers = Set::new();

    let registers_reserved_for_allocation =
        Set::from([S1, S2, S3, S4, S5, S6, S7, S8, S9, S10, S11]);

    for r in program
        .functions
        .values()
        .flat_map(|f| f.basic_blocks.values())
        .flat_map(|bb| &bb.instructions)
        .flat_map(|insn| insn.used_registers())
    {
        if let Physical(r_physical) = r {
            if registers_reserved_for_allocation.contains(&r_physical) {
                invalid_registers.insert(r_physical);
            }
        }
    }

    invalid_registers.into_iter().map(InvalidRegister).collect()
}

/// Check if the program uses any illegal instructions.
fn check_illegal_instructions(
    program: &Program<InfiniteRegister, Unvalidated>,
) -> Vec<ValidationError> {
    use ArithOp::*;
    use Condition::*;
    use Instruction::*;

    program
        .functions
        .values()
        .flat_map(|f| {
            f.basic_blocks
                .values()
                .flat_map(|bb| &bb.instructions)
                .filter(|insn| match insn {
                    Instruction::Sd {
                        dst: Global { .. }, ..
                    } => true,
                    ArithI { op, rhs, .. }
                        if matches!(op, Mul | Div | Sub) || rhs.abs() >= (1 << 11) =>
                    {
                        true
                    }

                    SCmpZ {
                        cond: GreaterEq | LessEq,
                        ..
                    } => true,
                    _ => false,
                })
                .cloned()
        })
        .map(IllegalInstruction)
        .collect()
}

/// Check if the program calls the GC initialization function.  The register allocator is not
/// compatible with the GC so register-allocating codegen is not allowed to use the GC.
fn check_gc_calls(program: &Program<InfiniteRegister, Unvalidated>) -> Vec<ValidationError> {
    let gc_init_target = JumpTarget::Global(id(GC_INIT_FN));
    program
        .functions
        .values()
        .filter(|f| {
            f.basic_blocks.values().flat_map(|bb| &bb.instructions).any(
                |insn| matches!(insn, Instruction::Jal { target, .. } if *target == gc_init_target),
            )
        })
        .map(|f| CalledGCInit(f.id))
        .collect()
}
