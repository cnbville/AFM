#!/usr/bin/env bash
# Puts a finished build on a release of its own on this repository, never
# marked latest: build-release.sh <tag> <commit> <title> <notes> <file>...
#
# The tag is made first, at the build's own commit, and pushed with git. The
# release is then made on that tag without naming a commit. A build takes a
# while, so workflow files on main have often changed by the time it is done,
# and then GitHub's API can ask for the "workflows" permission, which a
# workflow's own token can't have, and answer 403 "Resource not accessible by
# integration" (now and then, not every time). It does so when a release names
# a commit (gh's --target; Mac build 1257 on 2026-12-24, 8 of 14 trials) and
# when a tag is made through the API (Mac build 1372 on 2026-12-25, 2 of 6
# trials at its commit). A tag pushed with git was never refused (20 trials at
# such commits). So never make the tag with gh api. The release's
# target_commitish says main, not the build's commit: read the tag instead.
#
# Needs: GH_TOKEN, REPO (owner/name), and to run in actions/checkout's copy of
# the build's commit (its token pushes the tag).
set -euo pipefail
repo=${REPO:?REPO is not set}
tag=$1 sha=$2 title=$3 notes=$4
shift 4

# Running a build's jobs again starts from a clean release and tag.
gh release delete "$tag" --repo "$repo" --yes 2>/dev/null || true
gh api -X DELETE "repos/$repo/git/refs/tags/$tag" > /dev/null 2>&1 || true

git push origin "$sha:refs/tags/$tag"
gh release create "$tag" "$@" --repo "$repo" --latest=false --title "$title" --notes "$notes"
