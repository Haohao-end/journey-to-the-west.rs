//! Negative compile snippet: `Character` must NOT implement `Clone`.
//!
//! This file is NOT a cargo test — it is a standalone snippet that must
//! FAIL to compile. It is checked by `tests/compile_fail_trybuild.rs`
//! (via `trybuild`) and by `tests/compile_fail_gate.rs` (fault injection).

use journey_to_the_west::world::Character;

pub fn main() {
    let tang = Character::tang_sanzang();
    let _clone = tang.clone();
}
