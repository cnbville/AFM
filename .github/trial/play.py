"""Builds a small world in the game process of each program and compares every file: play.py <old> <new>"""
import hashlib, json, os, struct, subprocess, sys, time

def frame(p, cmd, args):
    b = json.dumps({"cmd": cmd, "args": args}).encode()
    p.stdin.write(bytes([1]) + struct.pack("<I", len(b)) + b); p.stdin.flush()
    head = p.stdout.read(5)
    n = struct.unpack("<I", head[1:])[0]
    body = p.stdout.read(n).decode()
    assert head[0] == 2, body
    return json.loads(body)

def build(program, home):
    os.makedirs(home, exist_ok=True)
    p = subprocess.Popen([os.path.abspath(program), "--game", os.path.abspath(home)], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    t = time.time()
    print(frame(p, "hello", {}))
    print(frame(p, "build_world_file", {"seed": 23, "history_years": 1, "scale": 0.03}), flush=True)
    last = None
    while True:
        time.sleep(2)
        j = frame(p, "job", {})
        if j and j.get("text") != last:
            last = j.get("text"); print(f"  {time.time()-t:7.0f}s", j, flush=True)
        if j and j["finished"]:
            break
        if p.poll() is not None: raise SystemExit("the game stopped")
    print("built in", round(time.time() - t), "s", flush=True)
    p.stdin.close(); p.wait(30)

def files(home):
    out = {}
    for d, _, fs in os.walk(home):
        for f in fs:
            q = os.path.join(d, f); out[os.path.relpath(q, home)] = open(q, "rb").read()
    return out

old, new = sys.argv[1:]
build(old, "home-old"); build(new, "home-new")
a, b = files("home-old"), files("home-new")
same = 0
for f in sorted(set(a) | set(b)):
    x, y = a.get(f), b.get(f)
    if x == y: same += 1; print("same", f, len(x), hashlib.sha256(x).hexdigest()[:16]); continue
    if x is None or y is None: print("ONLY IN", "new" if x is None else "old", f); continue
    at = [i for i in range(min(len(x), len(y))) if x[i] != y[i]] if len(x) < 5_000_000 or len(x) == len(y) else []
    print("DIFFERS", f, len(x), len(y), "bytes that differ", len(at), "first", at[:5])
    if at: s = max(0, at[0] - 60); print("   old", x[s:at[0] + 60]); print("   new", y[s:at[0] + 60])
print(same, "files the same of", len(set(a) | set(b)))
