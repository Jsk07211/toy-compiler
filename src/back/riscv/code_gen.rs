//! Initial code generation for RISC-V
// Remove the following line after you are done with all the `todo!` macros.
#![allow(clippy::diverging_sub_expression)]

/*
How temporary registers are used:

- TMPR0, TMPR1 are used as temporaries for reading/writing from memory and arithmetic calculations.
  They are the primary temporary registers and their use shouldn't have long-distance effects.
- TMPR2 is used for:
  - Function prologue.
  - Handling division by zero.
  - Bounds calculation in Gep.
  - Reading the callee for indirect calls.
- TMPR3 is used for reading from/writing to memory in Instruction::emit_copy, etc.

Temporary registers' values are indeterminate at the beginning of each LIR instruction's
translation.
 */

use super::*;
use crate::{middle::lir, types::TypeI};

use lir::{id, Id};
use std::{fmt::format, mem};

use PhysicalRegister::*;

/// Temporary registers this code generator is allowed to use:
const TMPR0: InfiniteRegister = Physical(T0);
const TMPR1: InfiniteRegister = Physical(T1);
const TMPR2: InfiniteRegister = Physical(T2);
const TMPR3: InfiniteRegister = Physical(T3);
const ARRAY_TAG_SIZE: i32 = 3; // number of bits used for object tags in arrays
const ARRAY_LENGTH_BITS: i64 = 61;
const MAX_ARRAY_LENGTH_PLUS_ONE: i64 = 1 << ARRAY_LENGTH_BITS;

// Arguments that can be given to a function.  We define a separate types for
// these so that we can pass immediates directly as arguments rather than
// storing them in an intermediate virtual register.
type Argument<R> = Location<R>;

/// The data structure responsible for code generation for a single function.
#[derive(Debug, PartialEq, Eq)]
pub struct CodeGen {
    /// Location of each local variable and parameter.  This map does not
    /// include global variables (which are always in scope and addressed using
    /// `Location::Global` using their own name).
    pub(super) locals: Map<Id, Location<InfiniteRegister>>,
    /// Stack space used by the function, used for function prologue and
    /// epilogue.
    ///
    /// We maintain this as an explicit field to calculate the next available
    /// stack slot when assigning some variables memory locations.
    pub(super) stack_space: i32,
    /// Maximum stack space needed for a call.  If you update this for each
    /// call, then you can update `sp` only in the prologue and the epilogue.
    ///
    /// The linearization step already does the `sp` update for you.
    pub(super) max_stack_space_for_calls: i32,
    /// Code for the current basic block.  This instruciton sequence is reset at
    /// the end of code generation for a basic block (at the end of
    /// [CodeGen::gen_bb]).
    pub(super) current_code: Vec<Instruction<InfiniteRegister>>,
    /// ID of the next available register
    pub(super) next_reg: u32,
    /// ID of the allocation function, used for generating code for Alloc
    pub(super) alloc_fn: Id,
    /// Struct definitions from the LIR program to allow access to type
    /// information.  Each field is mapped to its offset and whether it is a
    /// pointer/array.
    pub(super) structs: Map<Id, Map<Id, (i32, bool)>>,
    /// Global definitions to allow looking up globals by name.  Used for function
    /// pointers.
    pub(super) name2global: Map<Id, usize>,
    /// Argument registers used for parameters after the prologue.  This is used
    /// for deciding which caller-save registers to save before a call.
    ///
    /// This vector is calculated explicitly at the beginning of codegen for a
    /// function, so that we can handle edge cases like when the return value's
    /// address is passed via a0.
    pub(super) param_registers: Vec<InfiniteRegister>,
}

impl CodeGen {
    /// Get the location of a variable.  The variable may be a local, a
    /// parameter, or a global.
    fn get_loc(&self, x: &Id) -> Location<InfiniteRegister> {
        // Map NULL to `zero`.
        if **x == lir::Program::NULL {
            Reg(Physical(Zero))
        } else if let Some(&var) = self.locals.get(x) {
            // locals and parameters
            var
        } else {
            // globals
            MemoryL(Global {
                index: *self.name2global.get(x).unwrap(),
                offset: 0,
            })
        }
    }

    /// Generate the next virtual register.  Use this only when you need a
    /// "saved" register that will be persisted across instructions (including
    /// calls).  Otherwise, use temporary registers.
    fn fresh_reg(&mut self) -> InfiniteRegister {
        let r = self.next_reg;
        self.next_reg += 1;
        InfiniteRegister::Virtual(r)
    }

    /// Create a code gen object that will be used for generating the code for a
    /// single function.
    pub(super) fn new(program: &lir::Program) -> CodeGen {
        // calculate field offsets for structs
        let structs = program
            .structs()
            .iter()
            .map(|(&s, fields)| {
                (
                    s,
                    fields
                        .iter()
                        .enumerate()
                        .map(|(i, (&id, typ))| {
                            (id, ((i * 8) as i32, typ.is_ptr() || typ.is_array()))
                        })
                        .collect(),
                )
            })
            .collect::<Map<Id, Map<Id, (i32, bool)>>>();

        let mut name2global = program
            .functions()
            .keys()
            .enumerate()
            .map(|(i, f)| (*f, i))
            .collect::<Map<Id, usize>>();

        for &ext in program.externs().keys() {
            name2global.insert(ext, name2global.len());
        }

        CodeGen {
            locals: Map::new(),
            stack_space: 2 * WORD_SIZE, // the stack starts as 2 words for offset (for the frame info)
            max_stack_space_for_calls: 0,
            current_code: Vec::new(),
            next_reg: 0,
            alloc_fn: id(ALLOC_FN),
            structs,
            param_registers: Vec::new(),
            name2global,
        }
    }

    /// Generate code for an LIR function
    #[allow(unreachable_code, unused_variables)] // remove this line after you implement this function
    fn gen_fn(&mut self, f: &lir::Function) -> Function<InfiniteRegister> {
        // Using RV64I ABI
        //
        // First 8 arguments are passed via registers (they are passed by
        // reference if their size is > 1 register).
        //
        // Remaining arguments are passed on the stack.
        //
        // We don't need to handle large return values

        // caller allocs space for callee prms
        for (i, (prm, _)) in f.prms().iter().enumerate() {
            // self.emit(Instruction::Comment(format(format_args!("prm: {:?}, i {:?}", prm, i))));
            let dst = if i < 8 {
                // Load to arg registers in asm_out
                self.param_registers.push(ARG_REGISTERS[i]);
                Reg(ARG_REGISTERS[i])
            } else {
                // Overflow, add to stack
                let offset = (i - 8) as i32 * WORD_SIZE;
                MemoryL(Mem(Physical(Fp), offset))
            };

            self.locals.insert(*prm, dst);
        }

        let entry = id("entry");

        // code for the function prologue, emit instructions here first then put
        // them in the beginning of the entry block (otherwise this part becomes
        // O(n^2).
        let mut prologue = Vec::new();
        // in this backend, all locals should be on a register (virtual or
        // physical).  instruction selection should not use any additional stack
        // space (except for calls, which is calculated separately; see the
        // CodeGen struct definition for that).
        assert_eq!(self.stack_space, 2 * WORD_SIZE);

        // generate and append zero initialization code for the prologue:
        //
        // 1. initialize all virtual registers to 0 (physical registers are
        // already guaranteed to be initialized).
        //
        // 2. Only when we are adding GC support: move parameters to the stack.
        for (&local, _) in f.locals().iter() {
            // Just use zero register
            let dst = if *local == "_const_0" {
                // Physical(Zero)
                // FIXME: Something weird happens for direct_call6 if I just make a fresh reg
                self.fresh_reg()
            } else {
                self.fresh_reg()
            };

            prologue.push(Instruction::Comment(format(format_args!(
                "Local {:?} : {:?}",
                local, dst
            ))));
            prologue.push(Instruction::mov(dst, Physical(Zero)));

            self.locals.insert(local, Reg(dst));
        }

        let mut basic_blocks: Map<Id, BasicBlock<InfiniteRegister>> = f
            .body
            .iter()
            .map(|(&bb_id, bb)| (bb_id, self.gen_bb(bb)))
            .collect();

        // prepend the prologue to the entry block's code.
        let entry_insns = &mut basic_blocks.get_mut(&entry).unwrap().instructions;
        mem::swap(entry_insns, &mut prologue);
        entry_insns.extend(prologue);

        Function {
            id: f.name,
            basic_blocks,
            stack_space: self.stack_space,
            stack_space_needed_for_calls: self.max_stack_space_for_calls,
            used_registers: Vec::new(),
        }
    }

    /// Generate code for a basic block
    fn gen_bb(&mut self, bb: &lir::Block) -> BasicBlock<InfiniteRegister> {
        for insn in &bb.insts {
            self.gen_insn(insn);
        }

        self.gen_terminal(&bb.term);

        BasicBlock {
            id: bb.lbl,
            instructions: mem::take(&mut self.current_code),
        }
    }

    /// Given an instruction expecting a register to store its result, and a
    /// location, emit given instruction and save its result to given location.
    /// This emits just the instruction if given location is a register.
    pub(super) fn emit_to_loc<F: Fn(InfiniteRegister) -> Instruction<InfiniteRegister>>(
        &mut self,
        insn: F,
        loc: Location<InfiniteRegister>,
        tmp: InfiniteRegister,
    ) {
        match loc {
            Reg(r) => {
                self.emit(insn(r));
            }
            MemoryL(dst) => {
                self.emit(insn(tmp));
                self.emit(Instruction::Sd { dst, src: tmp });
            }
        }
    }

    /// Generate code for an LIR instruction
    fn gen_insn(&mut self, insn: &lir::Inst) {
        use lir::Inst::*;

        // hint: you can use comments like the one below to insert debug
        // information into the instruction stream you are generating:
        self.emit(Instruction::Comment(insn.to_string()));

        match insn {
            AllocArray { lhs, amt, typ } => {
                let num_elems = self.read_to_register(amt, TMPR0);
                self.emit_alloc(lhs, Some(num_elems), typ);
            }
            AllocSingle { lhs, typ } => {
                self.emit_alloc(lhs, None, typ);
            }
            Arith {
                lhs,
                aop,
                left,
                right,
            } => {
                let left = self.read_to_register(left, TMPR0);
                let right = self.read_to_register(right, TMPR1);

                let op = match aop {
                    lir::ArithOp::Add => ArithOp::Add,
                    lir::ArithOp::Sub => ArithOp::Sub,
                    lir::ArithOp::Mul => ArithOp::Mul,
                    lir::ArithOp::Div => ArithOp::Div,
                };

                if op == ArithOp::Div {
                    // tmp2 = r == 0
                    self.emit(Instruction::SCmpZ {
                        dst: TMPR2,
                        lhs: right,
                        cond: Condition::Equal,
                    });
                }

                match self.get_loc(lhs) {
                    Reg(dst) => {
                        // `op` lhs, left, right
                        self.emit(Instruction::Arith {
                            op,
                            dst,
                            lhs: left,
                            rhs: right,
                        });

                        if op == ArithOp::Div {
                            // add tmp0, tmp0, tmp2
                            self.emit(Instruction::Arith {
                                op: ArithOp::Add,
                                dst,
                                lhs: dst,
                                rhs: TMPR2,
                            });
                        }
                    }
                    MemoryL(dst) => {
                        // `op` tmp0, left, right
                        self.emit(Instruction::Arith {
                            op,
                            dst: TMPR0,
                            lhs: left,
                            rhs: right,
                        });

                        if op == ArithOp::Div {
                            // add tmp0, tmp0, tmp2
                            self.emit(Instruction::Arith {
                                op: ArithOp::Add,
                                dst: TMPR0,
                                lhs: TMPR0,
                                rhs: TMPR2,
                            });
                        }

                        // sd lhs, tmp0
                        self.emit(Instruction::Sd { dst, src: TMPR0 });
                    }
                };
            }
            Call { lhs, callee, args } => {
                let lhs = if let Some(id) = lhs { Some(id) } else { None };

                let call_insn = if let Reg(src) = self.get_loc(callee) {
                    // self.emit(Instruction::Comment(format(format_args!("{src:?}"))));

                    Instruction::Jalr {
                        dst: Physical(Ra),
                        target: src,
                    }
                } else {
                    // self.emit(Instruction::Comment(format(format_args!("{callee:?}"))));
                    Instruction::call(*callee)
                };

                self.emit_call(
                    lhs,
                    call_insn,
                    args.iter().map(|arg| self.get_loc(arg)).collect(),
                );
            }
            Cmp {
                lhs,
                rop,
                left,
                right,
            } => {
                let left = self.read_to_register(left, TMPR0);
                let right = self.read_to_register(right, TMPR1);
                let cond = match rop {
                    lir::RelOp::Eq => Condition::Equal,
                    lir::RelOp::NotEq => Condition::NotEqual,
                    lir::RelOp::Lt => Condition::Less,
                    lir::RelOp::Gt => Condition::Greater,
                    lir::RelOp::Lte => Condition::LessEq,
                    lir::RelOp::Gte => Condition::GreaterEq,
                };

                self.emit(Instruction::Arith {
                    op: ArithOp::Sub,
                    dst: TMPR0,
                    lhs: left,
                    rhs: right,
                });

                match cond {
                    Condition::LessEq => {
                        // left <= right == !(left > right)
                        // tmp = (left > right) == 0
                        self.emit(Instruction::SCmpZ {
                            dst: TMPR0,
                            lhs: TMPR0,
                            cond: Condition::Greater,
                        });
                        // tmp = !tmp
                        self.emit(Instruction::SCmpZ {
                            dst: TMPR0,
                            lhs: TMPR0,
                            cond: Condition::Equal,
                        });
                    }
                    Condition::GreaterEq => {
                        // left => right == !(left < right)
                        // tmp = (left < right) == 0
                        self.emit(Instruction::SCmpZ {
                            dst: TMPR0,
                            lhs: TMPR0,
                            cond: Condition::Less,
                        });
                        // tmp = !tmp
                        self.emit(Instruction::SCmpZ {
                            dst: TMPR0,
                            lhs: TMPR0,
                            cond: Condition::Equal,
                        });
                    }
                    _ => self.emit(Instruction::SCmpZ {
                        dst: TMPR0,
                        lhs: TMPR0,
                        cond,
                    }),
                }

                self.emit_copy(self.get_loc(lhs), Reg(TMPR0));
            }
            Const { lhs, rhs } => {
                self.emit_const(self.get_loc(lhs), *rhs);
            }
            Copy { lhs, rhs } => {
                self.emit_copy(self.get_loc(lhs), self.get_loc(rhs));
            }
            Gep {
                lhs,
                src,
                idx,
                checked,
            } => {
                let offset = self.read_to_register(idx, TMPR0);
                let ptr = self.read_to_register(src, TMPR3);

                //       -- expected --
                //       ld t4, -24(fp)
                //       ld t5, -24(fp)
                // !     ble t0, t5, .out_of_bounds
                // !     addi t0, zero, 0
                // !     ld t4, -24(fp)
                // !     blt t4, zero, .out_of_bounds
                // !     ld t4, -24(fp)
                // !     slli t0, t4, 3
                // !     ld t4, -64(fp)
                // !     addi t1, t4, 0
                // !     add t0, t1, t0
                // !     addi t4, t0, 0

                //       --  actual  --
                // !     # ptr==Virtual(5)
                // !     blt t3, zero, .out_of_bounds
                // !     bge t3, t0, .out_of_bounds
                //       ld t4, -24(fp)
                // !     slli t4, t4, 3
                // !     sd t4, -24(fp)
                // !     ld t4, -64(fp)
                //       ld t5, -24(fp)
                // !     add t4, t4, t5

                self.emit(Instruction::Comment(format(format_args!(
                    "arr ptr: {ptr:?}"
                ))));

                if *checked {
                    if let MemoryL(Mem(hdr, _)) = self.get_pointee(MemoryL(Mem(ptr, -WORD_SIZE))) {
                        // srli hdr, hdr, 3
                        self.emit(Instruction::ArithI {
                            op: ArithOp::Srl,
                            dst: hdr,
                            lhs: hdr,
                            rhs: 3,
                        });

                        self.emit(Instruction::Comment(format(format_args!("ptr=={ptr:?}"))));

                        // if (offset < 0), j .oob
                        self.emit(Instruction::Branch {
                            cond: Condition::Less,
                            lhs: offset,
                            rhs: Physical(Zero),
                            target: JumpTarget::Global(id(".out_of_bounds")),
                        });
                        // if (offset >= hdr), j .oob
                        self.emit(Instruction::Branch {
                            cond: Condition::LessEq,
                            lhs: hdr,
                            rhs: offset,
                            target: JumpTarget::Global(id(".out_of_bounds")),
                        });
                    }
                }

                // slli tmp0, offset, 3
                self.emit(Instruction::ArithI {
                    op: ArithOp::Sll,
                    dst: TMPR0,
                    lhs: offset,
                    rhs: 3,
                });

                // addi lhs, ptr, offset (sets lhs to point at the correct mem loc for field)
                self.emit_to_loc(
                    |dst| Instruction::Arith {
                        op: ArithOp::Add,
                        dst,
                        lhs: ptr,
                        rhs: TMPR0,
                    },
                    self.get_loc(lhs),
                    TMPR3,
                );
            }
            Gfp { lhs, src, sid, fld } => {
                let offset = self.get_field_offset(sid, fld);
                let ptr = self.read_to_register(src, TMPR1);

                // addi lhs, ptr, offset (sets lhs to point at the correct mem loc for field)
                self.emit_to_loc(
                    |dst| Instruction::ArithI {
                        op: ArithOp::Add,
                        dst,
                        lhs: ptr,
                        rhs: offset,
                    },
                    self.get_loc(lhs),
                    TMPR3,
                );
            }
            Load { lhs, src } => match (self.get_loc(lhs), self.get_loc(src)) {
                (Reg(dst), Reg(src)) => {
                    self.emit(Instruction::Ld {
                        dst,
                        src: Mem(src, 0),
                    });
                }
                (MemoryL(dst), MemoryL(src)) => {
                    self.emit(Instruction::Ld { dst: TMPR3, src });
                    self.emit(Instruction::Sd { dst, src: TMPR3 });
                }
                (MemoryL(dst), Reg(src)) => {
                    self.emit(Instruction::Ld {
                        dst: TMPR3,
                        src: Mem(src, 0),
                    });
                    self.emit(Instruction::Sd { dst, src: TMPR3 });
                }
                (Reg(dst), MemoryL(src)) => {
                    self.emit(Instruction::Ld { dst: TMPR3, src });
                    self.emit(Instruction::Sd {
                        dst: Mem(dst, 0),
                        src: TMPR3,
                    });
                }
            },
            Store { dst, op } => match (self.get_loc(dst), self.get_loc(op)) {
                (Reg(dst), Reg(src)) => {
                    self.emit(Instruction::Sd {
                        dst: Mem(dst, 0),
                        src,
                    });
                }
                (MemoryL(dst), MemoryL(src)) => {
                    self.emit(Instruction::Ld { dst: TMPR3, src });
                    self.emit(Instruction::Sd { dst, src: TMPR3 });
                }
                (MemoryL(dst), Reg(src)) => {
                    self.emit(Instruction::Sd { dst, src });
                    self.emit(Instruction::Sd { dst, src: TMPR3 });
                }
                (Reg(dst), MemoryL(src)) => {
                    self.emit(Instruction::Ld { dst: TMPR3, src });
                    self.emit(Instruction::Sd {
                        dst: Mem(dst, 0),
                        src: TMPR3,
                    });
                }
            },
        }
    }

    /// Emit the instruction to copy a word from `src` to `dst`, using `t3` as
    /// a temporary register if necessary.
    pub(super) fn emit_copy(
        &mut self,
        dst: Location<InfiniteRegister>,
        src: Location<InfiniteRegister>,
    ) {
        self.emit_copy_word(dst, src, TMPR3);
    }

    /// Load given immediate value to the given location, using `t3` as a temporary register if necessary.
    ///
    /// Use `zero` whenever possible.
    pub(super) fn emit_const(&mut self, dst: Location<InfiniteRegister>, imm: i64) {
        self.emit_to_loc(|dst| Instruction::Li { dst, imm }, dst, TMPR3);
    }

    /// Emit the instruction to copy a word from `src` to `dst`, using
    /// the given temporary register if necessary.
    ///
    /// Use only when `t3` is not available.
    pub(super) fn emit_copy_word(
        &mut self,
        dst: Location<InfiniteRegister>,
        src: Location<InfiniteRegister>,
        tmp: InfiniteRegister,
    ) {
        if let Reg(src) = src {
            // sd x, y
            self.emit(Instruction::write(dst, src));
        } else if let Reg(dst) = dst {
            // ld x, y
            self.emit(Instruction::read(dst, src));
        } else {
            // ld tmp, y
            self.emit(Instruction::read(tmp, src));
            // sd x, tmp
            self.emit(Instruction::write(dst, tmp));
        }
    }

    /// Emit a function call.
    ///
    /// This function implements the function call protocol (saving relevant
    /// registers, preparing the argument data, setting up the new stack frame,
    /// and storing the return value) around the call instruction (given in
    /// [call_insn]).
    ///
    /// This function cannot use TMPR2 because that register is used for storing
    /// the function pointer for indirect calls.
    fn emit_call(
        &mut self,
        lhs: Option<&Id>,
        call_insn: Instruction<InfiniteRegister>,
        args: Vec<Argument<InfiniteRegister>>,
    ) {
        let return_loc = lhs.map(|x| self.get_loc(x));
        // pre-call sequence:

        // 1. calculate the needed stack space and update the
        //    maximum stack space needed for calls. The stack needs to be
        //    aligned at a 16-byte (2-word) boundary.
        let call_clobbered = self.param_registers.len() as i32;
        let overflow_args = 0.max(-8 + args.len() as i32);
        // sp + fp + caller-saved regs (caller arg regs) + overflow regs (callee arg > 8)
        let mut new = (call_clobbered + overflow_args) * WORD_SIZE;

        // Ensure alignment to 16 bytes
        if new % (2 * WORD_SIZE) == WORD_SIZE {
            new += WORD_SIZE;
        }
        self.max_stack_space_for_calls = self.max_stack_space_for_calls.max(new);

        // 2. save caller-save registers (except temporary registers) these are
        //    all the parameters (a-type registers) that are in use.
        let insns: Vec<_> = self
            .param_registers
            .iter()
            .enumerate()
            .map(|(i, prm_reg)| Instruction::Sd {
                dst: Mem(Physical(Sp), WORD_SIZE * i as i32),
                src: *prm_reg,
            })
            .collect();

        for insn in insns.into_iter() {
            self.emit(insn);
        }

        // 3. pass arguments through registers then stack, use T3 as a temporary.
        for (i, arg) in args.iter().enumerate() {
            if i < 8 {
                self.emit_copy(Reg(ARG_REGISTERS[i]), *arg);
            } else if let Reg(InfiniteRegister::Virtual(_)) = *arg {
                // Eg. 0 to -8: Fp, -8 to -16: Sp, -16 to -24: _const_1
                // self.locals acts as a stack that keeps track of position
                // let offset = pos_in_local + 16

                // FIXME: If I set _const_0 to Zero reg, mul 2, otherwise mul 3
                // WHY IS THIS A THING
                let mut offset = 3 * WORD_SIZE;
                // let mut offset = 2 * WORD_SIZE;

                for (_, loc) in self.locals.iter() {
                    if loc == arg {
                        break;
                    }

                    offset += 8;
                }

                self.emit(Instruction::Ld {
                    dst: TMPR3,
                    src: Mem(Physical(Fp), -offset),
                });

                offset = WORD_SIZE * (-8 + i as i32);

                self.emit(Instruction::Sd {
                    dst: Mem(Physical(Sp), offset),
                    src: TMPR3,
                });
            } else {
                // Can directly copy register/mem loc to Sp
                self.emit_copy(MemoryL(Mem(Physical(Sp), 0)), *arg);
            }
        }

        // emit the call instruction
        self.emit(call_insn);

        // post-return sequence:
        let insns = if let Some(loc) = return_loc {
            // 1. save the return value from a0 to lhs.
            self.emit_copy(loc, Reg(ARG_REGISTERS[0]));

            // 2. restore parameter & caller-save registers, except the lhs
            let mut insns = vec![];
            for (i, prm_reg) in self.param_registers.iter().enumerate() {
                if Reg(*prm_reg) == loc {
                    continue;
                }

                let offset = WORD_SIZE * (i as i32 + overflow_args);

                insns.push(Instruction::Ld {
                    dst: *prm_reg,
                    src: Mem(Physical(Sp), offset),
                });
            }

            insns
        } else {
            self.param_registers
                .iter()
                .enumerate()
                .map(|(i, prm_reg)| {
                    let offset = WORD_SIZE * (i as i32 + overflow_args);

                    Instruction::Ld {
                        dst: *prm_reg,
                        src: Mem(Physical(Sp), offset),
                    }
                })
                .collect()
        };

        for insn in insns.into_iter() {
            self.emit(insn);
        }
    }

    // Emit code for a memory allocation.
    //
    // - `num_elems` is Some(..) if we are allocating an array.
    // - it is `None` if we are allocating a singleton.
    fn emit_alloc(&mut self, lhs: &Id, num_elems: Option<InfiniteRegister>, typ: &lir::Type) {
        // When allocating memory, we also need to allocate the space for the
        // array/object header and initialize it:
        //
        if let Some(num_elems) = num_elems {
            // 1. For array allocations only:
            //    - check if the array length is valid (positive, <= max array length).

            // if (num_elems < 0), j .oob
            self.emit(Instruction::Branch {
                cond: Condition::LessEq,
                lhs: num_elems,
                rhs: Physical(Zero),
                target: JumpTarget::Global(id(".invalid_array_length")),
            });

            self.emit(Instruction::Li {
                dst: TMPR0,
                imm: 2_i64.pow(61),
            });

            // if (tmp3 <= 0), j .oob
            self.emit(Instruction::Branch {
                cond: Condition::GreaterEq,
                lhs: num_elems,
                rhs: TMPR0,
                target: JumpTarget::Global(id(".invalid_array_length")),
            });

            // -- expected --
            // ld t4, -32(fp)
            // slli t0, t4, 3
            // addi t0, t0, 8
            // addi a0, t0, 0

            // --  actual  --
            // ld t4, -32(fp)
            // slli t4, t4, 3
            // sd t4, -32(fp)
            // ld t4, -32(fp)
            // addi t0, t4, 8
            // addi a0, t0, 0

            // 2. tmp3 = num_elems * WORD_SIZE
            self.emit(Instruction::ArithI {
                op: ArithOp::Sll,
                dst: TMPR0,
                lhs: num_elems,
                rhs: 3,
            });
            // t0 = num_elems + WORD_SIZE
            self.emit(Instruction::ArithI {
                op: ArithOp::Add,
                dst: TMPR0,
                lhs: TMPR0,
                rhs: WORD_SIZE,
            });
        } else {
            // t0 = 2 * WORD_SIZE
            self.emit(Instruction::Li {
                dst: TMPR0,
                imm: 2 * WORD_SIZE as i64,
            })
        }

        // Emit the call
        let insns: Vec<_> = self
            .param_registers
            .iter()
            .enumerate()
            .map(|(i, r)| Instruction::Sd {
                dst: Mem(Physical(Sp), i as i32 * WORD_SIZE),
                src: *r,
            })
            .collect();
        for insn in insns.into_iter() {
            self.emit(insn);
        }

        self.emit(Instruction::mov(Physical(A0), TMPR0));

        // FIXME: Why can't I use call for this? Why is the saving registers stuff so weird???
        self.emit(Instruction::Jal {
            dst: Physical(Ra),
            target: JumpTarget::Global(id(ALLOC_FN)),
        });

        // 2. lhs = alloc(num_elems + WORD_SIZE)
        let lhs_loc = self.read_to_register(lhs, TMPR0);
        // FIXME: ALSO ANOTHER REASON WHY I CANT USE EMIT_CALL
        self.emit(Instruction::mov(lhs_loc, Physical(A0)));

        // Restore registers
        let insns: Vec<_> = self
            .param_registers
            .iter()
            .enumerate()
            .map(|(i, r)| Instruction::Ld {
                dst: *r,
                src: Mem(Physical(Sp), i as i32 * WORD_SIZE),
            })
            .collect();

        for insn in insns.into_iter() {
            self.emit(insn);
        }

        // 3. store header -> lhs
        let header = self.compute_obj_hdr(num_elems.is_some(), *typ);

        self.emit(Instruction::Comment(format(format_args!(
            "header: {header:?}"
        ))));
        if let Some(num_elems) = num_elems {
            self.emit(Instruction::ArithI {
                op: ArithOp::Sll,
                dst: TMPR0,
                lhs: num_elems,
                rhs: 3,
            });
        }

        self.emit_const(Reg(TMPR1), header);
        self.emit(Instruction::Arith {
            op: ArithOp::Add,
            dst: TMPR0,
            lhs: TMPR0,
            rhs: TMPR1,
        });

        // self.emit(Instruction::Comment(format(format_args!(
        //     "store header -> lhs"
        // ))));
        self.emit(Instruction::Sd {
            dst: Mem(lhs_loc, 0),
            src: TMPR0,
        });

        // 4. make lhs point to the start of the first element's data.
        // self.emit(Instruction::Comment(format(format_args!(
        //     "Point to start of first elem"
        // ))));
        self.emit(Instruction::ArithI {
            op: ArithOp::Add,
            dst: lhs_loc,
            lhs: lhs_loc,
            rhs: 8,
        });

        // After the execution of this instruction, the memory should look like:
        //
        //        +--------+
        //        | header |
        //        +--------+
        // lhs -> | field1 |  <-+
        //        +--------+    |
        //        | ...    |    |  all of these are zero-initialized by runtime.
        //        +--------+    |
        //        | fieldN |    |
        //        +--------+  <-+
        //
        // See the comment on `compute_obj_hdr` for object headers.

        // Note: if you are generating the code to allocate an array, you need
        // to generate code that writes the number of elements to the header
        // too. `compute_obj_hdr` does not do that because the array length is
        // unknown at compile time.
    }

    /// Return the size of given type in terms of bytes.
    pub(super) fn size_of(&self, t: &lir::Type) -> i32 {
        Self::size_of_impl(&self.structs, t)
    }

    // The actual implementation of size_of, this is an associated function so
    // that it can be called from [new] and the [super::validate] module.
    pub(super) fn size_of_impl(struct_defs: &Map<Id, Map<Id, (i32, bool)>>, t: &lir::Type) -> i32 {
        use TypeI::*;
        match &**t {
            Struct(id) => struct_defs[&id.interned()].len() as i32 * WORD_SIZE,
            Int | Ptr(_) | Array(_) => WORD_SIZE,
            Nil | Fn(..) => unreachable!(),
        }
    }

    /// Get a location for the pointee of given location.  If the given location
    /// is on memory, it is loaded to a register so that it can be read.
    pub(super) fn get_pointee(
        &mut self,
        loc: Location<InfiniteRegister>,
    ) -> Location<InfiniteRegister> {
        match loc {
            MemoryL(src) => {
                // ld tmp3, offset(src)
                self.emit(Instruction::Ld { dst: TMPR0, src });
                MemoryL(Mem(TMPR0, 0))
            }
            Reg(dst) => MemoryL(Mem(dst, 0)),
        }
    }

    /// Generate code for a terminal LIR instruction
    fn gen_terminal(&mut self, insn: &lir::Terminal) {
        use lir::Terminal::*;

        match insn {
            Branch { guard, tt, ff } => {
                let lhs = self.read_to_register(guard, TMPR0);
                self.emit(Instruction::Branch {
                    cond: Condition::NotEqual,
                    lhs,
                    rhs: Physical(Zero),
                    target: JumpTarget::Local(*tt),
                });
                self.emit(Instruction::jump(JumpTarget::Local(*ff)));
            }
            Jump(label) => self.emit(Instruction::jump(JumpTarget::Local(*label))),
            Ret(x) => {
                self.emit_copy(Reg(Physical(A0)), self.get_loc(x));
                self.emit(Instruction::jump(JumpTarget::Local(id("epilogue"))));
            }
        }
    }

    /// Add given backend instruction to the current basic blcok
    fn emit(&mut self, insn: Instruction<InfiniteRegister>) {
        // Make sure that immediate-mode instructions are used properly.
        if let Instruction::ArithI { op, rhs, .. } = &insn {
            use ArithOp::*;
            assert!(
                matches!(op, Add | Slt | And | Or | Xor | Srl | Sra | Sll),
                "{op} cannot be used in an immediate-mode arithmetic instruction"
            );
            assert!(
                rhs.abs() < (1 << 11),
                "immediate value {rhs} does not fit in 12 bits"
            );
        }

        self.current_code.push(insn);
    }

    /// Put the given LIR variable to a value that's on a register.  Use given register
    /// if given variable is not on a register.
    pub(super) fn read_to_register(&mut self, x: &Id, r: InfiniteRegister) -> InfiniteRegister {
        match self.get_loc(x) {
            Reg(r) => r,
            MemoryL(m) => {
                self.emit(Instruction::Ld { dst: r, src: m });
                r
            }
        }
    }

    /// Get the offset of given field in the given struct.
    ///
    /// If the field is a struct object, then the offset is to its first data
    /// member.
    pub fn get_field_offset(&self, s: &Id, field_id: &Id) -> i32 {
        self.structs[s][field_id].0
    }

    // compute the header word for allocated objects. hdr[63] is the most
    // significant bit; hdr[0] is the least significant bit.
    //
    // if allocated object is an array:
    // - hdr[1] == true
    // - hdr[2] == whether array elements are arrays/pointers
    // - hdr[3:63] == number of elements in the array
    //
    // if allocated object is not an array (treat primitives as single-word
    // structs):
    // - hdr[1] == false
    // - hdr[2:7] == number of fields (<= 56)
    // - hdr[8:63] == whether corresponding field is an array/pointer
    //
    // hdr[0] is reserved for the runtime GC as a mark (for mark-sweep) or to
    // indicate a forwarding pointer (for copying GC). it is always initialized
    // to false.
    //
    // For arrays, this function sets the bits for the number of elements to 0.
    // The caller is responsible for initializing those bits (potentially during
    // runtime).
    //
    // Note that this scheme limits the number of fields in each struct to at
    // most 56.
    pub(super) fn compute_obj_hdr(&self, is_array: bool, typ: lir::Type) -> i64 {
        use intbits::Bits;

        let mut hdr = 0_u64;

        hdr.set_bit(0, false); // hdr[0] reserved for runtime GC, always set to false
        hdr.set_bit(1, is_array); // hdr[1] indicates if object is an array

        if is_array {
            hdr.set_bit(2, typ.is_ptr() || typ.is_array()); // whether array elements are pointers/arrays
            hdr.set_bits(3..63, 0); // for arrays, this function sets the bits for the number of elements to 0
        } else if typ.is_not_struct_typ() {
            hdr.set_bits(2..7, 1); // hdr[2:7] for n_fields, treat primitives as single-word structs
            hdr.set_bit(8, typ.is_ptr() || typ.is_array()); // hdr[8] corresponds to first field, indicates if only field is ptr/array
        } else {
            // Get fields
            let sid = &id(&typ.struct_id().unwrap());
            let fields = &self.structs[sid];

            let len = fields.len() as u64;
            assert!(len < 57); // number of fields (<= 56)

            hdr.set_bits(2..7, len); // hdr[2:7] for n_fields

            // FIXME: Use this for debugging purposes
            // for (id, (offset, is_ptr_is_arr)) in fields.iter() {
            //    println!("{id:?} at {offset:?} offset is {is_ptr_is_arr:?}");
            //    hdr.set_bit(8 + offset, *is_ptr_is_arr);
            // }

            for (i, field) in fields.values().enumerate() {
                hdr.set_bit(i + 8, field.1);
            }
        }

        hdr.try_into().unwrap()
    }
}

/// Generate code for the whole program
pub fn gen_code(program: &lir::Program) -> Result<Program<InfiniteRegister>, Vec<ValidationError>> {
    let backend_program = Program {
        functions: program
            .functions()
            .iter()
            .map(|(id, f)| (*id, CodeGen::new(program).gen_fn(f)))
            .collect(),
        phantom: PhantomData::<Unvalidated>,
    };

    backend_program.validate()
}
