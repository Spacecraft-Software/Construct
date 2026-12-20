// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Standard §3.2.2 canary: the test build must keep arithmetic overflow
//! checks on. If a profile or `RUSTFLAGS` turns them off, this addition
//! wraps silently and the test fails, instead of every overflow the suite
//! exists to catch passing unnoticed.

#[test]
#[should_panic(expected = "overflow")]
fn overflow_checks_are_on() {
    let max: u8 = std::hint::black_box(u8::MAX);
    let _ = std::hint::black_box(max + 1);
}
