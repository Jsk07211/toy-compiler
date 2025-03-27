//! Final assembly code generation.  This module contains code that writes out a
//! backend program using physical registers to a buffer that can be consumed by
//! the GNU assembler.

use std::io::{BufWriter, Write};

use to_vec::ToVec;

use super::*;

/// Generate assembly code that can be consumed by GNU assembler.
///
/// The return value is a byte array containing the generated code.
pub fn gen_asm(p: &Program<PhysicalRegister>) -> String {
    use Instruction::*;
    let mut w = BufWriter::new(Vec::new());

    // ordered function names for decoding globals
    let function_names = p.functions.keys().to_vec();

    writeln!(w, "\t.section .data").unwrap();

    for x in &function_names {
        writeln!(w, ".globl _{0}\n_{0}:\n    .quad {0}", x.to_string()).unwrap();
    }

    writeln!(w, "\t.section .rodata").unwrap();
    // out-of-bounds message
    writeln!(
        w,
        r#"
out_of_bounds_msg:
    .asciz "out-of-bounds array access"
invalid_array_length_msg:
    .asciz "invalid allocation amount"
"#,
    )
    .unwrap();

    writeln!(w, "\n\t.text\n\t.section .text").unwrap();

    // These are not a standalone Display implementations because we need the
    // names of the globals when formatting locations.
    let mem_to_string = |m: &Memory<PhysicalRegister>| match m {
        Mem(r, offset) => format!("{offset}({r})"),
        Global { index, offset } => format!("_{} + {}", function_names[*index], offset),
    };

    let mut gen_asm_for_fn = |f: &Function<PhysicalRegister>| -> std::io::Result<()> {
        let target_to_string = |target: &JumpTarget| match target {
            JumpTarget::Local(bb_id) => format!("{}_{}", f.id, bb_id),
            JumpTarget::Global(label) => format!("{}", label),
        };
        let gen_asm_for_insn = |w: &mut BufWriter<Vec<u8>>,
                                insn: &Instruction<PhysicalRegister>|
         -> std::io::Result<()> {
            write!(w, "    ")?;
            match insn {
                La {
                    dst,
                    src: src @ Global { .. },
                } => writeln!(w, "la {}, {}", dst, mem_to_string(src)),
                La {
                    dst,
                    src: Mem(r, offset),
                } => writeln!(w, "addi {dst}, {r}, {offset}"),
                Ld { dst, src } => writeln!(w, "ld {}, {}", dst, mem_to_string(src)),
                Sd { dst, src } => writeln!(w, "sd {}, {}", src, mem_to_string(dst)),
                Li { dst, imm } => writeln!(w, "li {}, {}", dst, imm),
                Arith { op, dst, lhs, rhs } => {
                    writeln!(w, "{op} {dst}, {lhs}, {rhs}")
                }
                ArithI { op, dst, lhs, rhs } => {
                    assert!(!matches!(op, ArithOp::Mul | ArithOp::Div));
                    writeln!(w, "{op}i {dst}, {lhs}, {rhs}")
                }
                Jal { dst, target } => writeln!(w, "jal {dst}, {}", target_to_string(target)),
                Jalr { dst, target } => writeln!(w, "jalr {dst}, {target}"),
                Branch {
                    cond,
                    lhs,
                    rhs,
                    target,
                } => {
                    let target = target_to_string(target);
                    writeln!(w, "b{cond} {lhs}, {rhs}, {target}")
                }
                SCmpZ { dst, lhs, cond } => writeln!(w, "s{cond}z {dst}, {lhs}"),
                Comment(c) => writeln!(w, "# {}", c),
            }
        };

        writeln!(&mut w, "    .globl {}", f.id)?;
        writeln!(&mut w, "{}:", f.id)?;
        // function prologue
        writeln!(
            &mut w,
            r#"
    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, {}"#,
            -(f.stack_space + f.stack_space_needed_for_calls),
        )?;
        for (i, r) in f.used_registers.iter().enumerate() {
            writeln!(
                &mut w,
                "    sd {1}, {0}(sp)",
                ((i + 1) as i32) * WORD_SIZE,
                *r
            )?;
        }
        writeln!(&mut w, "    jal zero, {}_entry", f.id)?;

        for (id, bb) in &f.basic_blocks {
            writeln!(&mut w, "{}_{}:", f.id, id)?;

            for insn in &bb.instructions {
                gen_asm_for_insn(&mut w, insn)?;
            }
        }

        // function epilogue
        writeln!(&mut w, "\n{}_epilogue:", f.id)?;
        for (i, r) in f.used_registers.iter().enumerate() {
            writeln!(
                &mut w,
                "    ld {1}, {0}(sp)",
                ((i + 1) as i32) * WORD_SIZE,
                *r
            )?;
        }
        writeln!(
            &mut w,
            r#"
    addi sp, sp, {}
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra
"#,
            f.stack_space + f.stack_space_needed_for_calls,
        )?;

        Ok(())
    };

    for f in p.functions.values() {
        gen_asm_for_fn(f).unwrap();
    }

    writeln!(
        &mut w,
        r#"
    .text
    .align 8
.out_of_bounds:
    la a0, out_of_bounds_msg
    call _cflat_panic
.invalid_array_length:
    la a0, invalid_array_length_msg
    call _cflat_panic
"#,
    )
    .unwrap();

    String::from_utf8(w.into_inner().unwrap()).unwrap()
}
