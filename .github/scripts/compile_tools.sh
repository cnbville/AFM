#!/usr/bin/env bash
# Compiles the engine's tools for a job on one of GitHub's Linux machines:
#
#     .github/scripts/compile_tools.sh --bin afm_world --bin star_mix
#
# is `cargo build --release --bin afm_world --bin star_mix` with 16 GB of
# swap on the machine's disk first (more_swap.sh, once a machine) and inside
# the memory fence (heavy_step.py). The engine alone takes most of such a
# machine's memory to compile, and one of GitHub's Amazon machines freezes
# for good when a job uses all of it (more_swap.sh has why). Every workflow
# compiles its tools with this script; ci.yml's `ui` job stops one that
# doesn't.
set -euo pipefail
here=$(dirname "$0")
[ -e /swapfile-engine ] || "$here/more_swap.sh" 16
exec python3 "$here/heavy_step.py" -- cargo build --release "$@"
