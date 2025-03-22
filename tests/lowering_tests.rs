use cflat::front::lower::lower;
use cflat::front::parse::*;
use cflat::middle::lir::Program;
use cflat::{
    front::lex::lex,
    vm::{run, RuntimeError},
};
use expect_test::expect;

const STEP_BUDGET: usize = 1_000_000;

// Note: if you get an error from inside this function, run the tests with
// RUST_BACKTRACE=1 to see which call to this function has failed.
fn lower_program(input: &str) -> Program {
    lower(
        parse(&lex(input))
            .expect("Parser failed to parse the input")
            .validate()
            .unwrap(),
    )
}

// Note: if you get an error from inside this function, run the tests with
// RUST_BACKTRACE=1 to see which call to this function has failed.
fn lower_and_run_capture_output(input: &str) -> Result<(i64, Vec<i64>), RuntimeError> {
    run(
        &lower(
            parse(&lex(input))
                .expect("Parser failed to parse the input")
                .validate()
                .unwrap(),
        ),
        vec![],
        STEP_BUDGET,
    )
}

fn lower_and_run(input: &str) -> Result<i64, RuntimeError> {
    lower_and_run_capture_output(input).map(|x| x.0)
}

#[test]
fn struct_extern_and_funptr() {
    // You need to get `0` and `nil` handled to pass this test case.
    let actual = lower_program(
        r#"
extern print_num_num: (int) -> int;
extern read_num: () -> int;

struct bar { a: &bar, b: &&int }

fn foo(x:int, y: &[&bar]) -> &int { return nil; }

fn main() -> int { return 0; }
"#,
    )
    .to_string();
    let expected = expect![[r#"
        funptr foo: &(int, &[&bar]) -> &int

        struct bar {
          a: &bar
          b: &&int
        }

        extern print_num_num: (int) -> int
        extern read_num: () -> int

        fn foo(x:int, y:&[&bar]) -> &int {
        entry:
          $ret __NULL
        }

        fn main() -> int {
        let _const_0:int

        entry:
          _const_0 = $const 0
          $ret _const_0
        }
    "#]];
    expected.assert_eq(&actual);
}

#[test]
fn minimal_program() {
    assert_eq!(lower_and_run("fn main() -> int { return 0; }"), Ok(0));
    assert_eq!(lower_and_run("fn main() -> int { return 7; }"), Ok(7));
}

#[test]
fn assign_basic() {
    assert_eq!(
        lower_and_run("fn main() -> int { let x: int; x = 2; return x; }"),
        Ok(2)
    );
    assert_eq!(
        lower_and_run("fn main() -> int { let x: int, y: int; x = 4; y = x; return y; }"),
        Ok(4)
    );
}

#[test]
fn assign_compare_nil() {
    assert_eq!(
        lower_and_run("fn main() -> int { let x: &int; x = nil; return x == nil; }"),
        Ok(1)
    );
}

#[test]
fn arith0() {
    assert_eq!(
        lower_and_run(
            r"fn main() -> int {
  return (-5);
}"
        ),
        Ok(-5)
    );
    assert_eq!(
        lower_and_run(
            r"fn main() -> int {
  return -(-5);
}"
        ),
        Ok(5)
    );
}

#[test]
fn arith1() {
    assert_eq!(
        lower_and_run(
            r"fn main() -> int {
  return 2 + 2;
}"
        ),
        Ok(4)
    );
}

#[test]
fn arith2() {
    assert_eq!(
        lower_and_run(
            r"fn main() -> int {
  return 5 * (3 + 4) - 2 / 6;
}"
        ),
        Ok(35)
    );
}

#[test]
fn arith3() {
    assert_eq!(
        lower_and_run(
            r"fn main() -> int {
  return 5 * (3 + 4) / (2 / 6);
}"
        ),
        Ok(0),
    );
    assert_eq!(
        lower_and_run(
            r"fn main() -> int {
  return 4 + (3 + 4) / (2 / 6);
}"
        ),
        Ok(4)
    );
}

#[test]
fn assign_and_arith() {
    assert_eq!(
        lower_and_run(
            r"fn main() -> int {
  let x: int, y: int;
  x = 2;
  y = 3;
  return (20 - 2 * x) + y * 4 / (-5);
}"
        ),
        Ok(14)
    );
}

#[test]
fn compare1() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    return (1 > 0) + (1 < 0) + (1 == 0) + (1 != 0) + (1 >= 0) + (1 <= 0);
}
"
        ),
        Ok(3)
    );
}

#[test]
fn compare2() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(101)
    );
}

#[test]
fn not1() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    return not 0;
}
"
        ),
        Ok(1)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    return not 1;
}
"
        ),
        Ok(0)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    return not 90;
}
"
        ),
        Ok(0)
    );
}

#[test]
fn not2() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    return (1 > 0) + not (1 < 0) + not (1 == 0) + (1 != 0) + (1 >= 0) + not (1 <= 0) + not 99;
}
"
        ),
        Ok(6)
    );
}

#[test]
fn not3() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    return not not 7;
}
"
        ),
        Ok(1)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    return not - 1;
}
"
        ),
        Ok(0)
    );
}

#[test]
fn new_deref() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    let x: &int;
    x = new int;
    return x.*;
}
"
        ),
        Ok(0)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    let x: &int;
    x = new int;
    x.* = 1;
    return x.*;
}
"
        ),
        Ok(1)
    );
}

#[test]
fn new_array() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    let x: [int];
    x = [int; 5];
    return x[3];
}
"
        ),
        Ok(0)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    let x: [int];
    x = [int; 5];
    return x[9];
}
"
        ),
        Err(RuntimeError::ArrayOutOfBounds(9, 5))
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    let x: [int];
    x = [int; 5];
    x[3] = 1;
    x[4] = 2;
    return x[3] + x[4];
}
"
        ),
        Ok(3)
    );
}

#[test]
fn new_field() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(1)
    );
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(7)
    );
}

#[test]
fn if1() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  if 1 { x = 3; }
  return x;
}
"
        ),
        Ok(3)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  x = 2;
  if 0 { x = 3; }
  return x;
}
"
        ),
        Ok(2)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  x = 4;
  if 1 { }
  return x;
}
"
        ),
        Ok(4)
    );
}

#[test]
fn if2() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  if 1 { x = 3; } else { x = 4; }
  return x;
}
"
        ),
        Ok(3)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  x = 2;
  if 0 { x = 3; } else { x = 4; }
  return x;
}
"
        ),
        Ok(4)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  x = 2;
  if 0 { x = 3; } else { x = 4; }
  x = 5;
  return x;
}
"
        ),
        Ok(5)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  x = 2;
  if 1 { x = 3; } else { x = 4; }
  x = 5;
  return x;
}
"
        ),
        Ok(5)
    );
}

#[test]
fn if3() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  if 3 { x = 3; }
  return x;
}
"
        ),
        Ok(3)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  if -1 { x = 3; } else { x = 4; }
  return x;
}
"
        ),
        Ok(3)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  x = 2;
  if 19 { x = 3; } else { x = 4; }
  x = 5;
  return x;
}
"
        ),
        Ok(5)
    );
}

#[test]
fn if4() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(15)
    );
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(99)
    );
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(14)
    );
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(-18)
    );
}

#[test]
fn while1() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  x = 2;
  while 0 { }
  return x;
}
"
        ),
        Ok(2)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  x = 2;
  while 0 { x = 3; }
  return x;
}
"
        ),
        Ok(2)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  x = 2;
  while x - 3 { x = 3; }
  return x;
}
"
        ),
        Ok(3)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  x = 2;
  while x - 3 { x = 3; }
  x = 5;
  return x;
}
"
        ),
        Ok(5)
    );
}

#[test]
fn while2() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(55)
    );
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int, y: int, sum: int;
  x = 10;
  sum = 1;
  while y < x {
    y = y + 1;
    sum = sum * y;
  }
  return sum;
}
"
        ),
        Ok(3628800)
    );
}

#[test]
fn while3() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(110)
    );
}

#[test]
fn break1() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(3)
    );
}

#[test]
fn break2() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(9)
    );
}

#[test]
fn break3() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(9)
    );
}

#[test]
fn continue1() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(71)
    );
}

#[test]
fn continue2() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(9)
    );
}

#[test]
fn and1() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    let x: int, y: int, acc: int;
    x = 3;
    acc = x and y;
    y = 5;
    acc = acc * 10 + (x and y);
    acc = acc * 10 + (y and x);
    x = 0;
    acc = acc * 10 + (x and y);
    return acc;
}
"
        ),
        Ok(530)
    );
}

#[test]
fn or1() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
    let x: int, y: int, acc: int;
    x = 3;
    acc = x or y;
    y = 5;
    acc = acc * 10 + (x or y);
    acc = acc * 10 + (y or x);
    x = 0;
    acc = acc * 10 + (x or y);
    acc = acc * 10 + (y or x);
    y = 0;
    acc = acc * 10 + (x or y);
    return acc;
}
"
        ),
        Ok(335550)
    );
}

#[test]
fn linked_list() {
    assert_eq!(
        lower_and_run(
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
    i = 10 * i + m.value;
    m = m.next;
  }

  return i;
}
"
        ),
        Ok(3210)
    );
}

#[test]
fn tortoise_and_hare() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(0)
    );
}

#[test]
fn tortoise_and_hare2() {
    assert_eq!(
        lower_and_run(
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
"
        ),
        Ok(1)
    );
}

#[test]
fn more_if() {
    assert_eq!(
        lower_and_run(
            r"
fn main() -> int {
  let x: int;
  x = 2;
  if 0 { x = 3; } else { x = x + 7; }
  return x;
}
"
        ),
        Ok(9)
    );
}

#[test]
fn extern_call_stmt1() {
    assert_eq!(
        lower_and_run_capture_output(
            r"
extern print_num: (int) -> int;

fn main() -> int {
  print_num(414);
  print_num(42);
  return 0;
}
"
        ),
        Ok((0, vec![414, 42]))
    );
}

#[test]
fn direct_call1() {
    assert_eq!(
        lower_and_run_capture_output(
            r"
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
        Ok((0, vec![10, 10]))
    );
}

#[test]
fn indirect_call1() {
    assert_eq!(
        lower_and_run_capture_output(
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
        Ok((0, vec![10, 10]))
    );
}

#[test]
fn fib1() {
    assert_eq!(
        lower_and_run_capture_output(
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
        Ok((8, vec![6, 5, 4, 3, 2, 1, 2, 3, 2, 1, 4, 3, 2, 1, 2]))
    );
}

#[test]
fn fib2() {
    assert_eq!(
        lower_and_run_capture_output(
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
        Ok((8, vec![6, 5, 4, 3, 2, 1, 2, 3, 2, 1, 4, 3, 2, 1, 2]))
    );
}

#[test]
fn hehe() {
    assert_eq!(
        lower_and_run(
            r"
extern print_num: (int) -> int;

struct foo {
  self: [&foo],
  value: int
}

fn main() -> int {
  let foo: [&foo];
  let k: int;
  let foogler: int;
  let FOOS: int;

  k = 0;
  foogler = 0;
  FOOS = 10;

  foo = [&foo; FOOS];
  while k < FOOS {
    foo[k] = new foo;
    foo[k].self = foo;
    k = k + 1;
  }

  foo[0].self[0].self[1].self[0].self[0].self[1].self[1].self[0].self[1].self[0].self[0].self = foo;
  foo[1].value = foo[0].self[0].value + 1;
  foo[1].self[1].self[0].value = foo[1].self[0].self[0].self[1].value + 1;
  foo[9].self[6].self[6].self[4].self[1].self[8].self[8].self[3].self[6].self[2].self[7].value = foo[8].self[8].self[2].self[7].self[3].self[0].value + 1;
  foo[7].self[3].self[1].self[3].self[2].self[2].self[7].self[5].value = foo[8].self[8].self[2].self[7].self[3].self[0].value + foo[8].self[8].self[2].self[7].value;
  foo[1].self[5].self[8].self[9].self[9].self[9].self[9].self[6].self[6].self[4].self[1].self[4].self[8].self[6].value = foo[3].self[0].self[1].self[5].self[2].self[5].self[9].self[5].value - foo[7].self[3].self[1].self[1].value;
  foo[4].self[2].self[7].self[5].self[5].self[5].self[1].self[4].self[8].self[4].self[1].self[8].self[8].self[6].self[2].value = foo[3].self[0].self[1].self[0].value * foo[4].self[2].self[7].self[7].value;
  foo[3].self[9].self[5].self[0].self[0].self[9].value = foo[foo[foo[foo[5].value].value].value].value + foo[foo[foo[3].value].value].value - foo[foo[foo[7].value].value].value;
  foo[2].self[foo[3].value + foo[foo[4].self[5].value].value + 3].value = 7;
  foo[3].value = foo[4].value + foo[5].value + 3;

  foogler = foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[foo[2].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value].value;
  
  k = 0;

  while k < FOOS {
    print_num(foo[k].value);
    k = k + 1;
  }

  print_num(foogler);

  return 10;
  // EXPECT 2, 1, 6, 8, 0, 5, 4, 3, 7, 9, 2
}
"
        ),
        Ok((10, vec![2, 1, 6, 8, 0, 5, 4, 3, 7, 9, 2]))
    );
}
