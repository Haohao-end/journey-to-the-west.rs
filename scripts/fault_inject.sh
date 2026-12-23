#!/usr/bin/env bash
#
# Fault injection for acceptance step 4m — runs in an isolated temp directory.
#
# Usage:
#   bash scripts/fault_inject.sh
#
# Behavior (isolated, no repo modification):
#   1. Record real SHA256 of the formal workspace in the real tree.
#   2. Copy current source to mktemp -d isolated dir (exclude .git, target, etc.).
#   3. cd into temp dir, set independent CARGO_TARGET_DIR.
#   4. Normal doctests must pass first (in isolated copy).
#   5. Inject exactly one fault: Character gets #[derive(Clone)].
#   6. cargo test --doc in isolated copy must FAIL with the exact expected
#      compile_fail diagnostic.
#   7. cd back to the real tree and verify the formal workspace SHA256
#      is unchanged — fault must not leak into the real tree.
#   8. Delete temp dir (trap).

set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

TMPDIR_BASE="$(mktemp -d)"
trap 'rm -rf "$TMPDIR_BASE"' EXIT

# --- Record real SHA256 of the formal workspace BEFORE entering temp dir. ---
export REAL_WORKSPACE="$(pwd)"
SHA256_WORKSPACE_FORMAL="$(shasum -a 256 Cargo.toml Cargo.lock src/world/mod.rs src/world/characters.rs src/lib.rs 2>/dev/null | shasum -a 256 | awk '{print $1}')"

if ! tar -cf - --exclude=.git --exclude=target --exclude=.github --exclude=novel --exclude=original . 2>/dev/null | tar -xf - -C "$TMPDIR_BASE"; then
  echo "ERROR: failed to copy source to isolated dir" >&2
  exit 1
fi

# --- cd into isolated dir; all builds/tests/hashes now operate on the COPY. ---
cd "$TMPDIR_BASE"
export CARGO_TARGET_DIR="$TMPDIR_BASE/target"

# --- Normal doctests must pass in clean isolated state. ---
cargo test --doc || { echo "ERROR: normal doctests fail in clean state" >&2; exit 1; }
echo "NORMAL_DOCTESTS_PASS: cargo test --doc passes in clean isolated state"

# --- Record SHA256 of the isolated copy AFTER injection target (same relative path). ---
SHA256_BEFORE_WORKSPACE="$(shasum -a 256 Cargo.toml Cargo.lock src/world/mod.rs src/world/characters.rs src/lib.rs 2>/dev/null | shasum -a 256 | awk '{print $1}')"

# --- Inject exactly one fault: Character gets #[derive(Clone)]. ---
python3 - <<'PYEOF'
import sys
from pathlib import Path

path = Path("src/world/characters.rs")
content = path.read_text()

old = "pub struct Character {"
new = "#[derive(Clone)]\npub struct Character {"

if old not in content:
    print("ERROR: expected `pub struct Character {` not found in source", file=sys.stderr)
    sys.exit(1)

content = content.replace(old, new)
path.write_text(content)
print("FAULT_INJECTED: Character derives Clone (one fault only)")
PYEOF

# --- Record real SHA256 AFTER injection (isolated copy must differ from before). ---
SHA256_AFTER_WORKSPACE="$(shasum -a 256 Cargo.toml Cargo.lock src/world/mod.rs src/world/characters.rs src/lib.rs 2>/dev/null | shasum -a 256 | awk '{print $1}')"

if [ "$SHA256_BEFORE_WORKSPACE" = "$SHA256_AFTER_WORKSPACE" ]; then
  echo "ERROR: isolated copy unchanged after injection — fault not applied" >&2
  exit 1
fi
echo "SHA256_INJECTED: isolated copy hash differs after injection (real values above)"

# --- Run cargo test --doc in the isolated dir; capture real exit code. ---
set +e
cargo test --doc > "$TMPDIR_BASE/doctest.out" 2>&1
CODE=$?
set -e

if [ "$CODE" -eq 0 ]; then
  echo "ERROR: with Clone, cargo test --doc passes — gate not sensitive!" >&2
  exit 1
fi

# --- Verify the failure is EXACTLY because the compile_fail doctest
#     unexpectedly compiled (doctest failure: "Test compiled successfully,
#     but it's marked `compile_fail`."), not some unrelated error. ---
if grep -q "Test compiled successfully, but it's marked \`compile_fail\`" "$TMPDIR_BASE/doctest.out"; then
  echo "FAULT_DETECTED: compile_fail doctest compiled when it must not (the doctest itself fails)"
else
  echo "ERROR: cargo test --doc failed but output does not match the expected compile_fail doctest failure; false positive possible" >&2
  cat "$TMPDIR_BASE/doctest.out" >&2
  exit 1
fi

# --- cd back to the real tree and verify the formal workspace is unchanged.
# The real tree must NOT have been mutated by the injection — any fault
# leak makes this hash differ from the value recorded before entering the
# isolated dir.
cd "$REAL_WORKSPACE" || exit 1
SHA256_WORKSPACE_AFTER="$(shasum -a 256 Cargo.toml Cargo.lock src/world/mod.rs src/world/characters.rs src/lib.rs 2>/dev/null | shasum -a 256 | awk '{print $1}')"

if [ "$SHA256_WORKSPACE_FORMAL" != "$SHA256_WORKSPACE_AFTER" ]; then
  echo "ERROR: formal workspace SHA256 changed after injection — fault leaked out of isolated dir" >&2
  exit 1
fi
echo "SHA256_FORMAL_UNCHANGED: formal workspace hash consistent before/after injection (real values above)"

echo "TEMP_DIR_CLEANED: $(rm -rf "$TMPDIR_BASE" 2>/dev/null; echo ok)"
