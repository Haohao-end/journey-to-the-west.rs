# PROGRESS.md

## Project State

- **Original text**: `original/pg23962.txt` (Gutenberg pg23962)
  - SHA256: `bd18088ccb70d3164e3a4bc9805a6ea72095d6cc3891e4f172ed0a3d281292bb`
  - Verified: 100/100 chapter headings present. No 陈光蕊 variant.
- **Git HEAD**: `1186b14` (all 100 chapters implemented)
- **GitHub**: `https://github.com/Haohao-end/journey-to-the-west.rs`

## Completed

- [x] Project skeleton: `Cargo.toml`, `src/lib.rs`, `src/main.rs`, `src/world/`, `src/chapters/`
- [x] World model: characters, tribulations, world state
- [x] CLI: `--help`, `--chapter`, `--all`, `--list`, `--tribulations`
- [x] 100 chapter titles loaded from original text
- [x] 81 tribulations loaded from original text (第九十九回揭谛呈簿)
- [x] README.md / README.en.md / LICENSE / PROGRESS.md
- [x] Chapter 1 source version (src/chapters/chapter_001.rs) — real implementation
- [x] Chapter 1 literary version (novel/chapter_001.md) — real content
- [x] Integration tests: ownership.rs (7), tribulations.rs (5) = 12 tests
- [x] CI: .github/workflows/ci.yml
- [x] acceptance.sh verification script
- [x] Chapters 2–100 Rust source (src/chapters/chapter_002.rs … chapter_100.rs)
- [x] Chapters 2–100 literary versions (novel/chapter_002.md … chapter_100.md)
- [x] `src/chapters/mod.rs` dispatcher: all 100 chapters registered
- [x] `cargo run --all` runs the full book: 全书终。唐僧四眾歷盡八十一難，至西天取得真經。
- [x] All acceptance checks pass: build, clippy, fmt, tests, full run
- [x] Repo cleaned: internal docs (.research/, AGENTS.md) moved to $HOME/.journey-to-the-west-qa/
- [x] README AI flavor removed: show, don't tell; no self-praise, no defensive claims
- [x] GitHub description: "Journey to the West, rewritten in Rust. Tang Sanzang no longer implements Clone."
- [x] GitHub topics: Rust, journey-to-the-west,西游记, ownership, chinese-literature

## Engineering Acceptance

- `cargo build` — PASS
- `cargo test --all --all-features` — 12 passed (7 ownership + 5 tribulations)
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS
- `cargo fmt --all -- --check` — PASS
- `cargo run -- --all` — full book runs to completion
- `cargo run -- --chapter N` — correct chapter dispatch, unimplemented chapters fail properly
- `cargo run -- --list` — lists all 100 original chapter titles

## World State Design (prevents "false success" in Chapter 1)

- `WorldState` is not Clone / Copy; Tang Sanzang's `CharacterKind::Human` guarantees uniqueness.
- Each `run_chapter` reads prior state (locations / knowledge / tribulations); Chapter 100's "五圣成真" results from the actual final chapter's plot driven by state accumulated through all previous chapters.
- Chapter 1 uses `assert_eq!(chapter, 1)` to bind the chapter number and prevent dispatcher mis-routing.

## Tribulation Verification

- `Tribulation::canonical_list()` returns 81 standard tribulations.
- Tests assert: count == 81, ordered by chapter, Chapter 37 「身落天河」 and Chapter 50 「赛城扫塔」 mounted correctly.

## Next

- None for Phase 5/6. All acceptance criteria met.
