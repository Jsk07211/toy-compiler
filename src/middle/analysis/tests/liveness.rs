// tests for reaching definitions analysis.

use std::collections::BTreeMap as Map;

use super::*;
use collapse::*;

use crate::middle::{
    analysis::{liveness, liveness::Env, InstId},
    lir::*,
};

fn pretty_print(env: &Env) -> String {
    let mut w = BufWriter::new(Vec::new());
    write!(w, "{{").unwrap();
    env.live_defs
        .iter()
        .for_each(|(bb, n)| write!(w, "{bb}.{n}, ").unwrap());
    write!(w, "}}\n").unwrap();

    String::from_utf8(w.into_inner().unwrap()).unwrap()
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
      a = $arith add a dummy
      b = $arith sub b dummy
      c = $arith mul c dummy
      d = $arith div d dummy
      $jump bbdummy

    bbdummy:
      e = $arith add top a
      f = $arith sub top b
      g = $arith mul c top
      h = $arith div dummy top
      i = $arith add bot dummy
      j = $arith sub bot dummy
      k = $arith mul dummy bot
      l = $arith div dummy bot
      i = $arith add bot top
      j = $arith sub bot top
      k = $arith mul top bot
      l = $arith div top bot
      $ret f
    }

    fn main() -> int {
    let x:int
    entry:
      $ret x
    }
    "#;

    let expected = r#"
    {entry.6,
    }
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = liveness::analyze(&program, id("test"));

    collapsed_eq!(pretty_print(&result.0[&id("entry")]).as_str(), expected);
}

#[test]
fn simple_calldir1() {
    let code = r#"
    funptr foo: &(&&int) -> int

    fn test() -> int {
    let a:int, b:int, c:&int, d:&&int
    entry:
      d = $alloc_single &int
      $jump bb1

    bb1:
      b = $call foo(d)
      $jump exit

    exit:
      $ret a
    }

    fn foo(p:&&int) -> int {
    let _const_42:int
    entry:
      $ret _const_42
    }

    fn main() -> int {
    let x:int
        entry:
          $ret x
        }
    "#;

    let expected = r#"
    {entry.0, }
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = liveness::analyze(&program, id("test"));

    collapsed_eq!(pretty_print(&result.0[&id("entry")]).as_str(), expected);
}

#[test]
fn simple_calldir2() {
    let code = r#"
    funptr foo: &(&&int) -> &int

    fn test() -> int {
    let a:int, b:&int, c:&int, d:&&int
    entry:
      $jump bb1

    bb1:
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
    let x:int
        entry:
          $ret x
        }
    "#;

    let expected = r#"
    {}
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = liveness::analyze(&program, id("test"));

    collapsed_eq!(pretty_print(&result.0[&id("entry")]).as_str(), expected);
}

#[test]
fn simple_callext() {
    let code = r#"
    extern foo:(&&int) -> int

    fn test() -> int {
      let a:int, b:int, c:&int, d:&&int
      entry:
        $jump bb1

      bb1:
        b = $call foo(d)
        $ret a
      }

      fn main() -> int {
    let x:int
        entry:
          $ret x
        }
    "#;

    let expected = r#"
    {}
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = liveness::analyze(&program, id("test"));

    collapsed_eq!(pretty_print(&result.0[&id("entry")]).as_str(), expected);
}

#[test]
fn simple_cmp() {
    let code = r#"
    fn test(top:int) -> int {
      let a:int, b:int, c:int, d:int, e:int, f:int, g:int, h:int, i:int, j:int, k:int, l:int, m:int, n:int, o:int, p:int, q:int, r:int, s:int, t:int, u:int, v:&int, w:&int, bot:int, dummy:int
      entry:
        a = $const 0
        b = $const 0
        c = $const 0
        d = $const 0
        bot = $arith div dummy dummy
        $jump bb1
  
      bb1:
        a = $cmp eq a dummy
        b = $cmp ne a dummy
        c = $cmp lt b c
        d = $cmp lte b dummy
        m = $cmp gt b dummy
        n = $cmp gte c c
        e = $cmp eq top a
        f = $cmp ne top a
        g = $cmp lt a top
        h = $cmp lte a top
        o = $cmp gt top dummy
        p = $cmp gte dummy top
        i = $cmp eq bot a
        j = $cmp ne bot a
        k = $cmp lt a bot
        l = $cmp lte a bot
        q = $cmp gt bot dummy
        r = $cmp gte dummy bot
        i = $cmp eq bot top
        j = $cmp ne bot top
        k = $cmp lt top bot
        l = $cmp lte top bot
        s = $cmp gt bot top
        t = $cmp gte top bot
        u = $cmp eq v w
        $ret l
    }

    fn main() -> int {
    let x:int
        entry:
          $ret x
        }
    "#;

    let expected = r#"
    {entry.4,
    }
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = liveness::analyze(&program, id("test"));

    collapsed_eq!(pretty_print(&result.0[&id("entry")]).as_str(), expected);
}

#[test]
fn simple_copy() {
    let code = r#"
    fn test() -> int {
    let a:int
    entry:
      a = $const 5
      $jump bb1

    bb1:
      a = $const 10
      a = $copy a
      $ret a
    }

    fn main() -> int {
    let x:int
        entry:
          $ret x
        }
    "#;

    let expected = r#"{}"#;

    let program = code.parse::<Program>().unwrap();

    let result = liveness::analyze(&program, id("test"));

    collapsed_eq!(pretty_print(&result.0[&id("entry")]).as_str(), expected);
}

#[test]
fn simple_load() {
    let code = r#"
    fn test() -> int {
    let a:int, b:&int
    entry:
      b = $alloc_single int
      a = $const 10
      $jump bb1

    bb1:
      a = $const 10
      a = $load b
      $ret a
    }

    fn main() -> int {
    let x:int
        entry:
          $ret x
        }
    "#;

    let expected = r#"{entry.0, }"#;

    let program = code.parse::<Program>().unwrap();

    let result = liveness::analyze(&program, id("test"));

    collapsed_eq!(pretty_print(&result.0[&id("entry")]).as_str(), expected);
}

#[test]
fn simple_store() {
    let code = r#"
    fn test() -> int {
    let a:int, b:&int, c:&int, d:int
    entry:
      c = $alloc_single int
      d = $const 5
      $jump bb1

    bb1:
      $store c d
      $ret a
    }

    fn main() -> int {
        let x:int
        entry:
          $ret x
        }
    "#;

    let expected = r#"
    {entry.0, entry.1, }
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = liveness::analyze(&program, id("test"));

    println!("result: {:?}", result.0);

    collapsed_eq!(pretty_print(&result.0[&id("entry")]).as_str(), expected);
}

#[test]
fn control_flow() {
    let code = r#"
    fn test() -> int {
    let a:int, b:int, c:int, d:int, dummy:int
    entry:
      $jump begin

    begin:
      a = $const 1
      b = $const 2
      c = $const 3
      $branch a tt ff

    tt:
      b = $const 4
      c = $const 5
      $jump join

    ff:
      c = $copy b
      $jump join

    join:
      d = $copy c
      $jump loop_hdr

    loop_hdr:
      $branch d loop exit

    loop:
      d = $arith add d dummy
      $jump loop_hdr

    exit:
      $ret d
    }

    fn main() -> int {
    let x:int
        entry:
          $ret x
        }
    "#;

    let expected_entry = r#"
    {ff.0, loop.0, tt.1,  }
    "#;

    let expected_begin = r#"
    {begin.1, ff.0, loop.0, tt.1, }
    "#;

    let expected_tt = r#"
    {ff.0, loop.0, tt.1,  }
    "#;

    let expected_ff = r#"
    {ff.0, loop.0, tt.1,  }
    "#;

    let expected_join = r#"
    {join.0, loop.0, }
    "#;

    let expected_loop_hdr = r#"
    {join.0, loop.0, }
    "#;

    let expected_loop = r#"
    {join.0, loop.0, }
    "#;

    let expected_exit = r#"
    {}
    "#;

    let program = code.parse::<Program>().unwrap();

    let result = liveness::analyze(&program, id("test"));
    collapsed_eq!(
        pretty_print(&result.0[&id("entry")]).as_str(),
        expected_entry
    );
    collapsed_eq!(
        pretty_print(&result.0[&id("begin")]).as_str(),
        expected_begin
    );
    collapsed_eq!(pretty_print(&result.0[&id("tt")]).as_str(), expected_tt);
    collapsed_eq!(pretty_print(&result.0[&id("ff")]).as_str(), expected_ff);
    collapsed_eq!(pretty_print(&result.0[&id("join")]).as_str(), expected_join);
    collapsed_eq!(pretty_print(&result.0[&id("loop")]).as_str(), expected_loop);
    collapsed_eq!(
        pretty_print(&result.0[&id("loop_hdr")]).as_str(),
        expected_loop_hdr
    );
    collapsed_eq!(pretty_print(&result.0[&id("exit")]).as_str(), expected_exit);
}

// Test for per-instruction post states
#[test]
fn post_insn() {
    let code = r#"
    fn test() -> int {
    let a:int, b:&int, c:&int, d:int
    entry:
      b = $alloc_single int
      c = $alloc_single int
      d = $const 5
      $store b a
      a = $load c
      $ret a
    }

    fn main() -> int {
    let x:int
        entry:
          $ret x
        }
    "#;

    let entry = id("entry");

    let expected_post_states: Map<InstId, String> = Map::from(
        [
            ((entry.clone(), 0), "{entry.0, }\n"),
            ((entry.clone(), 1), "{entry.0, entry.1, }\n"),
            ((entry.clone(), 2), "{entry.0, entry.1, }\n"),
            ((entry.clone(), 3), "{entry.1, }\n"),
            ((entry.clone(), 4), "{entry.4, }\n"),
            ((entry.clone(), 5), "{}\n"),
        ]
        .map(|(i, s)| (i, s.to_string())),
    );

    let program = code.parse::<Program>().unwrap();

    let result = liveness::analyze(&program, id("test"));
    let actual_post_states = result
        .1
        .into_iter()
        .map(|(i, post)| (i, pretty_print(&post)))
        .collect::<Map<_, _>>();

    assert_eq!(actual_post_states, expected_post_states,);
}
