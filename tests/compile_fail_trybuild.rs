//! Compile-fail gate for `Character`: the negative snippet
//! `tests/compile_fail/clone_tang.rs` (which does `Character::clone()`)
//! must FAIL to compile — that proves `Character` does not implement `Clone`.
//!
//! `trybuild` runs `rustc` against the **real, freshly-built crate** via
//! `--extern`, so a stale `target/` or a stale snippet can never produce a
//! false pass.

use trybuild::TestCases;

#[test]
fn compile_fail_character_not_clone() {
    let t = TestCases::new();
    // Negative test: the snippet must NOT compile; when `Character`
    // accidentally implements `Clone` this test fails (properly, with a
    // real diagnostic) instead of silently passing.
    t.compile_fail("tests/compile_fail/clone_tang.rs");
}
