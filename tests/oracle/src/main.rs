// Copyright 2026 The num-integer-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `num-integer` 0.1.47 gives for each case of `tests/vector_test/src/cases.rs`, one line
//! for each case. A call that panics gives `panic`.

use std::io::Write;

// Runs the call, and catches its panic.
macro_rules! call {
    ($panics:expr, $text:expr) => {{
        let _ = $panics;
        match std::panic::catch_unwind(|| $text) {
            Ok(text) => text,
            Err(_) => "panic".to_string(),
        }
    }};
}

#[path = "../../vector_test/src/cases.rs"]
mod cases;

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{}", line).unwrap();
        }
    }
}
