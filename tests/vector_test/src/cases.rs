// Copyright 2026 The num-integer-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, so what it writes says where they differ. Each side defines `call!(panics, text)`: the
// library's side writes `panic` where `panics` says that a call panics, and the crate's side runs the call and catches
// its panic. So a call that panics on one side only shows up as a line that differs.

use num_integer::{Average, Integer, Roots};

pub const GROUPS: usize = 12;

pub const NAMES: [&str; 12] = ["u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize"];

// The degrees of the roots.
const DEGREES: [u32; 18] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 16, 31, 32, 63, 64, 65, 127, 128, 1000];

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    // A number of 128 bits: all of them, or few, or a product of small ones, so that there are common divisors.
    fn wide(&mut self) -> u128 {
        let kind = self.next() % 4;
        if kind == 0 {
            ((self.next() as u128) << 64) | self.next() as u128
        } else if kind == 1 {
            let bits = self.next() % 128;
            (((self.next() as u128) << 64) | self.next() as u128) >> bits
        } else if kind == 2 {
            let mut x: u128 = 1;
            let count = self.next() % 6;
            let mut k = 0;
            while k < count {
                x = x.wrapping_mul((self.next() % 30 + 1) as u128);
                k += 1;
            }
            x
        } else {
            (self.next() % 1000) as u128
        }
    }
}

// The greatest common divisor of two magnitudes, by Euclid.
fn euclid(a: u128, b: u128) -> u128 {
    let mut x = a;
    let mut y = b;
    while y != 0 {
        let r = x % y;
        x = y;
        y = r;
    }
    x
}

// Whether the least common multiple of two magnitudes is above `max`.
fn lcm_above(a: u128, b: u128, max: u128) -> bool {
    if a == 0 || b == 0 {
        return false;
    }
    match (a / euclid(a, b)).checked_mul(b) {
        Some(l) => l > max,
        None => true,
    }
}

macro_rules! unsigned_group {
    ($T:ty, $name:expr, $seed:expr) => {{
        let mut out: Vec<String> = Vec::new();
        let mut values: Vec<$T> = Vec::new();
        let max = <$T>::MAX;
        let edges: [$T; 12] = [0, 1, 2, 3, 4, 6, 7, 12, max / 2, max / 2 + 1, max - 1, max];
        for v in edges.iter() {
            values.push(*v);
        }
        let mut random = Random { state: $seed };
        let mut k = 0;
        while k < 120 {
            values.push(random.wide() as $T);
            k += 1;
        }
        for &a in values.iter() {
            out.push(format!("{} is_even {} = {}", $name, a, Integer::is_even(&a)));
            out.push(format!("{} is_odd {} = {}", $name, a, Integer::is_odd(&a)));
            out.push(format!("{} sqrt {} = {}", $name, a, call!(false, format!("{}", Roots::sqrt(&a)))));
            out.push(format!("{} cbrt {} = {}", $name, a, call!(false, format!("{}", Roots::cbrt(&a)))));
            for &n in DEGREES.iter() {
                out.push(format!("{} nth_root {} {} = {}", $name, a, n, call!(false, format!("{}", Roots::nth_root(&a, n)))));
            }
        }
        let mut pairs: Vec<($T, $T)> = Vec::new();
        for &a in edges.iter() {
            for &b in edges.iter() {
                pairs.push((a, b));
            }
        }
        let mut k = 0;
        while k < 4000 {
            let a = random.wide() as $T;
            let b = random.wide() as $T;
            pairs.push((a, b));
            k += 1;
        }
        for &(a, b) in pairs.iter() {
            let zero = b == 0;
            let wide_lcm = lcm_above(a as u128, b as u128, max as u128);
            let next_over = !zero && a % b != 0 && a.checked_add(b - a % b).is_none();
            out.push(format!("{} div_floor {} {} = {}", $name, a, b, call!(zero, format!("{}", Integer::div_floor(&a, &b)))));
            out.push(format!("{} mod_floor {} {} = {}", $name, a, b, call!(zero, format!("{}", Integer::mod_floor(&a, &b)))));
            out.push(format!("{} div_ceil {} {} = {}", $name, a, b, call!(zero, format!("{}", Integer::div_ceil(&a, &b)))));
            out.push(format!("{} div_rem {} {} = {}", $name, a, b, call!(zero, {
                let (q, r) = Integer::div_rem(&a, &b);
                format!("{} {}", q, r)
            })));
            out.push(format!("{} div_mod_floor {} {} = {}", $name, a, b, call!(zero, {
                let (q, r) = Integer::div_mod_floor(&a, &b);
                format!("{} {}", q, r)
            })));
            out.push(format!("{} gcd {} {} = {}", $name, a, b, call!(false, format!("{}", Integer::gcd(&a, &b)))));
            out.push(format!("{} lcm {} {} = {}", $name, a, b, call!(wide_lcm, format!("{}", Integer::lcm(&a, &b)))));
            out.push(format!("{} gcd_lcm {} {} = {}", $name, a, b, call!(wide_lcm, {
                let (g, l) = Integer::gcd_lcm(&a, &b);
                format!("{} {}", g, l)
            })));
            out.push(format!("{} is_multiple_of {} {} = {}", $name, a, b, call!(false, format!("{}", Integer::is_multiple_of(&a, &b)))));
            out.push(format!("{} next_multiple_of {} {} = {}", $name, a, b,
                call!(zero || next_over, format!("{}", Integer::next_multiple_of(&a, &b)))));
            out.push(format!("{} prev_multiple_of {} {} = {}", $name, a, b,
                call!(zero, format!("{}", Integer::prev_multiple_of(&a, &b)))));
            out.push(format!("{} average_floor {} {} = {}", $name, a, b, Average::average_floor(&a, &b)));
            out.push(format!("{} average_ceil {} {} = {}", $name, a, b, Average::average_ceil(&a, &b)));
        }
        out
    }};
}

macro_rules! signed_group {
    ($T:ty, $U:ty, $name:expr, $seed:expr) => {{
        let mut out: Vec<String> = Vec::new();
        let mut values: Vec<$T> = Vec::new();
        let max = <$T>::MAX;
        let min = <$T>::MIN;
        let edges: [$T; 20] = [0, 1, 2, 3, 4, 6, 7, 12, -1, -2, -3, -4, -6, -7, -12, max / 2, max - 1, max, min + 1, min];
        for v in edges.iter() {
            values.push(*v);
        }
        let mut random = Random { state: $seed };
        let mut k = 0;
        while k < 120 {
            let x = random.wide() as $T;
            values.push(x);
            k += 1;
        }
        for &a in values.iter() {
            let negative = a < 0;
            out.push(format!("{} is_even {} = {}", $name, a, Integer::is_even(&a)));
            out.push(format!("{} is_odd {} = {}", $name, a, Integer::is_odd(&a)));
            out.push(format!("{} sqrt {} = {}", $name, a, call!(negative, format!("{}", Roots::sqrt(&a)))));
            out.push(format!("{} cbrt {} = {}", $name, a, call!(false, format!("{}", Roots::cbrt(&a)))));
            for &n in DEGREES.iter() {
                // The crate overflows here when overflow is checked, and gives the least value when it isn't, as
                // this library does: see "What is different" in the README.
                if a == min && n == 1 {
                    continue;
                }
                out.push(format!("{} nth_root {} {} = {}", $name, a, n,
                    call!(negative && n % 2 == 0, format!("{}", Roots::nth_root(&a, n)))));
            }
        }
        let mut pairs: Vec<($T, $T)> = Vec::new();
        for &a in edges.iter() {
            for &b in edges.iter() {
                pairs.push((a, b));
            }
        }
        let mut k = 0;
        while k < 4000 {
            let a = random.wide() as $T;
            let b = random.wide() as $T;
            pairs.push((a, b));
            k += 1;
        }
        let top = max as u128;
        for &(a, b) in pairs.iter() {
            let bad = b == 0 || (b == -1 && a == min);
            let ma = a.unsigned_abs() as u128;
            let mb = b.unsigned_abs() as u128;
            let g = euclid(ma, mb);
            let gcd_over = g > top;
            let lcm_over = !(a == 0 && b == 0) && (gcd_over || lcm_above(ma, mb, top));
            // The crate panics here and this library gives 0: see "What is different" in the README.
            let skip_lcm = (a == min && b == 0) || (a == 0 && b == min);
            // The floor remainder, with the sign of `b`, as the crate's `mod_floor` gives it.
            let m: $T = if b == 0 || b == -1 {
                0
            } else {
                let r = a % b;
                if r != 0 && ((r < 0) != (b < 0)) { r + b } else { r }
            };
            let next_over = b != 0 && b != -1 && m != 0 && a.checked_add(b - m).is_none();
            let prev_over = b != 0 && b != -1 && a.checked_sub(m).is_none();
            out.push(format!("{} div_floor {} {} = {}", $name, a, b, call!(bad, format!("{}", Integer::div_floor(&a, &b)))));
            out.push(format!("{} mod_floor {} {} = {}", $name, a, b, call!(bad, format!("{}", Integer::mod_floor(&a, &b)))));
            out.push(format!("{} div_ceil {} {} = {}", $name, a, b, call!(bad, format!("{}", Integer::div_ceil(&a, &b)))));
            out.push(format!("{} div_rem {} {} = {}", $name, a, b, call!(bad, {
                let (q, r) = Integer::div_rem(&a, &b);
                format!("{} {}", q, r)
            })));
            out.push(format!("{} div_mod_floor {} {} = {}", $name, a, b, call!(bad, {
                let (q, r) = Integer::div_mod_floor(&a, &b);
                format!("{} {}", q, r)
            })));
            out.push(format!("{} gcd {} {} = {}", $name, a, b, call!(gcd_over, format!("{}", Integer::gcd(&a, &b)))));
            if !skip_lcm {
                out.push(format!("{} lcm {} {} = {}", $name, a, b, call!(lcm_over, format!("{}", Integer::lcm(&a, &b)))));
                out.push(format!("{} gcd_lcm {} {} = {}", $name, a, b, call!(lcm_over, {
                    let (g, l) = Integer::gcd_lcm(&a, &b);
                    format!("{} {}", g, l)
                })));
            }
            out.push(format!("{} is_multiple_of {} {} = {}", $name, a, b,
                call!(b == -1 && a == min, format!("{}", Integer::is_multiple_of(&a, &b)))));
            out.push(format!("{} next_multiple_of {} {} = {}", $name, a, b,
                call!(b == 0 || next_over, format!("{}", Integer::next_multiple_of(&a, &b)))));
            out.push(format!("{} prev_multiple_of {} {} = {}", $name, a, b,
                call!(b == 0 || prev_over, format!("{}", Integer::prev_multiple_of(&a, &b)))));
            out.push(format!("{} average_floor {} {} = {}", $name, a, b, Average::average_floor(&a, &b)));
            out.push(format!("{} average_ceil {} {} = {}", $name, a, b, Average::average_ceil(&a, &b)));
        }
        out
    }};
}

/// The lines of group `number`, one for each case.
pub fn group(number: usize) -> Vec<String> {
    match number {
        0 => unsigned_group!(u8, "u8", 1),
        1 => unsigned_group!(u16, "u16", 2),
        2 => unsigned_group!(u32, "u32", 3),
        3 => unsigned_group!(u64, "u64", 4),
        4 => unsigned_group!(u128, "u128", 5),
        5 => unsigned_group!(usize, "usize", 6),
        6 => signed_group!(i8, u8, "i8", 7),
        7 => signed_group!(i16, u16, "i16", 8),
        8 => signed_group!(i32, u32, "i32", 9),
        9 => signed_group!(i64, u64, "i64", 10),
        10 => signed_group!(i128, u128, "i128", 11),
        _ => signed_group!(isize, usize, "isize", 12),
    }
}
