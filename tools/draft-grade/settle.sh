#!/bin/sh
# Settles what the combined draft grade takes from a world's own classes:
# how far apart the college levels stand (`levels.json`), what each place at a
# position goes for (`places.json`), the typical class (`typical.json`) and
# what a record says of each skill (`skills.json`), all in
# `crates/afm-engine/data/draft_grade/`. Run it whenever player growth, the
# engine or the grade's weights change; the weights themselves stay.
#
#   tools/draft-grade/settle.sh <work folder> <spring world> <summer world> [more spring worlds]
#
# The spring world gives the first draft of a career that starts in January or
# in the spring (it reads the stat book), the summer world plays a season on
# film for every other draft. Worlds are read only. About 3 hours on 4 cores
# with full-size worlds, nearly all of it the filmed season; every step whose
# file is there already is skipped, so a run picks up where it stopped. Needs
# 16 GB of memory and 15 GB of disk. Then: `git diff --stat`, the checks it
# prints, and a commit.
set -eu
[ $# -ge 3 ] || { sed -n '2,20p' "$0"; exit 1; }
work=$1 spring=$2 summer=$3
shift 3
here=$(cd "$(dirname "$0")/../.." && pwd)
data=$here/crates/afm-engine/data/draft_grade
mkdir -p "$work"
export AFM_OPEN=1
build() {
    (cd "$here" && CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
        cargo build --release -p afm-tools --bin grade_check --bin observed_check)
}
bin=$here/target/release
build

# 0. How far the levels below the FCS stand under it, on engine games. Built
# in before the season is filmed, which keeps every team's strength.
[ -s "$work/levels.json" ] || {
    "$bin/grade_check" levels "$work/levels.part" 2000 "$spring" "$summer" "$@" > "$work/levels.txt"
    mv "$work/levels.part" "$work/levels.json"
}
cat "$work/levels.txt"
cp "$work/levels.json" "$data/"
build

# 1. The draft mornings.
books=""
for w in "$spring" "$@"; do
    out=$work/$(basename "$w" .afmworld)-morning.afmworld
    [ -s "$out" ] || { "$bin/observed_check" morning "$w" "$out.part" on > "$out.log" && mv "$out.part" "$out"; }
    books="$books $out"
done
film=$work/$(basename "$summer" .afmworld)-morning.afmworld
[ -s "$film" ] || { AFM_NO_HS=1 "$bin/grade_check" film "$summer" "$film.part" on > "$film.log" && mv "$film.part" "$film"; }

# 2. What a record says of each skill.
# shellcheck disable=SC2086
"$bin/grade_check" skills "$data/skills.json" $books "$film" | tee "$work/skills.txt"

# 3. The prices: every stat-book class by itself, then as one, and the
# filmed class (each run writes all four files and moves only its own two).
folders=""
for m in $books; do
    name=$(basename "$m" .afmworld)
    "$bin/grade_check" market "$m" "$work/$name-prices" 6 > "$work/$name-market.txt"
    folders="$folders $work/$name-prices"
done
# shellcheck disable=SC2086
"$bin/grade_check" average "$work/book" $folders
"$bin/grade_check" market "$film" "$work/film" 6 > "$work/film-market.txt"
cp "$work/book/first_places.json" "$work/book/first_typical.json" "$data/"
cp "$work/film/places.json" "$work/film/typical.json" "$data/"

# Filmed classes swing by position: with a second filmed morning, run
# `market` on it too and `average` the two folders before copying (seeds 661
# and 653 on 2026-12-26: 20 and 31 linebackers a draft on one set of prices).

# 4. The checks: nothing hidden moves anything, and who goes where.
build
for m in $books "$film"; do
    name=$(basename "$m" .afmworld)
    "$bin/grade_check" hidden "$m" 3 > "$work/$name-hidden.txt"
    "$bin/grade_check" picks "$m" 20 > "$work/$name-picks.txt"
    echo "== $name"
    tail -3 "$work/$name-hidden.txt"
    head -22 "$work/$name-picks.txt"
done
