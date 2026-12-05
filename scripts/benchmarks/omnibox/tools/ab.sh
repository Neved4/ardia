#!/bin/bash
# Interleaved A/B: baseline (HEAD copy) and after (worktree). Load is checked before taking the lock, and the lock is held only for one timing.
BENCH=/tmp/ardia-ws.U8Rpup/bench
LOCK=$BENCH/bench.lock
ROUNDS=${ROUNDS:-7}
LOG=/tmp/omnibox-ref-U8/ab.log
load1() { uptime | sed 's/.*load averages*: *//' | awk '{print $1}' | tr -d ','; }
quiet() { awk -v l="$(load1)" 'BEGIN{exit !(l<=12)}'; }
run() { # $1 label, $2 root, $3 outfile
  while true; do
    quiet || { sleep 5; continue; }
    until mkdir "$LOCK" 2>/dev/null; do sleep 2; done
    if quiet; then break; fi
    rmdir "$LOCK"; sleep 5
  done
  echo "load=$(load1) label=$1 $(date +%T)" >> $LOG
  (cd $BENCH && node --no-warnings omnibox-bench.ts "$2" . 2>&1 | grep -E "fixupUrl|resolveInput") > "$3" 2>&1
  cat "$3" >> $LOG
  rmdir "$LOCK"
}
for r in $(seq 1 $ROUNDS); do
  run base /tmp/omnibox-ref-U8 /tmp/omnibox-ref-U8/base.$r
  run after /tmp/ardia-ws.U8Rpup/wt/omnibox/packages/core /tmp/omnibox-ref-U8/after.$r
done
echo DONE >> $LOG
