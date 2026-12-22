<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">num-integer-rattle</h1>

<p align="center">
  <strong>Floor division, divisors and roots of integers, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-num/num-integer"><code>num-integer</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20num--integer%200.1.47-702%2C304%20cases-blue" alt="tested against num-integer 0.1.47: 702,304 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-num/num-integer"><img src="https://img.shields.io/badge/port%20of-num--integer-dea584?logo=rust&amp;logoColor=white" alt="port of: num-integer" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody
> has audited this code.
>
> Every function of the traits `Integer`, `Roots` and `Average` is proved, for all twelve integer types, from
> definitions over the integers. That the results are also those of the Rust crate is only tested. Nothing here is
> constant time, and timing isn't proved: don't use it on secret values where that matters. `binomial`,
> `multinomial`, `IterBinomial` and `extended_gcd` are [missing](#what-is-missing).

`num-integer` adds to Rust's integers what the standard library leaves out: division rounded down and up, the
remainder with the sign of the divisor, the greatest common divisor and the least common multiple, multiples, roots
rounded toward zero, and averages that don't overflow. Here each of them is proved to give the integer that a short
definition gives, for every input of every type, and to panic exactly where the crate does.

```rust
use num_integer::{Average, Integer, Roots};

let (q, r) = (-7i32).div_mod_floor(&3);        // (-3, 2): rounded down, r has the sign of 3
let up = Integer::div_ceil(&-7i32, &3);          // -2
let (g, l) = 84u64.gcd_lcm(&36);                 // (12, 252)
let next = 17u32.next_multiple_of(&5);           // 20
let side = 1000u64.sqrt();                       // 31
let root = (-1000i64).cbrt();                    // -10
let mid = u8::MAX.average_floor(&(u8::MAX - 1)); // 254, with no overflow
```

| Claim | Basis |
|:--|:--|
| Each function gives the integer of its definition, for every input of `u8` to `u128`, `i8` to `i128`, `usize` and `isize` | **Proved** |
| It panics only where its contract says: division by 0, `MIN / -1`, a result out of range, an even root of a negative | **Proved** |
| Nothing reads or writes memory that it shouldn't, and every call ends | **Proved** |
| It gives the same results as the Rust crate, panics included, in 702,304 cases | **Tested** |
| It takes 0.85 to 1.2 times the time the crate takes, but 2.1 times for `cbrt` | **Measured**, on one machine |
| The time of a call doesn't depend on the values | **No**: it does |

The Rust crate is widely used. On 23 December 2026, crates.io counted 994 million downloads of it and 813 crates that
depend on it, among them `num-bigint`, `num-rational` and `chrono`.

## Features

- **Proved from definitions over the integers.** The contracts speak of `ℤ`, by way of `Integral.int` of
  [num-traits-rattle](https://github.com/jiayaoqijia/num-traits-rattle), and not of bits.
- **Floor and ceiling division**: `div_floor`, `mod_floor`, `div_mod_floor`, `div_ceil`, and `div_rem` as Rust
  divides.
- **Divisors**: `gcd` by Stein's binary method, `lcm`, `gcd_lcm`, `is_multiple_of`, `is_even`, `is_odd`.
- **Multiples**: `next_multiple_of` and `prev_multiple_of`.
- **Roots**: `sqrt`, `cbrt` and `nth_root`, rounded toward zero.
- **Averages** without overflow: `average_floor` and `average_ceil`.
- **All twelve primitive types**, and the free functions `gcd`, `lcm`, `div_floor`, `sqrt` and the rest.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it:

```bash
git clone https://github.com/jiayaoqijia/num-integer-rattle.git
cd num-integer-rattle
```

Check every proof, run the example, and compare with the Rust crate:

```bash
bazel build //...
bazel run //example

# Write what the Rust crate gives for each test case. This needs only Rust.
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/num-integer.txt

# Compare the proved program with it
bazel run //tests/vector_test -- $PWD/tests/vectors/num-integer.txt
```

The first build also checks the proofs of Rattle's standard library, which took about fifteen minutes on 8 cores.
This library's own proofs, with those of `num_traits`, take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "num_integer_rattle")
local_path_override(module_name = "num_integer_rattle", path = "../num-integer-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@num_integer_rattle//num_integer",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on these
definitions, from [`num_integer/specs/Lib.antt`](num_integer/specs/Lib.antt). `×` means "and", `|a|` is the
magnitude, and `floor_div` divides by a positive number and rounds down:

```
div_floor a b     = floor_div (a * signum b) |b|           -- rounded down
mod_floor a b     = a - b * div_floor a b                   -- with the sign of b
div_ceil a b      = - div_floor (- a) b                     -- rounded up
gcd_of a b        = gcd |a| |b|                             -- gcd 0 0 = 0
lcm_of a b        = |a| * |b| / gcd |a| |b|                 -- 0 if either is 0
divides d n       = if |d| = 0 then |n| = 0 else |n| % |d| = 0
next_multiple a b = if mod_floor a b = 0 then a else a + (b - mod_floor a b)
prev_multiple a b = a - mod_floor a b
IsRoot n a r      = |r| ^ n ≤ |a| < (|r| + 1) ^ n  ×  r has the sign of a
```

`gcd` is that of the natural numbers in AnTT's library, with its laws. Each function of the trait says that the
integer of its result is that of the definition, for example:

```rust
fn div_floor(&self, other: &Self) -> Self
    ensures { Self-Integral.int result ≡ specs.div_floor (Self-Integral.int self.now) (Self-Integral.int other.now) };

fn nth_root(&self, n: u32) -> Self
    ensures { specs.IsRoot n (Self-Integral.int self.now) (Self-Integral.int result) };
```

and each type's function adds when it may panic, such as for `i32`:

```rust
fn div_floor(&self, other: &i32) -> i32
    panics_only_if { ¬ specs.CanDivide true 32 self.now other.now }  -- other is 0, or -1 and self is MIN

fn lcm(&self, other: &i32) -> i32
    panics_only_if { ¬ specs.Fits true 32 (specs.lcm_of self.now other.now) }
```

```mermaid
flowchart LR
    src["<b>num_integer/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>num_integer/specs</b><br/>definitions over ℤ"] --> rattle
    traits["<b>num_traits</b><br/>Integral, proved"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>num_integer/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise | Panics only if |
|:--|:--|:--|
| `div_floor`, `mod_floor`, `div_mod_floor`, `div_ceil`, `div_rem` | The definitions above, and Rust's `/` and `%` | `other` is 0, or -1 with `self` the least value |
| `gcd` | `gcd_of`, never negative | the result is out of range: `gcd(MIN, 0)`, `gcd(MIN, MIN)` |
| `lcm`, `gcd_lcm` | `lcm_of`, and `gcd_of` | the result is out of range |
| `is_multiple_of`, `is_even`, `is_odd` | `divides` | `MIN.is_multiple_of(-1)`, as `%` in Rust |
| `next_multiple_of`, `prev_multiple_of` | `next_multiple`, `prev_multiple`; `self` when `other` is -1 | `other` is 0, or the result is out of range |
| `sqrt`, `cbrt`, `nth_root` | `IsRoot` | `n` is 0; an even root of a negative |
| `average_floor`, `average_ceil` | `(a + b) / 2`, rounded down or up, as integers | never |

The free functions have the same contracts. The helpers have their own: `gcd_u64` and `gcd_u128` give `gcd a b` by
Stein's method, with an invariant that `gcd m n * 2^min(i, j)` stays that of the input, and `root_u64` and
`root_u128` find the root one bit at a time, with an invariant that `root ^ n ≤ x < (root + 2^place) ^ n`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: those in [`num_integer/src`](num_integer/src) and the definitions in
  [`num_integer/specs/Lib.antt`](num_integer/specs/Lib.antt), about 60 lines.
- **`Integral.int`** of `num_traits`, which says which integer a value of each type is. It comes, with its proofs,
  from num-traits-rattle.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `num_integer` | 626 | 167 | 1,167 |
| `num_traits`, from [num-traits-rattle](https://github.com/jiayaoqijia/num-traits-rattle) | 1,540 | 632 | 1,033 |

The lemmas on divisors came from the port of `num-bigint`. Most of the proof is about Stein's method, where each
step drops factors of 2 that the two numbers don't share, and about the root, where each bit that is tried keeps the
root within a window that halves. The signed functions needed lemmas on rounding: that the crate's correction of
Rust's quotient by one gives the quotient rounded down.

## Design

Each function is written once in a macro, for the unsigned and for the signed types, as in the crate. Two helpers
of 64 and 128 bits do the work of `gcd` and of the roots for all the types: a smaller type is widened to them, and the
result is narrowed back with a cast that is proved to fit.

## API

| Part | Available |
|:--|:--|
| `Integer` | `div_floor`, `mod_floor`, `div_mod_floor`, `div_ceil`, `gcd`, `lcm`, `gcd_lcm`, `is_multiple_of`, `is_even`, `is_odd`, `div_rem`, `next_multiple_of`, `prev_multiple_of` |
| `Roots` | `nth_root`, `sqrt`, `cbrt` |
| `Average` | `average_floor`, `average_ceil` |
| Free functions | `div_rem`, `div_floor`, `mod_floor`, `div_mod_floor`, `div_ceil`, `gcd`, `lcm`, `gcd_lcm`, `sqrt`, `cbrt`, `nth_root`, `average_floor`, `average_ceil` |
| Types | `u8`, `u16`, `u32`, `u64`, `u128`, `usize`, `i8`, `i16`, `i32`, `i64`, `i128`, `isize` |

### What is missing

- `binomial`, `multinomial` and `IterBinomial`.
- `extended_gcd`, `extended_gcd_lcm` and `ExtendedGcd`.
- `Integer::dec` and `Integer::inc`.
- The implementations for big integers, which live in `num-bigint`.
- A `no_std` build, and `i128` behind a feature: here it is always there.

### What is different

- `Integer` asks for `Copy`, where the crate asks for `Sized + Num + PartialOrd + Ord + Eq`. Every type here is
  `Copy`.
- A panic ends the program, as Rattle's panics do. The crate unwinds.
- Where the crate overflows only in a debug build, this library gives the right answer: `lcm(MIN, 0)` is 0, and
  `MIN.nth_root(1)` is `MIN`. The crate panics for both when overflow is checked. The test leaves these out.
- Where the crate overflows silently in a release build, such as an `lcm` out of range, this library always panics.
  The test compares with the crate built with overflow checks.

## Use it with an AI model

[`skills/num-integer-rattle`](skills/num-integer-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/num-integer-rattle
/plugin install num-integer-rattle@num-integer-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/num-integer-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Split a list of items into pages of a given size, and prove that the number of pages is the quotient rounded up.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`num_integer/src`](num_integer/src) | The code, with its contracts |
| [`num_integer/specs`](num_integer/specs) | The definitions, and lemmas on divisors, rounding and powers |
| [`num_integer/proofs`](num_integer/proofs) | The proofs |
| [`num_traits`](num_traits) | `Integral` and the other traits, with their proofs, from num-traits-rattle |
| [`example`](example) | Division, a square and a gcd, with contracts, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives |
| [`tests/vector_test`](tests/vector_test) | The test cases, and the proved program that compares |
| [`bench`](bench) | The benchmarks, here and in Rust |
| [`tools`](tools) | The script that writes the answers shared by the twelve types |

## Tests

The same [source](tests/vector_test/src/cases.rs) is compiled with the Rust crate and with this library. It goes over
702,304 cases and writes a line about each, and the proved program compares its lines with those of the Rust crate
0.1.47, built with overflow checks. A call that panics writes `panic`: the crate's side catches the panic, and this
library's side writes `panic` where its contract says that the call panics, so a panic on one side only is a line that
differs. For each of the twelve types:

- 132 or 140 numbers, the edges (0, 1, 2, -1, `MIN`, `MAX` and their neighbours, and small numbers with common
  divisors) and random ones, with `is_even`, `is_odd`, `sqrt`, `cbrt`, and `nth_root` of 18 degrees from 1 to 1,000
- 4,144 or 4,400 pairs, every two edges and random ones, with the thirteen functions of two numbers

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Planted bugs</b></summary>

Each bug below was put into the code, one at a time, and the build refused it: a contract goal stayed open, or a
proof failed over the values that the bug changes. The originals pass again after each one.

| Function | Bug | How the build refused it |
|---|---|---|
| `div_floor` | rounds up when the signs differ | a proof fails over values |
| `mod_floor` | takes the sign of `self` | a proof fails over values |
| `div_ceil` | adds one when the signs differ | a proof fails over values |
| `div_mod_floor` | forgets to move the remainder | a proof fails over values |
| `lcm` | multiplies by `other`, not by `other / gcd` | goals left open |
| `next_multiple_of` | adds `other`, not the rest | goals left open |
| `prev_multiple_of` | adds the remainder rounded down | goals left open |
| `average_floor` | adds one when either is odd | goals left open |
| `average_ceil` | adds one only when both are odd | goals left open |
| `gcd` | takes one step of the loop the wrong way | a proof fails over values |
| `gcd` | forgets the common factors of 2 | goals left open |
| `is_multiple_of` | says that everything is a multiple of 0 | goals left open |
| `is_even` | tests an unsigned number for odd | goals left open |
| `nth_root` | an odd root of a negative number forgets the sign | goals left open |
| `nth_root` | the power test lets a power one above `x` through | a proof fails over values |

</details>

## Benchmarks

Best of 7 runs, nanoseconds a call, on one x86-64 Linux machine. The Rust crate is built with LTO and one codegen unit,
and once more with AVX2.

| Operation | This port | Rust | Rust, AVX2 |
|---|---:|---:|---:|
| `gcd`, u64 | 194 | 200 | 214 |
| `gcd`, u128 | 485 | 515 | 522 |
| `lcm`, u32 | 58.7 | 68.6 | 66.1 |
| `div_floor`, i64 | 13.5 | 13.3 | 13.4 |
| `mod_floor`, i64 | 12.7 | 13.8 | 13.8 |
| `div_ceil`, i64 | 13.5 | 13.4 | 13.3 |
| `sqrt`, u64 | 16.3 | 18.9 | 19.3 |
| `cbrt`, u64 | 115 | 55.6 | 55.5 |
| `nth_root`, u64, 5 | 51.4 | 53.8 | 52.1 |
| `average_floor`, u64 | 2.05 | 1.69 | 1.68 |

`cargo run --release --manifest-path bench/rust/Cargo.toml` and `bazel run //bench` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `num-integer` there.

### Why does `Integer` need `Copy`?

A generic function in Rattle has to say what happens to a value that goes out of scope. All the types here are
`Copy`, so that is the simplest bound.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //num_integer:num_integer.dev` is faster than a build and
lists the goals that are open, but it gives no verdict. The answers that are the same for each type are written by
[`tools/impl_proofs.py`](tools/impl_proofs.py).

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/num-integer-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

num-integer-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`num-integer`](https://github.com/rust-num/num-integer), which is under the MIT or Apache-2.0
license, as you choose. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from
where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
