//! cflat compiler integration tests using the riscv backend with the spill-all register allocator
//! and no GC.

use std::io::Write;

use derive_more::derive::Display;
use expect_test::{expect, Expect};

use cflat::{
    back::riscv::*,
    front::{ast::Program, lower::lower},
    middle::lir,
    utils::Unvalidated,
};
use reg_alloc::spill_all;

// SECTION: helpers

// the output of a program's execution. `exit_code` is None if the program
// exited normally.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Display)]
#[display("stdout:\n{stdout}\nstderr:\n{stderr}\nexit code:{exit_code:?}")]
struct ExecOutput {
    exit_code: Option<i8>,
    stdout: String,
    stderr: String,
}

const RUNTIME_LIB: &str = "runtime/cflat_lib_riscv_gc.c";
const RUNTIME_DIR: &str = "runtime";
const GCC_COMMAND: &str = "riscv64-unknown-linux-gnu-gcc";
const QEMU_COMMAND: &str = "qemu-riscv64";

// compile and execute the given code (assumed to be a valid LIR program)
// using the RISCV backend.  This is a shim that will compare different
// register allocators in the future.
fn run_backend(code: &str, heap_size: usize) -> Result<ExecOutput, String> {
    compile_execute_spill_all(code, heap_size)
}

// compile and execute the given code (which is assumed to be a valid LIR
// program) using the spill-all register allocator. returns Err(String) if
// something went wrong, otherwise returns the output of the execution.
fn compile_execute_spill_all(code: &str, heap_size: usize) -> Result<ExecOutput, String> {
    let asm = gen_asm(&spill_all::reg_alloc(
        gen_code(&code.parse::<lir::Program>().unwrap()).unwrap(),
    ));
    compile_and_execute(&asm, heap_size)
}

// compile and execute the given RISC-V assembly code (which is assumed to be a valid program).
// returns Err(String) if something went wrong, otherwise returns the output of
// the execution.
fn compile_and_execute(asm: &str, heap_size: usize) -> Result<ExecOutput, String> {
    use std::process::*;

    // create a file for the program being compiled.
    let mut asm_loc = tempfile::Builder::new()
        .suffix(".s")
        .tempfile()
        .map_err(|e| e.to_string())?;

    // create a file for the executable resulting from compilation.
    let exe_name = tempfile::Builder::new()
        .suffix(".exe")
        .tempfile()
        .map_err(|e| e.to_string())?
        .path()
        .to_str()
        .unwrap()
        .to_string();

    // write out the program to the created file.
    asm_loc
        .as_file_mut()
        .write_all(asm.as_bytes())
        .map_err(|e| e.to_string())?;

    // compile the program along with the cflat runtime library.
    let gcc_output = Command::new(GCC_COMMAND)
        .args([
            "-g",
            RUNTIME_LIB,
            asm_loc.path().to_str().unwrap(),
            "-o",
            &exe_name,
        ])
        .output()
        .map_err(|e| e.to_string())?;

    if !gcc_output.status.success() {
        return Err(format!("gcc failure: {gcc_output:?}"));
    }

    // run the compiled program under QEMU
    let mut proc = Command::new(QEMU_COMMAND);
    proc.args([&exe_name]);
    proc.env("MAX_HEAP_WORDS", heap_size.to_string());
    proc.stdin(Stdio::null());
    let prog_output = proc.output().map_err(|e| e.to_string())?;

    Ok(ExecOutput {
        exit_code: prog_output.status.code().map(|i| i as i8),
        stdout: String::from_utf8(prog_output.stdout).map_err(|e| e.to_string())?,
        stderr: String::from_utf8(prog_output.stderr).map_err(|e| e.to_string())?,
    })
}

macro_rules! check_return_code {
    ($input:expr, $heap_size:expr, $expected:expr) => {
        let input = $input;
        let heap_size = $heap_size;
        assert_eq!(
            run_backend(input, heap_size).unwrap().exit_code,
            Some($expected),
            "The compiled program did not produce the expected return code on input\n{input}\nheap size = {heap_size}",
        );
    };
}

macro_rules! update_test {
    ($expect:expr, $heap_size:expr, $input:expr, $expected:expr) => {
        let input = $input;
        let lir = &lower(
            input
                .parse::<Program<Unvalidated>>()
                .unwrap()
                .validate()
                .unwrap(),
        );
        $expect.assert_eq(&lir.to_string());
    };
}

macro_rules! check_output {
    ($input:expr, $heap_size:expr, $expected:expr) => {
        check(
            &run_backend($input, $heap_size).unwrap().to_string(),
            $expected,
        );
    };
}

macro_rules! check_asm {
    ($input:expr, $heap_size:expr, $expected:expr) => {
        check(
            &compile_and_execute($input, $heap_size).unwrap().to_string(),
            $expected,
        );
    };
}

// for making "expect" tests.
fn check(actual: &str, expect: Expect) {
    expect.assert_eq(actual);
}

// SECTION: tests

// Attempting to run the prof's asm
#[test]
fn asm_test() {
    check_asm!(
        r#"	.section .data
.globl _main
_main:
    .quad main
	.section .rodata

out_of_bounds_msg:
    .asciz "out-of-bounds array access "
invalid_array_length_msg:
    .asciz "invalid allocation amount"


	.text
	.section .text
    .globl main
main:

    sd fp, -16(sp)
    sd ra, -8(sp)
    addi fp, sp, 0
    addi sp, sp, -96
    jal zero, main_entry
main_entry:
    addi t4, zero, 0
    sd t4, -48(fp)
    addi t4, zero, 0
    sd t4, -56(fp)
    addi t4, zero, 0
    sd t4, -64(fp)
    sd zero, -32(fp)
    addi t4, zero, 0
    sd t4, -72(fp)
    sd zero, -40(fp)
    li t3, 2
    sd t3, -24(fp)
    jal ra, _cflat_init_gc
    # _const_5 = $const 5
    li t4, 5
    sd t4, -48(fp)
    # _const_9 = $const 9
    li t4, 9
    sd t4, -56(fp)
    # _tmp1 = $alloc_array _const_5 int
    ld t4, -48(fp)
    ble t4, zero, .invalid_array_length
    li t0, 2305843009213693952
    ld t4, -48(fp)
    bge t4, t0, .invalid_array_length
    ld t4, -48(fp)
    addi t0, t4, 1
    addi a0, t0, 0
    jal ra, _cflat_alloc
    sd a0, -32(fp)
    ld t5, -32(fp)
    sd t5, -80(fp)
    ld t4, -48(fp)
    slli t0, t4, 3
    addi t0, t0, 2
    ld t4, -80(fp)
    sd t0, 0(t4)
    ld t0, -32(fp)
    addi t0, t0, 8
    sd t0, -32(fp)
    # x = $copy _tmp1
    ld t3, -32(fp)
    sd t3, -40(fp)
    # _inner2 = $gep x _const_9 [true]
    ld t5, -40(fp)
    sd t5, -88(fp)
    ld t4, -88(fp)
    ld t0, -8(t4)
    srli t0, t0, 3
    addi a7, t0, 0
    ld t4, -56(fp)
    addi a6, t4, 0
    ld t5, -56(fp)
    ble t0, t5, .out_of_bounds
    addi t0, zero, 0
    ld t4, -56(fp)
    blt t4, zero, .out_of_bounds
    ld t4, -56(fp)
    slli t0, t4, 3
    ld t1, -40(fp)
    add t0, t1, t0
    addi t4, t0, 0
    sd t4, -64(fp)
    # _tmp3 = $load _inner2
    ld t4, -64(fp)
    ld t5, 0(t4)
    sd t5, -72(fp)
    ld t4, -72(fp)
    addi a0, t4, 0
    jal zero, main_epilogue

main_epilogue:

    addi sp, sp, 96
    ld ra, -8(sp)
    ld fp, -16(sp)
    jr ra


    .text
    .align 8
.out_of_bounds:
    la a0, out_of_bounds_msg
    call _cflat_panic
.invalid_array_length:
    la a0, invalid_array_length_msg
    call _cflat_panic


"#,
        6,
        expect![[r#"
stdout:

stderr:
out-of-bounds array access

exit code:Some(1)"#]]
    );
}

#[test]
fn minimal_program() {
    check_return_code!(
        r"fn main() -> int {
let _const_0:int

entry:
  _const_0 = $const 0
  $ret _const_0
}
",
        2,
        0
    );
    check_return_code!(
        r"fn main() -> int {
let _const_7:int

entry:
  _const_7 = $const 7
  $ret _const_7
}
",
        2,
        7
    );
}

#[test]
fn assign_basic() {
    check_return_code!(
        r"fn main() -> int {
let _const_2:int, x:int

entry:
  _const_2 = $const 2
  x = $copy _const_2
  $ret x
}

",
        2,
        2
    );
    check_return_code!(
        r"fn main() -> int {
let _const_4:int, x:int, y:int

entry:
  _const_4 = $const 4
  x = $copy _const_4
  y = $copy x
  $ret y
}
",
        2,
        4
    );
}

#[test]
fn assign_compare_nil() {
    check_return_code!(
        r"fn main() -> int {
let _tmp1:int, x:&int

entry:
  x = $copy __NULL
  _tmp1 = $cmp eq x __NULL
  $ret _tmp1
}

",
        2,
        1
    );
}

#[test]
fn arith0() {
    check_return_code!(
        r"fn main() -> int {
let _const_n5:int

entry:
  _const_n5 = $const -5
  $ret _const_n5
}

",
        2,
        -5
    );
    check_return_code!(
        r"fn main() -> int {
let _const_0:int, _const_n5:int, _tmp1:int

entry:
  _const_0 = $const 0
  _const_n5 = $const -5
  _tmp1 = $arith sub _const_0 _const_n5
  $ret _tmp1
}

",
        2,
        5
    );
}

#[test]
fn arith1() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_2:int, _tmp1:int

        entry:
          _const_2 = $const 2
          _tmp1 = $arith add _const_2 _const_2
          $ret _tmp1
        }
    "#,
        2,
        4
    );
}

#[test]
fn arith2() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_2:int, _const_3:int, _const_4:int, _const_5:int, _const_6:int, _tmp1:int, _tmp2:int, _tmp3:int

        entry:
          _const_2 = $const 2
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          _const_6 = $const 6
          _tmp1 = $arith add _const_3 _const_4
          _tmp2 = $arith mul _const_5 _tmp1
          _tmp1 = $arith div _const_2 _const_6
          _tmp3 = $arith sub _tmp2 _tmp1
          $ret _tmp3
        }
    "#,
        2,
        35
    );
}

#[test]
fn arith3() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_2:int, _const_3:int, _const_4:int, _const_5:int, _const_6:int, _tmp1:int, _tmp2:int, _tmp3:int

        entry:
          _const_2 = $const 2
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          _const_6 = $const 6
          _tmp1 = $arith add _const_3 _const_4
          _tmp2 = $arith mul _const_5 _tmp1
          _tmp1 = $arith div _const_2 _const_6
          _tmp3 = $arith div _tmp2 _tmp1
          $ret _tmp3
        }
    "#,
        2,
        0
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_2:int, _const_3:int, _const_4:int, _const_6:int, _tmp1:int, _tmp2:int, _tmp3:int

        entry:
          _const_2 = $const 2
          _const_3 = $const 3
          _const_4 = $const 4
          _const_6 = $const 6
          _tmp1 = $arith add _const_3 _const_4
          _tmp2 = $arith div _const_2 _const_6
          _tmp3 = $arith div _tmp1 _tmp2
          _tmp2 = $arith add _const_4 _tmp3
          $ret _tmp2
        }
    "#,
        2,
        4
    );
}

#[test]
fn assign_and_arith() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_2:int, _const_20:int, _const_3:int, _const_4:int, _const_n5:int, _tmp1:int, _tmp2:int, _tmp3:int, x:int, y:int

        entry:
          _const_2 = $const 2
          _const_20 = $const 20
          _const_3 = $const 3
          _const_4 = $const 4
          _const_n5 = $const -5
          x = $copy _const_2
          y = $copy _const_3
          _tmp1 = $arith mul _const_2 x
          _tmp2 = $arith sub _const_20 _tmp1
          _tmp1 = $arith mul y _const_4
          _tmp3 = $arith div _tmp1 _const_n5
          _tmp1 = $arith add _tmp2 _tmp3
          $ret _tmp1
        }
    "#,
        2,
        14
    );
}

#[test]
fn compare1() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_1:int, _tmp1:int, _tmp2:int, _tmp3:int

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _tmp1 = $cmp gt _const_1 _const_0
          _tmp2 = $cmp lt _const_1 _const_0
          _tmp3 = $arith add _tmp1 _tmp2
          _tmp2 = $cmp eq _const_1 _const_0
          _tmp1 = $arith add _tmp3 _tmp2
          _tmp2 = $cmp ne _const_1 _const_0
          _tmp3 = $arith add _tmp1 _tmp2
          _tmp2 = $cmp gte _const_1 _const_0
          _tmp1 = $arith add _tmp3 _tmp2
          _tmp2 = $cmp lte _const_1 _const_0
          _tmp3 = $arith add _tmp1 _tmp2
          $ret _tmp3
        }
    "#,
        2,
        3
    );
}

#[test]
fn compare2() {
    check_return_code!(
        r#"
        funptr foo: &() -> int

        fn foo() -> int {
        let _const_0:int

        entry:
          _const_0 = $const 0
          $ret _const_0
        }

        fn main() -> int {
        let _const_10:int, _const_n2:int, _tmp1:&int, _tmp2:int, _tmp3:int, _tmp4:int, _tmp5:int, _tmp6:int, p:&() -> int, q:&() -> int, r:&int, x:int

        entry:
          _const_10 = $const 10
          _const_n2 = $const -2
          p = $copy foo
          _tmp1 = $alloc_single int
          r = $copy _tmp1
          _tmp2 = $cmp gt x _const_n2
          _tmp3 = $cmp eq p q
          _tmp4 = $cmp ne q p
          _tmp5 = $cmp eq r __NULL
          _tmp6 = $arith mul _const_10 _tmp5
          _tmp5 = $arith add _tmp4 _tmp6
          _tmp6 = $arith mul _const_10 _tmp5
          _tmp5 = $arith add _tmp3 _tmp6
          _tmp6 = $arith mul _const_10 _tmp5
          _tmp5 = $arith add _tmp2 _tmp6
          $ret _tmp5
        }
    "#,
        4,
        101
    );
}

#[test]
fn not1() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _tmp1:int

        entry:
          _const_0 = $const 0
          _tmp1 = $cmp eq _const_0 _const_0
          $ret _tmp1
        }
    "#,
        2,
        1
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_1:int, _tmp1:int

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _tmp1 = $cmp eq _const_1 _const_0
          $ret _tmp1
        }
    "#,
        2,
        0
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_90:int, _tmp1:int

        entry:
          _const_0 = $const 0
          _const_90 = $const 90
          _tmp1 = $cmp eq _const_90 _const_0
          $ret _tmp1
        }
    "#,
        2,
        0
    );
}

#[test]
fn not2() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_1:int, _const_99:int, _tmp1:int, _tmp2:int, _tmp3:int

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_99 = $const 99
          _tmp1 = $cmp gt _const_1 _const_0
          _tmp2 = $cmp lt _const_1 _const_0
          _tmp3 = $cmp eq _tmp2 _const_0
          _tmp2 = $arith add _tmp1 _tmp3
          _tmp3 = $cmp eq _const_1 _const_0
          _tmp1 = $cmp eq _tmp3 _const_0
          _tmp3 = $arith add _tmp2 _tmp1
          _tmp1 = $cmp ne _const_1 _const_0
          _tmp2 = $arith add _tmp3 _tmp1
          _tmp1 = $cmp gte _const_1 _const_0
          _tmp3 = $arith add _tmp2 _tmp1
          _tmp1 = $cmp lte _const_1 _const_0
          _tmp2 = $cmp eq _tmp1 _const_0
          _tmp1 = $arith add _tmp3 _tmp2
          _tmp2 = $cmp eq _const_99 _const_0
          _tmp3 = $arith add _tmp1 _tmp2
          $ret _tmp3
        }
    "#,
        2,
        6
    );
}

#[test]
fn not3() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_7:int, _tmp1:int, _tmp2:int

        entry:
          _const_0 = $const 0
          _const_7 = $const 7
          _tmp1 = $cmp eq _const_7 _const_0
          _tmp2 = $cmp eq _tmp1 _const_0
          $ret _tmp2
        }
    "#,
        2,
        1
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_n1:int, _tmp1:int

        entry:
          _const_0 = $const 0
          _const_n1 = $const -1
          _tmp1 = $cmp eq _const_n1 _const_0
          $ret _tmp1
        }
    "#,
        2,
        0
    );
}

#[test]
fn new_deref() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _tmp1:&int, _tmp2:int, x:&int

        entry:
          _tmp1 = $alloc_single int
          x = $copy _tmp1
          _tmp2 = $load x
          $ret _tmp2
        }
    "#,
        4,
        0
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_7:int, _tmp1:&int, _tmp2:int, x:&int

        entry:
          _const_7 = $const 7
          _tmp1 = $alloc_single int
          x = $copy _tmp1
          $store x _const_7
          _tmp2 = $load x
          $ret _tmp2
        }
    "#,
        4,
        7
    );
}

#[test]
fn new_deref_oom() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _tmp1:&int, _tmp2:int, x:&int

        entry:
          _tmp1 = $alloc_single int
          x = $copy _tmp1
          _tmp2 = $load x
          $ret _tmp2
        }
    "#,
        2,
        1
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _tmp1:&int, _tmp2:int, x:&int

        entry:
          _const_1 = $const 1
          _tmp1 = $alloc_single int
          x = $copy _tmp1
          $store x _const_1
          _tmp2 = $load x
          $ret _tmp2
        }
    "#,
        2,
        1
    );
}

#[test]
fn new_array() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_3:int, _const_5:int, _inner2:&int, _tmp1:[int], _tmp3:int, x:[int]

        entry:
          _const_3 = $const 3
          _const_5 = $const 5
          _tmp1 = $alloc_array _const_5 int
          x = $copy _tmp1
          _inner2 = $gep x _const_3 [true]
          _tmp3 = $load _inner2
          $ret _tmp3
        }
    "#,
        12,
        0
    );
    check_output!(
        r#"
        fn main() -> int {
        let _const_5:int, _const_9:int, _inner2:&int, _tmp1:[int], _tmp3:int, x:[int]

        entry:
          _const_5 = $const 5
          _const_9 = $const 9
          _tmp1 = $alloc_array _const_5 int
          x = $copy _tmp1
          _inner2 = $gep x _const_9 [true]
          _tmp3 = $load _inner2
          $ret _tmp3
        }
    "#,
        12,
        expect![[r#"
            stdout:

            stderr:
            out-of-bounds array access

            exit code:Some(1)"#]]
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_2:int, _const_3:int, _const_4:int, _const_5:int, _inner2:&int, _tmp1:[int], _tmp3:int, _tmp4:int, _tmp5:int, x:[int]

        entry:
          _const_1 = $const 1
          _const_2 = $const 2
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          _tmp1 = $alloc_array _const_5 int
          x = $copy _tmp1
          _inner2 = $gep x _const_3 [true]
          $store _inner2 _const_1
          _inner2 = $gep x _const_4 [true]
          $store _inner2 _const_2
          _inner2 = $gep x _const_3 [true]
          _tmp3 = $load _inner2
          _inner2 = $gep x _const_4 [true]
          _tmp4 = $load _inner2
          _tmp5 = $arith add _tmp3 _tmp4
          $ret _tmp5
        }
    "#,
        12,
        3
    );
}

#[test]
fn new_array_oom() {
    // check_return_code!(
    //     r#"
    //     fn main() -> int {
    //     let _const_3:int, _const_5:int, _inner2:&int, _tmp1:[int], _tmp3:int, x:[int]

    //     entry:
    //       _const_3 = $const 3
    //       _const_5 = $const 5
    //       _tmp1 = $alloc_array _const_5 int
    //       x = $copy _tmp1
    //       _inner2 = $gep x _const_3 [true]
    //       _tmp3 = $load _inner2
    //       $ret _tmp3
    //     }
    // "#,
    //     12,
    //     0
    // );
    check_output!(
        r#"
        fn main() -> int {
        let _const_5:int, _const_9:int, _inner2:&int, _tmp1:[int], _tmp3:int, x:[int]

        entry:
          _const_5 = $const 5
          _const_9 = $const 9
          _tmp1 = $alloc_array _const_5 int
          x = $copy _tmp1
          _inner2 = $gep x _const_9 [true]
          _tmp3 = $load _inner2
          $ret _tmp3
        }
    "#,
        10,
        expect![[r#"
            stdout:

            stderr:
            [GC Invocation     1] heap space used after GC = 0 words
            error: out of memory.

            exit code:Some(1)"#]]
    );
    // check_return_code!(
    //     r#"
    //     fn main() -> int {
    //     let _const_1:int, _const_2:int, _const_3:int, _const_4:int, _const_5:int, _inner2:&int, _tmp1:[int], _tmp3:int, _tmp4:int, _tmp5:int, x:[int]

    //     entry:
    //       _const_1 = $const 1
    //       _const_2 = $const 2
    //       _const_3 = $const 3
    //       _const_4 = $const 4
    //       _const_5 = $const 5
    //       _tmp1 = $alloc_array _const_5 int
    //       x = $copy _tmp1
    //       _inner2 = $gep x _const_3 [true]
    //       $store _inner2 _const_1
    //       _inner2 = $gep x _const_4 [true]
    //       $store _inner2 _const_2
    //       _inner2 = $gep x _const_3 [true]
    //       _tmp3 = $load _inner2
    //       _inner2 = $gep x _const_4 [true]
    //       _tmp4 = $load _inner2
    //       _tmp5 = $arith add _tmp3 _tmp4
    //       $ret _tmp5
    //     }
    // "#,
    //     10,
    //     1
    // );
}

#[test]
fn new_field() {
    check_return_code!(
        r#"
        struct foo {
          f1: int
          f2: &foo
        }

        fn main() -> int {
        let _inner2:&&foo, _tmp1:&foo, _tmp3:int, x:&foo

        entry:
          _tmp1 = $alloc_single foo
          x = $copy _tmp1
          _inner2 = $gfp x foo::f2
          _tmp1 = $load _inner2
          _tmp3 = $cmp eq _tmp1 __NULL
          $ret _tmp3
        }
    "#,
        6,
        1
    );
    check_return_code!(
        r#"
        struct foo {
          f1: int
          f2: &foo
        }

        fn main() -> int {
        let _const_7:int, _inner2:&int, _tmp1:&foo, _tmp3:int, x:&foo

        entry:
          _const_7 = $const 7
          _tmp1 = $alloc_single foo
          x = $copy _tmp1
          _inner2 = $gfp x foo::f1
          $store _inner2 _const_7
          _inner2 = $gfp x foo::f1
          _tmp3 = $load _inner2
          $ret _tmp3
        }
    "#,
        6,
        7
    );
}

#[test]
fn new_field_oom() {
    check_return_code!(
        r#"
        struct foo {
          f1: int
          f2: &foo
        }

        fn main() -> int {
        let _inner2:&&foo, _tmp1:&foo, _tmp3:int, x:&foo

        entry:
          _tmp1 = $alloc_single foo
          x = $copy _tmp1
          _inner2 = $gfp x foo::f2
          _tmp1 = $load _inner2
          _tmp3 = $cmp eq _tmp1 __NULL
          $ret _tmp3
        }
    "#,
        4,
        1
    );
    check_return_code!(
        r#"
        struct foo {
          f1: int
          f2: &foo
        }

        fn main() -> int {
        let _const_7:int, _inner2:&int, _tmp1:&foo, _tmp3:int, x:&foo

        entry:
          _const_7 = $const 7
          _tmp1 = $alloc_single foo
          x = $copy _tmp1
          _inner2 = $gfp x foo::f1
          $store _inner2 _const_7
          _inner2 = $gfp x foo::f1
          _tmp3 = $load _inner2
          $ret _tmp3
        }
    "#,
        4,
        1
    );
}

#[test]
fn if1() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_3:int, x:int

        entry:
          _const_1 = $const 1
          _const_3 = $const 3
          $branch _const_1 lbl1 lbl2

        lbl1:
          x = $copy _const_3
          $jump lbl3

        lbl2:
          $jump lbl3

        lbl3:
          $ret x
        }
    "#,
        2,
        3
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_2:int, _const_3:int, x:int

        entry:
          _const_0 = $const 0
          _const_2 = $const 2
          _const_3 = $const 3
          x = $copy _const_2
          $branch _const_0 lbl1 lbl2

        lbl1:
          x = $copy _const_3
          $jump lbl3

        lbl2:
          $jump lbl3

        lbl3:
          $ret x
        }
    "#,
        2,
        2
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_4:int, x:int

        entry:
          _const_1 = $const 1
          _const_4 = $const 4
          x = $copy _const_4
          $branch _const_1 lbl1 lbl2

        lbl1:
          $jump lbl3

        lbl2:
          $jump lbl3

        lbl3:
          $ret x
        }
    "#,
        2,
        4
    );
}

#[test]
fn if2() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_3:int, _const_4:int, x:int

        entry:
          _const_1 = $const 1
          _const_3 = $const 3
          _const_4 = $const 4
          $branch _const_1 lbl1 lbl2

        lbl1:
          x = $copy _const_3
          $jump lbl3

        lbl2:
          x = $copy _const_4
          $jump lbl3

        lbl3:
          $ret x
        }
    "#,
        2,
        3
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_2:int, _const_3:int, _const_4:int, x:int

        entry:
          _const_0 = $const 0
          _const_2 = $const 2
          _const_3 = $const 3
          _const_4 = $const 4
          x = $copy _const_2
          $branch _const_0 lbl1 lbl2

        lbl1:
          x = $copy _const_3
          $jump lbl3

        lbl2:
          x = $copy _const_4
          $jump lbl3

        lbl3:
          $ret x
        }
    "#,
        2,
        4
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_2:int, _const_3:int, _const_4:int, _const_5:int, x:int

        entry:
          _const_0 = $const 0
          _const_2 = $const 2
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          x = $copy _const_2
          $branch _const_0 lbl1 lbl2

        lbl1:
          x = $copy _const_3
          $jump lbl3

        lbl2:
          x = $copy _const_4
          $jump lbl3

        lbl3:
          x = $copy _const_5
          $ret x
        }
    "#,
        2,
        5
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_2:int, _const_3:int, _const_4:int, _const_5:int, x:int

        entry:
          _const_1 = $const 1
          _const_2 = $const 2
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          x = $copy _const_2
          $branch _const_1 lbl1 lbl2

        lbl1:
          x = $copy _const_3
          $jump lbl3

        lbl2:
          x = $copy _const_4
          $jump lbl3

        lbl3:
          x = $copy _const_5
          $ret x
        }
    "#,
        2,
        5
    );
}

#[test]
fn if3() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_3:int, x:int

        entry:
          _const_3 = $const 3
          $branch _const_3 lbl1 lbl2

        lbl1:
          x = $copy _const_3
          $jump lbl3

        lbl2:
          $jump lbl3

        lbl3:
          $ret x
        }
    "#,
        2,
        3
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_3:int, _const_4:int, _const_n1:int, x:int

        entry:
          _const_3 = $const 3
          _const_4 = $const 4
          _const_n1 = $const -1
          $branch _const_n1 lbl1 lbl2

        lbl1:
          x = $copy _const_3
          $jump lbl3

        lbl2:
          x = $copy _const_4
          $jump lbl3

        lbl3:
          $ret x
        }
    "#,
        2,
        3
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_19:int, _const_2:int, _const_3:int, _const_4:int, _const_5:int, x:int

        entry:
          _const_19 = $const 19
          _const_2 = $const 2
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          x = $copy _const_2
          $branch _const_19 lbl1 lbl2

        lbl1:
          x = $copy _const_3
          $jump lbl3

        lbl2:
          x = $copy _const_4
          $jump lbl3

        lbl3:
          x = $copy _const_5
          $ret x
        }
    "#,
        2,
        5
    );
}

#[test]
fn if4() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_1:int, _const_10:int, _const_3:int, _const_4:int, _const_5:int, _const_9:int, _tmp1:int, _tmp2:int, x:int, y:int

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_10 = $const 10
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          _const_9 = $const 9
          _tmp1 = $cmp eq x _const_0
          $branch _tmp1 lbl1 lbl2

        lbl1:
          _tmp1 = $cmp eq y _const_0
          $branch _tmp1 lbl4 lbl5

        lbl2:
          _tmp1 = $cmp eq y _const_0
          $branch _tmp1 lbl7 lbl8

        lbl3:
          _tmp1 = $arith mul x _const_10
          _tmp2 = $arith add _tmp1 y
          $ret _tmp2

        lbl4:
          _tmp1 = $arith add x _const_5
          y = $copy _tmp1
          $jump lbl6

        lbl5:
          y = $copy _const_4
          $jump lbl6

        lbl6:
          _tmp1 = $arith add x _const_1
          x = $copy _tmp1
          $jump lbl3

        lbl7:
          x = $copy _const_9
          $jump lbl9

        lbl8:
          y = $copy _const_3
          $jump lbl9

        lbl9:
          _tmp1 = $arith sub y _const_1
          y = $copy _tmp1
          _tmp1 = $arith sub x y
          x = $copy _tmp1
          $jump lbl3
        }
    "#,
        2,
        15
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_1:int, _const_10:int, _const_3:int, _const_4:int, _const_5:int, _const_9:int, _tmp1:int, _tmp2:int, x:int, y:int

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_10 = $const 10
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          _const_9 = $const 9
          _tmp1 = $cmp gt x _const_0
          $branch _tmp1 lbl1 lbl2

        lbl1:
          _tmp1 = $cmp eq y _const_0
          $branch _tmp1 lbl4 lbl5

        lbl2:
          _tmp1 = $cmp lte y _const_0
          $branch _tmp1 lbl7 lbl8

        lbl3:
          _tmp1 = $arith mul x _const_10
          _tmp2 = $arith add _tmp1 y
          $ret _tmp2

        lbl4:
          _tmp1 = $arith add x _const_5
          y = $copy _tmp1
          $jump lbl6

        lbl5:
          y = $copy _const_4
          $jump lbl6

        lbl6:
          _tmp1 = $arith add x _const_1
          x = $copy _tmp1
          $jump lbl3

        lbl7:
          x = $copy _const_9
          $jump lbl9

        lbl8:
          y = $copy _const_3
          $jump lbl9

        lbl9:
          _tmp1 = $arith sub y _const_1
          y = $copy _tmp1
          _tmp1 = $arith sub x y
          x = $copy _tmp1
          $jump lbl3
        }
    "#,
        2,
        99
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_1:int, _const_10:int, _const_3:int, _const_4:int, _const_5:int, _const_9:int, _tmp1:int, _tmp2:int, x:int, y:int

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_10 = $const 10
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          _const_9 = $const 9
          _tmp1 = $cmp gte x _const_0
          $branch _tmp1 lbl1 lbl2

        lbl1:
          _tmp1 = $cmp lt y _const_0
          $branch _tmp1 lbl4 lbl5

        lbl2:
          _tmp1 = $cmp eq y _const_0
          $branch _tmp1 lbl7 lbl8

        lbl3:
          _tmp1 = $arith mul x _const_10
          _tmp2 = $arith add _tmp1 y
          $ret _tmp2

        lbl4:
          _tmp1 = $arith add x _const_5
          y = $copy _tmp1
          $jump lbl6

        lbl5:
          y = $copy _const_4
          $jump lbl6

        lbl6:
          _tmp1 = $arith add x _const_1
          x = $copy _tmp1
          $jump lbl3

        lbl7:
          x = $copy _const_9
          $jump lbl9

        lbl8:
          y = $copy _const_3
          $jump lbl9

        lbl9:
          _tmp1 = $arith sub y _const_1
          y = $copy _tmp1
          _tmp1 = $arith sub x y
          x = $copy _tmp1
          $jump lbl3
        }
    "#,
        2,
        14
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_1:int, _const_10:int, _const_3:int, _const_4:int, _const_5:int, _const_9:int, _tmp1:int, _tmp2:int, x:int, y:int

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_10 = $const 10
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          _const_9 = $const 9
          _tmp1 = $cmp gt x _const_0
          $branch _tmp1 lbl1 lbl2

        lbl1:
          _tmp1 = $cmp lt y _const_0
          $branch _tmp1 lbl4 lbl5

        lbl2:
          _tmp1 = $cmp lt y _const_0
          $branch _tmp1 lbl7 lbl8

        lbl3:
          _tmp1 = $arith mul x _const_10
          _tmp2 = $arith add _tmp1 y
          $ret _tmp2

        lbl4:
          _tmp1 = $arith add x _const_5
          y = $copy _tmp1
          $jump lbl6

        lbl5:
          y = $copy _const_4
          $jump lbl6

        lbl6:
          _tmp1 = $arith add x _const_1
          x = $copy _tmp1
          $jump lbl3

        lbl7:
          x = $copy _const_9
          $jump lbl9

        lbl8:
          y = $copy _const_3
          $jump lbl9

        lbl9:
          _tmp1 = $arith sub y _const_1
          y = $copy _tmp1
          _tmp1 = $arith sub x y
          x = $copy _tmp1
          $jump lbl3
        }
    "#,
        2,
        -18
    );
}

#[test]
fn while1() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_2:int, x:int

        entry:
          _const_0 = $const 0
          _const_2 = $const 2
          x = $copy _const_2
          $jump lbl1

        lbl1:
          $branch _const_0 lbl2 lbl3

        lbl2:
          $jump lbl1

        lbl3:
          $ret x
        }
    "#,
        2,
        2
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_2:int, _const_3:int, x:int

        entry:
          _const_0 = $const 0
          _const_2 = $const 2
          _const_3 = $const 3
          x = $copy _const_2
          $jump lbl1

        lbl1:
          $branch _const_0 lbl2 lbl3

        lbl2:
          x = $copy _const_3
          $jump lbl1

        lbl3:
          $ret x
        }
    "#,
        2,
        2
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_2:int, _const_3:int, _tmp1:int, x:int

        entry:
          _const_2 = $const 2
          _const_3 = $const 3
          x = $copy _const_2
          $jump lbl1

        lbl1:
          _tmp1 = $arith sub x _const_3
          $branch _tmp1 lbl2 lbl3

        lbl2:
          x = $copy _const_3
          $jump lbl1

        lbl3:
          $ret x
        }
    "#,
        2,
        3
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_2:int, _const_3:int, _const_5:int, _tmp1:int, x:int

        entry:
          _const_2 = $const 2
          _const_3 = $const 3
          _const_5 = $const 5
          x = $copy _const_2
          $jump lbl1

        lbl1:
          _tmp1 = $arith sub x _const_3
          $branch _tmp1 lbl2 lbl3

        lbl2:
          x = $copy _const_3
          $jump lbl1

        lbl3:
          x = $copy _const_5
          $ret x
        }
    "#,
        2,
        5
    );
}

#[test]
fn while2() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_10:int, _tmp1:int, sum:int, x:int, y:int

        entry:
          _const_1 = $const 1
          _const_10 = $const 10
          x = $copy _const_10
          $jump lbl1

        lbl1:
          _tmp1 = $cmp lt y x
          $branch _tmp1 lbl2 lbl3

        lbl2:
          _tmp1 = $arith add y _const_1
          y = $copy _tmp1
          _tmp1 = $arith add sum y
          sum = $copy _tmp1
          $jump lbl1

        lbl3:
          $ret sum
        }
    "#,
        2,
        55
    );
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_5:int, _tmp1:int, sum:int, x:int, y:int

        entry:
          _const_1 = $const 1
          _const_5 = $const 5
          x = $copy _const_5
          sum = $copy _const_1
          $jump lbl1

        lbl1:
          _tmp1 = $cmp lt y x
          $branch _tmp1 lbl2 lbl3

        lbl2:
          _tmp1 = $arith add y _const_1
          y = $copy _tmp1
          _tmp1 = $arith mul sum y
          sum = $copy _tmp1
          $jump lbl1

        lbl3:
          $ret sum
        }
    "#,
        2,
        120
    );
}

#[test]
fn while3() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_10:int, _const_2:int, _const_3:int, _const_5:int, _const_9:int, _tmp1:int, x:int, y:int

        entry:
          _const_1 = $const 1
          _const_10 = $const 10
          _const_2 = $const 2
          _const_3 = $const 3
          _const_5 = $const 5
          _const_9 = $const 9
          x = $copy _const_2
          $jump lbl1

        lbl1:
          _tmp1 = $arith sub x _const_9
          $branch _tmp1 lbl2 lbl3

        lbl2:
          x = $copy _const_3
          y = $copy _const_10
          $jump lbl4

        lbl3:
          _tmp1 = $arith add x _const_1
          x = $copy _tmp1
          _tmp1 = $arith mul x y
          $ret _tmp1

        lbl4:
          _tmp1 = $cmp lt x y
          $branch _tmp1 lbl5 lbl6

        lbl5:
          _tmp1 = $arith add x _const_1
          x = $copy _tmp1
          _tmp1 = $arith sub y _const_1
          y = $copy _tmp1
          $jump lbl4

        lbl6:
          _tmp1 = $arith add x _const_2
          x = $copy _tmp1
          _tmp1 = $arith add y _const_5
          y = $copy _tmp1
          $jump lbl1
        }
    "#,
        2,
        110
    );
}

#[test]
fn break1() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_2:int, _tmp1:int, x:int, y:int

        entry:
          _const_1 = $const 1
          _const_2 = $const 2
          $jump lbl1

        lbl1:
          $branch _const_1 lbl2 lbl3

        lbl2:
          _tmp1 = $cmp gt x _const_2
          $branch _tmp1 lbl4 lbl5

        lbl3:
          $ret x

        lbl4:
          $jump lbl3

        lbl5:
          $jump lbl6

        lbl6:
          _tmp1 = $arith add x _const_1
          x = $copy _tmp1
          $jump lbl1
        }
    "#,
        2,
        3
    );
}

#[test]
fn break2() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_10:int, _tmp1:int, x:int, y:int

        entry:
          _const_1 = $const 1
          _const_10 = $const 10
          $jump lbl1

        lbl1:
          _tmp1 = $cmp lt x _const_10
          $branch _tmp1 lbl2 lbl3

        lbl2:
          $jump lbl4

        lbl3:
          $ret y

        lbl4:
          _tmp1 = $cmp lte y x
          $branch _tmp1 lbl5 lbl6

        lbl5:
          y = $copy x
          $jump lbl6

        lbl6:
          _tmp1 = $arith add x _const_1
          x = $copy _tmp1
          $jump lbl1
        }
    "#,
        2,
        9
    );
}

#[test]
fn break3() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_1:int, _const_10:int, _tmp1:int, x:int, y:int

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_10 = $const 10
          $jump lbl1

        lbl1:
          _tmp1 = $cmp lt x _const_10
          $branch _tmp1 lbl2 lbl3

        lbl2:
          $jump lbl4

        lbl3:
          $ret y

        lbl4:
          _tmp1 = $cmp lte y x
          $branch _tmp1 lbl5 lbl6

        lbl5:
          y = $copy x
          $jump lbl6

        lbl6:
          _tmp1 = $arith add x _const_1
          x = $copy _tmp1
          $jump lbl1
        }
    "#,
        2,
        9
    );
}

#[test]
fn continue1() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_10:int, _const_2:int, _const_5:int, _const_7:int, _tmp1:int, _tmp2:int, x:int, y:int

        entry:
          _const_1 = $const 1
          _const_10 = $const 10
          _const_2 = $const 2
          _const_5 = $const 5
          _const_7 = $const 7
          y = $copy _const_5
          $jump lbl1

        lbl1:
          _tmp1 = $cmp lt x _const_7
          $branch _tmp1 lbl2 lbl3

        lbl2:
          _tmp1 = $arith add x _const_1
          x = $copy _tmp1
          _tmp1 = $arith mul _const_2 y
          _tmp2 = $cmp gt x _tmp1
          $branch _tmp2 lbl4 lbl5

        lbl3:
          _tmp2 = $arith mul x _const_10
          _tmp1 = $arith add _tmp2 y
          $ret _tmp1

        lbl4:
          $jump lbl1

        lbl5:
          $jump lbl6

        lbl6:
          _tmp2 = $arith sub y _const_1
          y = $copy _tmp2
          $jump lbl1
        }
    "#,
        2,
        71
    );
}

#[test]
fn continue2() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_1:int, _const_10:int, _tmp1:int, x:int, y:int

        entry:
          _const_1 = $const 1
          _const_10 = $const 10
          $jump lbl1

        lbl1:
          _tmp1 = $cmp lt x _const_10
          $branch _tmp1 lbl2 lbl3

        lbl2:
          $jump lbl4

        lbl3:
          $ret y

        lbl4:
          _tmp1 = $cmp lt y x
          $branch _tmp1 lbl5 lbl6

        lbl5:
          y = $copy x
          $jump lbl4

        lbl6:
          _tmp1 = $arith add x _const_1
          x = $copy _tmp1
          $jump lbl1
        }
    "#,
        2,
        9
    );
}

#[test]
fn and1() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_1:int, _const_2:int, _const_4:int, _tmp1:int, _tmp2:int, _tmp3:int, acc:int, x:int, y:int

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_2 = $const 2
          _const_4 = $const 4
          x = $copy _const_1
          $branch x lbl1 lbl2

        lbl1:
          _tmp1 = $copy y
          $jump lbl3

        lbl10:
          _tmp2 = $copy y
          $jump lbl12

        lbl11:
          _tmp2 = $copy _const_0
          $jump lbl12

        lbl12:
          _tmp3 = $arith add _tmp1 _tmp2
          acc = $copy _tmp3
          $ret acc

        lbl2:
          _tmp1 = $copy _const_0
          $jump lbl3

        lbl3:
          acc = $copy _tmp1
          y = $copy _const_2
          _tmp1 = $arith mul acc _const_4
          $branch x lbl4 lbl5

        lbl4:
          _tmp2 = $copy y
          $jump lbl6

        lbl5:
          _tmp2 = $copy _const_0
          $jump lbl6

        lbl6:
          _tmp3 = $arith add _tmp1 _tmp2
          acc = $copy _tmp3
          _tmp3 = $arith mul acc _const_4
          $branch y lbl7 lbl8

        lbl7:
          _tmp2 = $copy x
          $jump lbl9

        lbl8:
          _tmp2 = $copy _const_0
          $jump lbl9

        lbl9:
          _tmp1 = $arith add _tmp3 _tmp2
          acc = $copy _tmp1
          x = $copy _const_0
          _tmp1 = $arith mul acc _const_4
          $branch x lbl10 lbl11
        }
    "#,
        2,
        36
    );
}

#[test]
fn or1() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_1:int, _const_2:int, _const_3:int, _tmp1:int, _tmp2:int, _tmp3:int, acc:int, x:int, y:int

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_2 = $const 2
          _const_3 = $const 3
          _tmp1 = $copy x
          $branch _tmp1 lbl2 lbl1

        lbl1:
          _tmp1 = $copy y
          $jump lbl2

        lbl10:
          _tmp1 = $arith add _tmp3 _tmp2
          acc = $copy _tmp1
          y = $copy _const_0
          $ret acc

        lbl2:
          acc = $copy _tmp1
          x = $copy _const_1
          _tmp1 = $arith mul acc _const_3
          _tmp2 = $copy x
          $branch _tmp2 lbl4 lbl3

        lbl3:
          _tmp2 = $copy y
          $jump lbl4

        lbl4:
          _tmp3 = $arith add _tmp1 _tmp2
          acc = $copy _tmp3
          y = $copy _const_2
          _tmp3 = $arith mul acc _const_3
          _tmp2 = $copy x
          $branch _tmp2 lbl6 lbl5

        lbl5:
          _tmp2 = $copy y
          $jump lbl6

        lbl6:
          _tmp1 = $arith add _tmp3 _tmp2
          acc = $copy _tmp1
          _tmp1 = $arith mul acc _const_3
          _tmp2 = $copy y
          $branch _tmp2 lbl8 lbl7

        lbl7:
          _tmp2 = $copy x
          $jump lbl8

        lbl8:
          _tmp3 = $arith add _tmp1 _tmp2
          acc = $copy _tmp3
          x = $copy _const_0
          _tmp3 = $arith mul acc _const_3
          _tmp2 = $copy x
          $branch _tmp2 lbl10 lbl9

        lbl9:
          _tmp2 = $copy y
          $jump lbl10
        }
    "#,
        2,
        44
    );
}

#[test]
fn linked_list() {
    check_return_code!(
        r#"
        struct list {
          next: &list
          value: int
        }

        fn main() -> int {
        let _const_0:int, _const_1:int, _const_3:int, _const_4:int, _inner3:&&list, _inner4:&int, _tmp1:&list, _tmp2:int, _tmp5:int, _tmp6:int, i:int, m:&list, n:&list

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_3 = $const 3
          _const_4 = $const 4
          i = $copy _const_3
          _tmp1 = $alloc_single list
          n = $copy _tmp1
          m = $copy n
          $jump lbl1

        lbl1:
          _tmp2 = $cmp gt i _const_0
          $branch _tmp2 lbl2 lbl3

        lbl2:
          _tmp1 = $alloc_single list
          _inner3 = $gfp n list::next
          $store _inner3 _tmp1
          _inner4 = $gfp n list::value
          $store _inner4 i
          _inner3 = $gfp n list::next
          _tmp1 = $load _inner3
          n = $copy _tmp1
          _tmp2 = $arith sub i _const_1
          i = $copy _tmp2
          $jump lbl1

        lbl3:
          $jump lbl4

        lbl4:
          _tmp2 = $cmp ne m __NULL
          $branch _tmp2 lbl5 lbl6

        lbl5:
          _tmp2 = $arith mul _const_4 i
          _inner4 = $gfp m list::value
          _tmp5 = $load _inner4
          _tmp6 = $arith add _tmp2 _tmp5
          i = $copy _tmp6
          _inner3 = $gfp m list::next
          _tmp1 = $load _inner3
          m = $copy _tmp1
          $jump lbl4

        lbl6:
          $ret i
        }
    "#,
        24,
        -28 /* (3210 base 4) as i8 */
    );
}

#[test]
fn tortoise_and_hare() {
    check_return_code!(
        r#"
        struct list {
          next: &list
          value: int
        }

        fn main() -> int {
        let _const_0:int, _const_1:int, _const_10:int, _inner3:&&list, _inner4:&int, _tmp1:&list, _tmp2:int, _tmp5:int, _tmp6:&list, hare:&list, i:int, m:&list, n:&list, p:&list, tortoise:&list

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_10 = $const 10
          i = $copy _const_10
          _tmp1 = $alloc_single list
          n = $copy _tmp1
          m = $copy n
          $jump lbl1

        lbl1:
          _tmp2 = $cmp gt i _const_0
          $branch _tmp2 lbl2 lbl3

        lbl10:
          _tmp2 = $cmp ne tortoise hare
          _tmp5 = $copy _tmp2
          $jump lbl12

        lbl11:
          _tmp5 = $copy _const_0
          $jump lbl12

        lbl12:
          _tmp2 = $copy _tmp5
          $jump lbl9

        lbl13:
          _inner3 = $gfp hare list::next
          _tmp1 = $load _inner3
          _tmp6 = $copy _tmp1
          $jump lbl15

        lbl14:
          _tmp6 = $copy hare
          $jump lbl15

        lbl15:
          hare = $copy _tmp6
          $jump lbl4

        lbl2:
          _tmp1 = $alloc_single list
          _inner3 = $gfp n list::next
          $store _inner3 _tmp1
          _inner4 = $gfp n list::value
          $store _inner4 i
          p = $copy n
          _inner3 = $gfp n list::next
          _tmp1 = $load _inner3
          n = $copy _tmp1
          _tmp2 = $arith sub i _const_1
          i = $copy _tmp2
          $jump lbl1

        lbl3:
          tortoise = $copy m
          _inner3 = $gfp m list::next
          _tmp1 = $load _inner3
          hare = $copy _tmp1
          $jump lbl4

        lbl4:
          _tmp2 = $cmp ne tortoise __NULL
          $branch _tmp2 lbl7 lbl8

        lbl5:
          _inner3 = $gfp tortoise list::next
          _tmp1 = $load _inner3
          tortoise = $copy _tmp1
          _inner3 = $gfp hare list::next
          _tmp1 = $load _inner3
          hare = $copy _tmp1
          _tmp2 = $cmp ne hare __NULL
          $branch _tmp2 lbl13 lbl14

        lbl6:
          _tmp2 = $cmp eq tortoise hare
          $ret _tmp2

        lbl7:
          _tmp2 = $cmp ne hare __NULL
          $branch _tmp2 lbl10 lbl11

        lbl8:
          _tmp2 = $copy _const_0
          $jump lbl9

        lbl9:
          $branch _tmp2 lbl5 lbl6
        }
    "#,
        66,
        0
    );
}

#[test]
fn tortoise_and_hare2() {
    check_return_code!(
        r#"
        struct list {
          next: &list
          value: int
        }

        fn main() -> int {
        let _const_0:int, _const_1:int, _const_10:int, _inner3:&&list, _inner4:&int, _tmp1:&list, _tmp2:int, _tmp5:int, _tmp6:&list, hare:&list, i:int, m:&list, n:&list, p:&list, tortoise:&list

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_10 = $const 10
          i = $copy _const_10
          _tmp1 = $alloc_single list
          n = $copy _tmp1
          m = $copy n
          $jump lbl1

        lbl1:
          _tmp2 = $cmp gt i _const_0
          $branch _tmp2 lbl2 lbl3

        lbl10:
          _tmp2 = $cmp ne tortoise hare
          _tmp5 = $copy _tmp2
          $jump lbl12

        lbl11:
          _tmp5 = $copy _const_0
          $jump lbl12

        lbl12:
          _tmp2 = $copy _tmp5
          $jump lbl9

        lbl13:
          _inner3 = $gfp hare list::next
          _tmp1 = $load _inner3
          _tmp6 = $copy _tmp1
          $jump lbl15

        lbl14:
          _tmp6 = $copy hare
          $jump lbl15

        lbl15:
          hare = $copy _tmp6
          $jump lbl4

        lbl2:
          _tmp1 = $alloc_single list
          _inner3 = $gfp n list::next
          $store _inner3 _tmp1
          _inner4 = $gfp n list::value
          $store _inner4 i
          p = $copy n
          _inner3 = $gfp n list::next
          _tmp1 = $load _inner3
          n = $copy _tmp1
          _tmp2 = $arith sub i _const_1
          i = $copy _tmp2
          $jump lbl1

        lbl3:
          _inner3 = $gfp m list::next
          _tmp1 = $load _inner3
          _inner3 = $gfp _tmp1 list::next
          _tmp1 = $load _inner3
          _inner3 = $gfp _tmp1 list::next
          _tmp1 = $load _inner3
          _inner3 = $gfp _tmp1 list::next
          _tmp1 = $load _inner3
          _inner3 = $gfp _tmp1 list::next
          _tmp1 = $load _inner3
          _inner3 = $gfp p list::next
          $store _inner3 _tmp1
          tortoise = $copy m
          _inner3 = $gfp m list::next
          _tmp1 = $load _inner3
          hare = $copy _tmp1
          $jump lbl4

        lbl4:
          _tmp2 = $cmp ne tortoise __NULL
          $branch _tmp2 lbl7 lbl8

        lbl5:
          _inner3 = $gfp tortoise list::next
          _tmp1 = $load _inner3
          tortoise = $copy _tmp1
          _inner3 = $gfp hare list::next
          _tmp1 = $load _inner3
          hare = $copy _tmp1
          _tmp2 = $cmp ne hare __NULL
          $branch _tmp2 lbl13 lbl14

        lbl6:
          _tmp2 = $cmp eq tortoise hare
          $ret _tmp2

        lbl7:
          _tmp2 = $cmp ne hare __NULL
          $branch _tmp2 lbl10 lbl11

        lbl8:
          _tmp2 = $copy _const_0
          $jump lbl9

        lbl9:
          $branch _tmp2 lbl5 lbl6
        }
    "#,
        66,
        1
    );
}

#[test]
fn more_if() {
    check_return_code!(
        r#"
        fn main() -> int {
        let _const_0:int, _const_2:int, _const_3:int, _const_7:int, _tmp1:int, x:int

        entry:
          _const_0 = $const 0
          _const_2 = $const 2
          _const_3 = $const 3
          _const_7 = $const 7
          x = $copy _const_2
          $branch _const_0 lbl1 lbl2

        lbl1:
          x = $copy _const_3
          $jump lbl3

        lbl2:
          _tmp1 = $arith add x _const_7
          x = $copy _tmp1
          $jump lbl3

        lbl3:
          $ret x
        }
    "#,
        2,
        9
    );
}

#[test]
fn extern_call_stmt1() {
    check_output!(
        r#"
        extern print_num: (int) -> int

        fn main() -> int {
        let _const_0:int, _const_414:int, _const_42:int

        entry:
          _const_0 = $const 0
          _const_414 = $const 414
          _const_42 = $const 42
          $call print_num(_const_414)
          $call print_num(_const_42)
          $ret _const_0
        }
    "#,
        2,
        expect![[r#"
            stdout:
            414
            42

            stderr:

            exit code:Some(0)"#]]
    );
}

#[test]
fn direct_call1() {
    check_output!(
        r#"
        funptr f: &() -> int

        extern print_num: (int) -> int

        fn f() -> int {
        let _const_0:int, _const_10:int

        entry:
          _const_0 = $const 0
          _const_10 = $const 10
          $call print_num(_const_10)
          $ret _const_0
        }

        fn main() -> int {
        let _const_0:int

        entry:
          _const_0 = $const 0
          $call f()
          $call f()
          $ret _const_0
        }
    "#,
        2,
        expect![[r#"
            stdout:
            10
            10

            stderr:

            exit code:Some(0)"#]]
    );
}

#[test]
fn indirect_call1() {
    check_output!(
        r#"
        funptr f: &() -> int

        extern print_num: (int) -> int

        fn f() -> int {
        let _const_0:int, _const_10:int

        entry:
          _const_0 = $const 0
          _const_10 = $const 10
          $call print_num(_const_10)
          $ret _const_0
        }

        fn main() -> int {
        let _const_0:int, g:&() -> int

        entry:
          _const_0 = $const 0
          g = $copy f
          $call g()
          $call g()
          $ret _const_0
        }
    "#,
        2,
        expect![[r#"
            stdout:
            10
            10

            stderr:

            exit code:Some(0)"#]]
    );
}

#[test]
fn fib1() {
    check_output!(
        r#"
        funptr fib: &(int) -> int

        extern print_num: (int) -> int

        fn fib(n:int) -> int {
        let _const_1:int, _const_2:int, _tmp1:int, _tmp2:int, _tmp3:int, result:int

        entry:
          _const_1 = $const 1
          _const_2 = $const 2
          result = $copy _const_1
          $call print_num(n)
          _tmp1 = $cmp gt n _const_2
          $branch _tmp1 lbl1 lbl2

        lbl1:
          _tmp1 = $arith sub n _const_1
          _tmp2 = $call fib(_tmp1)
          _tmp1 = $arith sub n _const_2
          _tmp3 = $call fib(_tmp1)
          _tmp1 = $arith add _tmp2 _tmp3
          result = $copy _tmp1
          $jump lbl3

        lbl2:
          $jump lbl3

        lbl3:
          $ret result
        }

        fn main() -> int {
        let _const_6:int, _tmp1:int

        entry:
          _const_6 = $const 6
          _tmp1 = $call fib(_const_6)
          $ret _tmp1
        }
    "#,
        2,
        expect![[r#"
            stdout:
            6
            5
            4
            3
            2
            1
            2
            3
            2
            1
            4
            3
            2
            1
            2

            stderr:

            exit code:Some(8)"#]]
    );
}

#[test]
fn fib2() {
    check_output!(
        r#"
        funptr fib: &(int) -> int

        extern print_num: (int) -> int

        fn fib(n:int) -> int {
        let _const_1:int, _const_2:int, _tmp1:int, _tmp2:int, _tmp3:int

        entry:
          _const_1 = $const 1
          _const_2 = $const 2
          $call print_num(n)
          _tmp1 = $cmp lte n _const_2
          $branch _tmp1 lbl1 lbl2

        lbl1:
          $ret _const_1

        lbl2:
          $jump lbl3

        lbl3:
          _tmp1 = $arith sub n _const_1
          _tmp2 = $call fib(_tmp1)
          _tmp1 = $arith sub n _const_2
          _tmp3 = $call fib(_tmp1)
          _tmp1 = $arith add _tmp2 _tmp3
          $ret _tmp1
        }

        fn main() -> int {
        let _const_6:int, _tmp1:int

        entry:
          _const_6 = $const 6
          _tmp1 = $call fib(_const_6)
          $ret _tmp1
        }
    "#,
        2,
        expect![[r#"
            stdout:
            6
            5
            4
            3
            2
            1
            2
            3
            2
            1
            4
            3
            2
            1
            2

            stderr:

            exit code:Some(8)"#]]
    );
}

#[test]
fn direct_call2() {
    check_output!(
        r#"
        funptr bar: &(int, int) -> int
        funptr foo: &(int, int) -> int

        fn bar(x:int, y:int) -> int {
        let _tmp1:int

        entry:
          _tmp1 = $arith mul x y
          $ret _tmp1
        }

        fn foo(x:int, y:int) -> int {
        let _tmp1:int

        entry:
          _tmp1 = $arith sub x y
          $ret _tmp1
        }

        fn main() -> int {
        let _const_10:int, _const_4:int, _const_5:int, _const_7:int, _tmp1:int, _tmp2:int, _tmp3:int

        entry:
          _const_10 = $const 10
          _const_4 = $const 4
          _const_5 = $const 5
          _const_7 = $const 7
          _tmp1 = $call foo(_const_10, _const_7)
          _tmp2 = $call bar(_const_5, _const_4)
          _tmp3 = $arith add _tmp1 _tmp2
          $ret _tmp3
        }
    "#,
        2,
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(23)"#]]
    );
}

#[test]
fn direct_call3() {
    check_output!(
        r#"
        funptr foo: &(&s, &s) -> int

        struct s {
          f1: int
          f2: int
        }

        extern print_num: (int) -> int

        fn foo(x:&s, y:&s) -> int {
        let _const_0:int, _inner2:&int, _tmp1:&s, _tmp3:int, p:&s

        entry:
          _const_0 = $const 0
          _tmp1 = $alloc_single s
          p = $copy _tmp1
          _inner2 = $gfp x s::f1
          _tmp3 = $load _inner2
          _inner2 = $gfp p s::f1
          $store _inner2 _tmp3
          _inner2 = $gfp x s::f2
          _tmp3 = $load _inner2
          _inner2 = $gfp p s::f2
          $store _inner2 _tmp3
          _inner2 = $gfp p s::f1
          _tmp3 = $load _inner2
          $call print_num(_tmp3)
          _inner2 = $gfp p s::f2
          _tmp3 = $load _inner2
          $call print_num(_tmp3)
          _inner2 = $gfp y s::f1
          _tmp3 = $load _inner2
          _inner2 = $gfp p s::f1
          $store _inner2 _tmp3
          _inner2 = $gfp y s::f2
          _tmp3 = $load _inner2
          _inner2 = $gfp p s::f2
          $store _inner2 _tmp3
          _inner2 = $gfp p s::f1
          _tmp3 = $load _inner2
          $call print_num(_tmp3)
          _inner2 = $gfp p s::f2
          _tmp3 = $load _inner2
          $call print_num(_tmp3)
          $ret _const_0
        }

        fn main() -> int {
        let _const_0:int, _const_3:int, _const_4:int, _const_5:int, _const_7:int, _inner2:&int, _tmp1:&s, _tmp3:int, a:&s, b:&s, p:&s

        entry:
          _const_0 = $const 0
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          _const_7 = $const 7
          _tmp1 = $alloc_single s
          a = $copy _tmp1
          _tmp1 = $alloc_single s
          b = $copy _tmp1
          _tmp1 = $alloc_single s
          p = $copy _tmp1
          _tmp1 = $copy __NULL
          _inner2 = $gfp p s::f1
          $store _inner2 _const_3
          _inner2 = $gfp p s::f2
          $store _inner2 _const_4
          _inner2 = $gfp p s::f1
          _tmp3 = $load _inner2
          _inner2 = $gfp b s::f1
          $store _inner2 _tmp3
          _inner2 = $gfp p s::f2
          _tmp3 = $load _inner2
          _inner2 = $gfp b s::f2
          $store _inner2 _tmp3
          _inner2 = $gfp p s::f1
          $store _inner2 _const_5
          _inner2 = $gfp p s::f2
          $store _inner2 _const_7
          _inner2 = $gfp p s::f1
          _tmp3 = $load _inner2
          _inner2 = $gfp a s::f1
          $store _inner2 _tmp3
          _inner2 = $gfp p s::f2
          _tmp3 = $load _inner2
          _inner2 = $gfp a s::f2
          $store _inner2 _tmp3
          p = $copy __NULL
          $call foo(b, a)
          $ret _const_0
        }
    "#,
        18,
        expect![[r#"
            stdout:
            3
            4
            5
            7

            stderr:
            [GC Invocation     1] heap space used after GC = 6 words

            exit code:Some(0)"#]]
    );
}

#[test]
fn direct_call4() {
    check_output!(
        r#"
        funptr foo: &(int, int) -> &s

        struct s {
          f1: int
          f2: int
          f3: int
        }

        extern print_num: (int) -> int

        fn foo(x:int, y:int) -> &s {
        let _inner2:&int, _tmp1:&s, _tmp3:int, _tmp4:int, p:&s

        entry:
          $call print_num(x)
          $call print_num(y)
          _tmp1 = $alloc_single s
          p = $copy _tmp1
          _inner2 = $gfp p s::f1
          $store _inner2 x
          _tmp3 = $arith add x y
          _inner2 = $gfp p s::f2
          $store _inner2 _tmp3
          _tmp3 = $arith add x y
          _tmp4 = $arith add _tmp3 y
          _inner2 = $gfp p s::f3
          $store _inner2 _tmp4
          $ret p
        }

        fn main() -> int {
        let _const_0:int, _const_2:int, _const_3:int, _inner2:&int, _tmp1:&s, _tmp3:int, p:&s

        entry:
          _const_0 = $const 0
          _const_2 = $const 2
          _const_3 = $const 3
          _tmp1 = $alloc_single s
          p = $copy _tmp1
          _tmp1 = $call foo(_const_3, _const_2)
          p = $copy _tmp1
          _inner2 = $gfp p s::f1
          _tmp3 = $load _inner2
          $call print_num(_tmp3)
          _inner2 = $gfp p s::f2
          _tmp3 = $load _inner2
          $call print_num(_tmp3)
          _inner2 = $gfp p s::f3
          _tmp3 = $load _inner2
          $call print_num(_tmp3)
          $ret _const_0
        }
    "#,
        24,
        expect![[r#"
        stdout:
        3
        2
        3
        5
        7

        stderr:

        exit code:Some(0)"#]]
    );
}

#[test]
fn direct_call5() {
    check_output!(
        r#"
        funptr foo: &(int, int, int, int, int, int, int, int) -> int

        fn foo(a:int, b:int, c:int, d:int, e:int, f:int, g:int, h:int) -> int {
        let _const_10:int, _tmp1:int, _tmp2:int

        entry:
          _const_10 = $const 10
          _tmp1 = $arith mul a _const_10
          _tmp2 = $arith add _tmp1 b
          a = $copy _tmp2
          _tmp2 = $arith mul a _const_10
          _tmp1 = $arith add _tmp2 c
          a = $copy _tmp1
          _tmp1 = $arith mul a _const_10
          _tmp2 = $arith add _tmp1 d
          a = $copy _tmp2
          _tmp2 = $arith mul a _const_10
          _tmp1 = $arith add _tmp2 e
          a = $copy _tmp1
          _tmp1 = $arith mul a _const_10
          _tmp2 = $arith add _tmp1 f
          a = $copy _tmp2
          _tmp2 = $arith mul a _const_10
          _tmp1 = $arith add _tmp2 g
          a = $copy _tmp1
          _tmp1 = $arith mul a _const_10
          _tmp2 = $arith add _tmp1 h
          a = $copy _tmp2
          $ret a
        }

        fn main() -> int {
        let _const_1:int, _const_107:int, _const_2:int, _const_3:int, _const_4:int, _const_5:int, _const_6:int, _const_7:int, _const_8:int, _tmp1:int, _tmp2:int, x:int

        entry:
          _const_1 = $const 1
          _const_107 = $const 107
          _const_2 = $const 2
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          _const_6 = $const 6
          _const_7 = $const 7
          _const_8 = $const 8
          _tmp1 = $call foo(_const_1, _const_3, _const_5, _const_7, _const_2, _const_4, _const_6, _const_8)
          x = $copy _tmp1
          _tmp1 = $arith div x _const_107
          _tmp2 = $arith mul _tmp1 _const_107
          _tmp1 = $arith sub x _tmp2
          x = $copy _tmp1
          $ret x
        }
    "#,
        2,
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(53)"#]]
    );
}

#[test]
fn direct_call6() {
    check_output!(
        r#"
        funptr foo: &(int, int, int, int, int, int, int, int, int, int) -> int

        extern print_num: (int) -> int

        fn foo(a:int, b:int, c:int, d:int, e:int, f:int, g:int, h:int, i:int, j:int) -> int {
        let _const_10:int, _tmp1:int, _tmp2:int

        entry:
          _const_10 = $const 10
          $call print_num(a)
          _tmp1 = $arith mul a _const_10
          _tmp2 = $arith add _tmp1 b
          a = $copy _tmp2
          _tmp2 = $arith mul a _const_10
          _tmp1 = $arith add _tmp2 c
          a = $copy _tmp1
          _tmp1 = $arith mul a _const_10
          _tmp2 = $arith add _tmp1 d
          a = $copy _tmp2
          _tmp2 = $arith mul a _const_10
          _tmp1 = $arith add _tmp2 e
          a = $copy _tmp1
          _tmp1 = $arith mul a _const_10
          _tmp2 = $arith add _tmp1 f
          a = $copy _tmp2
          _tmp2 = $arith mul a _const_10
          _tmp1 = $arith add _tmp2 g
          a = $copy _tmp1
          _tmp1 = $arith mul a _const_10
          _tmp2 = $arith add _tmp1 h
          a = $copy _tmp2
          _tmp2 = $arith add a i
          a = $copy _tmp2
          _tmp2 = $arith mul _const_10 j
          _tmp1 = $arith add a _tmp2
          a = $copy _tmp1
          $call print_num(b)
          $call print_num(c)
          $call print_num(d)
          $call print_num(e)
          $call print_num(f)
          $call print_num(g)
          $call print_num(h)
          $call print_num(i)
          $call print_num(j)
          $ret a
        }

        fn main() -> int {
        let _const_1:int, _const_107:int, _const_2:int, _const_3:int, _const_4:int, _const_5:int, _const_6:int, _const_7:int, _const_8:int, _const_n2:int, _tmp1:int, _tmp2:int, x:int

        entry:
          _const_1 = $const 1
          _const_107 = $const 107
          _const_2 = $const 2
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          _const_6 = $const 6
          _const_7 = $const 7
          _const_8 = $const 8
          _const_n2 = $const -2
          _tmp1 = $call foo(_const_1, _const_3, _const_5, _const_7, _const_2, _const_4, _const_6, _const_8, _const_7, _const_n2)
          x = $copy _tmp1
          _tmp1 = $arith div x _const_107
          _tmp2 = $arith mul _tmp1 _const_107
          _tmp1 = $arith sub x _tmp2
          x = $copy _tmp1
          $ret x
        }
    "#,
        2,
        expect![[r#"
        stdout:
        1
        3
        5
        7
        2
        4
        6
        8
        7
        -2

        stderr:

        exit code:Some(40)"#]]
    );
}

#[test]
fn direct_call7() {
    check_output!(
        r#"
        funptr foo: &(int, int, int, int, int, int, int, int, int, int, &bar) -> int

        struct bar {
          x: int
          y: int
        }

        extern print_num: (int) -> int

        fn foo(a:int, b:int, c:int, d:int, e:int, f:int, g:int, h:int, i:int, j:int, p:&bar) -> int {
        let _const_10:int, _inner1:&int, _tmp2:int, _tmp3:int, _tmp4:int

        entry:
          _const_10 = $const 10
          $call print_num(i)
          $call print_num(j)
          _inner1 = $gfp p bar::x
          _tmp2 = $load _inner1
          $call print_num(_tmp2)
          _inner1 = $gfp p bar::y
          _tmp2 = $load _inner1
          $call print_num(_tmp2)
          _tmp2 = $arith mul a _const_10
          _tmp3 = $arith add _tmp2 b
          a = $copy _tmp3
          _tmp3 = $arith mul a _const_10
          _tmp2 = $arith add _tmp3 c
          a = $copy _tmp2
          _tmp2 = $arith mul a _const_10
          _tmp3 = $arith add _tmp2 d
          a = $copy _tmp3
          _tmp3 = $arith mul a _const_10
          _tmp2 = $arith add _tmp3 e
          a = $copy _tmp2
          _tmp2 = $arith mul a _const_10
          _tmp3 = $arith add _tmp2 f
          a = $copy _tmp3
          _tmp3 = $arith mul a _const_10
          _tmp2 = $arith add _tmp3 g
          a = $copy _tmp2
          _tmp2 = $arith mul a _const_10
          _tmp3 = $arith add _tmp2 h
          a = $copy _tmp3
          _tmp3 = $arith add a i
          a = $copy _tmp3
          _tmp3 = $arith mul _const_10 j
          _tmp2 = $arith add a _tmp3
          a = $copy _tmp2
          _inner1 = $gfp p bar::x
          _tmp2 = $load _inner1
          _tmp3 = $arith add a _tmp2
          _inner1 = $gfp p bar::y
          _tmp2 = $load _inner1
          _tmp4 = $arith sub _tmp3 _tmp2
          a = $copy _tmp4
          $ret a
        }

        fn main() -> int {
        let _const_1:int, _const_100:int, _const_107:int, _const_2:int, _const_3:int, _const_4:int, _const_5:int, _const_6:int, _const_65:int, _const_7:int, _const_8:int, _const_n2:int, _inner2:&int, _tmp1:&bar, _tmp3:int, _tmp4:int, q:&bar, x:int

        entry:
          _const_1 = $const 1
          _const_100 = $const 100
          _const_107 = $const 107
          _const_2 = $const 2
          _const_3 = $const 3
          _const_4 = $const 4
          _const_5 = $const 5
          _const_6 = $const 6
          _const_65 = $const 65
          _const_7 = $const 7
          _const_8 = $const 8
          _const_n2 = $const -2
          _tmp1 = $alloc_single bar
          q = $copy _tmp1
          _inner2 = $gfp q bar::x
          $store _inner2 _const_100
          _inner2 = $gfp q bar::y
          $store _inner2 _const_65
          _tmp3 = $call foo(_const_1, _const_3, _const_5, _const_7, _const_2, _const_4, _const_6, _const_8, _const_7, _const_n2, q)
          x = $copy _tmp3
          _tmp3 = $arith div x _const_107
          _tmp4 = $arith mul _tmp3 _const_107
          _tmp3 = $arith sub x _tmp4
          x = $copy _tmp3
          $ret x
        }
    "#,
        6,
        expect![[r#"
        stdout:
        7
        -2
        100
        65

        stderr:

        exit code:Some(75)"#]]
    );
}

#[test]
fn direct_call8() {
    check_output!(
        r#"
        funptr foo: &() -> int

        extern print_num: (int) -> int

        fn foo() -> int {
        let _const_10:int, _const_4:int

        entry:
          _const_10 = $const 10
          _const_4 = $const 4
          $call print_num(_const_10)
          $ret _const_4
        }

        fn main() -> int {
        let _const_1:int, _tmp1:int, x:int

        entry:
          _const_1 = $const 1
          $call foo()
          _tmp1 = $call foo()
          x = $copy _tmp1
          _tmp1 = $arith add x _const_1
          $ret _tmp1
        }
    "#,
        2,
        expect![[r#"
        stdout:
        10
        10

        stderr:

        exit code:Some(5)"#]]
    );
}

#[test]
fn indirect_call2() {
    check_output!(
        r#"
        funptr f: &() -> int
        funptr h: &() -> int

        extern print_num: (int) -> int

        fn f() -> int {
        let _const_0:int, _const_10:int

        entry:
          _const_0 = $const 0
          _const_10 = $const 10
          $call print_num(_const_10)
          $ret _const_0
        }

        fn h() -> int {
        let _const_0:int, _const_10:int

        entry:
          _const_0 = $const 0
          _const_10 = $const 10
          $call print_num(_const_10)
          $ret _const_0
        }

        fn main() -> int {
        let _const_0:int, g:&() -> int

        entry:
          _const_0 = $const 0
          g = $copy f
          $call g()
          g = $copy h
          $call g()
          $ret _const_0
        }
    "#,
        2,
        expect![[r#"
        stdout:
        10
        10

        stderr:

        exit code:Some(0)"#]]
    );
}

#[test]
fn indirect_call3() {
    check_output!(
        r#"
        funptr bar: &(int, int) -> int
        funptr foo: &(int, int) -> int

        fn bar(x:int, y:int) -> int {
        let _tmp1:int

        entry:
          _tmp1 = $arith mul x y
          $ret _tmp1
        }

        fn foo(x:int, y:int) -> int {
        let _tmp1:int

        entry:
          _tmp1 = $arith sub x y
          $ret _tmp1
        }

        fn main() -> int {
        let _const_10:int, _const_4:int, _const_5:int, _const_7:int, _tmp1:int, _tmp2:int, f:&(int, int) -> int, x:int

        entry:
          _const_10 = $const 10
          _const_4 = $const 4
          _const_5 = $const 5
          _const_7 = $const 7
          f = $copy foo
          _tmp1 = $call f(_const_10, _const_7)
          _tmp2 = $arith add x _tmp1
          x = $copy _tmp2
          f = $copy bar
          _tmp2 = $call f(_const_5, _const_4)
          _tmp1 = $arith add x _tmp2
          x = $copy _tmp1
          $ret x
        }
    "#,
        2,
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(23)"#]]
    );
}

#[test]
fn call_ptr_args() {
    check_output!(
        r#"
        funptr fun: &(int, &int, &foo, [int]) -> [int]

        struct foo {
          f1: int
          f2: int
        }

        fn fun(a:int, b:&int, c:&foo, d:[int]) -> [int] {
        let _const_0:int, _inner3:&int, _tmp1:int, _tmp2:int

        entry:
          _const_0 = $const 0
          _tmp1 = $load b
          _tmp2 = $arith add a _tmp1
          a = $copy _tmp2
          _inner3 = $gfp c foo::f1
          _tmp2 = $load _inner3
          _tmp1 = $arith mul a _tmp2
          a = $copy _tmp1
          _inner3 = $gfp c foo::f2
          _tmp1 = $load _inner3
          _tmp2 = $arith div a _tmp1
          a = $copy _tmp2
          _inner3 = $gep d _const_0 [true]
          $store _inner3 a
          $ret d
        }

        fn main() -> int {
        let _const_0:int, _const_1:int, _const_4:int, _const_5:int, _const_6:int, _inner4:&int, _tmp1:&int, _tmp2:[int], _tmp3:&foo, _tmp5:int, f:&foo, p:&int, q:[int], x:int

        entry:
          _const_0 = $const 0
          _const_1 = $const 1
          _const_4 = $const 4
          _const_5 = $const 5
          _const_6 = $const 6
          x = $copy _const_1
          _tmp1 = $alloc_single int
          p = $copy _tmp1
          _tmp2 = $alloc_array x int
          q = $copy _tmp2
          _tmp3 = $alloc_single foo
          f = $copy _tmp3
          $store p _const_4
          _inner4 = $gfp f foo::f1
          $store _inner4 _const_5
          _inner4 = $gfp f foo::f2
          $store _inner4 _const_6
          _inner4 = $gep q _const_0 [true]
          $store _inner4 _const_5
          _tmp2 = $call fun(x, p, f, q)
          _inner4 = $gep _tmp2 _const_0 [true]
          _tmp5 = $load _inner4
          $ret _tmp5
        }
    "#,
        14,
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(4)"#]]
    );
}

#[test]
fn multi_call() {
    check_output!(
        r#"
        funptr square: &(int) -> int

        fn main() -> int {
        let _const_3:int, _const_4:int, _tmp1:int, _tmp2:int, _tmp3:int

        entry:
          _const_3 = $const 3
          _const_4 = $const 4
          _tmp1 = $call square(_const_3)
          _tmp2 = $call square(_const_4)
          _tmp3 = $arith add _tmp1 _tmp2
          $ret _tmp3
        }

        fn square(x:int) -> int {
        let _tmp1:int

        entry:
          _tmp1 = $arith mul x x
          $ret _tmp1
        }
    "#,
        2,
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(25)"#]]
    );
}

#[test]
fn nested_call1() {
    check_output!(
        r#"
        funptr hypo: &(int, int) -> int
        funptr square: &(int) -> int

        fn hypo(x:int, y:int) -> int {
        let _tmp1:int, _tmp2:int, _tmp3:int

        entry:
          _tmp1 = $call square(x)
          _tmp2 = $call square(y)
          _tmp3 = $arith add _tmp1 _tmp2
          $ret _tmp3
        }

        fn main() -> int {
        let _const_3:int, _const_4:int, _tmp1:int

        entry:
          _const_3 = $const 3
          _const_4 = $const 4
          _tmp1 = $call hypo(_const_3, _const_4)
          $ret _tmp1
        }

        fn square(x:int) -> int {
        let _tmp1:int

        entry:
          _tmp1 = $arith mul x x
          $ret _tmp1
        }
    "#,
        2,
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(25)"#]]
    );
}

#[test]
fn nested_call2() {
    check_output!(
        r#"
        funptr bar: &(int) -> &s
        funptr baz: &(&s, &s) -> &s
        funptr foo: &(int) -> &s

        struct s {
          f1: int
          f2: int
          f3: int
        }

        extern print_num: (int) -> int

        fn bar(n:int) -> &s {
        let _const_100:int, _const_2:int, _inner3:&int, _tmp1:int, _tmp2:&s, p:&s

        entry:
          _const_100 = $const 100
          _const_2 = $const 2
          _tmp1 = $arith mul n _const_2
          _tmp2 = $call foo(_tmp1)
          p = $copy _tmp2
          _inner3 = $gfp p s::f1
          $store _inner3 _const_100
          $ret p
        }

        fn baz(p:&s, q:&s) -> &s {
        let _inner1:&int, _tmp2:int, _tmp3:int, _tmp4:int

        entry:
          _inner1 = $gfp p s::f1
          _tmp2 = $load _inner1
          _inner1 = $gfp q s::f1
          _tmp3 = $load _inner1
          _tmp4 = $arith sub _tmp2 _tmp3
          $call print_num(_tmp4)
          _inner1 = $gfp p s::f2
          _tmp4 = $load _inner1
          _inner1 = $gfp q s::f2
          _tmp3 = $load _inner1
          _tmp2 = $arith sub _tmp4 _tmp3
          $call print_num(_tmp2)
          _inner1 = $gfp p s::f3
          _tmp2 = $load _inner1
          _inner1 = $gfp q s::f3
          _tmp3 = $load _inner1
          _tmp4 = $arith sub _tmp2 _tmp3
          $call print_num(_tmp4)
          $ret p
        }

        fn foo(n:int) -> &s {
        let _const_1:int, _const_2:int, _inner2:&int, _tmp1:&s, _tmp3:int, p:&s

        entry:
          _const_1 = $const 1
          _const_2 = $const 2
          _tmp1 = $alloc_single s
          p = $copy _tmp1
          _inner2 = $gfp p s::f1
          $store _inner2 n
          _tmp3 = $arith add n _const_1
          _inner2 = $gfp p s::f2
          $store _inner2 _tmp3
          _tmp3 = $arith add n _const_2
          _inner2 = $gfp p s::f3
          $store _inner2 _tmp3
          $ret p
        }

        fn main() -> int {
        let _const_10:int, _const_3:int, _inner4:&int, _tmp1:&s, _tmp2:&s, _tmp3:&s, _tmp5:int

        entry:
          _const_10 = $const 10
          _const_3 = $const 3
          _tmp1 = $call bar(_const_3)
          _tmp2 = $call foo(_const_10)
          _tmp3 = $call baz(_tmp2, _tmp1)
          _inner4 = $gfp _tmp3 s::f1
          _tmp5 = $load _inner4
          $ret _tmp5
        }
    "#,
        16,
        expect![[r#"
        stdout:
        -90
        4
        4

        stderr:

        exit code:Some(10)"#]]
    );
}
