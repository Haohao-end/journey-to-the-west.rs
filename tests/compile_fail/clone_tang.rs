//! Compile-fail test for `Character`.
//!
//! This file is NOT a cargo test. It is a standalone snippet that must
//! FAIL to compile — that is the desired outcome.
//!
//! If `Character` accidentally gains `#[derive(Clone)]`, this file will
//! compile successfully, and CI / `bash scripts/acceptance.sh` will
//! detect it via the negative check below.
// This test verifies that `Character` does not implement `Clone`.
// It must FAIL to compile — that is the desired outcome.
//
// If someone accidentally adds `#[derive(Clone)]` to `Character`,
// this file will no longer fail, and CI will catch it.

use journey_to_the_west::world::Character;

#[test]
fn clone_tang_should_not_compile() {
    let tang = Character::tang_sanzang();
    let _clone = tang.clone();
}
