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
# The engine in 16 parts: in one part (Cargo.toml's release profile, which the
# app keeps) it compiled on a single core for 50 minutes before every world.
# Thin LTO joins the parts again, so the tools run as fast and give the same
# results (2026-12-26, the world builder at full size, seed 853: 15 minutes of
# compiling instead of 66, a season 192 s against 191, every store the same).
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
[ -e /swapfile-engine ] || "$here/more_swap.sh" 16
exec python3 "$here/heavy_step.py" -- cargo build --release "$@"
