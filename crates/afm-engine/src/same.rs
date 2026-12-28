//! The math functions every number of a world goes through: `exp`, `ln`,
//! `powf` and the rest, the same to the last bit on every machine.
//!
//! Rust hands these to the math library of the system it runs on, and those
//! differ in the last bit: Ubuntu 26.04 from 24.04, an ARM chip from an Intel
//! one, a Mac from all of them, and the compiler works out some of them itself
//! with the library of the machine it runs on. One such bit decides a close
//! call somewhere within a season, and from there one seed is two worlds
//! (2026-12-27, `docs/reference/how-it-works/clock.md`, "One seed, one world").
//!
//! So nothing in the workspace calls the system's: `clippy.toml` bars them all
//! and CI stops on it. Bring in [`Same`] and write `x.same_exp()`. What a
//! processor works out itself is exact everywhere and stays as it is: `+`,
//! `-`, `*`, `/`, `%`, `sqrt`, `floor`, `round`, `abs`.
//!
//! One thing else is a machine's own: the larger or the smaller of 0 and -0.
//! `(-0.0).max(0.0)` is 0 on an ARM chip and -0 on an Intel one, and the same
//! chip can answer both ways in two builds. The two are equal, so sums and
//! `<` never tell them apart; an order, a sign or the bare bits do. Those read
//! them as one number here: `a.same_cmp(&b)` in place of `total_cmp`,
//! `same_signum`, `same_copysign`, `same_bits`, and `same_atan2`, `same_powf`
//! and `same_powi`, where a -0 would turn the answer round. `clippy.toml` bars
//! the plain ones too.
//!
//! `exp`, `ln` and `powf` are ours for speed (the method of ARM's optimized
//! routines, without the fused step only some processors have); the rest are
//! the `libm` crate's, plain Rust too, its version pinned in `Cargo.toml`
//! because another may answer in other bits. Each is within 1 step of the last
//! digit. A change to any of them changes every world: `tests::the_bits_hold`
//! keeps what they answer today.

mod tables;
use std::cmp::Ordering;
use tables::{EXP, LOG, OFF};

/// The system's math functions under our own hand (see the module).
pub trait Same: Sized {
    fn same_exp(self) -> Self;
    fn same_exp2(self) -> Self;
    fn same_exp_m1(self) -> Self;
    fn same_ln(self) -> Self;
    fn same_ln_1p(self) -> Self;
    fn same_log2(self) -> Self;
    fn same_log10(self) -> Self;
    fn same_powf(self, y: Self) -> Self;
    /// Whole powers, multiplied out.
    fn same_powi(self, n: i32) -> Self;
    fn same_sin(self) -> Self;
    fn same_cos(self) -> Self;
    fn same_sin_cos(self) -> (Self, Self);
    fn same_tan(self) -> Self;
    fn same_asin(self) -> Self;
    fn same_acos(self) -> Self;
    fn same_atan(self) -> Self;
    fn same_atan2(self, x: Self) -> Self;
    fn same_tanh(self) -> Self;
    fn same_asinh(self) -> Self;
    fn same_hypot(self, y: Self) -> Self;
    fn same_cbrt(self) -> Self;
    /// Every number in order, 0 and -0 alike and what is no number last.
    fn same_cmp(&self, other: &Self) -> Ordering;
    /// 1 for 0 and up (-0 too), -1 below.
    fn same_signum(self) -> Self;
    /// This size with the sign of another, 0 and -0 both up.
    fn same_copysign(self, sign: Self) -> Self;
    /// The bits, for a key or a seed: one answer for 0 and -0.
    fn same_bits(self) -> Self::Bits;
    type Bits;
}

macro_rules! each {
    ($t:ty, $bits:ty) => {
        impl Same for $t {
            type Bits = $bits;
            each!($t: same_exp exp, same_exp2 libm::exp2, same_exp_m1 libm::expm1);
            each!($t: same_ln ln, same_ln_1p libm::log1p, same_log2 libm::log2, same_log10 libm::log10);
            each!($t: same_sin libm::sin, same_cos libm::cos, same_tan libm::tan);
            each!($t: same_asin libm::asin, same_acos libm::acos, same_atan libm::atan);
            each!($t: same_tanh libm::tanh, same_asinh libm::asinh, same_cbrt libm::cbrt);
            each!($t; same_powf powf, same_atan2 atan2, same_hypot libm::hypot);
            #[inline]
            fn same_sin_cos(self) -> (Self, Self) {
                (self.same_sin(), self.same_cos())
            }
            #[inline]
            fn same_powi(self, n: i32) -> Self {
                let (mut a, mut left, mut r) = (self + 0.0, n.unsigned_abs(), 1.0);
                loop {
                    if left & 1 == 1 {
                        r *= a;
                    }
                    left >>= 1;
                    if left == 0 {
                        break;
                    }
                    a *= a;
                }
                if n < 0 { 1.0 / r } else { r }
            }
            #[inline]
            fn same_cmp(&self, other: &Self) -> Ordering {
                self.partial_cmp(other).unwrap_or_else(|| self.is_nan().cmp(&other.is_nan()))
            }
            #[inline]
            fn same_signum(self) -> Self {
                if self.is_nan() {
                    self
                } else if self < 0.0 {
                    -1.0
                } else {
                    1.0
                }
            }
            #[inline]
            fn same_copysign(self, sign: Self) -> Self {
                if sign < 0.0 { -self.abs() } else { self.abs() }
            }
            #[inline]
            #[allow(clippy::disallowed_methods)]
            fn same_bits(self) -> $bits {
                if self.is_nan() { <$t>::NAN.to_bits() } else { (self + 0.0).to_bits() }
            }
        }
    };
    ($t:ty: $($name:ident $of:expr),*) => {$(
        #[inline]
        fn $name(self) -> Self {
            $of(self as f64) as $t
        }
    )*};
    ($t:ty; $($name:ident $of:expr),*) => {$(
        #[inline]
        fn $name(self, y: Self) -> Self {
            $of(self as f64, y as f64) as $t
        }
    )*};
}
each!(f64, u64);
each!(f32, u32);

/// ln 2, the first 42 bits (so a whole number times it is exact) and the rest.
const LN2: (f64, f64) = (0.6931471805598903, 5.497923018708371e-14);
/// ln 2 / 128 the same way, and 128 / ln 2.
const LN2_128: (f64, f64) = (0.005415212348111709, 1.2864023111638346e-14);
const PER_LN2: f64 = 184.6649652337873;
/// Added and taken off again, it rounds to a whole number.
const ROUND: f64 = 6755399441055744.0;

/// ln x for a normal x over 0, as a sum of two: the second is what the first
/// leaves out.
#[inline]
#[allow(clippy::disallowed_methods)]
fn ln_two(x: f64) -> (f64, f64) {
    let bits = x.to_bits();
    let over = bits.wrapping_sub(OFF);
    let (inv, ln_c, rest_c) = LOG[(over >> 45) as usize & 127];
    let (inv, ln_c, rest_c) = (f64::from_bits(inv), f64::from_bits(ln_c), f64::from_bits(rest_c));
    let k = ((over as i64) >> 52) as f64;
    // x = z * 2^k, and r = z / c - 1 in two parts, both exact.
    let z = bits.wrapping_sub(over & (0xfff << 52));
    let front = f64::from_bits(z.wrapping_add(1 << 31) & (!0 << 32));
    let r1 = front * inv - 1.0;
    let r2 = (f64::from_bits(z) - front) * inv;
    let r = r1 + r2;
    let whole = k * LN2.0 + ln_c;
    let with_r = whole + r;
    let left1 = k * LN2.1 + rest_c;
    let left2 = whole - with_r + r;
    // ln(1 + r) = r - r^2/2 + r^3/3 - ... + r^7/7 - r^8/8.
    let h = -0.5 * r;
    let h1 = -0.5 * r1;
    let sq = r1 * h1;
    let hi = with_r + sq;
    let left3 = r2 * (h + h1);
    let left4 = with_r - hi + sq;
    let r_sq = r * h;
    let more = r * r_sq * (-2.0 / 3.0 + r * 0.5 + r_sq * (0.8 - r * (2.0 / 3.0) + r_sq * (-8.0 / 7.0 + r)));
    let lo = left1 + left2 + left3 + left4 + more;
    let y = hi + lo;
    (y, hi - y + lo)
}

/// e^(x + rest) for a sum from -708 to 709.
#[inline]
#[allow(clippy::disallowed_methods)]
fn exp_two(x: f64, rest: f64) -> f64 {
    let kd = x * PER_LN2 + ROUND;
    let k = kd.to_bits();
    let kd = kd - ROUND;
    let r = x - kd * LN2_128.0 - kd * LN2_128.1 + rest;
    let (left, bits) = EXP[k as usize & 127];
    let scale = f64::from_bits(bits.wrapping_add(k << 45));
    let sq = r * r;
    let more = f64::from_bits(left) + r + sq * (0.5 + r * (1.0 / 6.0)) + sq * sq * (1.0 / 24.0 + r * (1.0 / 120.0));
    scale + scale * more
}

#[inline]
fn exp(x: f64) -> f64 {
    if x.abs() < 708.0 { exp_two(x, 0.0) } else { libm::exp(x) }
}

#[inline]
fn ln(x: f64) -> f64 {
    if (f64::MIN_POSITIVE..f64::INFINITY).contains(&x) { ln_two(x).0 } else { libm::log(x) }
}

#[inline]
#[allow(clippy::disallowed_methods)]
fn powf(x: f64, y: f64) -> f64 {
    if (f64::MIN_POSITIVE..f64::INFINITY).contains(&x) && y.abs() < 1e100 {
        let (hi, lo) = ln_two(x);
        // y * (hi + lo) in two parts: the halves' product is exact.
        let half = |v: f64| f64::from_bits(v.to_bits() & (!0 << 27));
        let (yh, hh) = (half(y), half(hi));
        let e = yh * hh;
        if e.abs() < 708.0 {
            return exp_two(e, (y - yh) * hh + y * (hi - hh + lo));
        }
    }
    libm::pow(x + 0.0, y)
}

/// The angle, a -0 read as 0: it would turn an angle straight behind from half
/// a turn one way to half a turn the other.
#[inline]
fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y + 0.0, x + 0.0)
}

#[cfg(test)]
mod tests {
    use super::Same;
    use std::cmp::Ordering::{Equal, Greater, Less};

    /// Numbers over a range, always the same ones.
    fn spread(n: usize, lo: f64, hi: f64) -> impl Iterator<Item = f64> {
        let mut s = 7u64;
        (0..n).map(move |_| {
            s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            lo + (hi - lo) * ((s >> 11) as f64 / (1u64 << 53) as f64)
        })
    }

    /// What every function answers to the same 20,000 numbers, in one number
    /// each. On another machine, compiler or `libm` this must not move: if it
    /// does, one seed builds two worlds again. Change these only on purpose,
    /// with every world changing.
    #[test]
    #[allow(clippy::disallowed_methods)]
    fn the_bits_hold() {
        macro_rules! print {
            ($t:ty, $lo:expr, $hi:expr, $f:expr) => {{
                let f: fn($t) -> $t = $f;
                spread(20_000, $lo, $hi).fold(1u64, |h, x| {
                    (h ^ f(std::hint::black_box(x as $t)).to_bits() as u64)
                        .wrapping_mul(0x100_0000_01b3)
                        .rotate_left(23)
                })
            }};
        }
        macro_rules! all {
            ($t:ty) => {
                [
                    ("exp", print!($t, -30.0, 9.0, |x| x.same_exp())),
                    ("exp2", print!($t, -30.0, 9.0, |x| x.same_exp2())),
                    ("exp_m1", print!($t, -3.0, 3.0, |x| x.same_exp_m1())),
                    ("ln", print!($t, 0.0, 50.0, |x| x.same_ln())),
                    ("ln_1p", print!($t, 0.0, 50.0, |x| x.same_ln_1p())),
                    ("log2", print!($t, 0.0, 50.0, |x| x.same_log2())),
                    ("log10", print!($t, 0.0, 50.0, |x| x.same_log10())),
                    ("powf up", print!($t, 0.0, 9.0, |x| x.same_powf(1.37))),
                    ("powf by", print!($t, -9.0, 40.0, |x| (1.07 as $t).same_powf(x))),
                    ("powi", print!($t, 0.3, 2.0, |x| x.same_powi(7) + x.same_powi(-3))),
                    ("sin", print!($t, -7.0, 7.0, |x| x.same_sin())),
                    ("cos", print!($t, -7.0, 7.0, |x| x.same_cos())),
                    ("tan", print!($t, -1.5, 1.5, |x| x.same_tan())),
                    ("asin", print!($t, -1.0, 1.0, |x| x.same_asin())),
                    ("acos", print!($t, -1.0, 1.0, |x| x.same_acos())),
                    ("atan", print!($t, -9.0, 9.0, |x| x.same_atan())),
                    ("atan2", print!($t, -9.0, 9.0, |x| x.same_atan2(2.3))),
                    ("tanh", print!($t, -4.0, 4.0, |x| x.same_tanh())),
                    ("asinh", print!($t, -9.0, 9.0, |x| x.same_asinh())),
                    ("hypot", print!($t, -9.0, 9.0, |x| x.same_hypot(2.3))),
                    ("cbrt", print!($t, -9.0, 9.0, |x| x.same_cbrt())),
                ]
            };
        }
        let doubles = all!(f64);
        let singles = all!(f32);
        let now: Vec<String> =
            doubles.iter().zip(&singles).map(|((n, d), (_, s))| format!("{n} {d:016x} {s:016x}")).collect();
        assert_eq!(now.join("\n"), BITS.trim());
    }

    const BITS: &str = "
exp d6a825b3d8f42c75 ee182274091bc77e
exp2 b5300193440011cc 5e6223d5a611036b
exp_m1 db908d5962cb030d 2d4bf0ab94e6f19d
ln 39578103ede53da5 e98905fedecf1db7
ln_1p 47b4e4051225d7df 1b1f412dd297eef3
log2 f76d77a623befe71 6bd21ac7baaea971
log10 cefa0b7c00b7b5d5 d54efcf4fa00b106
powf up 9269dbc411eddb92 38c2e1207bb1bcdc
powf by f906edb1714f1bd7 9859702f43a82a5e
powi 795b728c7d9543c4 18b345f74beb3330
sin 93e4b1bf0c1b3c12 696f2b62cb6627a9
cos f4eb2402350bb0c3 8339f981eb01184f
tan eecf8adc65a3477c d99dcca0864b9391
asin e713976707bbbb5d 95a30954f3e16177
acos efbdf3cde657174d cbba8f6c40077b6e
atan 3b1bbc0a94d3836b d9d83b521666468a
atan2 8c7cef820c177ca5 280426bda81b0290
tanh 3cef015c6a5f0275 c84f98a5a6196ec9
asinh e33daf49b64a77c1 41386e977de046b4
hypot bd2d24f9154f1233 2ed30c774f67c972
cbrt 93781f64642326ca e62dc449c5f4a118
";

    /// Ours against the system's: never further than a few steps of the last
    /// digit, and right at the edges.
    #[test]
    #[allow(clippy::disallowed_methods)]
    fn they_are_the_same_functions() {
        let steps = |a: f64, b: f64| (a.to_bits() as i64 - b.to_bits() as i64).abs();
        for x in spread(200_000, -40.0, 40.0) {
            assert!(steps(x.same_exp(), x.exp()) <= 1, "exp {x}");
            let far = (x * 17.0).same_exp();
            assert!(steps(far, (x * 17.0).exp()) <= 1, "exp {}", x * 17.0);
            assert!(steps(far.same_ln(), far.ln()) <= 1, "ln {far}");
            let near = 1.0 + x / 4000.0;
            assert!(steps(near.same_ln(), near.ln()) <= 1, "ln {near}");
            for y in [0.37, 1.5, -2.2, x / 7.0] {
                let (a, b) = (x.abs().same_powf(y), x.abs().powf(y));
                assert!(steps(a, b) <= 1, "{} to the {y}: {a} {b}", x.abs());
            }
        }
        for n in 1..2000 {
            let x = f64::from(n);
            assert_eq!(x.same_powf(1.0), x);
            assert_eq!(x.same_powf(2.0), x * x);
            assert_eq!((x * x).same_powf(0.5), x);
            assert_eq!(x.same_powf(0.0), 1.0);
        }
        let odd = [
            0.0,
            -0.0,
            1.0,
            -1.0,
            2.0,
            3.0,
            -3.0,
            0.5,
            1e-310,
            1e308,
            -750.0,
            709.5,
            710.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ];
        let alike = |a: f64, b: f64| a == b || a.is_nan() && b.is_nan() || steps(a, b) <= 1;
        for x in odd.map(|x| x + 0.0) {
            assert!(alike(x.same_exp(), x.exp()), "exp {x}");
            assert!(alike(x.same_ln(), x.ln()), "ln {x}");
            for y in odd {
                assert!(alike(x.same_powf(y), x.powf(y)), "{x} to the {y}: {} {}", x.same_powf(y), x.powf(y));
            }
            for n in -5..12 {
                assert!(alike(x.same_powi(n), x.powi(n)), "{x} to the {n}");
            }
        }
    }
    /// 0 and -0 are one number to everything that could tell them apart: which
    /// of them `max` and `min` give is the machine's own.
    #[test]
    fn both_zeros_are_one() {
        let zeros = [0.0f64, -0.0];
        for a in zeros {
            assert_eq!((a.same_signum(), 3.0f64.same_copysign(a), (-3.0f64).same_copysign(a)), (1.0, 3.0, 3.0));
            assert_eq!((a.same_bits(), (a as f32).same_bits()), (0, 0));
            assert_eq!((a.same_atan2(-1.0), a.same_powi(-1)), (std::f64::consts::PI, f64::INFINITY));
            assert_eq!((a.same_powf(-1.0), 1.0f64.same_atan2(a)), (f64::INFINITY, std::f64::consts::FRAC_PI_2));
            for b in zeros {
                assert_eq!(a.same_cmp(&b), Equal);
            }
        }
        assert_eq!(((-2.5f64).same_signum(), 3.0f64.same_copysign(-1.0)), (-1.0, -3.0));
        for nan in [f64::NAN, -f64::NAN] {
            assert_eq!(
                (nan.same_cmp(&f64::INFINITY), 1.0f64.same_cmp(&nan), nan.same_cmp(&-nan)),
                (Greater, Less, Equal)
            );
            assert_eq!(nan.same_bits(), f64::NAN.same_bits());
        }
    }
}
