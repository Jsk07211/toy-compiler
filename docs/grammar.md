## Expressions
```
exp ::= logical_op (`?` logical_op `:` logical_op)*

logical_op ::= cmp_op ((`and`|`or`) cmp_op)*

cmp_op ::= add_sub ((`==`|`!=`|`<`|`<=`|`>`|`>=`) add_sub)*

add_sub ::= div_mul ((`+`|`-`) div_mul)*

div_mul ::= unop ((`*`|`/`) unop)*

unop ::= ((`-`|`not`))* postfix_op

postfix_op ::= base index*

base ::= id
       | num
       | `nil`
       | `new` type
       | `[` type `;` exp `]`
       | `(` exp `)` 

index ::= `(` LIST (exp) `)`
        | `[` exp `]`                        
        | `.` (id | `*`)
```
- Unary and logical operators are right-associative.
- All other operators are left-associative.

## Statements
```
stmt ::= exp (`=` exp)? `;`
       | `if` exp block (`else` block)?
       | `while` exp block
       | `break` `;`
       | `continue` `;`
       | `return` exp `;`
```

## Types
```
type ::= `int`         # integer type
       | id            # struct type
       | `&` type      # pointer type
       | `[` type `]`  # array type
       | funtype       # function type

funtype ::= `(` LIST(type) `)` `->` type
```

## Everything Else
```
program ::= (struct | extern | function)+

decl ::= id `:` type
struct ::= `struct` id `{` LIST(decl) `}`
extern ::= `extern` id `:` funtype `;`
function ::= `fn` id `(` LIST(decl) `)` `->` type `{` let⋆ stmt⋆ `}`
let ::= `let` LIST(decl) `;`
block ::= `{` stmt⋆ `}`
```

## FIRST and FOLLOW Sets
```
FIRST(exp)
    = FIRST(logical_op)
    = FIRST(cmp_op)
    = FIRST(add_sub)
    = FIRST(div_mul)
    = FIRST(unop) 
    = { `-`, `not`, id, num, `nil`, `new`, `(`, `[` }

FIRST(postfix_op) 
    = FIRST(base) 
    = { id, num, `nil`, `new`, `(`, `[` }

FIRST(index) = { `(`, `[`, `.` }

FIRST(stmt) = { `if`, `while`, `break`, `continue`, `return` } ∪ FIRST(exp)

FIRST(program) 
    = FIRST(struct) ∪ FIRST(extern) ∪ FIRST(function)
    = { `struct`, `extern`, `fn` }

FIRST(decl) = { id }
FIRST(struct) = { `struct` }
FIRST(extern) = { `extern` }
FIRST(function) = { `fn` }
FIRST(let) = { `let` }
FIRST(block) = { `{` }

FIRST(type) = { `int`, id, `&`, `[`, funtype }
FIRST(funtype) = { `(` }
```
```
FOLLOW(exp) = { `)`, `]`, `{`, `=`, `;` }

FOLLOW(logical_op) = { `?`, `:` } ∪ FOLLOW(exp)

FOLLOW(cmp_op) = { `and`, `or` } ∪ FOLLOW(logical_op)

FOLLOW(add_sub) = { `==`, `!=`, `<`, `<=`, `>`, `>=` } ∪ FOLLOW(cmp_op)

FOLLOW(div_mul) = { `+`, `-` } ∪ FOLLOW(add_sub)

FOLLOW(unop)
    = FOLLOW(postfix_op)
    = FOLLOW(index)
    = { `*`, `/` } ∪ FOLLOW(div_mul)

FOLLOW(base) = FIRST(index) ∪ FOLLOW(unop)

FOLLOW(index) = FIRST(index) ∪ FOLLLOW(postfix_op)

FOLLOW(stmt) = { `}` } ∪ FIRST(stmt)
FOLLOW(program) = {}
FOLLOW(decl) = { `}`, `)`, `;` }
FOLLOW(struct) 
    = FOLLOW(extern)
    = FOLLOW(function) 
    = FIRST(struct) ∪ FIRST(extern) ∪ FIRST(function) ∪ FOLLOW(program)
FOLLOW(let) = FIRST(let) ∪ FIRST(stmt) ∪ { `}` }
FOLLOW(block) = { `else` } ∪ FOLLOW(stmt)

FOLLOW(type) = { `]`, `)` } ∪ FOLLOW(decl) ∪ { `;`, `{` } ∪ FOLLOW(funtype)
FOLLOW(funtype) = FOLLOW(type)
```