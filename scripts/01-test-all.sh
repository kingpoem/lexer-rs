#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

cargo clean
cargo build --quiet

exit_code=0
while IFS= read -r cfile; do
  printf '\n======== %s ========\n' "$cfile"
  if ! cargo run --quiet -- "$cfile"; then
    exit_code=1
  fi
done < <(find test/c-program -name '*.c' -type f | sort)

exit "$exit_code"
