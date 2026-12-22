#!/usr/bin/env bash
#
# Fault injection for acceptance step 4m — runs in an isolated temp directory.
#
# Usage:
#   bash scripts/fault_inject.sh [commit-sha]
#
# Behavior:
#   1. Backup the current characters.rs.
#   2. Restore HEAD's characters.rs (pristine pre-fix copy).
#   3. Inject two faults:
#      a) Character gets #[derive(Clone)]
#      b) sun_wukong returns Character instead of SunWukong
#   4. Run cargo test --doc — it must FAIL (gate is sensitive to Clone).
#   5. Restore the original characters.rs from the backup.
#   6. Run cargo clean --lib + CARGO_INCREMENTAL=0 cargo test --doc —
#      must pass, proving the workspace is restored to the clean state.
#
# This script is intentionally self-contained (no nested bash -c) so the
# shell quoting is straightforward.

set -u

TMPDIR_BASE="$(mktemp -d)"
# The isolated copy lives at $TMPDIR_BASE/characters.rs; the backup of the
# real workspace file is at $TMPDIR_BASE/original_characters.rs.
BACKUP="$TMPDIR_BASE/original_characters.rs"
INJECT="$TMPDIR_BASE/inject_fault.py"

trap 'rm -rf "$TMPDIR_BASE"' EXIT

SHA="${1:-HEAD}"
SRC="src/world/characters.rs"

if [ ! -f "$SRC" ]; then
  echo "ERROR: $SRC does not exist in the workspace!" >&2
  exit 1
fi

# Backup the current real workspace file BEFORE any modification.
cp "$SRC" "$BACKUP"
if [ ! -f "$BACKUP" ]; then
  echo "ERROR: backup of $SRC failed!" >&2
  exit 1
fi

# Restore the pristine HEAD version into the workspace (isolated copy).
if ! git archive "$SHA" -- "$SRC" | tar -x -C "$TMPDIR_BASE" 2>/dev/null; then
  echo "ERROR: git archive of $SHA -- $SRC failed!" >&2
  exit 1
fi
if [ ! -f "$TMPDIR_BASE/$SRC" ]; then
  echo "ERROR: extracted file missing!" >&2
  exit 1
fi
cp "$TMPDIR_BASE/$SRC" "$SRC"

# Write the injection script to the isolated dir (double quotes inside, so
# the heredoc and outer shell quoting stay clean).
cat > "$INJECT" <<'PYEOF'
import sys

src = sys.argv[1]
with open(src) as f:
    content = f.read()
content = content.replace("pub struct Character {", "#[derive(Clone)]\npub struct Character {")
content = content.replace("pub fn sun_wukong() -> SunWukong {", "pub fn sun_wukong() -> Character {")
with open(src, "w") as f:
    f.write(content)
PYEOF

# Apply the fault.
python3 "$INJECT" "$SRC"

# Verify the fault actually landed (sanity, before running cargo).
grep -q "#\[derive(Clone)\]" "$SRC" || {
  echo "ERROR: fault injection did not apply #[derive(Clone)]!" >&2
  exit 1
}

# The gate: with Clone, cargo test --doc must FAIL.
if cargo test --doc 2>&1 | grep -qE "test result: ok"; then
  echo "ERROR: with Clone, doctest still passes — gate not sensitive!" >&2
  exit 1
fi
echo "FAULT DETECTED: with Clone, compile_fail doctest fails as expected"

# Restore the real workspace file (never git checkout — avoid overwriting
# uncommitted changes or reverting to a potentially stale HEAD version).
cp "$BACKUP" "$SRC"

# Recompile cleanly to prove the restored source builds and the gate passes.
cargo clean --lib -q 2>/dev/null
CARGO_INCREMENTAL=0 cargo test --doc 2>&1 | grep -qE "test result: ok" || {
  echo "ERROR: after restore, doc test fails!" >&2
  exit 1
}
echo "RESTORED: clean source verified"
