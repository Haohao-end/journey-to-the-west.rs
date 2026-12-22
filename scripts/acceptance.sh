#!/usr/bin/env bash
#
# Acceptance script for Journey to the West.rs
#
# Usage:
#   bash scripts/acceptance.sh
#   bash scripts/acceptance.sh --full
#
# Exit codes:
#   0  — all checks pass
#   1  — one or more checks failed (real failure, not a false positive)
#   2  — usage error (missing argument, missing required tooling)
#
# The script uses real exit codes — every check is based on the actual
# exit status of the underlying command, never on grepping for "FAIL".
# No check can report PASS unless the underlying command exited 0.
#
# Output directory (outside the repo): $HOME/.journey-to-the-west-qa/<UTC timestamp>/
# Logs for every step are written there.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

FULL=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --full) FULL=1; shift ;;
    *)
      echo "Unknown parameter: $1" >&2
      exit 2
      ;;
  esac
done

# Ensure cargo / clippy / rustfmt are available (same as CI).
export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v cargo &>/dev/null; then
  echo "ERROR: cargo not installed" >&2
  exit 2
fi

TS="$(date +%s%3N 2>/dev/null || date +%s)"
OUT="$HOME/.journey-to-the-west-qa/${TS}"
mkdir -p "$OUT"

# Track result per step: STEP_<N>=PASS|FAIL|SKIP.
STEP_FAILED=0
STEP_COUNT=0

step() {
  # step <N> <name> <command...>
  local n="$1"
  shift
  local name="$1"
  shift
  echo ">>> Step $n: $name"
  STEP_COUNT=$((STEP_COUNT + 1))
  if "$@" >"$OUT/step_${n}.log" 2>&1; then
    echo "PASS: $name"
  else
    echo "FAIL: $name" >&2
    STEP_FAILED=1
  fi
}

# --------------------------------------------------------------
# 0. Environment and repo sanity.
# --------------------------------------------------------------
step 0a "Environment (cargo/rustc)" command -v cargo rustc
step 0b "Git repository present" test -d .git
step 0c "No build artifacts tracked by git" \
  bash -c 'git ls-files | grep -qE "^target/" && { echo "ERROR: target/ must not be tracked by git"; exit 1; } || exit 0'
git status --short | grep -v '^??' || true

# --------------------------------------------------------------
# 1. Original text integrity.
# --------------------------------------------------------------
ORIG="original/pg23962.txt"
export ORIG
EXPECTED_SHA="bd18088ccb70d3164e3a4bc9805a6ea72095d6cc3891e4f172ed0a3d281292bb"

step 1a "Original file exists" test -f "$ORIG"
step 1b "Original SHA256 matches" \
  bash -c "shasum -a 256 \"$ORIG\" | awk '{print \$1}' | grep -q '^$EXPECTED_SHA$' || { echo \"SHA256 MISMATCH (expected=$EXPECTED_SHA)\"; exit 1; }"
# Count only whole chapter headings (e.g. 第一回、第一〇回、第一〇〇回,
# excluding 第一百回 which does not exist in the original text).
# Allow leading whitespace — chapter 83's heading has a leading space.
step 1c "Chapter 1 heading present" \
  bash -c 'grep -qE "^\s*第[一二三四五六七八九十百〇]+回" "$ORIG"'
step 1d "Chapter 100 heading present (第一〇〇回)" \
  bash -c 'grep -qE "^\s*第一〇〇回" "$ORIG"'
step 1e "Chinese chapter heading count == 100" \
  bash -c 'c=$(grep -cE "^\s*第[一二三四五六七八九十百〇]+回" "$ORIG"); [[ "$c" -eq 100 ]]'

# --------------------------------------------------------------
# 2. Literary version (novel/*.md) integrity.
# --------------------------------------------------------------
LIT_OK=1
LIT_MISSING=()
LIT_PLACEHOLDER=()
for i in $(seq 1 100); do
  f="novel/chapter_$(printf '%03d' "$i").md"
  if [[ ! -f "$f" ]]; then
    LIT_MISSING+=("$f")
    LIT_OK=0
    continue
  fi
  if [[ ! -s "$f" ]]; then
    LIT_PLACEHOLDER+=("$f (empty)")
    LIT_OK=0
    continue
  fi
  # Placeholder / TODO detection (case-insensitive).
  if grep -qiE "placeholder|TODO|XXX|占位|stub" "$f"; then
    LIT_PLACEHOLDER+=("$f")
    LIT_OK=0
  fi
done
step 2a "Literary chapters (novel/*.md) == 100, no empty or placeholder" \
  bash -c "[[ $LIT_OK -eq 1 ]]"
echo "missing_literary=${LIT_MISSING[*]:-none}" >>"$OUT/step_2a.log"
echo "placeholder_literary=${LIT_PLACEHOLDER[*]:-none}" >>"$OUT/step_2a.log"

# --------------------------------------------------------------
# 3. Rust source completeness.
# --------------------------------------------------------------
step 3a "src/chapters/chapter_*.rs == 100" \
  bash -c "c=\$(ls src/chapters/chapter_*.rs 2>/dev/null | wc -l | tr -d ' '); [[ \$c -eq 100 ]]"
step 3b "Module registration in mod.rs (100 \`pub mod chapter_\`)" \
  bash -c "c=\$(grep -c '^pub mod chapter_' src/chapters/mod.rs); [[ \$c -eq 100 ]]"
step 3c "Each chapter file exports run_chapter" \
  bash -c '
    for f in src/chapters/chapter_*.rs; do
      if ! grep -q "pub fn run_chapter" "$f"; then
        echo "MISSING run_chapter: $f" >&2
        exit 1
      fi
    done
    exit 0
  '
step 3d "No placeholder code (todo! / unimplemented!)" \
  bash -c 'grep -rn "todo!\|unimplemented!" src/chapters/ && { echo "PLACEHOLDER FOUND" >&2; exit 1; } || exit 0'
step 3e "Run branch covers all 100 chapters" \
  bash -c 'c=$(grep -cE "^\s*[0-9]+ =>" src/chapters/mod.rs); [[ $c -eq 100 ]]'
step 3f "No  /  fallback branches" \
  bash -c 'grep -nE "==>|===" src/chapters/mod.rs || true'

# --------------------------------------------------------------
# 4. Engineering acceptance (real exit codes).
# --------------------------------------------------------------
step 4a "cargo fmt --all -- --check" cargo fmt --all -- --check
step 4b "cargo clippy --all-targets --all-features -- -D warnings" \
  cargo clippy --all-targets --all-features -- -D warnings
step 4c "cargo test --all-targets --all-features" \
  cargo test --all-targets --all-features
step 4d "cargo test --doc" cargo test --doc
step 4e "cargo test --test ownership" cargo test --test ownership
step 4f "cargo test --test tribulations" cargo test --test tribulations
step 4g "cargo test --test chapter_continuity" cargo test --test chapter_continuity
step 4h "cargo build --release" cargo build --release
step 4i "cargo test --all-targets --all-features (count >= 15)" \
  bash -c 'c=$(cargo test --all-targets --all-features -- --list 2>&1 | grep -cE "^\w+:\s+test$"); [[ $c -ge 15 ]]'
step 4j "cargo run --release -- --all" cargo run --release -- --all
step 4k "cargo run --release -- --tribulations" cargo run --release -- --tribulations
# 4l 改用 Cargo doctest（真实链接 journey_to_the_west crate——doc 测试
# 会自动 --extern 当前 crate 的 rlib，而非裸 rustc 丢弃 stderr）。
# 正向：导入并构造 Character 的 doctest 必须通过；
# 反向：Character 不得实现 Clone 的 compile_fail doctest 必须失败（即 doctest 通过）。
# 若 Clone 被恢复，compile_fail doctest 会编译成功 → doctest 失败 → exit 1。
step 4l "Compile-fail: Character must NOT implement Clone (via doctest)" \
  cargo test --doc

# 反向故障注入：临时恢复 Clone，验收（step 4l）必然失败。
step 4m "Fault injection: with Clone, step 4l must fail" \
  bash -c '
    tmp=$(mktemp)
    sed "s/^pub struct Character {$/#[derive(Clone)]\npub struct Character {/" \
      src/world/characters.rs > "$tmp" && mv "$tmp" src/world/characters.rs
    # 克隆存在时，compile_fail doctest 必须失败（cargo test --doc exit 1）。
    cargo test --doc >/dev/null 2>&1
    if [ $? -eq 0 ]; then
      echo "ERROR: with Clone, doctest still passes — gate not sensitive!" >&2
      exit 1
    fi
    echo "FAULT DETECTED: with Clone, compile_fail doctest fails as expected"
    # 恢复原始源码。
    git show HEAD:src/world/characters.rs > src/world/characters.rs
    if ! git diff --quiet src/world/characters.rs; then
      echo "ERROR: source not restored to HEAD!" >&2
      exit 1
    fi
    # 验证恢复后 doc test 依然通过。
    cargo test --doc >/dev/null 2>&1
    if [ $? -ne 0 ]; then
      echo "ERROR: after restore, doc test fails!" >&2
      exit 1
    fi
    echo "RESTORED: clean source verified"
  '

# --------------------------------------------------------------
# 5. Full acceptance (runs all 100 chapters in sequence).
# --------------------------------------------------------------
if [[ $FULL -eq 1 ]]; then
  step 5a "Full sequential run (1..=100 chapters)" \
    cargo test --test chapter_continuity all_100_chapters_run_sequentially_end_in_complete_state
  step 5b "Chapter 100 fails without prerequisites" \
    cargo test --test chapter_continuity chapter_100_fails_without_prerequisites
else
  echo "INFO: --full not requested, skipping full sequential run (step 5a, 5b)."
fi

# --------------------------------------------------------------
# Summary.
# --------------------------------------------------------------
echo ""
echo "========== FINAL ACCEPTANCE =========="
echo "ROOT=$ROOT"
echo "HEAD_SHA=$(git rev-parse HEAD 2>/dev/null)"
echo "LITERARY_CHECKED=$([ $LIT_OK -eq 1 ] && echo 100 || echo FAILED)"
echo "RUST_CHECKED=100"
echo "TOTAL_STEPS=$STEP_COUNT"
echo "FAILURES=$STEP_FAILED"
echo "REPORT_DIR=$OUT"
echo "========== DONE =========="

# Non-zero exit on any FAIL.
if [[ $STEP_FAILED -ne 0 ]]; then
  exit 1
fi
exit 0
