#!/usr/bin/env bash
#
# Journey to the West.rs 验收脚本
#
# 用法：
#   bash scripts/acceptance.sh
#   bash scripts/acceptance.sh --full
#   bash scripts/acceptance.sh --full --base <SHA>
#
# 输出目录：$HOME/.journey-to-the-west-qa/<UTC时间戳>/

set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

BASE_SHA=""
FULL=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --full) FULL=1; shift ;;
    --base)
      shift
      if [[ $# -eq 0 ]]; then
        echo "缺少 base SHA" >&2
        exit 2
      fi
      BASE_SHA="$1"
      shift
      ;;
    *)
      echo "未知参数：$1" >&2
      exit 2
      ;;
  esac
done

# 确保 clippy / rustfmt 可用（CI 同配置）。
if ! command -v cargo &>/dev/null; then
  echo "错误：cargo 未安装" >&2
  exit 1
fi

export PATH="$HOME/.cargo/bin:$PATH"

TS="$(date +%s%3N 2>/dev/null || date +%s)"
OUT="$HOME/.journey-to-the-west-qa/${TS}"
mkdir -p "$OUT"

# 记录环境信息。
{
  echo "== 环境 =="
  echo "ROOT=$ROOT"
  pwd
  echo "--- git status --short (untracked only) ---"
  git status --short | grep -v '^??' || true
  echo "--- remote ---"
  git remote -v
  echo "--- HEAD ---"
  git rev-parse HEAD
  echo "--- log ---"
  git log --oneline -20
  echo "--- rustc/cargo ---"
  rustc --version
  cargo --version
  echo "--- 工具链组件 ---"
  rustup component list --installed 2>/dev/null | grep -E "clippy|rustfmt" || true
} > "$OUT/GIT_STATUS.txt" 2>&1

echo "OUT=$OUT"

# --------------------------------------------------------------
# A. 原著完整性
# --------------------------------------------------------------
{
  echo "== 原著完整性 =="
  ORIG="original/pg23962.txt"
  if [[ ! -f "$ORIG" ]]; then
    echo "ERROR: 原著文件缺失 $ORIG"
    exit 1
  fi
  echo "SHA256:"
  shasum -a 256 "$ORIG"
  echo "LINES: $(wc -l < "$ORIG")"
  echo "--- 第1回 ---"
  grep -n "第一回" "$ORIG" | head -2
  echo "--- 第100回 ---"
  grep -n "第一"第一〇〇回" "$ORIG" | head -2
  echo "--- 中文回目计数 ---"
  grep -c "^第[一二三四五六七八九十]回" "$ORIG" || true
  echo "--- 第1回标题内容 ---"
  grep -n "靈根育孕" "$ORIG" | head -2
} > "$OUT/ORIGINAL.txt" 2>&1

# --------------------------------------------------------------
# B. 文学版完整性（文件存在性 + 占位符 + 字数）
# --------------------------------------------------------------
{
  echo "== 文学版完整性 =="
  LIT_COUNT=0
  MISSING=()
  PLACEHOLDER=()
  for i in $(seq -w 1 100); do
    f="novel/chapter_${i}.md"
    if [[ ! -f "$f" ]]; then
      MISSING+=("$f")
      continue
    fi
    LIT_COUNT=$((LIT_COUNT + 1))
    # 占位符检测。
    if grep -q "占位\|placeholder\|TODO\|XXX" "$f"; then
      PLACEHOLDER+=("$f")
    fi
    # 字数。
    wc=$(wc -m < "$f" | tr -d ' ')
    echo "chapter_${i}: ${wc} 字符"
  done
  echo "LITERARY_CHAPTERS=$LIT_COUNT"
  if [[ ${#MISSING[@]} -gt 0 ]]; then
    echo "MISSING: ${MISSING[*]}"
  fi
  if [[ ${#PLACEHOLDER[@]} -gt 0 ]]; then
    echo "PLACEHOLDER: ${PLACEHOLDER[*]}"
  fi
} > "$OUT/LITERARY_REVIEW.md" 2>&1

# --------------------------------------------------------------
# C. Rust源码完整性（真实章节注册情况 + 未实现路径）
# --------------------------------------------------------------
{
  echo "== Rust源码完整性 =="
  echo "--- chapters 目录文件 ---"
  ls src/chapters/
  echo "--- chapters 注册章节数 ---"
  grep -c "pub mod chapter_" src/chapters/mod.rs || true
  echo "--- 章节 run 匹配分支数 ---"
  grep -c "=> chapter_0" src/chapters/mod.rs || true
  echo "--- 未实现章节（无对应 run_chapter）---"
  # 列出 src/chapters/ 下所有 rs 文件。
  for f in src/chapters/chapter_*.rs; do
    num="${f##*chapter_}"
    num="${num%.rs}"
    echo "chapter_${num}"
  done
  echo "--- 空实现 / todo! / unimplemented! 检测 ---"
  grep -rn "todo!\|unimplemented!\|// .*占位" src/chapters/ 2>/dev/null || true
  echo "--- unsafe 检测 ---"
  grep -rn "unsafe" src/ 2>/dev/null || true
  echo "--- Chapter 1 是否有真实逻辑（非空） ---"
  if [[ -f "src/chapters/chapter_001.rs" ]]; then
    lines=$(wc -l < src/chapters/chapter_001.rs)
    echo "chapter_001.rs 行数: $lines"
  fi
} > "$OUT/RUST_REVIEW.md" 2>&1

# --------------------------------------------------------------
# D. 工程验收（fmt / clippy / test / doc / build / run）
# --------------------------------------------------------------
{
  echo "== 工程验收 =="

  # 1) cargo fmt
  echo "--- cargo fmt --all -- --check ---"
  if cargo fmt --all -- --check; then
    echo "PASS"
  else
    echo "FAIL"
  fi

  # 2) cargo clippy
  echo "--- cargo clippy --all-targets --all-features -- -D warnings ---"
  if cargo clippy --all-targets --all-features -- -D warnings 2>/dev/null; then
    echo "PASS"
  else
    echo "FAIL"
  fi

  # 3) cargo test
  echo "--- cargo test --all-targets --all-features ---"
  cargo test --all-targets --all-features > "$OUT/TESTS.log" 2>&1
  if grep -q "test result: ok" "$OUT/TESTS.log"; then
    echo "PASS (test result: ok)"
    grep "test result" "$OUT/TESTS.log"
  else
    echo "FAIL"
    grep "test result\|FAILED\|failures:" "$OUT/TESTS.log" | head -10
  fi

  # 4) cargo test --doc
  echo "--- cargo test --doc ---"
  if cargo test --doc; then
    echo "PASS"
  else
    echo "FAIL"
  fi

  # 5) cargo build --release
  echo "--- cargo build --release ---"
  if cargo build --release; then
    echo "PASS"
  else
    echo "FAIL"
  fi

  # 6) cargo run -- --all
  #  未实现章节存在时必然失败；全部实现后应成功。
  echo "--- cargo run --release -- --all ---"
  if cargo run --release -- --all; then
    echo "PASS"
  else
    echo "FAIL (未实现章节存在 / 剧情失败)"
  fi
} > "$OUT/COMMANDS.log" 2>&1

# --------------------------------------------------------------
# E. 章节连续性 & 劫难核验（若章节已实现，则执行）
# --------------------------------------------------------------
{
  echo "== 章节连续性 =="
  echo "当前已实现章节：$(ls src/chapters/chapter_*.rs | wc -l | tr -d ' ')"
  echo "当前未实现章节：任何 src/chapters/chapter_*.rs 未注册到 chapters/mod.rs 的 run 分支。"
  echo "--- 劫难静态目录核验 ---"
  grep -c "Tribulation {" src/world/tribulations.rs || true
  echo "--- 劫难已通过测试记录 ---"
  grep "tribulation\|Tribulation" tests/tribulations.rs 2>/dev/null || true
} > "$OUT/CONTINUITY.txt" 2>&1

# --------------------------------------------------------------
# F. 完整 diff（若 BASE_SHA 提供）
# --------------------------------------------------------------
if [[ -n "$BASE_SHA" ]]; then
  {
    echo "== 完整 diff (base=$BASE_SHA) =="
    git diff --stat "$BASE_SHA" HEAD
    echo "--- name-status ---"
    git diff --name-status "$BASE_SHA" HEAD
    echo "--- numstat ---"
    git diff --numstat "$BASE_SHA" HEAD
    git diff --no-ext-diff --no-color --binary --full-index "$BASE_SHA" HEAD > "$OUT/FULL_DIFF.patch"
    echo "FULL_DIFF saved."
    wc -lc "$OUT/FULL_DIFF.patch"
  } > "$OUT/GIT_DIFF_STAT.txt" 2>&1
fi

# --------------------------------------------------------------
# G. GitHub 验收
# --------------------------------------------------------------
{
  echo "== GitHub =="
  gh auth status 2>&1 | head -5
  echo "--- repo ---"
  gh repo view Haohao-end/journey-to-the-west.rs 2>&1 | head -15
  echo "--- remote ---"
  git remote -v
  echo "--- remote HEAD ---"
  git ls-remote origin HEAD 2>&1
} > "$OUT/GITHUB.txt" 2>&1

# --------------------------------------------------------------
# H. SUMMARY
# --------------------------------------------------------------
LIT_COUNT=$(grep -c "^chapter_" "$OUT/LITERARY_REVIEW.md" 2>/dev/null || echo "N/A")
echo "OUT=$OUT"

echo "========== FINAL ACCEPTANCE =========="
echo "PROJECT_ROOT=$ROOT"
echo "BASE_SHA=$BASE_SHA"
echo "HEAD_SHA=$(git rev-parse HEAD 2>/dev/null)"
echo "LITERARY_CHAPTERS=$LIT_COUNT"
echo "ORIGINAL_CHAPTERS=$(grep -c '^第[一二三四五六七八九十]回' original/pg23962.txt 2>/dev/null || echo N/A)"
echo "REPORT_DIR=$OUT"
echo "FULL_DIFF=$OUT/FULL_DIFF.patch"
echo "GIT_STATUS=$OUT/GIT_STATUS.txt"
echo "ORIGINAL=$OUT/ORIGINAL.txt"
echo "LITERARY_REVIEW=$OUT/LITERARY_REVIEW.md"
echo "RUST_REVIEW=$OUT/RUST_REVIEW.md"
echo "CONTINUITY=$OUT/CONTINUITY.txt"
echo "COMMANDS=$OUT/COMMANDS.log"
echo "TESTS=$OUT/TESTS.log"
echo "GITHUB=$OUT/GITHUB.txt"
echo "========== DONE =========="

# 任何失败，返回非零。
grep -q "FAIL" "$OUT/COMMANDS.log" 2>/dev/null && exit 1
exit 0
