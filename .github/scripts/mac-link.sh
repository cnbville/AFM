#!/usr/bin/env bash
# The last step of compiling the Mac app, on a Mac: links what mac-compile.sh
# packed, with the command the compiler wrote.
#
#   bash .github/scripts/mac-link.sh <pack.tar.zst> <program to make>
set -euo pipefail
pack=$1
mkdir -p "$(dirname "$2")"
made=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
at=$(mktemp -d)
# Unpacked in two steps, never `zstd | tar`: tar stops at the archive's end
# mark, and when zstd still has padding to write it fails with "Broken pipe",
# which failed whole builds now and then.
zstd -q -d "$pack" -o "$at/pack.tar"
tar -C "$at" -xf "$at/pack.tar"
rm "$at/pack.tar"
cd "$at"
args=()
while IFS= read -r w; do args+=("$w"); done <args
cc "${args[@]}" -o "$made"
# What the compiler does after linking a release build, with its own tool
# (which finds its library only when told where the compiler lives).
rust=$(rustc --print sysroot)
DYLD_FALLBACK_LIBRARY_PATH="$rust/lib" \
  "$rust/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/rust-objcopy" --strip-debug "$made"
cd /
rm -rf "$at"
file "$made"
otool -L "$made"
