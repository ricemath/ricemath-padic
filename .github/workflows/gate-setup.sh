#!/usr/bin/env bash
# Fetch what the offline gate needs from the repository. The tools come from the shared gate image.
set -euo pipefail
cd "$(dirname "$0")/../.."
for lock in $(git ls-files '*Cargo.lock'); do
  folder=$(dirname "$lock")
  cargo fetch --locked --manifest-path "$folder/Cargo.toml"
done
# The reference mode of tools/random_check.py needs mpmath 1.3.0; the gate image supplies it.
if [ "$(python3 -c 'import mpmath; print(mpmath.__version__)' 2>/dev/null)" != 1.3.0 ]; then
  printf 'MISSING TOOL: mpmath (version 1.3.0)\n' >&2
  exit 1
fi
