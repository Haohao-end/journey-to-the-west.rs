# PROGRESS.md

## Project State

- **Original text**: `original/journey-to-the-west.txt` (Gutenberg pg23962)
  - SHA256: `bd18088ccb70d3164e3a4bc9805a6ea72095d6cc3891e4f172ed0a3d281292bb`
  - Verified: 100/100 chapter headings present. No 陈光蕊 variant.
- **Git HEAD**: `bcf11ae` (initial commit with original text)

## Completed

- [x] Project skeleton: `Cargo.toml`, `src/lib.rs`, `src/main.rs`, `src/world/`, `src/chapters/`
- [x] World model: characters, tribulations, world state
- [x] CLI: `--help`, `--chapter`, `--all`, `--list`, `--tribulations`
- [x] 100 chapter titles loaded from original text
- [x] 81 tribulations loaded from original text (第九十九回揭谛呈簿)
- [x] README.md / README.en.md / LICENSE / PROGRESS.md
- [ ] Chapter 1 literary version (novel/chapter_001.md)
- [ ] Chapter 1 source version (src/chapters/chapter_001.rs) — stub only
- [ ] Tests: ownership.rs, tribulations.rs, compile_fail/
- [ ] CI: .github/workflows/ci.yml
- [ ] All 100 chapters written (novel + src)
- [ ] Engineering acceptance: fmt, clippy, test, doc, build, release, run --all
- [ ] GitHub publish & v1.0.0 release

## Completed Tests

(None yet — chapters not implemented.)

## Unresolved Issues

- Chapter 1 source is a stub; needs real implementation.
- Tests not yet written.
- Chapter files for chapters 2..100 not yet created.

## Next Task

Write real Chapter 1 source (`src/chapters/chapter_001.rs`) and literary
version (`novel/chapter_001.md`), then tests for ownership and tribulations.

## Phase 2 — 第一回完成（2026-12-21）
- [x] 第一回源码版 `src/chapters/chapter_001.rs`（仙石育猴、水帘洞、拜师、龙宫借宝、唐僧不可 Clone、劫难簿）
- [x] 第一回文学版 `novel/chapter_001.md`（完整文学叙事）
- [x] `src/chapters/mod.rs` 的 `run` 分发器
- [x] 修正：`Cargo.toml` 包名 vs lib crate 名映射、`main.rs` 导入路径、`fmt` 导入
- [x] 修正：`WATER Curtain Cave` → `WATER_CAVE`、`DRAGON PALACE` → `DRAGON_PALACE`
- [x] 修正：`CharacterId`/`TribulationId` 的 `as_u32()` 方法
- [x] 集成测试：`tests/ownership.rs`（9 个）+ `tests/tribulations.rs`（5 个），共 14 个
- [x] `cargo build`、`cargo test`、`cargo run --all` 全部通过
- [x] Phase 1 已完成：原文 pg23962、SHA256、81 劫难列表、100 回目

## 下一批：第 2–5 回（Phase 3 第一批）
- [ ] 第 2 回：悟彻菩提真妙理　断魔归本合元神
- [ ] 第 3 回：四海千山皆拱伏　九幽十类尽除名
- [ ] 第 4 回：官封弼马心何足　名注齐天意未宁
- [ ] 第 5 回：乱蟠桃大圣偷丹　反天宫诸神捉怪
- [ ] 每回：`src/chapters/chapter_0XX.rs` + `novel/chapter_0XX.md`
- [ ] 更新 `src/chapters/mod.rs` 的分发器
