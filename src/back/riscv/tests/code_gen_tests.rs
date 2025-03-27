//! Unit tests for initial code generation

use super::*;
use crate::middle::lir::id;
use code_gen::CodeGen;
use lir::Type;
use ArithOp::*;
use InfiniteRegister::*;
use PhysicalRegister::*;

// SECTION: test fixtures

fn dummy_program() -> lir::Program {
    r#"
    struct node {
      left: &node
      right: &node
      value: int
    }
    
    fn foo(a: int) -> int {
    let p: &int, q: &int, r: &node, x: int, y: int
    entry:
      $ret a
    }

    fn main() -> int {
    let a: int
    entry:
      $ret a
    }
"#
    .parse::<lir::Program>()
    .unwrap()
}

// a dummy code generator for the dummy program where each local is mapped to a
// virtual register.  The result of this function is invalid if it is called
// with any other program.
//
// gen_fn must build this right before calling `gen_bb`.
fn dummy_code_gen(program: &lir::Program) -> CodeGen {
    use crate::middle::lir::*;
    CodeGen {
        locals: Map::from([
            (id("a"), Reg(Physical(A0))),
            (id("p"), Reg(Virtual(0))),
            (id("q"), Reg(Virtual(1))),
            (id("r"), Reg(Virtual(2))),
            (id("x"), Reg(Virtual(3))),
            (id("y"), Reg(Virtual(4))),
        ]),
        stack_space: WORD_SIZE,
        next_reg: 5,
        param_registers: vec![Physical(A0)],
        ..CodeGen::new(program)
    }
}

#[test]
fn emit_to_loc1() {
    let p = dummy_program();
    let mut code_gen = dummy_code_gen(&p);

    code_gen.emit_to_loc(
        |r| Instruction::Li { dst: r, imm: 42 },
        Reg(Physical(A2)),
        Physical(T2),
    );

    assert_eq!(
        code_gen.current_code,
        vec![Instruction::Li {
            dst: Physical(A2),
            imm: 42
        },]
    );
}

#[test]
fn emit_to_loc2() {
    let p = dummy_program();

    let mut code_gen = dummy_code_gen(&p);

    code_gen.emit_to_loc(
        |r| Instruction::Li { dst: r, imm: 42 },
        MemoryL(Mem(Physical(A2), -8)),
        Physical(T2),
    );

    assert_eq!(
        code_gen.current_code,
        vec![
            Instruction::Li {
                dst: Physical(T2),
                imm: 42
            },
            Instruction::Sd {
                dst: Mem(Physical(A2), -8),
                src: Physical(T2)
            },
        ]
    );
}

#[test]
fn emit_copy_word() {
    let p = dummy_program();

    let mut code_gen = dummy_code_gen(&p);

    code_gen.emit_copy_word(Reg(Physical(A0)), Reg(Physical(A1)), Physical(T1));
    code_gen.emit_copy_word(
        Reg(Physical(A0)),
        MemoryL(Mem(Physical(A1), 0)),
        Physical(T2),
    );
    code_gen.emit_copy_word(
        MemoryL(Mem(Physical(A0), 0)),
        Reg(Physical(A1)),
        Physical(T3),
    );
    code_gen.emit_copy_word(
        MemoryL(Mem(Physical(A0), 0)),
        MemoryL(Mem(Physical(A1), 8)),
        Physical(T4),
    );

    assert_eq!(
        code_gen.current_code,
        vec![
            Instruction::ArithI {
                op: Add,
                dst: Physical(A0),
                lhs: Physical(A1),
                rhs: 0
            },
            Instruction::Ld {
                src: Mem(Physical(A1), 0),
                dst: Physical(A0)
            },
            Instruction::Sd {
                dst: Mem(Physical(A0), 0),
                src: Physical(A1)
            },
            Instruction::Ld {
                src: Mem(Physical(A1), 8),
                dst: Physical(T4)
            },
            Instruction::Sd {
                dst: Mem(Physical(A0), 0),
                src: Physical(T4)
            },
        ]
    );
}

#[test]
fn emit_copy() {
    let p = dummy_program();

    let mut code_gen = dummy_code_gen(&p);

    code_gen.emit_copy(Reg(Physical(A0)), Reg(Physical(A1)));
    code_gen.emit_copy(Reg(Physical(A0)), MemoryL(Mem(Physical(A1), 0)));
    code_gen.emit_copy(MemoryL(Mem(Physical(A0), 0)), Reg(Physical(A1)));
    code_gen.emit_copy(MemoryL(Mem(Physical(A0), 0)), MemoryL(Mem(Physical(A1), 8)));

    assert!(matches!(
            code_gen.current_code[..],
            [
                Instruction::ArithI {
                    op: Add,
                    dst: Physical(A0),
                    lhs: Physical(A1),
                    rhs: 0
                },
                Instruction::Ld {
                    src: Mem(Physical(A1), 0),
                    dst: Physical(A0)
                },
                Instruction::Sd {
                    dst: Mem(Physical(A0), 0),
                    src: Physical(A1)
                },
                Instruction::Ld {
                    src: Mem(Physical(A1), 8),
                    dst: Physical(r1)
                },
                Instruction::Sd {
                    dst: Mem(Physical(A0), 0),
                    src: Physical(r2)
                },
            ] if r1 == r2
    ));
}

#[test]
fn size_of() {
    let p = dummy_program();
    let code_gen = CodeGen::new(&p);

    assert_eq!(code_gen.size_of(&Type::int_ty()), WORD_SIZE);
    assert_eq!(code_gen.size_of(&Type::ptr_ty(Type::int_ty())), WORD_SIZE);
    assert_eq!(
        code_gen.size_of(&Type::ptr_ty(Type::struct_ty("node").unwrap())),
        WORD_SIZE
    );
    assert_eq!(
        code_gen.size_of(&Type::struct_ty("node").unwrap()),
        3 * WORD_SIZE
    );
}

#[test]
fn get_field_offset() {
    let p = dummy_program();
    let code_gen = CodeGen::new(&p);
    let node = id("node");
    let left = id("left");
    let right = id("right");
    let value = id("value");

    assert_eq!(code_gen.get_field_offset(&node, &left), 0);
    assert_eq!(code_gen.get_field_offset(&node, &right), WORD_SIZE);
    assert_eq!(code_gen.get_field_offset(&node, &value), 2 * WORD_SIZE);
}

#[test]
fn get_pointee() {
    let p = dummy_program();

    let mut code_gen = dummy_code_gen(&p);
    let loc1 = code_gen.get_pointee(Reg(Physical(A3)));
    let loc2 = code_gen.get_pointee(MemoryL(Mem(Virtual(1), -WORD_SIZE)));

    assert_eq!(loc1, MemoryL(Mem(Physical(A3), 0)));

    match loc2 {
        MemoryL(Mem(r, 0)) => assert_eq!(
            code_gen.current_code,
            vec![Instruction::Ld {
                dst: r,
                src: Mem(Virtual(1), -WORD_SIZE)
            },]
        ),
        _ => panic!("get_pointee did not return a location pointed to by a register."),
    }
}

#[test]
fn read_to_register() {
    let p = dummy_program();
    let mut code_gen = dummy_code_gen(&p);

    let var_to_loc = [
        (id("a"), Physical(A0)),
        (id("p"), Virtual(0)),
        (id("q"), Virtual(1)),
        (id("r"), Virtual(2)),
        (id("x"), Virtual(3)),
        (id("y"), Virtual(4)),
    ];

    for (x, loc) in var_to_loc {
        assert_eq!(code_gen.read_to_register(&x, Physical(S1)), loc);
    }
    assert!(code_gen.current_code.is_empty());

    let z = id("z");
    code_gen.locals.insert(z, MemoryL(Mem(Physical(Fp), -16)));

    assert_eq!(code_gen.read_to_register(&z, Physical(S1)), Physical(S1));
    assert_eq!(
        code_gen.current_code,
        vec![Instruction::Ld {
            dst: Physical(S1),
            src: Mem(Physical(Fp), -16)
        }]
    );
}
