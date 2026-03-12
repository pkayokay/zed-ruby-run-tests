#!/usr/bin/env bash
# ruby_run_tests.sh — helper script for Zed tasks
#
# Usage:
#   ruby_run_tests.sh run       <file> <worktree_root>
#   ruby_run_tests.sh run-line  <file> <worktree_root> <line>
#   ruby_run_tests.sh toggle    <file> <worktree_root>
#
# Designed to be called from Zed tasks using $ZED_FILE, $ZED_WORKTREE_ROOT,
# and $ZED_ROW template variables.

set -euo pipefail

ACTION="${1:-}"
CURRENT_FILE="${2:-}"
ROOT="${3:-}"
LINE="${4:-}"

if [[ -z "$ACTION" || -z "$CURRENT_FILE" || -z "$ROOT" ]]; then
  echo "ERROR: missing arguments" >&2
  exit 1
fi

# ── Detect test folder ────────────────────────────────────────────────────────
detect_test_folder() {
  if [[ -d "$ROOT/spec" ]]; then
    echo "spec"
  elif [[ -d "$ROOT/test" ]]; then
    echo "test"
  else
    echo "" # unknown
  fi
}

TEST_FOLDER="$(detect_test_folder)"
if [[ -z "$TEST_FOLDER" ]]; then
  echo "ERROR: could not find spec/ or test/ in $ROOT" >&2
  exit 1
fi

SUFFIX="_${TEST_FOLDER}.rb"

# ── Path helpers ──────────────────────────────────────────────────────────────

# Returns the test file path for a given source file.
to_test_path() {
  local file="$1"
  # Make relative to root
  local rel="${file#$ROOT/}"
  # Strip leading app/
  rel="${rel#app/}"
  # Replace .rb with _spec.rb / _test.rb
  local stem="${rel%.rb}"
  echo "$ROOT/$TEST_FOLDER/${stem}${SUFFIX}"
}

# Returns the source file path for a given test file.
to_source_path() {
  local file="$1"
  local rel="${file#$ROOT/$TEST_FOLDER/}"
  # Strip _spec.rb / _test.rb suffix
  local stem="${rel%$SUFFIX}"
  # Add app/ prefix unless it's a lib/ path
  if [[ "$stem" == lib/* ]]; then
    echo "$ROOT/${stem}.rb"
  else
    echo "$ROOT/app/${stem}.rb"
  fi
}

is_test_file() {
  [[ "$1" == *"$SUFFIX" ]]
}

# ── Actions ───────────────────────────────────────────────────────────────────

case "$ACTION" in

  run)
    if is_test_file "$CURRENT_FILE"; then
      TARGET="$CURRENT_FILE"
    else
      TARGET="$(to_test_path "$CURRENT_FILE")"
    fi
    if [[ ! -f "$TARGET" ]]; then
      echo "ERROR: test file not found: $TARGET" >&2
      exit 1
    fi
    cd "$ROOT"
    if [[ "$TEST_FOLDER" == "spec" ]]; then
      exec bundle exec rspec "$TARGET"
    else
      exec bundle exec rails t "$TARGET"
    fi
    ;;

  run-line)
    if ! is_test_file "$CURRENT_FILE"; then
      echo "ERROR: not a test file: $CURRENT_FILE" >&2
      exit 1
    fi
    if [[ -z "$LINE" ]]; then
      echo "ERROR: line number required for run-line" >&2
      exit 1
    fi
    cd "$ROOT"
    if [[ "$TEST_FOLDER" == "spec" ]]; then
      exec bundle exec rspec "${CURRENT_FILE}:${LINE}"
    else
      exec bundle exec rails t "${CURRENT_FILE}:${LINE}"
    fi
    ;;

  toggle)
    if is_test_file "$CURRENT_FILE"; then
      TARGET="$(to_source_path "$CURRENT_FILE")"
    else
      TARGET="$(to_test_path "$CURRENT_FILE")"
    fi
    # Use the Zed CLI to open the file in the editor
    exec zed "$TARGET"
    ;;

  *)
    echo "ERROR: unknown action '$ACTION'" >&2
    echo "Usage: $0 {run|run-line|toggle} <file> <root> [line]" >&2
    exit 1
    ;;

esac
