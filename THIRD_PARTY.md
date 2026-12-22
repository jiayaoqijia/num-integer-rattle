# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `num-integer`

By The Rust Project Developers, under the [MIT](licenses/num-integer/LICENSE-MIT) or
[Apache-2.0](licenses/num-integer/LICENSE-APACHE) license, as you choose. Its source is at
[rust-num/num-integer](https://github.com/rust-num/num-integer).

| Files | Follow |
|:--|:--|
| `num_integer/src` | The interface of version 0.1.47: the traits, the names, the signatures, and what each function does, with the crate's corrections of Rust's quotient and its averages |

The code inside is new, except where it follows the crate's way to compute: the corrections by one in `div_floor`,
`mod_floor` and `div_ceil`, the averages, and Stein's method for `gcd`. `tests/oracle` and `bench/rust` depend on the
crate, and `cargo` downloads it. No copy of it is in this repository.

## `num_traits`, from num-traits-rattle

The package `num_traits`, with its code, contracts and proofs, is a copy of the one in
[num-traits-rattle](https://github.com/jiayaoqijia/num-traits-rattle), unchanged, by the same authors as this
repository and under the same license. That one follows the interface of the Rust crate `num-traits`, Copyright (c)
2014 The Rust Project Developers, under the [MIT](licenses/num-traits/LICENSE-MIT) or
[Apache-2.0](licenses/num-traits/LICENSE-APACHE) license.

## Lemmas from num-bigint-rattle

Most of `num_integer/specs/Lemmas/Divisors.antt`, the lemmas on the greatest common divisor, is copied from
`lemmas/Divisors.antt` in [num-bigint-rattle](https://github.com/jiayaoqijia/num-bigint-rattle), by the same authors
and under the same license.

## The random numbers of the tests

`tests/vector_test/src/cases.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
