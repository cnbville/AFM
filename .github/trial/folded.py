import ctypes, struct
lib = ctypes.CDLL("/usr/lib/libSystem.B.dylib")
d = lambda h: struct.unpack(">d", bytes.fromhex(h))[0]
bad = n = 0
for r in open(".github/trial/folded.txt"):
    f, w, a, b, z = r.split(); g = getattr(lib, f); g.restype = ctypes.c_double
    k = int(w); g.argtypes = [ctypes.c_double] * k
    got = struct.pack(">d", g(*[d(a), d(b)][:k])).hex(); n += 1
    if got != z: bad += 1; print("DIFFERS", f, d(a), d(b) if k == 2 else "", "linux", z, "mac", got)
print(n, "values,", bad, "differ")
