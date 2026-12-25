#!/usr/bin/env python3
"""Runs one heavy cargo command of CI's test job (ci.yml) or a Full tests shard
(full-tests.yml) with the machine's memory in its log:

    python3 .github/scripts/heavy_step.py [--engine-built] -- cargo ...

Every 30 seconds (MEMORY_EVERY) a line says how much memory is in use (swap
included), the most so far, and every process over 300 MB, a compiler by its
crate ("afm_engine+test" is the engine's unit-test build). A GitHub runner
that runs out of memory shuts down without a word about memory ("The runner
has received a shutdown signal" with exit code 143, or "The hosted runner lost
communication with the server"): these lines are what is left to tell that
from a machine that really shut down.

With --engine-built the command must find the engine already built by a
step before it (ci.yml, ENGINE; full-tests.yml, the matrix's engine). If
cargo starts compiling afm-engine anyway, the command is stopped at once with
an error that says why, instead of compiling the engine beside everything
else and running the runner out of memory.

Every command runs in a systemd scope whose memory.high leaves FENCE_ROOM_GB
of the machine's memory to everything else, the fence. The engine's unit-test
build peaks at about 17 GB of a 15.6 GB machine whatever its codegen units or
opt-level (18.2 GB at 16, 256 and opt-level 1 alike: it is the compiler's own
picture of the crate), so without a fence the kernel takes pages from the
runner's own programs as readily as from the compiler, and a machine starved
that way stops answering GitHub ("lost communication"). Inside the fence the
command's oldest pages go to swap and the runner keeps its memory. Above
memory.high the kernel slows and reclaims; it never kills. Where systemd-run
can't make a scope, the command runs without one and the log says so.

The fence was only on the builds at first (2026-12-23), and the machines went
on dying in the one heavy step left without it, "Quick tests" (13 by
2026-12-25), so no step chooses any more. --fence, which the workflows still
pass, changes nothing.
"""

import os
import re
import signal
import subprocess
import sys
import threading
import time

EVERY = float(os.environ.get("MEMORY_EVERY", "30"))  # seconds between memory lines
FENCE_ROOM_GB = 2.5  # memory the fence keeps for the runner and the system
SMALLEST_MB = 300  # processes below this are left out of the line
COLOUR = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
ENGINE_COMPILE = re.compile(r"^\s*Compiling afm-engine v")

out = threading.Lock()


def say(text):
    with out:
        sys.stdout.write(text + "\n")
        sys.stdout.flush()


def meminfo():
    kb = {}
    with open("/proc/meminfo") as f:
        for line in f:
            key, rest = line.split(":", 1)
            kb[key] = int(rest.split()[0])
    return kb


def label(pid):
    """A process's name: a compiler by its crate, anything else by its program."""
    with open(f"/proc/{pid}/cmdline", "rb") as f:
        args = [a.decode(errors="replace") for a in f.read().split(b"\0")]
    if "--crate-name" in args:
        i = args.index("--crate-name")
        if i + 1 < len(args):
            return args[i + 1] + ("+test" if "--test" in args else "")
    return os.path.basename(args[0]) if args and args[0] else "?"


def big_processes():
    found = []
    for pid in os.listdir("/proc"):
        if not pid.isdigit():
            continue
        try:
            fields = {}
            with open(f"/proc/{pid}/status") as f:
                for line in f:
                    key, _, rest = line.partition(":")
                    fields[key] = rest
            kb = sum(int(fields.get(k, "0 kB").split()[0]) for k in ("VmRSS", "VmSwap"))
            if kb >= SMALLEST_MB * 1024:
                found.append((kb, label(pid)))
        except (OSError, ValueError, IndexError):
            continue  # gone between the listing and the read
    return sorted(found, reverse=True)


def gb(kb):
    return f"{kb / 1048576:.1f}"


peak = 0


def memory_line():
    global peak
    m = meminfo()
    swap = m["SwapTotal"] - m["SwapFree"]
    used = m["MemTotal"] - m["MemAvailable"] + swap
    peak = max(peak, used)
    procs = " ".join(f"{name} {gb(kb)}" for kb, name in big_processes())
    say(
        f"memory {time.strftime('%H:%M:%S', time.gmtime())}: {gb(used)} GB in use "
        f"(swap {gb(swap)}), most {gb(peak)}, of {gb(m['MemTotal'])} + {gb(m['SwapTotal'])} swap"
        + (f" | {procs}" if procs else "")
    )


def fenced(args):
    """args to run inside a systemd scope that leaves FENCE_ROOM_GB to the rest."""
    high = meminfo()["MemTotal"] * 1024 - int(FENCE_ROOM_GB * 2**30)
    scope = [
        "sudo", "-n", "systemd-run", "--scope", "--quiet",
        f"--uid={os.getuid()}", f"--gid={os.getgid()}", "-p", f"MemoryHigh={high}", "--",
    ]
    try:
        ok = subprocess.run(scope + ["/usr/bin/true"], capture_output=True, timeout=60).returncode == 0
    except (OSError, subprocess.TimeoutExpired):
        ok = False
    if not ok:
        say("memory fence: systemd-run can't make a scope on this machine, so none")
        return args
    say(
        f"memory fence: past {gb(high // 1024)} GB the command's oldest pages go to swap, "
        f"so {FENCE_ROOM_GB} GB stay for the runner"
    )
    # sudo starts the command with its own environment (GitHub's runners
    # ignore -E: "preserving the entire environment is not supported"), and
    # cargo reads its own (CARGO_INCREMENTAL, CARGO_HOME, PATH for rustup):
    # without this a fenced build is another build of the engine than the
    # next step's (PR 1442's first run). So the command gets this one whole.
    keep = [f"{k}={v}" for k, v in sorted(os.environ.items())]
    return scope + ["/usr/bin/env", "-i"] + keep + args


def memory_lines(stop):
    while not stop.wait(EVERY):
        try:
            memory_line()
        except OSError as e:
            say(f"memory: can't read ({e})")


def main():
    args = sys.argv[1:]
    if args and args[0] == "--fence":
        args = args[1:]
    engine_built = bool(args) and args[0] == "--engine-built"
    if engine_built:
        args = args[1:]
    if args and args[0] == "--":
        args = args[1:]
    if not args:
        sys.exit(__doc__)

    args = fenced(args)
    memory_line()
    stop = threading.Event()
    threading.Thread(target=memory_lines, args=(stop,), daemon=True).start()
    # Its own process group, so stopping it stops every compiler it started.
    proc = subprocess.Popen(
        args, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True
    )

    def stop_it(signum=signal.SIGTERM, *_):
        try:
            os.killpg(proc.pid, signum)
        except ProcessLookupError:
            pass

    # A cancelled job stops this script: pass it on to cargo and its compilers.
    signal.signal(signal.SIGTERM, stop_it)
    signal.signal(signal.SIGINT, stop_it)

    rebuilt = False
    for raw in proc.stdout:
        line = raw.decode(errors="replace").rstrip("\n")
        say(line)
        if engine_built and not rebuilt and ENGINE_COMPILE.match(COLOUR.sub("", line)):
            rebuilt = True
            say(
                "::error::This step started compiling afm-engine, which the step before it "
                "should have built alone: that step no longer builds the engine the way the "
                "whole workspace does (a dependency's features differ, or the two commands' "
                "profile flags do). Stopped here so the engine doesn't compile beside "
                "everything else and run the runner out of memory. Fix ENGINE or ENGINE_LEAN "
                "in .github/workflows/ci.yml, or the shard's engine in "
                ".github/workflows/full-tests.yml (see their comments)."
            )
            stop_it()
    code = proc.wait()
    stop.set()
    memory_line()
    if rebuilt:
        return 1
    return code if code >= 0 else 128 - code


if __name__ == "__main__":
    sys.exit(main())
