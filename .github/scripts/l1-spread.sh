#!/usr/bin/env bash
# L1 spread (temporary): the world's NFL clubs on a round robin, then each
# part made alike. Argument: the world file.
w="$1"
t=$(mktemp -d)/teams.json
run() {
  echo "=== flat: ${1:-none}"
  AFM_FLAT="$1" AFM_AB_WORLD="$w" AFM_TEAMS="$t" target/release/match_check nfl 2976 1 2>&1 \
    | grep -E "^points |^points sd|NFL clubs|clubs' strength|a game's own luck|strength over luck|home edge|favourite wins" || true
}
run ""
for f in "ALL" "QB" "OT,IOL" "WR,TE" "RB" "EDGE,DT" "LB" "CB,S" "STAFF" "CHEM" "ALL;STAFF;CHEM"; do run "$f"; done
echo "=== starters against the typical starter"
AFM_STARTERS=3 AFM_AB_WORLD="$w" AFM_TEAMS="$t" target/release/match_check nfl 992 1 2>&1 | grep -i -A 40 "starters" | head -80 || true
