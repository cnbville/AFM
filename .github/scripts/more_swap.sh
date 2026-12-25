#!/usr/bin/env bash
# More swap for a job that compiles the engine, on the machine's own disk:
#
#     .github/scripts/more_swap.sh <GB>
#
# Every block of the file is written once here, before memory runs short, and
# never only reserved (`fallocate`). About one in six of our machines is at
# Amazon, where the disk is a device-mapper snapshot that needs new memory
# for the first write to each block. With a reserved file, a page going to
# swap is that first write, made just when no memory is left: the disk waits
# for memory and memory for the disk. The machine freezes, and 45 minutes
# later GitHub calls it lost ("lost communication with the server"), with no
# log: 74 test jobs ended like that from 2026-12-12 to 2026-12-25.
# https://github.com/actions/runner-images/issues/15576
set -euo pipefail

gb=$1
file=/swapfile-engine
sudo install -m 600 /dev/null "$file"
sudo dd if=/dev/zero of="$file" bs=16M count=$((gb * 64)) oflag=direct
sudo mkswap "$file"
sudo swapon "$file"
free -m
