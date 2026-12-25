#!/usr/bin/env python3
"""Temporary (thread "Stop GitHub's test runs dying"): the quick check's load without the
quick check. `files`: what building the test programs does (writers filling
the disk with 250 MB files beside a few GB in use). `memory`: what the
engine's unit-test build did before it had a fence (one program growing past
the machine's memory)."""

import mmap
import multiprocessing as mp
import os
import shutil
import sys
import time

mp.set_start_method("fork")
MB = 1 << 20
POOL = os.urandom(32 * MB)
# Half noise, half zeros, page by page: about what a compiler's memory packs to.
HALF = b"".join(POOL[i : i + 2048] + bytes(2048) for i in range(0, 32 * MB, 4096))


def hold(gb, minutes, ready, step=0.0):
    m = mmap.mmap(-1, int(gb * 1024) * MB)
    n = len(HALF)
    for o in range(0, len(m), n):
        m[o : o + n] = HALF[: len(m) - o] if o + n > len(m) else HALF
        time.sleep(step)
    ready.set()
    end = time.time() + minutes * 60
    while time.time() < end:  # keep using it
        for o in range(0, len(m), 4096 * 16):
            m[o]
        time.sleep(0.5)


def write(d, gb, reread):
    os.makedirs(d, exist_ok=True)
    k = 0
    for i in range(int(gb * 1024 / 250)):
        p = f"{d}/{i}"
        with open(p, "wb") as f:
            for _ in range(250):
                k = (k + 7919 * 4096) % (31 * MB)
                f.write(POOL[k : k + MB])
        if reread:
            with open(f"{d}/{max(0, i - 6)}", "rb") as f:
                while f.read(4 * MB):
                    pass


def link(d, gb):
    """Writes 800 MB files through a shared map, as the linker does."""
    os.makedirs(d, exist_ok=True)
    k = 0
    for i in range(int(gb * 1024 / 800)):
        fd = os.open(f"{d}/{i}", os.O_RDWR | os.O_CREAT)
        os.ftruncate(fd, 800 * MB)
        m = mmap.mmap(fd, 800 * MB)
        for o in range(0, 800 * MB, MB):
            k = (k + 7919 * 4096) % (31 * MB)
            m[o : o + MB] = POOL[k : k + MB]
        m.close()
        os.close(fd)


def files():
    root = os.path.expanduser("~/stress")
    for r in range(3):
        t = time.time()
        ready = mp.Event()
        h = mp.Process(target=hold, args=(5, 10, ready))
        h.start()
        ready.wait()
        ws = [mp.Process(target=write, args=(f"{root}/{r}-{i}", 8, True)) for i in range(2)]
        ws += [mp.Process(target=link, args=(f"{root}/{r}-l{i}", 8)) for i in range(2)]
        [w.start() for w in ws]
        [w.join() for w in ws]
        h.terminate()
        h.join()
        print(f"files round {r}: 32 GB in {time.time() - t:.0f}s", flush=True)
        shutil.rmtree(root)


def memory(rounds=2):
    root = os.path.expanduser("~/stress")
    for r in range(rounds):
        t = time.time()
        ready = mp.Event()
        h = mp.Process(target=hold, args=(18.5, 1.0, ready, 0.12))
        h.start()
        w = mp.Process(target=write, args=(f"{root}/m{r}", 20, False))
        w.start()
        h.join()
        w.join()
        print(f"memory round {r}: 18.5 GB and 20 GB written in {time.time() - t:.0f}s", flush=True)
        shutil.rmtree(root)


{"files": files, "memory": memory}[sys.argv[1]](*map(int, sys.argv[2:]))
