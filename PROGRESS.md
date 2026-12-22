# PROGRESS.md

## Project State

- **Original text**: `original/pg23962.txt` (Gutenberg pg23962)
  - SHA256: `bd18088ccb70d3164e3a4bc9805a6ea72095d6cc3891e4f172ed0a3d281292bb`
  - Verified: 100/100 chapter headings present. No 陈光蕊 variant.
- **Git HEAD (old)**: `1186b14` (all 100 chapters implemented — recorded before state-transition work)
- **Git HEAD (current)**: see `git log` (post state-transition + new-test + acceptance fixes)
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
- [x] Repo cleaned: internal docs (.research/, AGENTS.md) moved outside the repo
- [x] README AI flavor removed: show, don't tell; no self-praise, no defensive claims
- [x] GitHub description: "Journey to the West, rewritten in Rust. Tang Sanzang no longer implements Clone."
- [x] GitHub topics: Rust, journey-to-the-west,西游记, ownership, chinese-literature

## Full SubAgent Review (10 agents × 10 chapters) — DONE

- [x] All 100 chapters reviewed by 10 parallel subagents
- [x] Real bugs found and fixed: chapter_003 (weight byte-count bug), chapter_026 (fruit count), chapter_069 (location OR-logic bug), chapter_080 (implemented chapter 81's plot instead of chapter 80)
- [x] Removed all `_karmaN` dead variables from all 100 chapter files
- [x] Clippy clean (2 unused-import errors fixed: chapter_014.rs, chapter_083.rs)

## State-Transition & Acceptance Fixes (post-old-HEAD)

- [x] chapter_100.rs: reads real state (81 tribulations + complete team + 长安) before 五圣成真
- [x] chapter_027.rs: real state transitions — 白骨精 three transformations, 识破, death, 悟空被逐
- [x] acceptance.sh: exit-code-based checks, SHA256 compares, chapter-count regex handles 第一〇〇回
- [x] team roster registration at canonical joining chapters (12/14/19/22/25/31)
- [x] dispatcher `?` propagation for chapters returning `Result`
- [x] 9 new continuity tests in tests/chapter_continuity.rs
- [x] PROGRESS.md records old HEAD (`1186b14`); internal progress saved outside the repo

## Engineering Acceptance

- `cargo build` — PASS
- `cargo test --all --all-features` — 21 passed (7 ownership + 5 tribulations + 9 continuity)
- `cargo clippy --all-targets --all-features -- -D warnings` — PASS
- `cargo fmt --all -- --check` — PASS
- `cargo run -- --all` — full book runs to completion
- `cargo run -- --chapter N` — correct chapter dispatch, unimplemented chapters fail properly
- `cargo run -- --list` — lists all 100 original chapter titles
- `bash scripts/acceptance.sh --full` — EXIT=0

## World State Design (prevents "false success" in Chapter 1)

- `WorldState` is not Clone / Copy; Tang Sanzang's `CharacterKind::Human` guarantees uniqueness.
- Each `run_chapter` reads prior state (locations / knowledge / tribulations); Chapter 100's "五圣成真" results from the actual final chapter's plot driven by state accumulated through all previous chapters.
- Chapter 1 uses `assert_eq!(chapter, 1)` to bind the chapter number and prevent dispatcher mis-routing.

## Tribulation Verification

- `Tribulation::canonical_list()` returns 81 standard tribulations.
- Tests assert: count == 81, ordered by chapter, Chapter 37 「身落天河」 and Chapter 50 「赛城扫塔」 mounted correctly.

## Next

- [ ] subAgent parallel review of all 100 chapters (10 agents × 10 chapters)
- [ ] Auto-commit, push GitHub, wait for CI, confirm remote==local
- [ ] Release v1.0.0 after CI passes
- [ ] Final 6-item report: completed / uncompleted / 100-chapter review / 81-tribulations verification / test results / GitHub links
