# AGENTS.md — journey-to-the-west.rs 多 Agent 开发规范

本项目是《西游记》Rust 重制版（100 回）。10 个 Agent 并行编写第 001—100 回，主 Agent 负责架构、集成、验收。

## 工作区

```
src/chapters/chapter_XXX.rs      # Rust 章节实现（每个 Agent 只写自己的）
novel/chapter_XXX.md             # 白话文/文言文学术版本（每个 Agent 只写自己的）
src/world/                       # 共享世界模型（Agent 禁止修改）
src/main.rs                      # CLI（主 Agent 修改）
tests/                           # 集成测试（主 Agent 修改）
.original/pg23962.txt            # 原著公版文本（只读，用于剧情核验）
```

## 铁律

- 每个 Agent **只能修改分配给它的文件**，禁止修改 `src/world/`、`src/main.rs`、`tests/`、其他 Agent 的文件。
- 章节必须**真实实现原著剧情**，禁止占位符、假数据、硬编码成功。
- 章节接口：`pub fn run_chapter(_chapter: u32, _state: &WorldState, next: &mut WorldState)` —— 不修改 `_state`，通过 `next` 记录知识/地点/劫难。
- 使用 `next.knowledge.push(...)` 记录事实，`next.locations.push(...)` 记录地点，`let _karma = TribulationId::of(N)` 引用劫难 ID（不要修改 `next.tribulations`）。
- 必须满足 `cargo clippy -- -D warnings`、`cargo fmt --check`、`cargo test` 通过。
- 文风要求：文言/白话混合，章回体风格，不可用现代网络用语或机翻腔。

## 世界模型关键接口

见 `src/world/mod.rs` 与 `src/world/characters.rs`：

- `WorldState { pilgrims, tribulations, knowledge, locations }`，`Clone`，通过 `next` 传递。
- `CharacterId`：TANG_SANZANG(0), SUN_WUKONG(1), ZHU_BAJIE(2), SHA_WUJING(3), WHITE_DRAGON(4), GUANYIN(5), REZHI_BUDA(6), LAOMEI(7), TIANZUN(8), RULAI(9), GOLDEN_KONG(10)。
- `Character::tang_sanzang()` / `sun_wukong()` / `zhu_bajie()` / `sha_wujing()` / `white_dragon()`。
- `captured_by(CharacterId)` / `rescued_by(CharacterId)` —— 唐僧被妖怪抓走即所有权转移；被救回后 `faith` 减少。
- `CharacterKind`：Human（唐僧，**不 Clone/Copy**）、Monkey、PigDemon、SandDemon、Dragon、Bodhisattva、Buddha 等。
- `ItemId`：JIN_GU_BANG（金箍棒）、KASAYA（袈裟）、TIANYI_GARABAO（天罡宝钯）、LOTUS_LANTERN（莲花灯笼）、PEARL（还魂珠）、TONGTIAN_JIE（通天诫）、BODHI_SEED（菩提种）、LOTUS_SEAT（莲座）、BANZHANG_SHU（榜文）。
- 劫难簿见 `Tribulation::canonical_list()` —— 81 难，每难给出 chapter/题/简，对应原著第八十九难簿（第九十九回揭谛呈簿）。

## 原著核验

- 原著文本：`original/pg23962.txt`（Project Gutenberg pg23962）。
- 每个 Agent 用 `grep -n "^第 N 回"` 找回目标题，用 `sed` 取对应行区间核对剧情。
- 每个回目的「剧情要点」在 agent 分配任务时给出；Agent 不得自行编造与原著矛盾的情节。

## 验收标准

每个 Agent 完成自己的文件后，由主 Agent 跑：
`cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、`cargo test --all-targets --all-features`、`cargo doc`。
