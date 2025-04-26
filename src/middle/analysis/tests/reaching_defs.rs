// tests for reaching definitions analysis.

use super::*;
use collapse::*;

use crate::middle::{
    analysis::{reaching_defs, reaching_defs::Env, AbstractEnv, InstId},
    lir::*,
};
use crate::Map;

fn get_post(result: &Map<InstId, Env>, block: &Block) -> Env {
    let bb = &block.lbl;
    let mut r = result
        .iter()
        .rfind(|((bb_, _), _)| bb_ == bb)
        .unwrap()
        .1
        .clone();
    r.analyze_term(&block.term);
    r
}

#[test]
fn simple_arith() {
    let code = r#"
    fn test(top:int) -> int {
    let a:int, b:int, c:int, d:int, e:int, f:int, g:int, h:int, i:int, j:int, k:int, l:int, bot:int, dummy:int
    entry:
      a = $arith add dummy dummy
      b = $arith sub dummy dummy
      c = $arith mul dummy dummy
      d = $arith div dummy dummy
      bot = $arith div dummy dummy
      e = $arith add top dummy
      f = $arith sub top dummy
      g = $arith mul dummy top
      h = $arith div dummy top
      i = $arith add bot dummy
      j = $arith sub bot dummy
      k = $arith mul dummy bot
      l = $arith div dummy bot
      i = $arith add bot top
      j = $arith sub bot top
      k = $arith mul top bot
      l = $arith div top bot
      $ret a
    }

    fn main() -> int {
    let a:int
    entry:
      $ret a
    }
    "#;

    let expected = r#"
    a -> {entry.0, }
    b -> {entry.1, }
    bot -> {entry.4, }
    c -> {entry.2, }
    d -> {entry.3, }
    e -> {entry.5, }
    f -> {entry.6, }
    g -> {entry.7, }
    h -> {entry.8, }
    i -> {entry.13, }
    j -> {entry.14, }
    k -> {entry.15, }
    l -> {entry.16, }
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = reaching_defs::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];

    collapsed_eq!(
        get_post(&result.1, get_block("entry")).to_string().as_str(),
        expected
    );
}

#[test]
fn simple_calldir1() {
    let code = r#"
    funptr foo: &(&&int) -> int

    fn test() -> int {
    let a:int, b:int, c:&int, d:&&int
    entry:
      b = $call foo(d)
      $jump exit

    exit:
      $ret a
    }

    fn foo(p:&&int) -> int {
    let _const_42:int
    entry:
      _const_42 = $const 42
      $ret _const_42
    }

    fn main() -> int {
        let a:int
        entry:
          $ret a
        }
    "#;

    let expected = r#"
    b -> {entry.0, }
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = reaching_defs::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    collapsed_eq!(
        get_post(&result.1, get_block("entry")).to_string().as_str(),
        expected
    );
}

#[test]
fn simple_calldir2() {
    let code = r#"
    funptr foo: &(&&int) -> &int

    fn test() -> int {
    let a:int, b:&int, c:&int, d:&&int
    entry:
      b = $call foo(d)
      $jump exit

    exit:
      c = $load d
      $ret a
    }

    fn foo(p:&&int) -> &int {
    let r:&int
    entry:
      r = $load p
      $ret r
    }

    fn main() -> int {
        let a:int
        entry:
          $ret a
        }
    "#;

    let expected = r#"
    b -> {entry.0, }
    c -> {exit.0, }
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = reaching_defs::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    collapsed_eq!(
        get_post(&result.1, get_block("exit")).to_string().as_str(),
        expected
    );
}

#[test]
fn simple_callext() {
    let code = r#"
    extern foo:(&&int) -> int

    fn test() -> int {
      let a:int, b:int, c:&int, d:&&int
      entry:
        b = $call foo(d)
        $ret a
      }

      fn main() -> int {
        let a:int
        entry:
          $ret a
        }
    "#;

    let expected = r#"
    b -> {entry.0, }
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = reaching_defs::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    collapsed_eq!(
        get_post(&result.1, get_block("entry")).to_string().as_str(),
        expected
    );
}

#[test]
fn simple_cmp() {
    let code = r#"
    fn test(top:int) -> int {
      let a:int, b:int, c:int, d:int, e:int, f:int, g:int, h:int, i:int, j:int, k:int, l:int, m:int, n:int, o:int, p:int, q:int, r:int, s:int, t:int, u:int, v:&int, w:&int, bot:int, dummy:int
      entry:
        bot = $arith div dummy dummy
        a = $cmp eq dummy dummy
        b = $cmp ne dummy dummy
        c = $cmp lt dummy dummy
        d = $cmp lte dummy dummy
        m = $cmp gt dummy dummy
        n = $cmp gte dummy dummy
        e = $cmp eq top dummy
        f = $cmp ne top dummy
        g = $cmp lt dummy top
        h = $cmp lte dummy top
        o = $cmp gt top dummy
        p = $cmp gte dummy top
        i = $cmp eq bot dummy
        j = $cmp ne bot dummy
        k = $cmp lt dummy bot
        l = $cmp lte dummy bot
        q = $cmp gt bot dummy
        r = $cmp gte dummy bot
        i = $cmp eq bot top
        j = $cmp ne bot top
        k = $cmp lt top bot
        l = $cmp lte top bot
        s = $cmp gt bot top
        t = $cmp gte top bot
        u = $cmp eq v w
        $ret a
    }

    fn main() -> int {
        let a:int
        entry:
          $ret a
        }
    "#;

    let expected = r#"
    a -> {entry.1, }
    b -> {entry.2, }
    bot -> {entry.0, }
    c -> {entry.3, }
    d -> {entry.4, }
    e -> {entry.7, }
    f -> {entry.8, }
    g -> {entry.9, }
    h -> {entry.10, }
    i -> {entry.19, }
    j -> {entry.20, }
    k -> {entry.21, }
    l -> {entry.22, }
    m -> {entry.5, }
    n -> {entry.6, }
    o -> {entry.11, }
    p -> {entry.12, }
    q -> {entry.17, }
    r -> {entry.18, }
    s -> {entry.23, }
    t -> {entry.24, }
    u -> {entry.25, }
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = reaching_defs::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    collapsed_eq!(
        get_post(&result.1, get_block("entry")).to_string().as_str(),
        expected
    );
}

#[test]
fn simple_copy() {
    let code = r#"
    fn test() -> int {
    let a:int
    entry:
      // set to non-bottom.
      a = $const 10 
      a = $copy a
      $ret a
    }

    fn main() -> int {
        let a:int
        entry:
          $ret a
        }
    "#;

    let expected = r#"a -> {entry.1, }"#;

    let program = code.parse::<Program>().unwrap();

    let result = reaching_defs::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    collapsed_eq!(
        get_post(&result.1, get_block("entry")).to_string().as_str(),
        expected
    );
}

#[test]
fn simple_load() {
    let code = r#"
    fn test() -> int {
    let a:int, b:&int
    entry:
      // set to non-bottom.
      a = $const 10
      a = $load b
      $ret a
    }

    fn main() -> int {
        let a:int
        entry:
          $ret a
        }
    "#;

    let expected = r#"a -> {entry.1, }"#;

    let program = code.parse::<Program>().unwrap();

    let result = reaching_defs::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    collapsed_eq!(
        get_post(&result.1, get_block("entry")).to_string().as_str(),
        expected
    );
}

#[test]
fn simple_store() {
    let code = r#"
    fn test() -> int {
    let a:int, b:&int, c:&int, d:int
    entry:
      // set to non-bottom.
      d = $const 3
      $store c a
      $ret a
    }

    fn main() -> int {
        let a:int
        entry:
          $ret a
        }
    "#;

    let expected = r#"
    d -> {entry.0, }
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = reaching_defs::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    collapsed_eq!(
        get_post(&result.1, get_block("entry")).to_string().as_str(),
        expected
    );
}

#[test]
fn control_flow() {
    let code = r#"
    fn test() -> int {
    let a:int, b:int, c:int, d:int, dummy:int
    entry:
      $jump begin

    begin:
      a = $copy dummy
      b = $copy dummy
      c = $copy dummy
      $branch a tt ff

    tt:
      b = $copy dummy
      c = $copy dummy
      $jump join

    ff:
      c = $copy dummy
      $jump join

    join:
      d = $copy dummy
      $jump loop_hdr

    loop_hdr:
      $branch d loop exit

    loop:
      d = $arith add d dummy
      $jump loop_hdr

    exit:
      $ret a
    }

    fn main() -> int {
        let a:int
        entry:
          $ret a
        }
    "#;

    let expected_entry = r#"
    "#;

    let expected_begin = r#"
    a -> {begin.0, }
    b -> {begin.1, }
    c -> {begin.2, }
    "#;

    let expected_tt = r#"
    a -> {begin.0, }
    b -> {tt.0, }
    c -> {tt.1, }
    "#;

    let expected_ff = r#"
    a -> {begin.0, }
    b -> {begin.1, }
    c -> {ff.0, }
    "#;

    let expected_join = r#"
    a -> {begin.0, }
    b -> {begin.1, tt.0, }
    c -> {ff.0, tt.1, }
    d -> {join.0, }
    "#;

    let expected_loop_hdr = r#"
    a -> {begin.0, }
    b -> {begin.1, tt.0, }
    c -> {ff.0, tt.1, }
    d -> {join.0, loop.0, }
    "#;

    let expected_loop = r#"
    a -> {begin.0, }
    b -> {begin.1, tt.0, }
    c -> {ff.0, tt.1, }
    d -> {loop.0, }
    "#;

    let expected_exit = r#"
    a -> {begin.0, }
    b -> {begin.1, tt.0, }
    c -> {ff.0, tt.1, }
    d -> {join.0, loop.0, }
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = reaching_defs::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    collapsed_eq!(
        get_post(&result.1, get_block("entry")).to_string().as_str(),
        expected_entry
    );
    collapsed_eq!(
        get_post(&result.1, get_block("begin")).to_string().as_str(),
        expected_begin
    );
    collapsed_eq!(
        get_post(&result.1, get_block("tt")).to_string().as_str(),
        expected_tt
    );
    collapsed_eq!(
        get_post(&result.1, get_block("ff")).to_string().as_str(),
        expected_ff
    );
    collapsed_eq!(
        get_post(&result.1, get_block("join")).to_string().as_str(),
        expected_join
    );
    collapsed_eq!(
        get_post(&result.1, get_block("loop")).to_string().as_str(),
        expected_loop
    );
    collapsed_eq!(
        get_post(&result.1, get_block("loop_hdr"))
            .to_string()
            .as_str(),
        expected_loop_hdr
    );
    collapsed_eq!(
        get_post(&result.1, get_block("exit")).to_string().as_str(),
        expected_exit
    );
}
