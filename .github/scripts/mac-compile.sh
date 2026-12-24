#!/usr/bin/env bash
# Compiles the Mac app for one chip on a Linux machine, all but its last step:
#
#   bash .github/scripts/mac-compile.sh <app folder> <chip's target> <out.tar.zst> <tauri settings as JSON>
#
# Why not on a Mac: the engine is one crate, and the build takes 20 to 25 GB of
# memory at its peak. GitHub's Macs have 7, so there the compiler mostly
# waited on the disk: 4 to 4.5 hours in December 2026, 45 minutes in October
# when the engine was under half the size. A Linux machine has 16 GB and takes
# about an hour.
#
# It is the same build: the same compiler version, target, profile and
# settings, and the compiler writes the same Mac code on any machine. Only
# linking needs Apple's own libraries, so .github/scripts/mac/keep-link stands
# where the linker would and packs what it reads, and mac-link.sh links that
# pack on a Mac in a minute or two.
set -euo pipefail
app=$1 target=$2 out=$(realpath -m "$3") conf=$4
tools=$(cd "$(dirname "$0")/mac" && pwd)
heavy=$(cd "$(dirname "$0")" && pwd)/heavy_step.py
low=${target//-/_}
up=$(tr '[:lower:]' '[:upper:]' <<<"$low")
export MAC_CHIP=${target%%-*}
# The oldest macOS the app runs on; Tauri's own build sets the same one.
MACOSX_DEPLOYMENT_TARGET=$(jq -r .bundle.macOS.minimumSystemVersion "$app/tauri.conf.json")
export MACOSX_DEPLOYMENT_TARGET
MAC_LINK_DIR=$(mktemp -d)
export MAC_LINK_DIR
# The compiler asks for Apple's kit before it calls a linker. There is none
# here and nothing reads it.
SDKROOT=$(mktemp -d)
export SDKROOT
export "CC_$low=$tools/cc" "AR_$low=$tools/ar" "CARGO_TARGET_${up}_LINKER=$tools/keep-link"
cd "$app"
# Its last lines warn that `rust-objcopy` failed: there is no program yet to
# take debug info out of. mac-link.sh does that too.
python3 "$heavy" --fence -- npx --yes @tauri-apps/cli@^2 build --target "$target" --no-bundle --config "$conf"
test -s "$MAC_LINK_DIR/args"
du -sh "$MAC_LINK_DIR"
tar -C "$MAC_LINK_DIR" -c . | zstd -q -T0 -6 -f -o "$out"
ls -l "$out"
