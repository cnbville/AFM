#!/usr/bin/env bash
# A world build's first look at its machine (world-segment.yml):
#
#     .github/scripts/machine.sh <tries left>
#
# writes go=yes (build here) or go=no (hand the work to the next job) to
# $GITHUB_OUTPUT. GitHub hands out machines with different processors, and
# the processor decides a world's speed. The same 2017 season of a full world
# from the same half-built file (2026-12-27, runs 52024199060 and its twins,
# 52033346936 and 52037197348):
#
#     AMD EPYC 9V45          1,006 and 1,066 s
#     Intel 6975P-C          1,244 to 1,253 s (4 machines)
#     AMD EPYC 9V74          1,297 to 1,310 s (3 machines)
#     Intel 8573C            1,441 and 1,571 s
#     AMD EPYC 7763          1,594 to 1,637 s (5 machines)
#
# Only the processors measured slow are passed over; one nobody has timed is
# taken. The build never loses its place: with no tries left it takes what it
# has, and so it does when the account's machines are nearly all busy, since
# the next job would then wait in line for longer than the slow machine costs.
# Every seed gives the same world on any of them.
set -uo pipefail
SLOW='EPYC 7763|8573C'
tries=${1:-0}
model=$(lscpu | sed -n 's/^Model name: *//p' | head -1)

# GitHub Pro runs 40 jobs at once; move on only with a few places to spare.
BUSY=36

# This repository's jobs on a machine right now, this one among them. Fails
# when GitHub can't be asked. Jobs held back by their own workflow (Full
# tests runs six shards at a time) aren't waiting for a machine, so only the
# running ones count.
running() {
  local ids id k n=0
  ids=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs?status=in_progress&per_page=100" -q '.workflow_runs[].id') || return 1
  for id in $ids; do
    k=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$id/jobs?per_page=100" \
      -q '[.jobs[] | select(.status == "in_progress")] | length') || return 1
    n=$((n + k))
  done
  echo "$n"
}

go=yes
if ! grep -qE "$SLOW" <<<"$model"; then
  why="not a slow one"
elif [ "$tries" -le 0 ]; then
  why="a slow one, and no tries left: it builds here"
elif ! n=$(running); then
  why="a slow one, but GitHub didn't say how busy the account is: it builds here"
elif [ "$n" -ge "$BUSY" ]; then
  why="a slow one, but $n jobs are running and the next job would wait in line: it builds here"
else
  go=no
  why="a slow one: the next job takes over on another machine ($tries tries left)"
fi
echo "go=$go" >> "${GITHUB_OUTPUT:-/dev/null}"
echo "Processor: $model: $why." | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
