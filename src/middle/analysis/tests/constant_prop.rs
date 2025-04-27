// tests for constant propagation analysis.

use super::*;
use collapse::*;

use crate::middle::{
    analysis::{constant_prop, constant_prop::Env, AbstractEnv, InstId},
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
    let a:int, b:int, c:int, d:int, e:int, f:int, g:int, h:int, i:int, j:int, k:int, l:int, bot:int, _const_1:int, _const_2:int, _const_4:int, _const_0:int
    entry:
     _const_0 = $const 0
     _const_1 = $const 1
     _const_2 = $const 2
     _const_4 = $const 4
      a = $arith add _const_1 _const_1
      b = $arith sub _const_1 _const_1
      c = $arith mul _const_2 _const_2
      d = $arith div _const_4 _const_2
      bot = $arith div _const_2 _const_0
      e = $arith add top _const_1
      f = $arith sub top _const_1
      g = $arith mul _const_1 top
      h = $arith div _const_1 top
      i = $arith add bot _const_1
      j = $arith sub bot _const_1
      k = $arith mul _const_1 bot
      l = $arith div _const_1 bot
      i = $arith add bot top
      j = $arith sub bot top
      k = $arith mul top bot
      l = $arith div top bot
      $ret a
    }

    fn main() -> int {
        let _const_0:int
    entry:
      $ret _const_0
    }
    "#;

    let expected = r#"
    _const_0 -> 0
    _const_1 -> 1
    _const_2 -> 2
    _const_4 -> 4
    a -> 2
    b -> 0
    bot -> -1
    c -> 4
    d -> 2
    e -> Top
    f -> Top
    g -> Top
    h -> Top
    i -> Top
    j -> Top
    k -> Top
    l -> Top
    top -> Top
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = constant_prop::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    for ((bb, n), env) in &result.1 {
        println!("{bb}.{n}:\n{env}");
    }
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
        let _const_0:int
        entry:
          $ret _const_0
        }
    "#;

    let expected = r#"
    a -> 0
    b -> Top
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = constant_prop::analyze(&program, id("test"));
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
        let _const_0:int
        entry:
          $ret _const_0
        }
    "#;

    let expected = r#"
    a -> 0
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = constant_prop::analyze(&program, id("test"));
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
        let _const_0:int
        entry:
          $ret _const_0
        }
    "#;

    let expected = r#"
    a -> 0
    b -> Top
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = constant_prop::analyze(&program, id("test"));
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
      let a:int, b:int, c:int, d:int, e:int, f:int, g:int, h:int, i:int, j:int, k:int, l:int, m:int, n:int, o:int, p:int, q:int, r:int, s:int, t:int, u:int, v:&int, w:&int, bot:int, _const_0:int, _const_1:int, _const_2:int, _const_3:int, _const_4:int
      entry:
        _const_1 = $const 1
        _const_2 = $const 2
        _const_3 = $const 3
        _const_4 = $const 4
        bot = $arith div _const_2 _const_0
        a = $cmp eq _const_1 _const_1
        b = $cmp ne _const_1 _const_1
        c = $cmp lt _const_2 _const_2
        d = $cmp lte _const_2 _const_4
        m = $cmp gt _const_2 _const_4
        n = $cmp gte _const_3 _const_3
        e = $cmp eq top _const_1
        f = $cmp ne top _const_1
        g = $cmp lt _const_1 top
        h = $cmp lte _const_1 top
        o = $cmp gt top _const_4
        p = $cmp gte _const_3 top
        i = $cmp eq bot _const_1
        j = $cmp ne bot _const_1
        k = $cmp lt _const_1 bot
        l = $cmp lte _const_1 bot
        q = $cmp gt bot _const_4
        r = $cmp gte _const_3 bot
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
        let _const_0:int
        entry:
          $ret _const_0
        }
    "#;

    let expected = r#"
    _const_0 -> 0
    _const_1 -> 1
    _const_2 -> 2
    _const_3 -> 3
    _const_4 -> 4
    a -> 1
    b -> 0
    bot -> -1
    c -> 0
    d -> 1
    e -> Top
    f -> Top
    g -> Top
    h -> Top
    i -> Top
    j -> Top
    k -> Top
    l -> Top
    m -> 0
    n -> 1
    o -> Top
    p -> Top
    q -> 0
    r -> 1
    s -> Top
    t -> Top
    top -> Top
    u -> Top
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = constant_prop::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    collapsed_eq!(
        get_post(&result.1, get_block("entry")).to_string().as_str(),
        expected
    );
}

#[test]
fn simple_copy1() {
    let code = r#"
    fn test() -> int {
    let a:int
    entry:
      // set to non-bottom.
      a = $const 10
      a = $const 42
      $ret a
    }

    fn main() -> int {
        let _const_0:int
        entry:
          $ret _const_0
        }
    "#;

    let expected = r#"a -> 42"#;

    let program = code.parse::<Program>().unwrap();

    let result = constant_prop::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    collapsed_eq!(
        get_post(&result.1, get_block("entry")).to_string().as_str(),
        expected
    );
}

#[test]
fn simple_copy2() {
    let code = r#"
    fn test() -> int {
    let a:int, b:int
    entry:
      // set to non-bottom.
      b = $const 42
      a = $copy b
      $ret a
    }

    fn main() -> int {
        let _const_0:int
        entry:
          $ret _const_0
        }
    "#;

    let expected = r#"a -> 42
    b -> 42"#;

    let program = code.parse::<Program>().unwrap();

    let result = constant_prop::analyze(&program, id("test"));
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
    let a:int, b:&int, _const_10:int
    entry:
      // set to non-bottom.
      _const_10 = $const 10
      a = $copy _const_10
      a = $load b
      $ret a
    }

    fn main() -> int {
        let _const_0:int
        entry:
          $ret _const_0
        }
    "#;

    let expected = r#"_const_10 -> 10 a -> Top"#;

    let program = code.parse::<Program>().unwrap();

    let result = constant_prop::analyze(&program, id("test"));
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
    let a:int, b:&int, c:&int, d:int, _const_3:int
    entry:
      // set to non-bottom.
      _const_3 = $const 3
      d = $copy _const_3
      $store c _const_3
      $ret a
    }

    fn main() -> int {
        let _const_0:int
        entry:
          $ret _const_0
        }
    "#;

    let expected = r#"
    _const_3 -> 3
    a -> 0
    d -> 3
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = constant_prop::analyze(&program, id("test"));
    let get_block = |name| &program.functions[&id("test")].body[&id(name)];
    collapsed_eq!(
        get_post(&result.1, get_block("entry")).to_string().as_str(),
        expected
    );
}

#[test]
fn control_flow() {
    let code = r#"
    fn test(top:int) -> int {
    let a:int, b:int, c:int, d:int, _const_1:int
    entry:
      $jump begin

    begin:
      _const_1 = $const 1
      a = $const 1
      b = $const 2
      c = $const 3
      $branch top tt ff

    tt:
      b = $const 4
      c = $const 5
      $jump join

    ff:
      c = $const 6
      $jump join

    join:
      d = $const 7
      $jump loop_hdr

    loop_hdr:
      $branch d loop exit

    loop:
      d = $arith add d _const_1
      $jump loop_hdr

    exit:
      $ret a
    }

    fn main() -> int {
        let _const_0:int
        entry:
          $ret _const_0
        }
    "#;

    let expected_entry = r#"
    _const_1 -> 0
    a -> 0
    b -> 0
    c -> 0
    d -> 0
    top -> Top
    "#;

    let expected_begin = r#"
    _const_1 -> 1
    a -> 1
    b -> 2
    c -> 3
    d -> 0
    top -> Top
    "#;

    let expected_tt = r#"
    _const_1 -> 1
    a -> 1
    b -> 4
    c -> 5
    d -> 0
    top -> Top
    "#;

    let expected_ff = r#"
    _const_1 -> 1
    a -> 1
    b -> 2
    c -> 6
    d -> 0
    top -> Top
    "#;

    let expected_join = r#"
    _const_1 -> 1
    a -> 1
    b -> Top
    c -> Top
    d -> 7
    top -> Top
    "#;

    let expected_loop_hdr = r#"
    _const_1 -> 1
    a -> 1
    b -> Top
    c -> Top
    d -> Top
    top -> Top
    "#;

    let expected_loop = r#"
    _const_1 -> 1
    a -> 1
    b -> Top
    c -> Top
    d -> Top
    top -> Top
    "#;

    let expected_exit = r#"
    _const_1 -> 1
    a -> 1
    b -> Top
    c -> Top
    d -> Top
    top -> Top
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = constant_prop::analyze(&program, id("test"));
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
