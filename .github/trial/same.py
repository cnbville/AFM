"""Whether two world files (or log files) hold the same things: maps compared by key, sets by content.
same.py <old home> <new home>"""
import glob, hashlib, io, json, struct, sys
from collections import Counter
import msgpack, zstandard

def h(b): return hashlib.blake2b(b, digest_size=12).digest()
ORDERED = True
def pairs(p):  # a map's print, whatever its order
    return h(b"m" + b"".join(sorted(h(msgpack.packb(k)) + h(msgpack.packb(v)) for k, v in p)))
def seq(l): return h(b"l" + b"".join(h(msgpack.packb(v)) for v in l))
def bag(l): return h(b"l" + b"".join(sorted(h(msgpack.packb(v)) for v in l)))
def reader(f): return zstandard.ZstdDecompressor().stream_reader(f, read_across_frames=True)
KW = dict(strict_map_key=False, raw=False, max_buffer_size=0, unicode_errors="surrogateescape")
def prints(raw, lists): return [h(msgpack.packb(x)) for x in msgpack.Unpacker(reader(io.BytesIO(raw)), object_pairs_hook=pairs, list_hook=lists, **KW)]
def full(raw): return list(msgpack.Unpacker(reader(io.BytesIO(raw)), object_pairs_hook=lambda p: dict((k if not isinstance(k, (list, dict)) else repr(k), v) for k, v in p), **KW))

def key(x):
    if isinstance(x, dict): return pairs([(k, key(v)) for k, v in x.items()])
    if isinstance(x, (list, tuple)): return bag([key(v) for v in x])
    return x
found = Counter(); shown = 0
def diff(a, b, path):
    global shown
    if type(a) is type(b) and a == b: return
    if isinstance(a, dict) and isinstance(b, dict):
        for k in a.keys() | b.keys():
            if k not in a or k not in b: say(path + "." + str(k), a.get(k, "-"), b.get(k, "-"))
            else: diff(a[k], b[k], path + "." + (str(k) if isinstance(k, str) else "#"))
        return
    if isinstance(a, list) and isinstance(b, list):
        if key(a) == key(b): found[path + " (same items, other order)"] += 1; return
        if len(a) == len(b):
            for x, y in zip(a, b): diff(x, y, path + "[]")
            return
    say(path, a, b)
def say(path, a, b):
    global shown
    found[path] += 1
    if found[path] <= 3 and shown < 60: shown += 1; print("   ", path, "|", repr(a)[:160], "|", repr(b)[:160])

def parts(path):
    b = open(path, "rb").read()
    assert b[:8] == b"AFMWORLD"
    n = struct.unpack_from("<I", b, 12)[0]; meta = json.loads(b[16:16 + n]); p = 16 + n
    c = struct.unpack_from("<I", b, p)[0]; p += 4; out = []
    for i in range(c):
        name = b[p:p + 8].rstrip(b"\0 ").decode(); cnt, off, ln = struct.unpack_from("<QQQ", b, p + 8); p += 32
        out.append((f"{name}{i}", cnt, b[off:off + ln]))
    return meta, out

old, new = sys.argv[1:]
for f in sorted(glob.glob(old + "/worlds/*.afmlog/*/*.mpz")):
    x, y = open(f, "rb").read(), open(f.replace(old, new, 1), "rb").read()
    if x == y: continue
    name = "/".join(f.split("/")[-2:])
    a, b = Counter(prints(x, seq)), Counter(prints(y, seq))
    print(name, sum(a.values()), "records,", sum((a - b).values()), "not found in the other")
    a, b = Counter(prints(x, bag)), Counter(prints(y, bag))
    print("   with lists' order left out:", sum((a - b).values()), "not found", flush=True)
f, = glob.glob(old + "/worlds/*.afmworld")
(ma, pa), (mb, pb) = parts(f), parts(f.replace(old, new, 1))
print({k: (ma[k], mb.get(k)) for k in ma if ma[k] != mb.get(k)}, len(pa), len(pb), "parts")
for (n, c, x), (m, d, y) in zip(pa, pb):
    if x == y: print("part", n, c, "the same bytes"); continue
    if prints(x, seq) == prints(y, seq): print("part", n, c, "the same, a map in another order", flush=True); continue
    print("part", n, c, d, "differs", flush=True)
    for i, (a, b) in enumerate(zip(full(x), full(y))): diff(a, b, n)
for k, v in found.most_common(80): print(v, k)
