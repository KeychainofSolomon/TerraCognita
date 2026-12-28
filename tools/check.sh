#!/usr/bin/env bash
# The checks before a commit, in one go. Says only what failed.
#   tools/check.sh quick   format, lint as the build has it, the lava's and
#                          gravity's tests, the drawing code, names
#   tools/check.sh full    quick, then every test and the self-test (some
#                          twenty minutes without a graphics card)
# Further words after the first are taken as more tests to run, by name:
#   tools/check.sh quick weather:: heavens::
set -u
cd "$(dirname "$0")/.."
kind="${1:-quick}"; shift || true
bad=0
say() { printf '%-28s %s\n' "$1" "$2"; }
run() { # name, command...
  local name="$1"; shift
  if out="$("$@" 2>&1)"; then say "$name" ok; else say "$name" FAILED; echo "$out" | grep -E "^error|FAILED|panicked|warning: unused|-->" | head -20; bad=1; fi
}
run "format" cargo fmt --all --check
run "lint" cargo clippy --release --locked -q --workspace --all-targets -- -D warnings
run "tests: lava, gravity" cargo test --release -q -p tc-worldgen --lib -- flowing:: running:: pieces:: flows:: gravity:: volcano:: "$@"
run "tests: the world" cargo test --release -q -p tc-worldgen --test world
if command -v gcc >/dev/null; then run "tests: other maths" tools/other-maths/run.sh; fi
run "drawing code" cargo test --release -q -p tc-render
# No name of a person, tool or company in what is about to be committed.
names="$(git diff HEAD | grep '^+' | grep -icE 'clau''de|anthro''pic|tollen''aar')"
if [ "$names" = 0 ]; then say "names" ok; else say "names" "FAILED: $names lines"; bad=1; fi
stray="$(git status --short crates/app/examples crates/worldgen/examples | grep -c '^??')"
[ "$stray" = 0 ] || say "examples" "note: $stray not yet added"
if [ "$kind" = full ]; then
  export TC_TEST_BACKEND="${TC_TEST_BACKEND:-vulkan}" TC_REQUIRE_GPU=1
  run "every test" cargo test --release --locked
  run "build" cargo build --release --locked -q
  if command -v xvfb-run >/dev/null; then show="xvfb-run -a"; else show=""; fi
  if $show ./target/release/terracognita --backend "$TC_TEST_BACKEND" --self-test >/tmp/self-test.log 2>&1 && grep -q "frame 120: finished" /tmp/self-test.log; then say "self-test" ok; else say "self-test" FAILED; tail -3 /tmp/self-test.log; bad=1; fi
fi
exit $bad
