#!/bin/bash
# Starts the check app in each mode, asks it to quit as macOS does and reads its log.
app="$PWD/target/debug/quit-check"; fail=0
start() { export QC_MODE=$1 QC_LOG=/tmp/qc-$2.log; rm -f $QC_LOG; "$app" & pid=$!; for _ in $(seq 60); do grep -q "ready\|page up" $QC_LOG 2>/dev/null && break; sleep 0.5; done; sleep 1; }
alive() { kill -0 $pid 2>/dev/null; }
want() { if eval "$2"; then echo "ok   $1"; else echo "FAIL $1"; fail=1; fi; }
gone() { for _ in $(seq 40); do alive || return 0; sleep 0.5; done; return 1; }
for how in dock logout; do
  echo "== $how, yes"; start yes $how-yes
  ./quit $pid $how & sleep 3
  want "still open while it asks" alive
  want "ends on a yes" gone
  cat $QC_LOG; want "clicked, saved, left in order" '[ "$(tail -5 $QC_LOG | tr "\n" ,)" = "asked 1,clicked,saved,answer true,exit event," ]'; wait
  echo "== $how, no"; start no $how-no
  ./quit $pid $how & sleep 14
  want "stays open on a no" alive
  want "said no" 'tail -1 $QC_LOG | grep -q "answer false"'
  ./quit $pid $how & want "asks again, then ends" gone
  cat $QC_LOG; kill -9 $pid 2>/dev/null; wait
done
echo "== page not listening"; start deaf deaf; ./quit $pid dock; want "ends at once" gone; cat $QC_LOG
exit $fail
