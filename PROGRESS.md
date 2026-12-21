# PROGRESS.md

## Project State

- **Original text**: `original/pg23962.txt` (Gutenberg pg23962)
  - SHA256: `bd18088ccb70d3164e3a4bc9805a6ea72095d6cc3891e4f172ed0a3d281292bb`
  - Verified: 100/100 chapter headings present. No 陈光蕊 variant.
- **Git HEAD**: `bcf11ae` (initial commit with original text)
- **GitHub**: `https://github.com/Haohao-end/journey-to-the-west.rs` (created)

## Completed

- [x] Project skeleton: `Cargo.toml`, `src/lib.rs`, `src/main.rs`, `src/world/`, `src/chapters/`
- [x] World model: characters, tribulations, world state
- [x] CLI: `--help`, `--chapter`, `--all`, `--list`, `--tribulations`
- [x] 100 chapter titles loaded from original text
- [x] 81 tribulations loaded from original text (第九十九回揭谛呈簿)
- [x] README.md / README.en.md / LICENSE / PROGRESS.md
- [x] Chapter 1 source version (src/chapters/chapter_001.rs) — real implementation
- [x] Chapter 1 literary version (novel/chapter_001.md) — real content
- [x] Integration tests: ownership.rs (9), tribulations.rs (5) = 14 tests
- [x] CI: .github/workflows/ci.yml
- [x] acceptance.sh verification script

## In Progress

- [ ] Chapters 2–5 (Phase 3 batch 1)
- [ ] Chapters 6–10
- [ ] ...
- [ ] All 100 chapters (literary + Rust source)

## Completed Tests

- `cargo build` — PASS
- `cargo test` — 14 passed (9 ownership + 5 tribulations)
- `cargo run --all` — currently fails at chapter 2 (unimplemented), which is correct behavior

## Unresolved Issues

- Chapters 2–100 not yet implemented. Currently `cargo run --all` panics at chapter 2, which is correct (no false success).
- Tests updated to reflect current implementation state.

## Next Task

Write chapters 2–5 (literary + Rust source), update `src/chapters/mod.rs` dispatcher, and run acceptance.

## Phase 2 — 第一回完成（2026-12-21）
- [x] 第一回源码版 `src/chapters/chapter_001.rs`（仙石育猴、水帘洞、拜师、龙宫借宝、唐僧不可 Clone、劫难簿）
- [x] 第一回文学版 `novel/chapter_001.md`（完整文学叙事）
- [x] `src/chapters/mod.rs` 的 `run` 分发器（未实现章节明确报错）
- [x] 修正：`Cargo.toml` 包名 vs lib crate 名映射、`main.rs` 导入路径、`fmt` 导入
- [x] 修正：`WATER Curtain Cave` → `WATER_CAVE`、`DRAGON PALACE` → `DRAGON_PALACE`
- [x] 修正：`CharacterId`/`TribulationId` 的 `as_u32()` 方法
- [x] 集成测试：`tests/ownership.rs`（9 个）+ `tests/tribulations.rs`（5 个），共 14 个
- [x] `cargo build`、`cargo test`、`cargo run --chapter 1` 全部通过
- [x] `cargo run --all` 正确拒绝未实现章节（非虚假成功）
- [x] Phase 1 已完成：原文 pg23962、SHA256、81 劫难列表、100 回目
