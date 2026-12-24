//! `asin` and `acos`: glibc 2.44 `sysdeps/ieee754/dbl-64/e_asin.c` with `uasncs.h`,
//! `asincos.tbl`, `root.tbl` and `powtwo.tbl` (IBM Accurate Mathematical Library), as its FMA
//! build computes them (01 §10.1.12), behind the wrappers `math/w_asin_compat.c` and
//! `w_acos_compat.c` (NaN with no sign for |x| > 1).

const u = @import("util.zig");
const d = @import("asin_data.zig");

const asncs = u.doubles(2568, d.asncs_bits);
const inroot = u.doubles(128, d.inroot_bits);
const powtwo = u.doubles(28, d.powtwo_bits);

/// The band of |x| in [0.125, 0.96875): where its polynomial starts in `asncs`, and the
/// index of its last coefficient after the start.
const Band = struct { n: usize, last: usize };

fn band(k: i32) Band {
    const uk: u32 = @bitCast(k);
    if (k < 0x3fe00000) {
        if (k < 0x3fd00000) return .{ .n = 11 * ((uk & 0x000fffff) >> 15), .last = 6 };
        return .{ .n = 11 * ((uk & 0x000fffff) >> 14) + 352, .last = 6 };
    }
    if (k < 0x3fe80000) return .{ .n = 1056 + ((uk & 0x000fe000) >> 11) * 3, .last = 7 };
    if (k < 0x3fed8000) return .{ .n = 992 + ((uk & 0x000fe000) >> 13) * 13, .last = 8 };
    if (k < 0x3fee8000) return .{ .n = 884 + ((uk & 0x000fe000) >> 13) * 14, .last = 9 };
    return .{ .n = 768 + ((uk & 0x000fe000) >> 13) * 15, .last = 10 };
}

/// The polynomial of a band at xx = |x| - x0: its value without the constant term, as
/// `t` of the source.
fn bandPoly(b: Band, xx: f64) f64 {
    const c = asncs[b.n..];
    var h = c[b.last];
    var i = b.last - 1;
    while (i >= 2) : (i -= 1) h = u.fma(h, xx, c[i]);
    const p = u.fma(xx * xx, h, c[b.last + 1]);
    return u.fma(c[1], xx, p);
}

/// The Taylor polynomial of asin at x2 = x * x, without its first term, over x * x2.
inline fn small(x2: f64) f64 {
    return u.fma(u.fma(u.fma(u.fma(u.fma(x2, d.f6, d.f5), x2, d.f4), x2, d.f3), x2, d.f2), x2, d.f1);
}

/// For 0.96875 <= |x| < 1: z = (1 - |x|) / 2, sqrt(z) as y + cc (y with its last bits cut
/// by `t24` or `t27`, `cut27`), and the polynomial p of asin at sqrt(z) over sqrt(z).
const Near1 = struct { z: f64, y: f64, cc: f64, p: f64 };

inline fn near1(x: f64, pos: bool, cut27: bool) Near1 {
    const z = (if (pos) 1.0 - x else x + 1.0) * 0.5;
    const k: u32 = @truncate(u.asU64(z) >> 32);
    const t0 = inroot[(k >> 14) & 127] * powtwo[511 - (k >> 21)];
    const r = u.fma(-(t0 * t0), z, 1.0);
    const t = u.fma(u.fma(u.fma(r, d.rt3, d.rt2), r, d.rt1), r, d.rt0) * t0;
    const c = z * t;
    const w = u.fma(-(t * 0.5), c, 1.5);
    const y = if (cut27) u.fma(-c, d.t27, u.fma(c, d.t27, c)) else (c + d.t24) - d.t24;
    const cc = u.fma(-y, y, z) / u.fma(w, c, y);
    const p = small(z) * z;
    return .{ .z = z, .y = y, .cc = cc, .p = p };
}

/// The arc sine of x, in [-pi/2, pi/2].
pub fn asin(x: f64) f64 {
    const m = u.hi32(x);
    const k = m & 0x7fffffff;
    if (k < 0x3e500000) return x;
    if (k < 0x3fc00000) {
        const x2 = x * x;
        return u.fma(small(x2), x * x2, x);
    }
    if (k < 0x3fef0000) {
        const b = band(k);
        const xx = if (m > 0) x - asncs[b.n] else -x - asncs[b.n];
        const res = asncs[b.n + b.last + 2] + bandPoly(b, xx);
        return if (m > 0) res else -res;
    }
    if (k < 0x3ff00000) {
        const q = near1(x, m > 0, false);
        const cor = u.fma(-((q.y + q.cc) * 2.0), q.p, u.fma(-q.cc, 2.0, d.hp1));
        const res = cor + u.fma(-q.y, 2.0, d.hp0);
        return if (m > 0) res else -res;
    }
    if (k == 0x3ff00000 and u.lo32(x) == 0) return if (m > 0) d.hp0 else -d.hp0;
    if (x != x) return x + x;
    return u.nan;
}

/// The arc cosine of x, in [0, pi].
pub fn acos(x: f64) f64 {
    const m = u.hi32(x);
    const k = m & 0x7fffffff;
    if (k < 0x3c880000) return d.hp0;
    if (k < 0x3fc00000) {
        const x2 = x * x;
        const r = d.hp0 - x;
        const cor = u.fma(-small(x2), x * x2, ((d.hp0 - r) - x) + d.hp1);
        return r + cor;
    }
    if (k < 0x3fef0000) {
        const b = band(k);
        const xx = if (m > 0) x - asncs[b.n] else -x - asncs[b.n];
        const t = bandPoly(b, xx);
        const a = asncs[b.n + b.last + 2];
        if (m > 0) return (d.hp1 - t) + (d.hp0 - a);
        return (t + d.hp1) + (a + d.hp0);
    }
    if (k < 0x3ff00000) {
        const q = near1(x, m > 0, true);
        const py = q.p * (q.y + q.cc);
        if (m < 0) {
            const res = ((d.hp1 - q.cc) - py) + (d.hp0 - q.y);
            return res * 2.0;
        }
        return (q.y + (q.cc + py)) * 2.0;
    }
    if (k == 0x3ff00000 and u.lo32(x) == 0) return if (m > 0) 0 else 2.0 * d.hp0;
    if (x != x) return x + x;
    return u.nan;
}
