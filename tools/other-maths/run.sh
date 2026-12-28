#!/usr/bin/env bash
# Is the ground the same on a computer whose own maths differs in the last
# digit, as that of Windows does? Asks the test of the stored checksum with
# every answer of the system's maths nudged. If it fails, NUDGE=expf and so on
# tells which function; what shapes the ground is to ask `libm` instead.
# Linux only.
set -eu
cd "$(dirname "$0")/../.."
made="$(mktemp -d)"; trap 'rm -rf "$made"' EXIT
gcc -O2 -fno-builtin -shared -fPIC tools/other-maths/other.c -o "$made/other.so" -ldl -lm
test="$(cargo test --release -p tc-worldgen --test world --no-run 2>&1 | sed -n 's/.*(\(.*world-[0-9a-f]*\)).*/\1/p')"
test="$(realpath "$test")"
cd crates/worldgen
NUDGE="${NUDGE:-all}" LD_PRELOAD="$made/other.so" "$test" world_matches_stored_checksum
