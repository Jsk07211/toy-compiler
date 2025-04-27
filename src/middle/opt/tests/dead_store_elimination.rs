use super::super::dead_store_elimination::*;
use crate::middle::lir::*;

// Check if the input program optimizes to the expected output program
fn optimizes_to(input: &str, expected: &str) {
    // parse & sanitize the inputs
    let input = input.parse::<Program>().unwrap();
    let expected = expected.parse::<Program>().unwrap().to_string();

    let actual = dead_store_elim(input);

    assert_eq!(actual.to_string(), expected);
}

#[test]
fn unused_var() {
    optimizes_to(
        r#"
    fn test(x:int, y: &int) -> int {
    let a:int, b:int, _const_1:int
    entry:
      _const_1 = $const 1
      a = $arith add _const_1 _const_1
      b = $arith sub _const_1 _const_1
      x = $arith add a x
      $ret x
    }

    fn main() -> int {
    let x:int
    entry:
      $ret x
    }
    "#,
        r#"
    fn test(x:int, y: &int) -> int {
    let a:int, _const_1:int
    entry:
      _const_1 = $const 1
      a = $arith add _const_1 _const_1
      x = $arith add a x
      $ret x
    }

    fn main() -> int {
    let x:int
    entry:
      $ret x
    }
    "#,
    );
}

#[test]
fn double_assign() {
    optimizes_to(
        r#"
    fn test(x:int, y: &int) -> int {
    let a:int, _const_1:int, _const_3:int
    entry:
      _const_1 = $const 1
      _const_3 = $const 3
      a = $arith add _const_1 _const_1
      a = $arith sub _const_3 _const_1
      x = $arith add a x
      $ret x
    }

    fn main() -> int {
    let x:int
    entry:
      $ret x
    }
    "#,
        r#"
    fn test(x:int, y: &int) -> int {
    let a:int, _const_1:int, _const_3:int
    entry:
      _const_1 = $const 1
      _const_3 = $const 3
      a = $arith sub _const_3 _const_1
      x = $arith add a x
      $ret x
    }

    fn main() -> int {
    let x:int
    entry:
      $ret x
    }
    "#,
    );
}

#[test]
fn faint_vars() {
    optimizes_to(
        r#"
    fn test(x:int, y: &int) -> int {
    let a:int, b:int, _const_1:int
    entry:
      _const_1 = $const 1
      a = $arith add _const_1 _const_1
      b = $arith sub a _const_1
      $ret x
    }

    fn main() -> int {
    let x:int
    entry:
      $ret x
    }
    "#,
        r#"
    fn test(x:int, y: &int) -> int {
    entry:
      $ret x
    }

    fn main() -> int {
    let x:int
    entry:
      $ret x
    }
    "#,
    );
}
