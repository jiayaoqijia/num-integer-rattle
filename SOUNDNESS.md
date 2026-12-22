# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function gives the integer of its definition.** For every input of each of the twelve types, the integer of
the result, `Integral.int` of [`num_traits`](num_traits), is that of the definitions in
[`num_integer/specs/Lib.antt`](num_integer/specs/Lib.antt): `div_floor`, `mod_floor`, `div_ceil`, Rust's `quotient`
and `remainder`, `gcd_of`, `lcm_of`, `divides`, `next_multiple`, `prev_multiple` and `IsRoot`, and the average
rounded down or up. The contracts are on the traits `Integer`, `Roots` and `Average`, so a generic caller can use them.

**It panics only where its contract says.** Each type's function has a `panics_only_if`: division by 0, `MIN / -1`, a
gcd or lcm or multiple out of range, `MIN.is_multiple_of(-1)`, a root of degree 0 or an even root of a negative. A
caller that excludes these gets no panic.

**Everything ends.** The loops of Stein's method and of the roots have measures.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, overflows where Rust would panic, or
uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| **Does a call take the same time for every value?** | **No.** Nothing about time is proved, and the loops of `gcd` and of the roots run longer for some values. Don't use it on secret values where timing matters |
| Does it behave as the Rust crate does? | 702,304 cases give the same results, panics included. The contracts say nothing of the crate. Two cases where the crate overflows only when overflow is checked are left out, as the README says |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** About 60 lines in `num_integer/specs/Lib.antt`, written by hand, and `Integral.int` in
  `num_traits`. `gcd` and its laws are those of AnTT's library.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions** of what that form means, the logic, and the contracts of the standard library, such as those of
  `trailing_zeros`, `isqrt` and `checked_mul`.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
