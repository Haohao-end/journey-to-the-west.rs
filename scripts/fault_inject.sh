#!/usr/bin/env bash
#
# Fault injection for acceptance step 4m — runs in an isolated temp directory.
#
# Usage:
#   bash scripts/fault_inject.sh
#
# Behavior (isolated, no repo modification):
#   1. Copy current source to mktemp -d isolated dir (exclude .git, target, etc.).
#   2. cd into temp dir, set independent CARGO_TARGET_DIR.
#   3. Normal doctests must pass first.
#   4. Inject exactly one fault: Character gets #[derive(Clone)].
#   5. cargo test --doc must FAIL (gate detects Clone).
#   6. Delete temp dir (trap).

set -euo pipefail

# Ensure cargo is available (same PATH as CI/acceptance.sh).
export PATH="$HOME/.cargo/bin:$PATH"

TMPDIR_BASE="$(mktemp -d)"
trap 'rm -rf "$TMPDIR_BASE"' EXIT

# Copy current source to isolated temp dir (exclude .git, target, etc.).
if ! tar -cf - --exclude=.git --exclude=target --exclude=.github --exclude=novel --exclude=original . 2>/dev/null | tar -xf - -C "$TMPDIR_BASE"; then
  echo "ERROR: failed to copy source to isolated dir" >&2
  exit 1
fi
cd "$TMPDIR_BASE"

# Independent cargo target dir.
export CARGO_TARGET_DIR="$TMPDIR_BASE/target"

# 8. Normal doctests must pass first.
cargo test --doc
echo "NORMAL_DOCTESTS_PASS: cargo test --doc passes in clean state"

# 9. Inject exactly one fault: Character gets #[derive(Clone)].
python3 - <<'PYEOF'
import sys

path = "src/world/characters.rs"
with open(path) as f:
    content = f.read()

old = "pub struct Character {"
new = "#[derive(Clone)]\npub struct Character {"

if old not in content:
    print("ERROR: expected `pub struct Character {` not found in source", file=sys.stderr)
    sys.exit(1)

content = content.replace(old, new)

with open(path, "w") as f:
    f.write(content)

print("FAULT_INJECTED: Character derives Clone (one fault only)")
PYEOF

# 10. Run cargo test --doc, capture REAL exit code.
set +e
cargo test --doc > "$TMPDIR_BASE/doctest.out" 2>&1
CODE=$?
set -e

if [ "$CODE" -eq 0 ]; then
  echo "ERROR: with Clone, cargo test --doc passes — gate not sensitive!" >&2
  exit 1
fi

# 11. Verify failure reason: compile_fail snippet compiled successfully.
if grep -q "FAILED" "$TMPDIR_BASE/doctest.out"; then
  echo "FAULT_DETECTED: cargo test --doc fails (exit code=$CODE), compile_fail snippet compiled"
else
  echo "ERROR: unexpected cargo test --doc output" >&2
  cat "$TMPDIR_BASE/doctest.out" >&2
  exit 1
fi

echo "TEMP_DIR_CLEANED: $(rm -rf "$TMPDIR_BASE" 2>/dev/null; echo ok)"
