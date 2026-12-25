#!/usr/bin/env bash
# More swap for a job that compiles the engine, on the machine's own disk:
#
#     .github/scripts/more_swap.sh <GB>
#
# About one in six of our machines is at Amazon, where the disk is a
# device-mapper snapshot that needs new memory for the first write to each
# block of any file. When a job has used up the memory, that write waits for
# memory and every other write waits behind it, the pages going to swap too.
# The machine freezes, and 45 minutes later GitHub calls it lost ("lost
# communication with the server"), with no log: 74 test jobs ended like that
# from 2026-12-12 to 2026-12-25.
# https://github.com/actions/runner-images/issues/15576
#
# So every block of this file is written once here, while memory is free, and
# never only reserved (`fallocate`): each page going to a reserved file is
# such a first write. That alone doesn't save a machine. Three of three froze
# with a written file on 2026-12-25, under a program that held 18.5 GB and
# wrote 20 GB of new files. What the disk needs is memory that the job can't
# take, so every heavy command runs inside heavy_step.py's fence as well: two
# of two lived through the same load in it.
set -euo pipefail

gb=$1
file=/swapfile-engine
sudo install -m 600 /dev/null "$file"
sudo dd if=/dev/zero of="$file" bs=16M count=$((gb * 64)) oflag=direct
sudo mkswap "$file"
sudo swapon "$file"
free -m
