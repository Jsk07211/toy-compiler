//! cflat compiler integration tests using the riscv backend with the spill-all register allocator
//! and no GC.

use std::io::Write;

use derive_more::derive::Display;
use expect_test::{expect, Expect};

use cflat::{
    back::riscv::*,
    front::{ast::Program, lower::lower},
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

const RUNTIME_LIB: &str = "runtime/cflat_lib_riscv.c";
const GCC_COMMAND: &str = "riscv64-unknown-linux-gnu-gcc";
const QEMU_COMMAND: &str = "qemu-riscv64";

// compile and execute the given code (assumed to be a valid cflat program)
// using the RISCV backend.  This is a shim that will compare different
// register allocators in the future.
fn run_backend(code: &str) -> Result<ExecOutput, String> {
    compile_execute_spill_all(code)
}

// compile and execute the given code (which is assumed to be a valid cflat
// program) using the spill-all register allocator. returns Err(String) if
// something went wrong, otherwise returns the output of the execution.
fn compile_execute_spill_all(code: &str) -> Result<ExecOutput, String> {
    let asm = gen_asm(&spill_all::reg_alloc(
        gen_code(&lower(
            code.parse::<Program<Unvalidated>>()
                .unwrap()
                .validate()
                .unwrap(),
        ))
        .unwrap(),
    ));
    compile_and_execute(&asm)
}

// compile and execute the given RISC-V assembly code (which is assumed to be a valid program).
// returns Err(String) if something went wrong, otherwise returns the output of
// the execution.
fn compile_and_execute(asm: &str) -> Result<ExecOutput, String> {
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
    proc.stdin(Stdio::null());
    let prog_output = proc.output().map_err(|e| e.to_string())?;

    Ok(ExecOutput {
        exit_code: prog_output.status.code().map(|i| i as i8),
        stdout: String::from_utf8(prog_output.stdout).map_err(|e| e.to_string())?,
        stderr: String::from_utf8(prog_output.stderr).map_err(|e| e.to_string())?,
    })
}

macro_rules! check_return_code {
    ($input:expr, $expected:expr) => {
        let input = $input;
        assert_eq!(
            run_backend(input).unwrap().exit_code,
            Some($expected),
            "The compiled program did not produce the expected return code on input {input}",
        );
    };
}

macro_rules! check_output {
    ($input:expr, $expected:expr) => {
        check(&run_backend($input).unwrap().to_string(), $expected);
    };
}

// for making "expect" tests.
fn check(actual: &str, expect: Expect) {
    expect.assert_eq(actual);
}

// SECTION: tests

#[test]
fn minimal_program() {
    check_return_code!("fn main() -> int { return 0; }", 0);
    check_return_code!("fn main() -> int { return 7; }", 7);
}

#[test]
fn assign_basic() {
    check_return_code!("fn main() -> int { let x: int; x = 2; return x; }", 2);
    check_return_code!(
        "fn main() -> int { let x: int, y: int; x = 4; y = x; return y; }",
        4
    );
}

#[test]
fn assign_compare_nil() {
    check_return_code!(
        "fn main() -> int { let x: &int; x = nil; return x == nil; }",
        1
    );
}

#[test]
fn arith0() {
    check_return_code!(
        r"fn main() -> int {
  return (-5);
}",
        -5
    );
    check_return_code!(
        r"fn main() -> int {
  return -(-5);
}",
        5
    );
}

#[test]
fn arith1() {
    check_return_code!(
        r"fn main() -> int {
  return 2 + 2;
}",
        4
    );
}

#[test]
fn arith2() {
    check_return_code!(
        r"fn main() -> int {
  return 5 * (3 + 4) - 2 / 6;
}",
        35
    );
}

#[test]
fn arith3() {
    check_return_code!(
        r"fn main() -> int {
  return 5 * (3 + 4) / (2 / 6);
}",
        0
    );
    check_return_code!(
        r"fn main() -> int {
  return 4 + (3 + 4) / (2 / 6);
}",
        4
    );
}

#[test]
fn assign_and_arith() {
    check_return_code!(
        r"fn main() -> int {
  let x: int, y: int;
  x = 2;
  y = 3;
  return (20 - 2 * x) + y * 4 / (-5);
}",
        14
    );
}

#[test]
fn compare1() {
    check_return_code!(
        r"
fn main() -> int {
    return (1 > 0) + (1 < 0) + (1 == 0) + (1 != 0) + (1 >= 0) + (1 <= 0);
}
",
        3
    );
}

#[test]
fn compare2() {
    check_return_code!(
        r"
fn foo() -> int { return 0; }

fn main() -> int {
    let p: &() -> int, q: &() -> int, x: int, r: &int;
    p = foo;
    r = new int;
    return (x > -2) + 10 * (
        (p == q) + 10 * (
            (q != p) + 10 * (r == nil)
    ));
}
",
        101
    );
}

#[test]
fn not1() {
    check_return_code!(
        r"
fn main() -> int {
    return not 0;
}
",
        1
    );
    check_return_code!(
        r"
fn main() -> int {
    return not 1;
}
",
        0
    );
    check_return_code!(
        r"
fn main() -> int {
    return not 90;
}
",
        0
    );
}

#[test]
fn not2() {
    check_return_code!(
        r"
fn main() -> int {
    return (1 > 0) + not (1 < 0) + not (1 == 0) + (1 != 0) + (1 >= 0) + not (1 <= 0) + not 99;
}
",
        6
    );
}

#[test]
fn not3() {
    check_return_code!(
        r"
fn main() -> int {
    return not not 7;
}
",
        1
    );
    check_return_code!(
        r"
fn main() -> int {
    return not - 1;
}
",
        0
    );
}

#[test]
fn new_deref() {
    check_return_code!(
        r"
fn main() -> int {
    let x: &int;
    x = new int;
    return x.*;
}
",
        0
    );
    check_return_code!(
        r"
fn main() -> int {
    let x: &int;
    x = new int;
    x.* = 1;
    return x.*;
}
",
        1
    );
}

#[test]
fn new_array() {
    check_return_code!(
        r"
fn main() -> int {
    let x: [int];
    x = [int; 5];
    return x[3];
}
",
        0
    );
    assert_eq!(
        run_backend(
            r"
fn main() -> int {
    let x: [int];
    x = [int; 5];
    return x[9];
}
"
        ),
        Ok(ExecOutput {
            exit_code: Some(1),
            stdout: String::from(""),
            stderr: String::from("out-of-bounds array access\n")
        })
    );
    check_return_code!(
        r"
fn main() -> int {
    let x: [int];
    x = [int; 5];
    x[3] = 1;
    x[4] = 2;
    return x[3] + x[4];
}
",
        3
    );
}

#[test]
fn new_field() {
    check_return_code!(
        r"
struct foo {
  f1: int,
  f2: &foo
}

fn main() -> int {
    let x: &foo;
    x = new foo;
    return x.f2 == nil;
}
",
        1
    );
    check_return_code!(
        r"
struct foo {
  f1: int,
  f2: &foo
}

fn main() -> int {
    let x: &foo;
    x = new foo;
    x.f1 = 7;
    return x.f1;
}
",
        7
    );
}

#[test]
fn if1() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  if 1 { x = 3; }
  return x;
}
",
        3
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  x = 2;
  if 0 { x = 3; }
  return x;
}
",
        2
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  x = 4;
  if 1 { }
  return x;
}
",
        4
    );
}

#[test]
fn if2() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  if 1 { x = 3; } else { x = 4; }
  return x;
}
",
        3
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  x = 2;
  if 0 { x = 3; } else { x = 4; }
  return x;
}
",
        4
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  x = 2;
  if 0 { x = 3; } else { x = 4; }
  x = 5;
  return x;
}
",
        5
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  x = 2;
  if 1 { x = 3; } else { x = 4; }
  x = 5;
  return x;
}
",
        5
    );
}

#[test]
fn if3() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  if 3 { x = 3; }
  return x;
}
",
        3
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  if -1 { x = 3; } else { x = 4; }
  return x;
}
",
        3
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  x = 2;
  if 19 { x = 3; } else { x = 4; }
  x = 5;
  return x;
}
",
        5
    );
}

#[test]
fn if4() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int;
  if x == 0 {
    if y == 0 {
      y = x + 5;
    } else {
      y = 4;
    }
    x = x + 1;
  } else {
    if y == 0 {
      x = 9;
    } else {
      y = 3;
    }
    y = y - 1;
    x = x - y;
  }
  return x * 10 + y;
}
",
        15
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int;
  if x > 0 {
    if y == 0 {
      y = x + 5;
    } else {
      y = 4;
    }
    x = x + 1;
  } else {
    if y <= 0 {
      x = 9;
    } else {
      y = 3;
    }
    y = y - 1;
    x = x - y;
  }
  return x * 10 + y;
}
",
        99
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int;
  if x >= 0 {
    if y < 0 {
      y = x + 5;
    } else {
      y = 4;
    }
    x = x + 1;
  } else {
    if y == 0 {
      x = 9;
    } else {
      y = 3;
    }
    y = y - 1;
    x = x - y;
  }
  return x * 10 + y;
}
",
        14
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int;
  if x > 0 {
    if y < 0 {
      y = x + 5;
    } else {
      y = 4;
    }
    x = x + 1;
  } else {
    if y < 0 {
      x = 9;
    } else {
      y = 3;
    }
    y = y - 1;
    x = x - y;
  }
  return x * 10 + y;
}
",
        -18
    );
}

#[test]
fn while1() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  x = 2;
  while 0 { }
  return x;
}
",
        2
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  x = 2;
  while 0 { x = 3; }
  return x;
}
",
        2
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  x = 2;
  while x - 3 { x = 3; }
  return x;
}
",
        3
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  x = 2;
  while x - 3 { x = 3; }
  x = 5;
  return x;
}
",
        5
    );
}

#[test]
fn while2() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int, sum: int;
  x = 10;
  while y < x {
    y = y + 1;
    sum = sum + y;
  }
  return sum;
}
",
        55
    );
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int, sum: int;
  x = 5;
  sum = 1;
  while y < x {
    y = y + 1;
    sum = sum * y;
  }
  return sum;
}
",
        120
    );
}

#[test]
fn while3() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int;
  x = 2;
  while x - 9 {
    x = 3;
    y = 10;
    while x < y {
      x = x + 1;
      y = y - 1;
    }
    x = x + 2;
    y = y + 5;
  }
  x = x + 1;
  return x * y;
}
",
        110
    );
}

#[test]
fn break1() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int;

  while 1 {
    if x > 2 {
      break;
    }
    x = x + 1;
  }
  
  return x;
}
",
        3
    );
}

#[test]
fn break2() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int;

  while x < 10 {
    while y <= x {
      y = x;
      break;
    }
    x = x + 1;
  }
  
  return y;
}
",
        9
    );
}

#[test]
fn break3() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int;

  while x < 10 {
    while y <= x {
      y = x;
      break;
      y = 0;
    }
    x = x + 1;
  }
  
  return y;
}
",
        9
    );
}

#[test]
fn continue1() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int;

  y = 5;
  while x < 7 {
    x = x + 1;
    if x > 2 * y {
      continue;
    }
    y = y - 1;
  }
  
  return x * 10 + y;
}
",
        71
    );
}

#[test]
fn continue2() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int, y: int;

  while x < 10 {
    while y < x {
      y = x;
      continue;
      y = y + 1;
    }
    x = x + 1;
  }
  
  return y;
}
",
        9
    );
}

#[test]
fn and1() {
    check_return_code!(
        r"
fn main() -> int {
    let x: int, y: int, acc: int;
    x = 1;
    acc = x and y;
    y = 2;
    acc = acc * 4 + (x and y);
    acc = acc * 4 + (y and x);
    x = 0;
    acc = acc * 4 + (x and y);
    return acc;
}
",
        36
    );
}

#[test]
fn or1() {
    check_return_code!(
        r"
fn main() -> int {
    let x: int, y: int, acc: int;
    acc = x or y;
    x = 1;
    acc = acc * 3 + (x or y);
    y = 2;
    acc = acc * 3 + (x or y);
    acc = acc * 3 + (y or x);
    x = 0;
    acc = acc * 3 + (x or y);
    y = 0;
    return acc;
}
",
        44
    );
}

#[test]
fn linked_list() {
    check_return_code!(
        r"
struct list {
  value: int,
  next: &list
}

fn main() -> int {
  let n: &list, m: &list;
  let i: int;

  i = 3;
  n = new list;
  m = n;

  while i > 0 {
    n.next = new list;
    n.value = i;
    n = n.next;
    i = i - 1;
  }

  while m != nil {
    i = 4 * i + m.value;
    m = m.next;
  }

  return i;
}
",
        -28 /* (3210 base 4) as i8 */
    );
}

#[test]
fn tortoise_and_hare() {
    check_return_code!(
        r"
struct list {
  value: int,
  next: &list
}

fn main() -> int {
  let n: &list, m: &list, p: &list;
  let i: int;
  let tortoise: &list, hare: &list;
  i = 10;

  n = new list;
  m = n;
  while i > 0 {
    n.next = new list;
    n.value = i;
    p = n;
    n = n.next;
    i = i - 1;
  }

  tortoise = m;
  hare = m.next;
  
  while tortoise != nil and hare != nil and tortoise != hare {
    tortoise = tortoise.next;
    hare = hare.next;
    hare = hare != nil ? hare.next : hare;
  }

  return tortoise == hare;
}
",
        0
    );
}

#[test]
fn tortoise_and_hare2() {
    check_return_code!(
        r"
struct list {
  value: int,
  next: &list
}

fn main() -> int {
  let n: &list, m: &list, p: &list;
  let i: int;
  let tortoise: &list, hare: &list;
  i = 10;

  n = new list;
  m = n;
  while i > 0 {
    n.next = new list;
    n.value = i;
    p = n;
    n = n.next;
    i = i - 1;
  }

  p.next = m.next.next.next.next.next;
  tortoise = m;
  hare = m.next;
  
  while tortoise != nil and hare != nil and tortoise != hare {
    tortoise = tortoise.next;
    hare = hare.next;
    hare = hare != nil ? hare.next : hare;
  }

  return tortoise == hare;
}
",
        1
    );
}

#[test]
fn more_if() {
    check_return_code!(
        r"
fn main() -> int {
  let x: int;
  x = 2;
  if 0 { x = 3; } else { x = x + 7; }
  return x;
}
",
        9
    );
}

#[test]
fn extern_call_stmt1() {
    assert_eq!(
        run_backend(
            r"
extern print_num: (int) -> int;

fn main() -> int {
  print_num(414);
  print_num(42);
  return 0;
}
"
        ),
        Ok(ExecOutput {
            exit_code: Some(0),
            stdout: String::from("414\n42\n"),
            stderr: String::from("")
        })
    );
}

#[test]
fn direct_call1() {
    assert_eq!(
        run_backend(
            "
extern print_num: (int) -> int;

fn f() -> int {
  print_num(10);
  return 0;
}

fn main() -> int {
  f();
  f();
  return 0;
}
"
        ),
        Ok(ExecOutput {
            exit_code: Some(0),
            stdout: String::from("10\n10\n"),
            stderr: String::from("")
        })
    );
}

#[test]
fn indirect_call1() {
    assert_eq!(
        run_backend(
            r"
extern print_num: (int) -> int;

fn f() -> int {
  print_num(10);
  return 0;
}

fn main() -> int {
  let g: &() -> int;
  g = f;
  g();
  g();
  return 0;
}
"
        ),
        Ok(ExecOutput {
            exit_code: Some(0),
            stdout: String::from("10\n10\n"),
            stderr: String::from("")
        })
    );
}

#[test]
fn fib1() {
    assert_eq!(
        run_backend(
            r"
extern print_num: (int) -> int;

fn fib(n: int) -> int {
  let result: int;
  result = 1;
  print_num(n);
  if n > 2 {
    result = fib(n - 1) + fib(n - 2);
  }
  return result;
}

fn main() -> int {
  return fib(6);
}
"
        ),
        Ok(ExecOutput {
            exit_code: Some(8),
            stdout: String::from(
                r"6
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
"
            ),
            stderr: String::from("")
        })
    );
}

#[test]
fn fib2() {
    assert_eq!(
        run_backend(
            r"
extern print_num: (int) -> int;

fn fib(n: int) -> int {
  print_num(n);
  if n <= 2 {
    return 1;
  }
  return fib(n - 1) + fib(n - 2);
}

fn main() -> int {
  return fib(6);
}
"
        ),
        Ok(ExecOutput {
            exit_code: Some(8),
            stdout: String::from(
                r"6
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
"
            ),
            stderr: String::from("")
        })
    );
}

#[test]
fn direct_call2() {
    check_output!(
        r"
fn foo(x:int, y: int) -> int { return x - y; }
fn bar(x:int, y: int) -> int { return x * y; }

fn main() -> int {
  return foo(10, 7) + bar(5, 4);
}
",
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(23)"#]]
    );
}

#[test]
fn direct_call3() {
    check_output!(
        r"
extern print_num: (int) -> int;

struct s {
  f1: int,
  f2: int
}

fn foo(x:&s, y:&s) -> int {
  let p: &s;
  p = new s;
  p.f1 = x.f1;
  p.f2 = x.f2;
  print_num(p.f1);
  print_num(p.f2);
  p.f1 = y.f1;
  p.f2 = y.f2;
  print_num(p.f1);
  print_num(p.f2);
  return 0;
}

fn main() -> int {
  let a:&s, b:&s, p:&s;
  a = new s;
  b = new s;
  p = new s;
  p.f1 = 3;
  p.f2 = 4;
  b.f1 = p.f1;
  b.f2 = p.f2;
  p.f1 = 5;
  p.f2 = 7;
  a.f1 = p.f1;
  a.f2 = p.f2;
  foo(b, a);
  return 0;
}
",
        expect![[r#"
        stdout:
        3
        4
        5
        7

        stderr:

        exit code:Some(0)"#]]
    );
}

#[test]
fn direct_call4() {
    check_output!(
        r"
extern print_num: (int) -> int;

struct s {
  f1: int,
  f2: int,
  f3: int
}

fn foo(x:int, y:int) -> &s {
  let p: &s;
  print_num(x);
  print_num(y);
  p = new s;
  p.f1 = x;
  p.f2 = x + y;
  p.f3 = x + y + y;
  return p;
}

fn main() -> int {
  let p:&s;
  p = new s;
  p = foo(3, 2);
  print_num(p.f1);
  print_num(p.f2);
  print_num(p.f3);
  return 0;
}
",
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
        r"
// expected: 53

fn foo(a: int, b: int, c: int, d: int, e: int, f: int, g: int, h: int) -> int {
  a = a * 10 + b;
  a = a * 10 + c;
  a = a * 10 + d;
  a = a * 10 + e;
  a = a * 10 + f;
  a = a * 10 + g;
  a = a * 10 + h;
  return a;
}

fn main() -> int {
  let x: int;
  x = foo(1,3,5,7,2,4,6,8);
  x = x - (x / 107) * 107;
  return x;
}
",
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(53)"#]]
    );
}

#[test]
fn direct_call6() {
    check_output!(
        r"
// expected: 40

extern print_num: (int) -> int;

fn foo(a: int, b: int, c: int, d: int, e: int, f: int, g: int, h: int, i: int, j: int) -> int {
  print_num(a);
  a = a * 10 + b;
  a = a * 10 + c;
  a = a * 10 + d;
  a = a * 10 + e;
  a = a * 10 + f;
  a = a * 10 + g;
  a = a * 10 + h;
  a = a + i;
  a = a + 10 * j;
  print_num(b);
  print_num(c);
  print_num(d);
  print_num(e);
  print_num(f);
  print_num(g);
  print_num(h);
  print_num(i);
  print_num(j);
  return a;
}

fn main() -> int {
  let x: int;
  x = foo(1,3,5,7,2,4,6,8,7,-2);
  x = x - (x / 107) * 107;
  return x;
}
",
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
        r"
// expected: 75

extern print_num: (int) -> int;

struct bar {
  x: int,
  y: int
}

fn foo(a: int, b: int, c: int, d: int, e: int, f: int, g: int, h: int, i: int, j: int, p: &bar) -> int {
  print_num(i);
  print_num(j);
  print_num(p.x);
  print_num(p.y);
  a = a * 10 + b;
  a = a * 10 + c;
  a = a * 10 + d;
  a = a * 10 + e;
  a = a * 10 + f;
  a = a * 10 + g;
  a = a * 10 + h;
  a = a + i;
  a = a + 10 * j;
  a = a + p.x - p.y;
  return a;
}

fn main() -> int {
  let q: &bar;
  let x: int;
  q = new bar;
  q.x = 100;
  q.y = 65;
  x = foo(1,3,5,7,2,4,6,8,7,-2, q);
  x = x - (x / 107) * 107;
  return x;
}
",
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
        r"
// expected: 5
// print_num: 10 10

extern print_num: (int) -> int;

fn foo() -> int { print_num(10); return 4; }

fn main() -> int {
  let x: int;
  foo();
  x = foo();
  return x + 1;
}
",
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
        r"
extern print_num: (int) -> int;

fn f() -> int {
  print_num(10);
  return 0;
}

fn h() -> int {
  print_num(10);
  return 0;
}

fn main() -> int {
  let g: &() -> int;
  g = f;
  g();
  g = h;
  g();
  return 0;
}
",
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
        r"
// expected: 23

fn foo(x:int, y: int) -> int { return x - y; }
fn bar(x:int, y: int) -> int { return x * y; }

fn main() -> int {
  let f: &(int, int) -> int, x: int;
  f = foo;
  x = x + f(10, 7);
  f = bar;
  x = x + f(5, 4);
  return x;
}
",
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(23)"#]]
    );
}

#[test]
fn call_ptr_args() {
    check_output!(
        r"
// expected: 4

struct foo {
  f1: int,
  f2: int
}

fn fun(a: int, b: &int, c: &foo, d: [int]) -> [int] {
    a = a + b.*;
    a = a * c.f1;
    a = a / c.f2;
    d[0] = a;
    return d;
}

fn main() -> int {
    let x: int, p: &int, q: [int], f: &foo;
    x = 1;
    p = new int;
    q = [int; x];
    f = new foo;
    p.* = 4;
    f.f1 = 5;
    f.f2 = 6;
    q[0] = 5;

  return fun(x, p, f, q)[0];
}
",
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(4)"#]]
    );
}

#[test]
fn multi_call() {
    check_output!(
        r"
fn square(x: int) -> int{
  return x * x;
}

fn main() -> int {
  return square(3) + square(4);
}
",
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(25)"#]]
    );
}

#[test]
fn nested_call1() {
    check_output!(
        r"
fn square(x: int) -> int{
  return x * x;
}

fn hypo(x: int, y: int) -> int {
  return square(x) + square(y);
}

fn main() -> int {
  return hypo(3, 4);
}
",
        expect![[r#"
        stdout:

        stderr:

        exit code:Some(25)"#]]
    );
}

#[test]
fn nested_call2() {
    check_output!(
        r"
extern print_num: (int) -> int;

struct s {
    f1: int,
    f2: int,
    f3: int
}

fn foo(n: int) -> &s {
    let p: &s;
    p = new s;
    p.f1 = n;
    p.f2 = n + 1;
    p.f3 = n + 2;

    return p;
}

fn bar(n: int) -> &s {
    let p: &s;
    p = foo(n * 2);
    p.f1 = 100;
    return p;
}

fn baz(p: &s, q: &s) -> &s {
    print_num(p.f1 - q.f1);
    print_num(p.f2 - q.f2);
    print_num(p.f3 - q.f3);
    return p;
}

fn main() -> int {
    return baz(foo(10), bar(3)).f1;
}
",
        expect![[r#"
        stdout:
        -90
        4
        4

        stderr:

        exit code:Some(10)"#]]
    );
}
