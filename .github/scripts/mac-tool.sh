#!/usr/bin/env bash
# Compiles one of our command line tools for an Apple chip on a Linux machine,
# all but its last step, as mac-compile.sh does for the app (its head says why
# not on a Mac). mac-link.sh links the pack on a Mac.
#
#   bash .github/scripts/mac-tool.sh <tool> <out.tar.zst>
set -euo pipefail
tool=$1 out=$(realpath -m "$2")
here=$(cd "$(dirname "$0")" && pwd)
export MAC_CHIP=aarch64
MACOSX_DEPLOYMENT_TARGET=$(jq -r .bundle.macOS.minimumSystemVersion app/src-tauri/tauri.conf.json)
MAC_LINK_DIR=$(mktemp -d)
SDKROOT=$(mktemp -d)
export MACOSX_DEPLOYMENT_TARGET MAC_LINK_DIR SDKROOT
export CC_aarch64_apple_darwin=$here/mac/cc AR_aarch64_apple_darwin=$here/mac/ar
export CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=$here/mac/keep-link
"$here/compile_tools.sh" --target aarch64-apple-darwin --bin "$tool"
test -s "$MAC_LINK_DIR/args"
tar -C "$MAC_LINK_DIR" -c . | zstd -q -T0 -6 -f -o "$out"
