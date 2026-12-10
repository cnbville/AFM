#!/usr/bin/env bash
# Puts the newest Mac build on the "latest" link and on the public downloads
# page. Run by the "publish" job of mac-app.yml, one run at a time (its
# concurrency group), after a build has put its own release (app-<run>) on the
# AFM repository.
#
# Builds now run side by side and finish in any order, so this never publishes
# "the build that just finished". It looks at every finished build release,
# takes the highest run number, and only ever moves forward:
#   1. the AFM repository's "latest" release becomes the highest build, unless
#      a higher one is already latest;
#   2. the downloads page (afm-worlds, release app-latest, which holds the
#      dmg and the in-app update's latest.json) is replaced by the highest
#      build's own files, unless it already shows that build or a newer one.
# A job that was dropped from the queue costs nothing: the next one reads the
# same releases and ends in the same place.
#
# The page's latest.json always ends up the same as its build's own: a build's
# patches (mac-patches.sh) add the list of them to the build's latest.json
# after the build is published, and this then puts it on the page.
#
# Two more jobs, both on the same releases:
#   3. every finished build gets a manifest of its own, downgrade.json: the
#      same signed update as its latest.json, but pointing at the app file on
#      its own release (latest.json points at the downloads page, which holds
#      only the newest build). Settings, "Other versions", installs an older
#      build from it. Builds made before the update was signed have no app
#      file and get none. A build that already has one is left alone.
#   4. the hold: a number in .github/app-hold puts the downloads page and
#      "latest" on exactly that build, newer or older, and keeps them there
#      while the file says so (an empty file lifts it). An installed app only
#      updates to a newer build, so a build you went back to stays put while
#      the page is held at it, even if it was made before updates could be
#      paused from inside the app. A merge that changes the file runs this
#      script by itself (app-hold.yml).
#
# Needs: REPO (owner/name of the AFM repository), AFM_TOKEN (the job's token),
# WORLDS_TOKEN (may be empty: then only step 1 runs). DRY_RUN=1 prints the
# writes instead of doing them.
set -euo pipefail

repo=${REPO:?REPO is not set}
worlds=${WORLDS_REPO:-cnbville/afm-worlds}
dry=${DRY_RUN:-}

gha() { GH_TOKEN="$AFM_TOKEN" gh "$@"; }
ghw() { GH_TOKEN="$WORLDS_TOKEN" gh "$@"; }
write() { if [ -n "$dry" ]; then echo "DRY RUN: $*"; else "$@"; fi; }

# The highest finished build: a published release app-<n> whose dmg is fully
# uploaded (a release that broke half way through its upload doesn't count).
newest=$(gha api --paginate "repos/$repo/releases?per_page=100" \
  --jq '.[] | select(.draft | not) | select(.tag_name | test("^app-[0-9]+$")) | select(any(.assets[]; .name == "AFM_universal.dmg" and .state == "uploaded")) | .tag_name | ltrimstr("app-")' \
  | sort -n | tail -n 1)
if [ -z "$newest" ]; then
  echo "No finished build release yet: nothing to publish."
  exit 0
fi
echo "Highest finished build: $newest."

# 3. A manifest of its own for every build that can be installed from here.
# Never allowed to stop the publishing below.
backfill() {
  local tag n dir
  # tag<TAB>has latest.json and app file<TAB>has downgrade.json
  gha api --paginate "repos/$repo/releases?per_page=100" --jq '.[] | select(.draft | not) | select(.tag_name | test("^app-[0-9]+$"))
    | [.tag_name,
       (any(.assets[]; .name == "latest.json" and .state == "uploaded") and any(.assets[]; .name == "AFM.app.tar.gz" and .state == "uploaded")),
       any(.assets[]; .name == "downgrade.json")] | @tsv' \
    | while IFS=$'\t' read -r tag can has; do
      [ "$can" = true ] && [ "$has" = false ] || continue
      n=${tag#app-}
      dir=$(mktemp -d)
      if gha release download "$tag" --repo "$repo" --pattern latest.json --dir "$dir" \
        && jq --arg u "https://github.com/$repo/releases/download/$tag/AFM.app.tar.gz" \
          '.platforms |= with_entries(.value.url = $u) | .notes = "AFM 0.2.'"$n"' (installed from Settings, Other versions)."' \
          "$dir/latest.json" > "$dir/downgrade.json" \
        && [ "$(jq -r '.version' "$dir/downgrade.json")" = "0.2.$n" ]; then
        write gha release upload "$tag" "$dir/downgrade.json" --repo "$repo" --clobber && echo "Build $n: downgrade.json added."
      else
        echo "Build $n: no downgrade.json (its latest.json isn't one this can use)."
      fi
      rm -rf "$dir"
    done
}
backfill || echo "The downgrade manifests could not all be written this time; the next run tries again."

# 4. The hold: a build number in .github/app-hold (lines starting # are notes).
hold=$(grep -v '^[[:space:]]*#' .github/app-hold 2>/dev/null | tr -d '[:space:]' || true)
if [ -n "$hold" ]; then
  if ! [[ "$hold" =~ ^[0-9]+$ ]]; then
    echo ".github/app-hold says '$hold', which isn't a build number: no hold."
    hold=
  elif ! gha api "repos/$repo/releases/tags/app-$hold" --jq 'select(.draft | not) | .assets[] | select(.name == "AFM_universal.dmg" and .state == "uploaded") | .name' 2>/dev/null | grep -q dmg; then
    echo "Build $hold is held, but it has no finished release: the hold is ignored."
    hold=
  else
    echo "The downloads are held at build $hold."
    newest=$hold
  fi
fi

# Whether the build shown ($1) is where things should stand: exactly the held
# build, or, with no hold, the newest one or a newer one (never back).
at_goal() {
  if [ -n "$hold" ]; then [ "$1" -eq "$newest" ]; else [ "$1" -ge "$newest" ]; fi
}

# 1. The AFM repository's latest release (github.com/<repo>/releases/latest).
# Held, it must be exactly the held build; otherwise it only moves forward.
current=$(gha api "repos/$repo/releases/latest" --jq .tag_name 2>/dev/null || true)
current_n=${current#app-}
if [[ "$current" =~ ^app-[0-9]+$ ]] && at_goal "$current_n"; then
  echo "Latest release is already $current."
else
  echo "Latest release is '${current:-none}': moving it to app-$newest."
  write gha release edit "app-$newest" --repo "$repo" --latest
fi

# 2. The public downloads page and the in-app update.
if [ -z "${WORLDS_TOKEN:-}" ]; then
  echo "No WORLDS_TOKEN secret yet: no public download or update."
  exit 0
fi
title=$(ghw release view app-latest --repo "$worlds" --json name --jq .name 2>/dev/null || true)
shown=$(printf '%s' "$title" | sed -n 's/.*0\.2\.\([0-9][0-9]*\).*/\1/p')
shown=${shown:-0}

# The page's latest.json kept the same as its build's own. A build's patches
# job (mac-patches.sh) adds the list of patches to the build's latest.json
# after the build's release is made, and another lane's publish can put the
# build on the page before that: then the page gets the list now.
sync_manifest() {
  local d
  d=$(mktemp -d)
  if ghw release download app-latest --repo "$worlds" --pattern latest.json --dir "$d/page" 2>/dev/null \
    && gha release download "app-$shown" --repo "$repo" --pattern latest.json --dir "$d/build" 2>/dev/null \
    && [ "$(jq -r .version "$d/page/latest.json")" = "0.2.$shown" ] \
    && [ "$(jq -r .version "$d/build/latest.json")" = "0.2.$shown" ]; then
    if cmp -s "$d/page/latest.json" "$d/build/latest.json"; then
      echo "Its latest.json is the build's own."
    else
      write ghw release upload app-latest "$d/build/latest.json" --repo "$worlds" --clobber
      echo "Its latest.json is now the build's own, with the list of patches."
    fi
  else
    echo "Its latest.json could not be compared with the build's own."
  fi
  rm -rf "$d"
}

if at_goal "$shown"; then
  echo "The downloads page shows build $shown: nothing to do but its latest.json."
  sync_manifest || echo "The page's latest.json could not be brought up to date this time; the next run tries again."
  exit 0
fi
echo "The downloads page shows build $shown: putting build $newest on it."

dl=$(mktemp -d)
gha release download "app-$newest" --repo "$repo" --dir "$dl" \
  --pattern AFM_universal.dmg --pattern AFM.app.tar.gz --pattern latest.json
files=("$dl/AFM_universal.dmg")
[ -f "$dl/AFM.app.tar.gz" ] && [ -f "$dl/latest.json" ] && files+=("$dl/AFM.app.tar.gz" "$dl/latest.json")

# A brand-new repository has no commit, and a release needs one.
ghw api "repos/$worlds/commits?per_page=1" > /dev/null 2>&1 || write ghw api -X PUT "repos/$worlds/contents/README.md" \
  -f message="Start the downloads page" \
  -f content="$(printf '# AFM downloads\n\nReady-built worlds and the newest AFM for Mac. The game downloads from here by itself.\n' | base64 | tr -d '\n')"

write ghw release delete app-latest --repo "$worlds" --cleanup-tag --yes || true
write ghw release create app-latest "${files[@]}" --repo "$worlds" --latest=false \
  --title "AFM for Mac 0.2.$newest" \
  --notes "${hold:+Held here on purpose (.github/app-hold). }The newest AFM for Mac (one app for Apple silicon and Intel). First install: open the dmg, drag AFM to Applications, then right-click AFM and choose Open. After that it updates itself."
echo "Done: the downloads page shows build $newest."
