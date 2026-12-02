#!/usr/bin/env bash
# Builds //... twice from nothing, each in a fresh output base with its own
# empty disk cache, and compares the action digests (the cache keys) and the
# output digests of every action. Identical digests mean a second machine
# would hit the cache for every action the first one wrote.
#
#   scripts/determinism_check.sh [workdir]
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
work="${1:-$(mktemp -d)}"
mkdir -p "$work"
cd "$root"

for run in a b; do
  echo "== build $run (output base $work/ob-$run)"
  bazelisk --output_base="$work/ob-$run" build //... \
    --disk_cache="$work/dc-$run" \
    --execution_log_json_file="$work/exec-$run.json" >"$work/build-$run.log" 2>&1 \
    || { tail -20 "$work/build-$run.log"; exit 1; }
  grep -E 'processes:' "$work/build-$run.log" | tail -1
  bazelisk --output_base="$work/ob-$run" shutdown
  jq -r 'select(.digest != null) | [.targetLabel, .mnemonic, ([.actualOutputs[]?.path] | join(",")), .digest.hash] | @tsv' \
    "$work/exec-$run.json" | sort >"$work/actions-$run.tsv"
  jq -r '.actualOutputs[]? | [.path, .digest.hash] | @tsv' "$work/exec-$run.json" | sort -u >"$work/outputs-$run.tsv"
done

na=$(wc -l <"$work/actions-a.tsv" | tr -d ' ')
nb=$(wc -l <"$work/actions-b.tsv" | tr -d ' ')
echo "actions with digests: a=$na b=$nb"
status=0
if diff -q "$work/actions-a.tsv" "$work/actions-b.tsv" >/dev/null; then
  echo "PASS: all $na action digests identical"
else
  status=1
  echo "FAIL: action digests differ:"
  diff "$work/actions-a.tsv" "$work/actions-b.tsv" | head -20
fi
if diff -q "$work/outputs-a.tsv" "$work/outputs-b.tsv" >/dev/null; then
  echo "PASS: all $(wc -l <"$work/outputs-a.tsv" | tr -d ' ') output digests identical"
else
  status=1
  echo "FAIL: output digests differ:"
  diff "$work/outputs-a.tsv" "$work/outputs-b.tsv" | head -20
fi
exit $status
