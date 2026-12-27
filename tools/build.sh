#!/usr/bin/env bash
# Where the build of a branch stands, in one line, and the address of its
# Windows download when there is one.
#   tools/build.sh             this branch
#   tools/build.sh main        another
set -u
repo="KeychainofSolomon/TerraCognita"
branch="${1:-$(git rev-parse --abbrev-ref HEAD)}"
run="$(gh api "repos/$repo/actions/runs?branch=$branch&per_page=1" --jq '.workflow_runs[0] | "\(.id) \(.head_sha[0:7]) \(.status) \(.conclusion // "-")"')"
[ -n "$run" ] || { echo "no build of $branch"; exit 1; }
id="${run%% *}"
jobs="$(gh api "repos/$repo/actions/runs/$id/jobs" --jq '[.jobs[] | "\(.name): \(.conclusion // ([.steps[] | select(.status=="in_progress") | .name[0:28]] | join(",")))"] | join("; ")')"
echo "$branch ${run#* } | $jobs"
art="$(gh api "repos/$repo/actions/runs/$id/artifacts" --jq '.artifacts[] | select(.name=="TerraCognita-windows") | .id')"
[ -z "$art" ] || echo "download: https://github.com/$repo/actions/runs/$id/artifacts/$art"
