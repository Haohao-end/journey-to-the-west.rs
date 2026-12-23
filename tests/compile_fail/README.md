# Compile-Fail Tests

These tests are designed to FAIL compilation. They are checked by CI by
attempting to compile them — if they compile successfully, the test suite
reports an error.

## Files

- `clone_tang.rs` — Verifies that `Character` does not implement `Clone`.
  The `Character` type represents a being whose identity is unique;
  cloning would violate world consistency. Tang (唐僧) especially must
  not be cloneable.
- `duplicate_tang.rs` — Verifies that only one `CharacterId::TANG_SANZANG`
  can exist.

## How to run

```bash
# These should FAIL to compile
rustc --edition 2021 tests/compile_fail/clone_tang.rs --crate-type lib
```

If compilation succeeds, the derive was accidentally added — remove it.
