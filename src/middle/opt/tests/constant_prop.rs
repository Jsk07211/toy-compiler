use super::super::constant_prop::*;
use crate::middle::lir::*;

// Check if the input program optimizes to the expected output program
fn optimizes_to(input: &str, expected: &str) {
    // parse & sanitize the inputs
    let input = input.parse::<Program>().unwrap();
    let expected = expected.parse::<Program>().unwrap().to_string();

    let actual = constant_prop(input);

    assert_eq!(actual.to_string(), expected);
}

#[test]
fn simple_arith1() {
    optimizes_to(
        r#"
    fn main() -> int {
    let _const_0: int
    entry:
      $ret _const_0
    }
    fn test(top:int) -> int {
    let a:int, b:int, c:int, d:int, e:int, f:int, g:int, h:int, i:int, j:int, k:int, l:int, bot:int, _const_0: int,_const_1: int,_const_2: int,_const_3: int,_const_4: int
    entry:
      _const_0 = $const 0
      _const_1 = $const 1
      _const_2 = $const 2
      _const_3 = $const 3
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
      $ret _const_0
    }
    "#,
        r#"
fn main() -> int {
let _const_0:int

entry:
  _const_0 = $const 0
  $ret _const_0
}

fn test(top:int) -> int {
let _const_0:int, _const_1:int, _const_2:int, _const_3:int, _const_4:int, _const_neg_1:int, _const_neg_2:int, a:int, b:int, bot:int, c:int, d:int, e:int, f:int, g:int, h:int, i:int, j:int, k:int, l:int

entry:
  _const_neg_2 = $const -2
  _const_neg_1 = $const -1
  _const_0 = $const 0
  _const_1 = $const 1
  _const_2 = $const 2
  _const_4 = $const 4
  a = $copy _const_2
  b = $copy _const_0
  c = $copy _const_4
  d = $copy _const_2
  bot = $copy _const_neg_1
  e = $arith add top _const_1
  f = $arith sub top _const_1
  g = $arith mul _const_1 top
  h = $arith div _const_1 top
  i = $copy _const_0
  j = $copy _const_neg_2
  k = $copy _const_neg_1
  l = $copy _const_neg_1
  i = $arith add _const_neg_1 top
  j = $arith sub _const_neg_1 top
  k = $arith mul top _const_neg_1
  l = $arith div top _const_neg_1
  $ret _const_0
}
    "#,
    );
}

#[test]
fn simple_arith2() {
    optimizes_to(
        r#"
    fn test(top:int) -> int {
    let a:int, b:int, c:int, d:int, e:int, f:int, g:int, h:int, i:int, j:int, k:int, l:int, bot:int, _const_0: int,_const_1: int,_const_2: int,_const_3: int,_const_4: int
    entry:
      _const_0 = $const 0
      _const_1 = $const 1
      _const_2 = $const 2
      _const_3 = $const 3
      _const_4 = $const 4
      a = $arith add _const_1 _const_1
      b = $arith sub a _const_4
      a = $arith mul b _const_2
      d = $arith div a _const_3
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
      $ret _const_0
    }

    fn main() -> int {
    let _const_0: int
    entry:
      $ret _const_0
    }
    "#,
        r#"
fn main() -> int {
let _const_0:int

entry:
  _const_0 = $const 0
  $ret _const_0
}

fn test(top:int) -> int {
let _const_0:int, _const_1:int, _const_2:int, _const_3:int, _const_4:int, _const_neg_1:int, _const_neg_2:int, _const_neg_4:int, a:int, b:int, bot:int, c:int, d:int, e:int, f:int, g:int, h:int, i:int, j:int, k:int, l:int

entry:
  _const_neg_4 = $const -4
  _const_neg_2 = $const -2
  _const_neg_1 = $const -1
  _const_0 = $const 0
  _const_1 = $const 1
  _const_2 = $const 2
  a = $copy _const_2
  b = $copy _const_neg_2
  a = $copy _const_neg_4
  d = $copy _const_neg_1
  bot = $copy _const_neg_1
  e = $arith add top _const_1
  f = $arith sub top _const_1
  g = $arith mul _const_1 top
  h = $arith div _const_1 top
  i = $copy _const_0
  j = $copy _const_neg_2
  k = $copy _const_neg_1
  l = $copy _const_neg_1
  i = $arith add _const_neg_1 top
  j = $arith sub _const_neg_1 top
  k = $arith mul top _const_neg_1
  l = $arith div top _const_neg_1
  $ret _const_0
}
    "#,
    );
}
