---
name: num-integer-rattle
description: "Use num-integer-rattle, proved integer division, divisors and roots for Rattle. Use when Rattle code (.rt files) needs division rounded down or up, a remainder with the sign of the divisor, gcd or lcm, the next or previous multiple, an integer square, cube or nth root, or an average without overflow, for any primitive integer type; when porting Rust code that uses the `num-integer` crate; or when a proof has to reason about such results."
license: GPL-3.0-only
---

# num-integer-rattle

The traits `Integer`, `Roots` and `Average`, for `u8` to `u128`, `i8` to `i128`, `usize` and `isize`. Each function's
contract gives the integer of its result, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `num-integer-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/num-integer-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "num_integer_rattle")
   local_path_override(module_name = "num_integer_rattle", path = "../num-integer-rattle")
   ```

3. Add `"@num_integer_rattle//num_integer"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use num_integer::{Average, Integer, Roots};

let (rows, over) = items.div_mod_floor(&width);   // rounded down, `over` has the sign of `width`
let pages = Integer::div_ceil(&count, &per_page);
let g = a.gcd(&b);
let next = t.next_multiple_of(&step);
let side = area.sqrt();
let mid = lo.average_floor(&hi);
```

- Call `div_ceil`, `next_multiple_of` and `prev_multiple_of` as `Integer::div_ceil(&a, &b)`: the integer types have
  methods of the same names, which come first.
- `Integer` asks for `Copy`. A generic function takes `T: Integer`.
- A panic ends the program. Each function says when it may panic, below, so exclude those cases with a `requires`.

## Prove with it

A clause sees a value of an unsigned type as `ℕ` and of a signed type as `ℤ`. The trait's contracts speak of
`Self-Integral.int x`, which is `pos x` for an unsigned type and `x` for a signed one. For a concrete type, state
your contract in those terms, as `example` does: `pos result ≡ gcd_of (pos a) (pos b)` for `u32`.

| Function | Promise | Panics only if |
|:--|:--|:--|
| `div_floor`, `mod_floor`, `div_ceil` | `specs.div_floor a b`, `specs.mod_floor a b`, `specs.div_ceil a b` | `b` is 0, or `-1` with `a` the least value |
| `div_mod_floor`, `div_rem` | the pair of the above, and `specs.quotient`, `specs.remainder` | the same |
| `gcd`, `lcm`, `gcd_lcm` | `specs.gcd_of a b`, `specs.lcm_of a b` | the result is out of range |
| `is_multiple_of`, `is_even`, `is_odd` | `specs.divides b a`, `specs.divides (pos 2) a` | `MIN.is_multiple_of(-1)` |
| `next_multiple_of`, `prev_multiple_of` | `specs.next_multiple a b`, `specs.prev_multiple a b` | `b` is 0, or the result is out of range |
| `nth_root(n)`, `sqrt`, `cbrt` | `specs.IsRoot n a result`, with `n` 2 and 3 | `n` is 0, or `n` is even and `a` negative |
| `average_floor`, `average_ceil` | `div_floor (a + b) 2`, `div_ceil (a + b) 2` | never |

`IsRoot n a r` is `|r|^n ≤ |a| < (|r| + 1)^n`, with `r` of the sign of `a`. The definitions are in
[`num_integer/specs/Lib.antt`](../../num_integer/specs/Lib.antt), and lemmas on them in `num_integer/specs/Lemmas`.
To use them in a contract of your own, import the names in a `ghost { from Rattle.num_integer.specs use ... };` line,
as [`example/src/main.rt`](../../example/src/main.rt) does.

Rattle's own [skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills) say
how to write the proofs.
