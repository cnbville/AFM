#!/usr/bin/env bash
# Makes a build's patches, so an installed copy downloads only what changed
# (crates/afm-patch; 2026-12-09). Run by mac-patches.yml once a run of the Mac
# app workflow has put its build on its own release (app-<run>).
#
# The whole update is one archive with the program for both chips (122 MB),
# though one build changes a few MB of it and a Mac runs only its own chip's
# half. For each chip this makes:
#   - the build's update archive for that chip: the app with only that chip's
#     program, packed without compression (afm_patch target), signed with the
#     update key like the whole one. It is never uploaded: each copy rebuilds
#     it from its own program and a patch, and the updater checks its
#     signature before it installs it;
#   - a patch to it from each of the last builds (afm_patch make, which checks
#     each one by rebuilding the archive with the app's own code): about 4 MB
#     from the build before, 6 to 7 MB from a day and a half before.
# The patches go on the build's release, then its latest.json gets their list
# under "afm_patches" (the format is in crates/afm-patch/src/lib.rs), and
# mac-publish.sh puts that latest.json on the downloads page if the page shows
# the build. Nothing depends on it: a copy that finds no patch for itself
# downloads the whole app as before.
#
# Needs: REPO (owner/name of the AFM repository), RUN (this build's run
# number), GH_TOKEN, TAURI_SIGNING_PRIVATE_KEY (and its password, usually
# empty, in TAURI_SIGNING_PRIVATE_KEY_PASSWORD), AFM_PATCH (the afm_patch
# program). Optional: SOURCES (how many earlier builds, 8), PARALLEL (patches
# made at once, 3), AGAIN=1 (make them again when the build has them),
# WORLDS_REPO, WORK (the folder to work in). CHECK=1 only says whether there
# is anything to make (todo=1 in GITHUB_OUTPUT), so the workflow builds
# afm_patch only then; after the upload it says made=1. DRY_RUN=1 makes and
# checks everything but uploads nothing.
set -euo pipefail

repo=${REPO:?REPO is not set}
run=${RUN:?RUN is not set}
worlds=${WORLDS_REPO:-cnbville/afm-worlds}
check=${CHECK:-}
sources=${SOURCES:-8}
parallel=${PARALLEL:-3}
dry=${DRY_RUN:-}
version="0.2.$run"
platforms=(darwin-aarch64 darwin-x86_64)

write() { if [ -n "$dry" ]; then echo "DRY RUN: $*"; else "$@"; fi; }
say() { if [ -n "${GITHUB_OUTPUT:-}" ]; then echo "$1" >> "$GITHUB_OUTPUT"; fi; }
# Signed as the bundler signs the whole update: the version goes in the
# signature's trusted comment, which the updater checks against the manifest's.
sign() { npx --yes @tauri-apps/cli@^2 signer sign --app-version "$version" "$1" < /dev/null; }

if [ -z "${TAURI_SIGNING_PRIVATE_KEY:-}" ]; then
  echo "No update signing key: no patches."
  exit 0
fi

# Every finished build: its number, with its whole update and latest.json
# fully uploaded.
builds=$(gh api --paginate "repos/$repo/releases?per_page=100" \
  --jq '.[] | select(.draft | not) | select(.tag_name | test("^app-[0-9]+$"))
    | select(any(.assets[]; .name == "AFM.app.tar.gz" and .state == "uploaded"))
    | select(any(.assets[]; .name == "latest.json" and .state == "uploaded"))
    | .tag_name | ltrimstr("app-")' | sort -n)
if ! grep -qx "$run" <<< "$builds"; then
  echo "Build $run has no signed update on its release: no patches."
  exit 0
fi

# The downloads page only moves forward, so once it shows a newer build this
# one never reaches it.
title=$(gh api "repos/$worlds/releases/tags/app-latest" --jq .name 2>/dev/null || true)
shown=$(printf '%s' "$title" | sed -n 's/.*0\.2\.\([0-9][0-9]*\).*/\1/p')
if [ -n "$shown" ] && [ "$shown" -gt "$run" ]; then
  echo "The downloads page already shows build $shown: build $run needs no patches."
  exit 0
fi

# The builds a copy may be at: the last few before this one, and the ones on
# the downloads page and held there (.github/app-hold), if older.
hold=$(grep -v '^[[:space:]]*#' .github/app-hold 2>/dev/null | tr -d '[:space:]' || true)
from=$(
  {
    awk -v r="$run" '$1 < r' <<< "$builds" | tail -n "$sources"
    for n in "$shown" "$hold"; do
      if [[ "$n" =~ ^[0-9]+$ ]] && [ "$n" -lt "$run" ] && grep -qx "$n" <<< "$builds"; then echo "$n"; fi
    done
  } | sort -n | uniq
)
if [ -z "$from" ]; then
  echo "No earlier build to patch from."
  exit 0
fi
echo "Build $run: patches from builds $(echo $from)."

work=${WORK:-$(mktemp -d)}
mkdir -p "$work"
gh release download "app-$run" --repo "$repo" --pattern latest.json --dir "$work/$run" --clobber
if [ "$(jq -r .version "$work/$run/latest.json")" != "$version" ]; then
  echo "::warning title=No patches::app-$run's latest.json isn't version $version."
  exit 0
fi
# A run of the Mac app workflow that was run again ends twice.
if jq -e .afm_patches "$work/$run/latest.json" > /dev/null && [ -z "${AGAIN:-}" ]; then
  echo "Build $run has its patches already."
  exit 0
fi
if [ -n "$check" ]; then
  say todo=1
  exit 0
fi
patcher=${AFM_PATCH:?AFM_PATCH is not set}
for n in "$run" $from; do
  gh release download "app-$n" --repo "$repo" --pattern AFM.app.tar.gz --dir "$work/$n" --clobber
done
whole=$(stat -c %s "$work/$run/AFM.app.tar.gz")

# Each chip's update archive, and its signature.
list=$(jq -n '{format: 1}')
for p in "${platforms[@]}"; do
  target="$work/AFM-$version-$p.app.tar.gz"
  size=$("$patcher" target "$work/$run/AFM.app.tar.gz" "$p" "$target" | jq -r .size)
  sign "$target" > /dev/null
  list=$(jq --arg p "$p" --argjson size "$size" --arg sig "$(cat "$target.sig")" \
    '.[$p] = {size: $size, signature: $sig, from: {}}' <<< "$list")
done

# The patches, a few at a time (each takes about half a minute and 1.3 GB).
for p in "${platforms[@]}"; do
  for n in $from; do
    while [ "$(jobs -rp | wc -l)" -ge "$parallel" ]; do wait -n || true; done
    "$patcher" make "$work/$n/AFM.app.tar.gz" "$p" "$work/AFM-$version-$p.app.tar.gz" \
      "$work/AFM-0.2.$n-$p.patch" > "$work/AFM-0.2.$n-$p.json" 2> "$work/AFM-0.2.$n-$p.log" &
  done
done
while [ "$(jobs -rp | wc -l)" -gt 0 ]; do wait -n || true; done

# Only patches that came out right and well under the whole download.
uploads=()
for p in "${platforms[@]}"; do
  for n in $from; do
    made="$work/AFM-0.2.$n-$p.json" patch="$work/AFM-0.2.$n-$p.patch"
    cat "$work/AFM-0.2.$n-$p.log" >&2
    if ! size=$(jq -er .size "$made" 2> /dev/null) || ! source=$(jq -er .source "$made"); then
      echo "::warning title=Patch not made::from build $n for $p; copies there download the whole app."
      continue
    fi
    if [ "$size" -ge $((whole / 2)) ]; then
      echo "From build $n for $p the patch is $size bytes, too close to the whole app's $whole: left out."
      continue
    fi
    uploads+=("$patch")
    list=$(jq --arg p "$p" --arg v "0.2.$n" --argjson size "$size" --argjson source "$source" \
      --arg url "https://github.com/$repo/releases/download/app-$run/AFM-0.2.$n-$p.patch" \
      '.[$p].from[$v] = {url: $url, size: $size, source: $source}' <<< "$list")
  done
done
if [ "${#uploads[@]}" -eq 0 ]; then
  echo "::warning title=No patches::none came out for build $run."
  exit 0
fi

# The patches first, then the list that points at them.
jq --argjson list "$list" '.afm_patches = $list' "$work/$run/latest.json" > "$work/latest.json"
jq -c '.afm_patches | map_values(if type == "object" then {size, from: (.from | map_values(.size))} else . end)' "$work/latest.json"
write gh release upload "app-$run" "${uploads[@]}" --repo "$repo" --clobber
write gh release upload "app-$run" "$work/latest.json" --repo "$repo" --clobber
echo "Build $run: ${#uploads[@]} patches, its latest.json lists them."
if [ -z "$dry" ]; then say made=1; fi
