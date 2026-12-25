#!/usr/bin/env bash
# Puts a finished build on a release of its own on this repository, never
# marked latest: build-release.sh <tag> <commit> <title> <notes> <file>...
#
# The tag is made first, at the build's own commit, and the release is then
# made on that tag without naming a commit. When a release names a commit (gh's
# --target) and workflow files have changed on main since then, GitHub can ask
# for the "workflows" permission, which a workflow's own token can't have, and
# answer 403 "Resource not accessible by integration". A build takes hours, so
# main has often moved by the time it is done: Mac build 1257 was refused that
# way on 2026-12-24. GitHub doesn't refuse every time: asked again for the same
# commit that night, 8 of 14 releases that named it were refused, and none of
# the 7 made on a tag. It means the release's target_commitish says main, not
# the build's commit: read the tag instead.
#
# Needs: GH_TOKEN, REPO (owner/name).
set -euo pipefail
repo=${REPO:?REPO is not set}
tag=$1 sha=$2 title=$3 notes=$4
shift 4

# Running a build's jobs again starts from a clean release and tag.
gh release delete "$tag" --repo "$repo" --yes 2>/dev/null || true
gh api -X DELETE "repos/$repo/git/refs/tags/$tag" > /dev/null 2>&1 || true

gh api -X POST "repos/$repo/git/refs" -f ref="refs/tags/$tag" -f sha="$sha" --jq '"\(.ref) is \(.object.sha)."'
gh release create "$tag" "$@" --repo "$repo" --latest=false --title "$title" --notes "$notes"
