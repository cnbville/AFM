#!/usr/bin/env python3
"""Temporary (thread "Stop GitHub's test runs dying"): a recorder that outlives the
runner. A machine GitHub loses leaves no log, so this sits in memory, outside
the job's own group of processes, and posts what the machine and its kernel
say as commit statuses on this branch's commit. Run as root."""

import ctypes
import http.client
import json
import os
import re
import ssl
import socket
import sys
import threading
import time

REPO, SHA, NAME, TOKEN = sys.argv[1], sys.argv[2], sys.argv[3], os.environ["BB_TOKEN"]
HOST = "api.github.com"
T0 = time.time()
ctypes.CDLL(None).mlockall(3)  # stay in memory whatever happens
IP = socket.gethostbyname(HOST)
TLS = ssl.create_default_context()
WANT = re.compile(
    r"device-mapper|snapshot|I/O error|EXT4-fs|hung|blocked for more|oom|Out of memory|Killed process|"
    r"allocation failure|nvme|lockup|BUG|Oops|panic|rcu|zram|Remounting|watchdog|stall|Call Trace|general protection",
    re.I,
)


class Conn(http.client.HTTPSConnection):
    def connect(self):
        s = socket.create_connection((IP, 443), 15)
        self.sock = TLS.wrap_socket(s, server_hostname=HOST)


def post(path, body):
    c = Conn(HOST, timeout=20, context=TLS)
    c.request(
        "POST",
        f"/repos/{REPO}/{path}",
        json.dumps(body),
        {"Authorization": f"Bearer {TOKEN}", "User-Agent": "runner-probe", "Accept": "application/vnd.github+json"},
    )
    r = c.getresponse()
    d = r.read()
    c.close()
    return r.status, d


def say(text, state="success"):
    for _ in range(4):
        try:
            code, _d = post(f"statuses/{SHA}", {"state": state, "context": NAME, "description": text[:139]})
            if code < 300:
                return True
        except Exception:
            pass
        time.sleep(3)
    return False


def blob(text):
    try:
        code, d = post("git/blobs", {"content": text, "encoding": "utf-8"})
        return json.loads(d)["sha"] if code < 300 else f"http {code}"
    except Exception as e:
        return type(e).__name__


def rd(p):
    try:
        with open(p) as f:
            return f.read()
    except OSError:
        return ""


def mem():
    kv = {}
    for l in rd("/proc/meminfo").splitlines():
        k, v = l.split(":", 1)
        kv[k] = int(v.split()[0]) / 1048576
    return kv


def swaps():
    out = []
    for l in rd("/proc/swaps").splitlines()[1:]:
        p = l.split()
        out.append(f"{os.path.basename(p[0])[:9]}={int(p[3]) / 1048576:.1f}")
    return ",".join(out)


def psi(k):
    m = re.search(r"full avg10=([\d.]+)", rd(f"/proc/pressure/{k}"))
    return m.group(1) if m else "?"


def alive():
    """The runner's programs that still live."""
    found = {}
    for pid in os.listdir("/proc"):
        if pid.isdigit():
            c = rd(f"/proc/{pid}/comm").strip()
            if c.startswith("Runner.") or c.startswith("hosted-comp") or c.startswith("provjobd"):
                st = rd(f"/proc/{pid}/stat").rsplit(") ", 1)[-1][:1]
                found[c] = st
    return found


disk = {"at": time.time(), "ms": 0.0, "err": ""}


def disk_watch():
    """Writes a few bytes to the machine's disk every 5 seconds."""
    p = "/var/tmp/blackbox-disk"
    while True:
        t = time.time()
        try:
            fd = os.open(p, os.O_CREAT | os.O_WRONLY | os.O_SYNC)
            os.write(fd, str(t).encode())
            os.fsync(fd)
            os.close(fd)
            disk["ms"], disk["err"] = (time.time() - t) * 1000, ""
        except OSError as e:
            disk["err"] = f"errno {e.errno}"
        disk["at"] = time.time()
        time.sleep(5)


klog = []
hits = []


def kernel():
    fd = os.open("/dev/kmsg", os.O_RDONLY)
    os.lseek(fd, 0, os.SEEK_END)
    while True:
        try:
            r = os.read(fd, 8192).decode(errors="replace")
        except OSError:
            continue
        head, _, msg = r.partition(";")
        ts = head.split(",")[2] if head.count(",") >= 2 else "0"
        line = f"[{int(ts) / 1e6:.3f}] {msg.splitlines()[0] if msg else ''}"
        klog.append(line)
        del klog[:-6000]
        if WANT.search(line):
            hits.append(line)


SYSRQ = os.open("/proc/sysrq-trigger", os.O_WRONLY) if os.path.exists("/proc/sysrq-trigger") else os.open("/dev/null", os.O_WRONLY)


def blocked():
    """Asks the kernel where every blocked program waits; the disk's own
    worker, if it is one of them, as one line of its functions."""
    n = len(klog)
    os.write(SYSRQ, b"w")
    time.sleep(2)
    text = "\n".join(klog[n:] if len(klog) > n else klog[-3000:])
    out = []
    for t in re.split(r"\n(?=\[[\d.]+\] task:)", text):
        fns = [f for f in re.findall(r"\]\s+(?:\? )?([a-z_][\w.]*)\+0x", t)]
        name = re.search(r"task:(\S+)", t)
        if name and any(re.search(r"dm_|snapshot|kcopyd|origin_map|persistent", f) for f in fns) and name.group(1).startswith("kworker"):
            wq = re.search(r"Workqueue: (.*)", t)
            out.append(name.group(1) + " [" + (wq.group(1) if wq else "-") + "] " + "<".join(fns))
    return out, text


def state():
    m = mem()
    dirty, wb = m.get("Dirty", 0), m.get("Writeback", 0)
    a = alive()
    ph = rd("/dev/shm/phase").strip() or "-"
    d = f"{disk['ms']:.0f}ms" if not disk["err"] else disk["err"]
    stuck = time.time() - disk["at"]
    if stuck > 15:
        d = f"STUCK {stuck:.0f}s"
    run = "".join(f"{k.split('.')[-1][:3]}{v}" for k, v in sorted(a.items()))
    return (
        f"+{(time.time() - T0) / 60:.1f}m {ph} free{m['MemFree']:.1f} av{m['MemAvailable']:.1f} an{m['AnonPages']:.1f} "
        f"dw{dirty:.1f}/{wb:.2f} sw {swaps()} psi m{psi('memory')} i{psi('io')} dsk {d} run {run}",
        a,
        stuck > 25 or bool(disk["err"]),
    )


def tail(n):
    """The last lines the step itself wrote."""
    try:
        with open("/dev/shm/quick.log", "rb") as f:
            f.seek(0, 2)
            f.seek(max(0, f.tell() - 20000))
            ls = [re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", x) for x in f.read().decode(errors="replace").splitlines()]
        return [x for x in ls if x.strip()][-n:] or ["-"]
    except OSError:
        return ["-"]


def main():
    for f in (disk_watch, kernel):
        threading.Thread(target=f, daemon=True).start()
    time.sleep(1)
    line, first, _ = state()
    print(line, flush=True)
    ok = say("START " + line, "pending")
    print("posted" if ok else "could not post", flush=True)
    trail = []
    last_beat, last_phase, seen, bad_since, told = time.time(), "", 0, None, 0
    while True:
        time.sleep(2)
        line, a, disk_bad = state()
        trail.append(line)
        del trail[:-300]
        gone = [k for k in first if k not in a]
        now = time.time()
        ph = rd("/dev/shm/phase").strip()
        if ph != last_phase:
            last_phase = ph
            say("PHASE " + line, "pending")
            last_beat = now
        if len(hits) > seen:
            new = hits[seen:]
            seen = len(hits)
            if told < 40:
                told += 1
                say(f"KERNEL +{(now - T0) / 60:.1f}m " + new[-1], "error")
                if told in (1, 3, 8, 20):
                    say(f"KLOG blob {blob(chr(10).join(klog + ['---- trail'] + trail + ['---- step'] + tail(60)))}", "error")
        if (gone or disk_bad) and (bad_since is None or now - bad_since > 60) and told < 60:
            if bad_since is None:
                workers, text = blocked()
                for w in workers[:3]:
                    for i in range(0, min(len(w), 520), 130):
                        say(f"STACK {w[i:i + 130]}", "failure")
                say(f"STACKS blob {blob(text[-60000:])}", "failure")
            bad_since = now
            told += 1
            say(f"BAD gone={gone} " + line, "failure")
            say(f"BADLOG blob {blob(chr(10).join(klog + ['---- trail'] + trail + ['---- step'] + tail(60)))}", "failure")
        every = 60 if ph.startswith(("quick", "s-")) else 300
        if now - last_beat > every:
            last_beat = now
            say(line, "pending")
            if ph.startswith("quick"):
                say("TAIL " + tail(1)[-1], "pending")


main()
