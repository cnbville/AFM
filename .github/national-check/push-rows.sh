#!/usr/bin/env bash
# The national reach check's rows (national-check.yml) go to the branch the
# run started on, gzipped, with the build's log: a thread can't download a
# run's artifacts, and a running job's log can't be read.
set -euo pipefail
d="national-out/${GITHUB_RUN_ID}"
mkdir -p "$d"
# A failed build still sends its log; rows only when there are some.
cp build.txt "$d/" || true
if compgen -G "out/*.csv" > /dev/null; then
  cp out/*.csv "$d/"
  gzip -9 "$d"/*.csv
fi
ls -la "$d"
git config user.name national-check
git config user.email national-check@users.noreply.github.com
git add national-out
git commit -q -m "National reach check: run ${GITHUB_RUN_ID}, rows"
for i in 1 2 3 4; do
  git pull -q --rebase origin "$BRANCH" && git push -q origin "HEAD:$BRANCH" && break
  sleep 5
done
