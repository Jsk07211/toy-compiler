# riscv info

- We generate userspace RISC-V assembly programs that are processed using GCC's cross-compiling
  toolchain (which is usually installed as `riscv64-unknown-linux-gnu-gcc`).
  
- The tests use QEMU's userspace emulation which transparently forwards system calls to the host
  OS so basic I/O works.  This program is usually named `qemu-riscv64`.

- The following environment variables must be set:

  ```
  export RISCV_HOME=<where the RISCV GNU toolchain is installed>
  export PATH=$RISCV_HOME/bin:$PATH
  export QEMU_LD_PREFIX=$RISCV_HOME/sysroot
  ```
  
# Registers

We use the ABI names for the registers:

- `zero` is the zero register, it is hardwired to 0 and it cannot be updated.
- `ra` holds the return address.
- `sp` is the stack pointer.
- `fp` is the frame pointer.
- `t0`--`t6` are temporary registers.
- `s1`--`s11` are saved registers.
  - `s0` is aliased to the frame pointer.  So, we don't use `s0`.
- `a0`--`a7` are argument registers. `a0` is also used for the return value.
  - The ABI specifies that `a1` is also used for the return value but CFlat
    functions always return 1 word so this is not relevant to us.

We do not use `gp` (global pointer) and `tp` (thread pointer).  We do not
manipulate them because libc uses them.

## Caller-save registers

`ra`, `t0`--`t6`, `a0`--`a7`.

## Callee-save registers

`sp`, `fp`, `s1`--`s11`.

# Instructions

Note that some of the instructions below (such as `li`) are pseudo-instructions
and the assembler generates a sequence of instructions for them.

## Notation

- `rXYZ` stands for a register.
- `mXYZ` stands for a memory address (e.g., offset from the value of a register).
- `lXYZ` stands for (offset from) a label.
- `iXYZ` stands for an immediate value.

## List of instructions

We use the following instructions:

- `la rDst, lSrc`: Load address of `rDst` to `lSrc`.
- `ld rDst, mSrc`: Load the 64-bit word at `mSrc` to `rDst`.
- `sd mDst, rSrc`: Store the value of `rSrc` (a 64-bit word) to `mSrc`.
- `li rDst, imm`: Load the immediate value `imm` to `rDst`.
- Arithmetic instructions `AOP rDst, rLhs, rRhs`: Perform `AOP` on `rLhs` and
  `rRhs` and store the result to `rDst`.
  - `AOP` can be one of `add`, `sub`, `div`, `mul`, `slt`, `xor`, `or`, `and`, `sll`, `srl`, `sra`.
  - `slt` = set if less-than: `rDst` <- if `rLhs < rRhs` then 1 else 0.
  - `sll`: left shift.
  - `srl`: logical right shift.  right-shift without extending the sign bit.
  - `sra`: arithmetic right shift.  right-shift with extending the sign bit.
- Arithmetic instructions `AOPi rDst, rLhs, imm`: Perform `AOP` on `rLhs` and
  `imm` and store the result to `rDst`.
  - `AOP` can be one of `add`, `slt`, `xor`, `or`, `and`, `sll`, `srl`, `sra`.
    This is everything in the regular arithmetic operations except for `sub`,
    `mul`, `div`.
  - `imm` must fit in 12 bits.  So, these instructions are used for operating
    with small immediate values for e.g., GC tag computation rather than
    user-given constants.
- `jal rDst, lTarget`:  Save the instruction pointer to `rDst` and jump to `lTarget`.
  - For calls, use `ra` for `rDst`.
  - For local jumps, use `zero` for `rDst` because we don't want to save it.
- `jal rDst, rSrc`:  Save the instruction pointer to `rDst` and jump to the
  address stored in `rSrc`.
- `bCOND rLhs, rRhs, lTarget`:  Branch instructions.  Jump to `lTarget` if `rLhs COND rRhs` is true.
  - `COND` can be one of `eq`, `ne`, `lt`, `gt`, `le`, `ge`.
- `sCONDz rDst, rLhs`:  Comparison instructions.
  - `rDst` <- if `rLhs COND 0` is true then 1 else 0
  - `COND` can be one of `eq`, `ne`, `lt`, `gt`, `le`, `ge`.
