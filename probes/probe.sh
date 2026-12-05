#!/bin/bash
# usage: probe.sh <commit> <test path relative to apps/browser> [subdir]
# Runs one node test file on <commit>^ and <commit>, each in its own worktree,
# and always removes both worktrees. Prints one line per side.
set -u
C="$1"; T="$2"; SUB="${3:-apps/browser}"
W=/Users/darwin/tmp/ardia-proptests.U8Nymx/wt-main
P=/Users/darwin/tmp/ardia-proptests.U8Nymx/p-probe-$C
H=/Users/darwin/tmp/ardia-proptests.U8Nymx/h-probe-$C
cleanup(){ git -C "$W" worktree remove --force "$P" 2>/dev/null; git -C "$W" worktree remove --force "$H" 2>/dev/null; git -C "$W" worktree prune; }
trap cleanup EXIT
cleanup
for side in parent head; do
  if [ "$side" = parent ]; then ref="$C^"; dir="$P"; else ref="$C"; dir="$H"; fi
  if ! git -C "$W" worktree add -q --detach "$dir" "$ref"; then echo "$C $side WORKTREE-FAIL"; continue; fi
  base=$(basename "$T")
  if ! git -C "$W" show "$C:$SUB/$T" > "$dir/$SUB/$(dirname "$T")/$base.probe.mjs" 2>/dev/null; then
    echo "$C $side NO-FILE-AT-COMMIT"; continue
  fi
  ( cd "$dir/$SUB" && timeout 900 node --test --no-warnings "$(dirname "$T")/$base.probe.mjs" > "/tmp/probe_${C}_${side}.log" 2>&1 )
  rc=$?
  echo "$C $side rc=$rc pass=$(grep -E '^ℹ pass' /tmp/probe_${C}_${side}.log | awk '{print $3}') fail=$(grep -E '^ℹ fail' /tmp/probe_${C}_${side}.log | awk '{print $3}') err=$(grep -cE 'ERR_MODULE_NOT_FOUND' /tmp/probe_${C}_${side}.log)"
done
