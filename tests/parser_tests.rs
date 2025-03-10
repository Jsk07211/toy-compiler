use cflat::front::lex::lex;
use cflat::front::parse::*;
use expect_test::{expect, Expect};

// Check if the parser returns a parse error on the given input.
macro_rules! assert_parse_error {
    ($input:expr) => {
        let input = $input;
        let actual = parse(&lex(input));
        assert!(
            actual.is_err(),
            "Expected a parse error on input:\n{input}\nGot:{}\n",
            actual.unwrap()
        );
    };
}

// Pretty-print the parsed program and check whether it is same as the expected program
//
// Note: if you get an error from inside this function, run the tests with
// RUST_BACKTRACE=1 to see which call to this function has failed.
fn check_parser_output(input: &str, expect: Expect) {
    expect.assert_eq(
        &parse(&lex(input))
            .expect("Parser failed to parse the input")
            .to_string(),
    );
}

#[test]
fn death_empty_program() {
    assert_parse_error!("");
}

#[test]
fn death_extra_tokens() {
    assert_parse_error!("struct foo { x: int } bar");
}

#[test]
fn extern_test() {
    check_parser_output(
        "extern foo: () -> int;",
        expect![[r#"
        extern foo: () -> int;


    "#]],
    );
    check_parser_output(
        "extern foo: (int, int, &int) -> int;",
        expect![[r#"
        extern foo: (int, int, &int) -> int;


    "#]],
    );
}

#[test]
fn extern_death_test() {
    assert_parse_error!("extern foo () -> int;");
    assert_parse_error!("extern foo: &() -> int;");
    assert_parse_error!("extern foo: &()");
}

#[test]
fn struct_test() {
    check_parser_output(
        "struct foo { x: int }",
        expect![[r#"
        struct foo {
          x: int
        }



    "#]],
    );
}

#[test]
fn fn_test() {
    check_parser_output(
        "fn foo() -> int {}",
        expect![[r#"
        fn foo() -> int {
        }
    "#]],
    );
    check_parser_output(
        "fn foo(x: int) -> int {}",
        expect![[r#"
        fn foo(x: int) -> int {
        }
    "#]],
    );
    check_parser_output(
        "fn foo(x: int, y: int) -> int {}",
        expect![[r#"
        fn foo(x: int, y: int) -> int {
        }
    "#]],
    );
}

#[test]
fn fn_death_test() {
    assert_parse_error!("fn foo() -> {}");
    assert_parse_error!("fn foo() {}");
}

#[test]
fn typ_test() {
    check_parser_output(
        "struct foo { x: &int }",
        expect![[r#"
        struct foo {
          x: &int
        }



    "#]],
    );
    check_parser_output(
        "struct foo { x: bar }",
        expect![[r#"
        struct foo {
          x: bar
        }



    "#]],
    );
    check_parser_output(
        "struct foo { x: &bar }",
        expect![[r#"
        struct foo {
          x: &bar
        }



    "#]],
    );
    check_parser_output(
        "struct foo { x: [int] }",
        expect![[r#"
        struct foo {
          x: [int]
        }



    "#]],
    );
    check_parser_output(
        "struct foo { x: () -> int }",
        expect![[r#"
        struct foo {
          x: () -> int
        }



    "#]],
    );
    check_parser_output(
        "struct foo { x: &(&[&int]) -> int }",
        expect![[r#"
        struct foo {
          x: &(&[&int]) -> int
        }



    "#]],
    );
}

#[test]
fn decl_test() {
    check_parser_output(
        "fn foo() -> int {let;}",
        expect![[r#"
        fn foo() -> int {
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {let x: int;}",
        expect![[r#"
        fn foo() -> int {
          let x: int;

        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {let x: int, y: &int;}",
        expect![[r#"
        fn foo() -> int {
          let x: int, y: &int;

        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {let x: int, y: &int; let; let x: int, z: &int;}",
        expect![[r#"
        fn foo() -> int {
          let x: int, y: &int, z: &int;

        }
    "#]],
    );
}

#[test]
fn break_test() {
    check_parser_output(
        "fn foo() -> int {break;}",
        expect![[r#"
        fn foo() -> int {
          break;
        }
    "#]],
    );
}

#[test]
fn continue_test() {
    check_parser_output(
        "fn foo() -> int {continue;}",
        expect![[r#"
        fn foo() -> int {
          continue;
        }
    "#]],
    );
}

#[test]
fn return_test() {
    check_parser_output(
        "fn foo() -> int {return x;}",
        expect![[r#"
        fn foo() -> int {
          return x;
        }
    "#]],
    );
}

#[test]
fn call_test() {
    check_parser_output(
        "fn foo() -> int {foo();}",
        expect![[r#"
        fn foo() -> int {
          foo();
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {foo(x);}",
        expect![[r#"
        fn foo() -> int {
          foo(x);
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {foo(x,y);}",
        expect![[r#"
        fn foo() -> int {
          foo(x, y);
        }
    "#]],
    );
}

#[test]
fn assign_test() {
    check_parser_output(
        "fn foo() -> int {x = y;}",
        expect![[r#"
        fn foo() -> int {
          x = y;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x.foo[bar].* = foo(x,y);}",
        expect![[r#"
        fn foo() -> int {
          (x.foo[bar]).* = foo(x, y);
        }
    "#]],
    );
}

#[test]
fn if_test() {
    check_parser_output(
        "fn foo() -> int {if x {}}",
        expect![[r#"
        fn foo() -> int {
          if x {
          }
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {if x {} else {}}",
        expect![[r#"
        fn foo() -> int {
          if x {
          }
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {if x {break;} else {continue;}}",
        expect![[r#"
        fn foo() -> int {
          if x {
            break;
          } else {
            continue;
          }
        }
    "#]],
    );
}

#[test]
fn while_test() {
    check_parser_output(
        "fn foo() -> int {while x {}}",
        expect![[r#"
        fn foo() -> int {
          while x {
          }
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {while x {break; continue;}}",
        expect![[r#"
        fn foo() -> int {
          while x {
            break;
            continue;
          }
        }
    "#]],
    );
}

#[test]
fn stmt_death_test() {
    assert_parse_error!("fn foo() -> int {break}");
    assert_parse_error!("fn foo() -> int {continue 5;}");
    assert_parse_error!("fn foo() -> int {return 0}");
    assert_parse_error!("fn foo() -> int {x = y}");
    assert_parse_error!("fn foo() -> int {0 = 4;}");
    assert_parse_error!("fn foo() -> int {x + y;}");
    assert_parse_error!("fn foo() -> int {if x {};}");
    assert_parse_error!("fn foo() -> int {if x {} else x = y;}");
    assert_parse_error!("fn foo() -> int {while x < 10 x = y;}");
    assert_parse_error!("fn foo() -> int { let a: &&&int b:&int, c: int; }");
    assert_parse_error!("fn foo() -> int { a = b + c d; }");
}

#[test]
fn expr_test() {
    check_parser_output(
        "fn foo() -> int {x = y;}",
        expect![[r#"
        fn foo() -> int {
          x = y;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = 0;}",
        expect![[r#"
        fn foo() -> int {
          x = 0;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = nil;}",
        expect![[r#"
        fn foo() -> int {
          x = nil;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = new y;}",
        expect![[r#"
        fn foo() -> int {
          x = new y;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = [int; y];}",
        expect![[r#"
        fn foo() -> int {
          x = [int; y];
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = [foo; y];}",
        expect![[r#"
        fn foo() -> int {
          x = [foo; y];
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = y + z;}",
        expect![[r#"
        fn foo() -> int {
          x = y + z;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = y + z + a;}",
        expect![[r#"
      fn foo() -> int {
        x = y + z + a;
      }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = y / z * a;}",
        expect![[r#"
      fn foo() -> int {
        x = y / z * a;
      }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = a and b;}",
        expect![[r#"
        fn foo() -> int {
          x = a and b;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = a and b and c;}",
        expect![[r#"
      fn foo() -> int {
        x = a and (b and c);
      }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = a or b;}",
        expect![[r#"
        fn foo() -> int {
          x = a or b;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = -y;}",
        expect![[r#"
        fn foo() -> int {
          x = -y;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = y.*;}",
        expect![[r#"
        fn foo() -> int {
          x = y.*;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = y[z];}",
        expect![[r#"
        fn foo() -> int {
          x = y[z];
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = y.foo;}",
        expect![[r#"
        fn foo() -> int {
          x = y.foo;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = y(z, t);}",
        expect![[r#"
        fn foo() -> int {
          x = y(z, t);
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = y ? z : t;}",
        expect![[r#"
        fn foo() -> int {
          x = y ? z : t;
        }
    "#]],
    );
    check_parser_output(
        "fn foo() -> int {x = (y ? z : t) + (u - v);}",
        expect![[r#"
        fn foo() -> int {
          x = (y ? z : t) + (u - v);
        }
    "#]],
    );
}

#[test]
fn expr_death_test() {
    assert_parse_error!("fn foo() -> int {x = foo.;}");
    assert_parse_error!("fn foo() -> int {x = x + y z;}");
}

#[test]
fn simple_fn() {
    assert_parse_error!("fn main() -> int { let a: int; a = 5; let b: int; b = a; return b; }");
    assert_parse_error!("fn main() -> int { return b; let a: int; a = 5; let b: int; b = a; }");
    assert_parse_error!("fn main() -> int { let a: int; a = 5; } let b: int; ");
    assert_parse_error!("fn main() -> int { let a: int; a = 5; } let; ");
}

#[test]
fn struct_death_test() {
    // assert_parse_error!("struct foo { x: int, }");
    // assert_parse_error!("struct { x: int }");
    // assert_parse_error!("struct foo { x.*: int  } ");
    // assert_parse_error!("struct foo { a: int, b: int  } extern foo: () -> int; "); // foo appears twice
}
