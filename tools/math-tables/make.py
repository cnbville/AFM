"""The tables behind the engine's own math (crates/afm-engine/src/same.rs), in
60 digits and rounded once:

    python3 -I tools/math-tables/make.py > crates/afm-engine/src/same/tables.rs
    rustfmt --edition 2024 crates/afm-engine/src/same/tables.rs

Its last two lines are the constants at the top of `same.rs`.
"""
from decimal import Decimal as D, getcontext
import struct
getcontext().prec = 60
bits = lambda f: struct.unpack("<Q", struct.pack("<d", f))[0]
flt = lambda b: struct.unpack("<d", struct.pack("<Q", b))[0]
N = 128
LN2 = D(2).ln()
OFF = 0x3FE6955500000000
print("""//! The tables behind `same.rs`: made by `tools/math-tables/make.py`, never by hand.

/// The bits of 0.7057: x is read as a number from there to its double, times
/// a power of two.
pub(super) const OFF: u64 = 0x%016x;
/// The range in 128 stretches with c near each middle: `(1/c, ln c, what ln c
/// left out)`, as bits.
#[rustfmt::skip]
pub(super) static LOG: [(u64, u64, u64); 128] = [""" % OFF)
for i in range(N):
    lo, hi = flt(OFF + (i << 45)), flt(OFF + ((i + 1) << 45) - 1)
    # 1/c in 9 bits after the point, so x * 1/c - 1 is exact; 1 around 1, so
    # ln x near 1 loses nothing.
    inv = 1.0 if lo <= 1.0 <= hi else round(512 * float(2 / (D(lo) + D(hi)))) / 512
    lc = -D(inv).ln()
    # ln c in 43 bits after the point, so adding k * ln 2 to it is exact.
    hi_ = float((lc * 2**43).to_integral_value()) / 2**43
    print("    (0x%016x, 0x%016x, 0x%016x)," % (bits(inv), bits(hi_ + 0.0), bits(float(lc - D(hi_)))))
print("];\n/// 2^(i/128): `(what the bits left out, the bits less i in the exponent)`.\n#[rustfmt::skip]\npub(super) static EXP: [(u64, u64); 128] = [")
for i in range(N):
    e = ((D(i) / N) * LN2).exp(); h = float(e)
    print("    (0x%016x, 0x%016x)," % (bits(float((e - D(h)) / D(h))), (bits(h) - (i << 45)) & (2**64 - 1)))
print("];")
h = flt(bits(float(LN2 / N)) & ~((1 << 17) - 1)); print("// ln2/128: hi %r lo %r" % (h, float(LN2 / N - D(h))))
h = flt(bits(float(LN2)) & ~((1 << 11) - 1)); print("// ln2: hi %r lo %r  inv %r" % (h, float(LN2 - D(h)), float(N / LN2)))
