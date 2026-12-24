"""Compares two Mach-O programs function by function: python3 compare.py old new"""
import re, struct, sys
from collections import defaultdict, Counter

HASH = re.compile(r"17h[0-9a-f]{16}E|(?<=Cs)[0-9A-Za-z]{8,13}_|\.llvm\.\d+|(?<=[._])[0-9a-f]{16,32}\b|\.\d+$")

def load(path):
    b = open(path, "rb").read()
    magic, cpu, _, _, ncmds, _, _, _ = struct.unpack_from("<8I", b)
    assert magic == 0xFEEDFACF, hex(magic)
    p, secs, syms = 32, [], []
    for _ in range(ncmds):
        cmd, size = struct.unpack_from("<2I", b, p)
        if cmd == 0x19:
            n = struct.unpack_from("<I", b, p + 64)[0]
            for i in range(n):
                q = p + 72 + 80 * i
                sn = b[q:q + 16].rstrip(b"\0").decode(); sg = b[q + 16:q + 32].rstrip(b"\0").decode()
                addr, sz, off = struct.unpack_from("<QQI", b, q + 32)
                secs.append((sg, sn, addr, sz, off))
        elif cmd == 2:
            symoff, nsyms, stroff, _ = struct.unpack_from("<4I", b, p + 8)
            for i in range(nsyms):
                sx, ty, sect, _, val = struct.unpack_from("<IBBHQ", b, symoff + 16 * i)
                if ty & 0xE0 or (ty & 0x0E) != 0x0E: continue
                e = b.index(b"\0", stroff + sx)
                syms.append((val, sect, b[stroff + sx:e].decode()))
        p += size
    return b, cpu, secs, syms

def norm(cpu, code, addr, name_at):
    end = addr + len(code)
    if cpu == 0x0100000C:
        w = list(struct.unpack(f"<{len(code)//4}I", code[: len(code) // 4 * 4])); page = {}
        for i, x in enumerate(w):
            pc = addr + 4 * i
            if x & 0x7C000000 == 0x14000000:
                d = x & 0x3FFFFFF; d -= (d >> 25) << 26; t = pc + 4 * d
                if not addr <= t < end: w[i] = (x & 0xFC000000, name_at(t))
            elif x & 0x9F000000 == 0x90000000: page[x & 31] = i; w[i] = ("adrp", x & 31)
            elif x & 0x9F000000 == 0x10000000: page[x & 31] = i; w[i] = ("adrp", x & 31)
            elif x == 0xD503201F: w[i] = "nop"
            elif (x & 0x1F000000 == 0x11000000 or x & 0x3B000000 == 0x39000000) and (x >> 5 & 31) in page and i - page[x >> 5 & 31] < 64:
                w[i] = (x & 0xFFC003FF, "lo")
        return w
    return code

def funcs(path):
    b, cpu, secs, syms = load(path)
    ti = next(i for i, s in enumerate(secs) if s[1] == "__text") + 1
    _, _, ta, ts, to = secs[ti - 1]
    s = sorted((v, HASH.sub("#", n)) for v, sect, n in syms if sect == ti)
    addrs = {}
    for v, n in s: addrs.setdefault(v, n)
    keys = sorted(addrs) + [ta + ts]
    import bisect
    def name_at(t):
        if not ta <= t < ta + ts: return "stub/data"
        i = bisect.bisect_right(keys, t) - 1
        return (addrs.get(keys[i]), t - keys[i])
    out = defaultdict(list)
    for a, z in zip(keys, keys[1:]):
        out[addrs[a]].append((a, b[to + a - ta: to + z - ta]))
    return b, cpu, secs, out, name_at, b[to:to + ts], keys

def same86(o, n, on, nn):
    (oa, oc), (na, nc) = o, n
    oc = oc.rstrip(b"\x90\xcc\0"); nc = nc.rstrip(b"\x90\xcc\0")
    if len(oc) != len(nc): return False
    if oc == nc: return True
    i = 0; L = len(oc)
    while i < L:
        if oc[i] == nc[i]: i += 1; continue
        ok = False
        for s in range(max(0, i - 3), i + 1):
            if s + 4 > L: continue
            ro, = struct.unpack_from("<i", oc, s); rn, = struct.unpack_from("<i", nc, s)
            for extra in (0, 1, 2, 4):
                to, tn = on(oa + s + 4 + extra + ro), nn(na + s + 4 + extra + rn)
                if to == tn: ok = True; break
            if ok: i = s + 4; break
        if not ok: return False
    return True

def main():
    O, N = funcs(sys.argv[1]), funcs(sys.argv[2])
    print("whole file identical:", O[0] == N[0], len(O[0]), len(N[0]))
    print("__text identical:", O[5] == N[5], len(O[5]), len(N[5]))
    so = {(a, b): c for a, b, _, c, _ in O[2]}; sn = {(a, b): c for a, b, _, c, _ in N[2]}
    for k in sorted(set(so) | set(sn)): print("section", *k, so.get(k), sn.get(k), "" if so.get(k) == sn.get(k) else "<> differs")
    print("functions", sum(map(len, O[3].values())), sum(map(len, N[3].values())))
    same = 0; bytes_same = 0; bad = []; miss = Counter()
    for name in sorted(set(O[3]) | set(N[3])):
        a, b = O[3].get(name, []), N[3].get(name, [])
        if O[1] == 0x0100000C:
            left = [norm(O[1], c, x, O[4]) for x, c in a]; right = [norm(N[1], c, x, N[4]) for x, c in b]
            eq = lambda i, j: left[i] == right[j]
        else:
            eq = lambda i, j: same86(a[i], b[j], O[4], N[4])
        free = list(range(len(b)))
        for i in range(len(a)):
            # nearest first: copies of one name mostly keep their order
            hit = next((j for j in sorted(free, key=lambda j: abs(j - i))[:400] if eq(i, j)), None)
            if hit is None: miss["old"] += 1; bad.append((len(a[i][1]), "old only", name))
            else: free.remove(hit); same += 1; bytes_same += len(a[i][1])
        for j in free: miss["new"] += 1; bad.append((len(b[j][1]), "new only", name))
    print("same functions:", same, "bytes", bytes_same, "of", len(O[5]), dict(miss))
    print("bytes in functions that differ (old):", sum(x[0] for x in bad if x[1] == "old only"))
    for x in sorted(bad, reverse=True)[:80]: print(*x[:2], x[2][:230])
main()
