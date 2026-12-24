//! `pow`: glibc 2.44 `sysdeps/ieee754/dbl-64/e_pow.c` (from Arm's optimized routines), as its
//! FMA build computes it (01 §10.1.12): log(x) in double-double from a table of N = 128
//! subintervals (`pow_data.zig`), then exp(y log(x)) by the method of `exp.zig` with a tail.

const u = @import("util.zig");
const d = @import("pow_data.zig");
const e = @import("exp_data.zig");
const top12 = @import("exp.zig").top12;

const n = 1 << 7;
const off: u64 = 0x3fe6955500000000;
const a = u.doubles(7, d.poly_bits);
const tab: [n][3]f64 = @bitCast(d.tab_bits);
const exp_table_bits = 7;
const exp_n = 1 << exp_table_bits;
const sign_bias_odd: u64 = 0x800 << exp_table_bits;

/// log(x) as hi + tail, x = asF64(ix) positive and normal (a subnormal one normalised with a
/// negative exponent).
inline fn logInline(ix: u64, tail: *f64) f64 {
    const tmp = ix -% off;
    const i: usize = @intCast((tmp >> (52 - 7)) % n);
    const k: i64 = @as(i64, @bitCast(tmp)) >> 52;
    const iz = ix -% (tmp & (@as(u64, 0xfff) << 52));
    const z = u.asF64(iz);
    const kd: f64 = @floatFromInt(k);
    const invc = tab[i][0];
    const logc = tab[i][1];
    const logctail = tab[i][2];
    const r = u.fma(z, invc, -1.0);
    const t1 = u.fma(kd, d.ln2hi, logc);
    const t2 = r + t1;
    const lo1 = u.fma(kd, d.ln2lo, logctail);
    const lo2 = r + (t1 - t2);
    const ar = r * a[0];
    const ar2 = r * ar;
    const ar3 = r * ar2;
    const hi = t2 + ar2;
    const lo3 = u.fma(r, ar, -ar2);
    const lo4 = ar2 + (t2 - hi);
    const p = u.fma(ar2, u.fma(ar2, u.fma(r, a[6], a[5]), u.fma(r, a[4], a[3])), u.fma(r, a[2], a[1]));
    const lo = u.fma(ar3, p, lo4 + (lo3 + (lo1 + lo2)));
    const y = hi + lo;
    tail.* = lo + (hi - y);
    return y;
}

/// sign * e^x where 2^(k/N) leaves the normal range: k > 0 by at most 460, or k < 0.
fn specialCase(tmp: f64, sbits0: u64, ki: u64) f64 {
    if (ki & 0x80000000 == 0) {
        const scale = u.asF64(sbits0 -% (@as(u64, 1009) << 52));
        return u.fma(tmp, scale, scale) * 0x1p1009;
    }
    const sbits = sbits0 +% (@as(u64, 1022) << 52);
    const scale = u.asF64(sbits);
    const st = tmp * scale;
    var y = scale + st;
    if (@abs(y) < 1.0) {
        const one: f64 = if (y < 0.0) -1.0 else 1.0;
        const lo0 = st + (scale - y);
        const hi = y + one;
        const lo = lo0 + (y + (one - hi));
        y = (hi + lo) - one;
        if (y == 0.0) y = u.asF64(sbits & 0x8000000000000000);
    }
    return y * 0x1p-1022;
}

/// sign * e^(x + xtail), the sign from `sign_bias` (0 or `sign_bias_odd`).
inline fn expInline(x: f64, xtail_hi: f64, xtail_lo: f64, y: f64, sign_bias: u64) f64 {
    var abstop = top12(x) & 0x7ff;
    if (abstop -% top12(0x1p-54) >= top12(512.0) - top12(0x1p-54)) {
        if (abstop -% top12(0x1p-54) >= 0x80000000) {
            const one = x + 1.0;
            return if (sign_bias != 0) -one else one;
        }
        if (abstop >= top12(1024.0)) {
            const neg = sign_bias != 0;
            if (u.asU64(x) >> 63 != 0) return if (neg) -0.0 else 0.0;
            return if (neg) -u.inf else u.inf;
        }
        abstop = 0;
    }
    // elo = y * lo + fma(y, hi, -ehi), computed here as the FMA build does.
    const xtail = u.fma(y, xtail_lo, u.fma(y, xtail_hi, -x));
    const kd0 = u.fma(x, e.invln2n, e.shift);
    const ki = u.asU64(kd0);
    const kd = kd0 - e.shift;
    const r = xtail + u.fma(kd, e.negln2lon, u.fma(kd, e.negln2hin, x));
    const idx: usize = @intCast(2 * (ki % exp_n));
    const top = (ki +% sign_bias) << (52 - exp_table_bits);
    const tail = u.asF64(e.tab[idx]);
    const sbits = top +% e.tab[idx + 1];
    const r2 = r * r;
    const p = u.fma(r2, u.fma(r, e.c3, e.c2), r + tail);
    const tmp = u.fma(r2 * r2, u.fma(r, e.c5, e.c4), p);
    if (abstop == 0) return specialCase(tmp, sbits, ki);
    const scale = u.asF64(sbits);
    return u.fma(tmp, scale, scale);
}

/// 0 when y is not an integer, 1 when it is odd, 2 when it is even (y finite, not zero).
fn checkInt(iy: u64) u2 {
    const ex: u64 = iy >> 52 & 0x7ff;
    if (ex < 0x3ff) return 0;
    if (ex > 0x3ff + 52) return 2;
    const sh: u6 = @intCast(0x3ff + 52 - ex);
    if (iy & ((@as(u64, 1) << sh) - 1) != 0) return 0;
    if (iy & (@as(u64, 1) << sh) != 0) return 1;
    return 2;
}

/// Whether i is the bits of 0, an infinity or NaN.
fn zeroInfNan(i: u64) bool {
    return 2 *% i -% 1 >= 2 *% u.asU64(u.inf) -% 1;
}

fn isSignaling(i: u64) bool {
    return i & 0x7ff0000000000000 == 0x7ff0000000000000 and i & 0x000fffffffffffff != 0 and
        i & 0x0008000000000000 == 0;
}

/// x raised to the power y.
pub fn pow(x: f64, y: f64) f64 {
    var sign_bias: u64 = 0;
    var ix = u.asU64(x);
    const iy = u.asU64(y);
    var topx = top12(x);
    const topy = top12(y);
    const one_bits = u.asU64(1.0);
    const inf_bits = u.asU64(u.inf);
    if (topx -% 0x001 >= 0x7ff - 0x001 or (topy & 0x7ff) -% 0x3be >= 0x43e - 0x3be) {
        if (zeroInfNan(iy)) {
            if (2 *% iy == 0) return if (isSignaling(ix)) u.addNan(x, y) else 1.0;
            if (ix == one_bits) return if (isSignaling(iy)) u.addNan(x, y) else 1.0;
            if (2 *% ix > 2 *% inf_bits or 2 *% iy > 2 *% inf_bits) return u.addNan(x, y);
            if (2 *% ix == 2 *% one_bits) return 1.0;
            if ((2 *% ix < 2 *% one_bits) == (iy >> 63 == 0)) return 0.0;
            return y * y;
        }
        if (zeroInfNan(ix)) {
            var x2 = x * x;
            var neg = false;
            if (ix >> 63 != 0 and checkInt(iy) == 1) {
                x2 = -x2;
                neg = true;
            }
            if (2 *% ix == 0 and iy >> 63 != 0) return if (neg) -u.inf else u.inf;
            return if (iy >> 63 != 0) 1 / x2 else x2;
        }
        if (ix >> 63 != 0) {
            const yint = checkInt(iy);
            if (yint == 0) return u.invalid(x);
            if (yint == 1) sign_bias = sign_bias_odd;
            ix &= 0x7fffffffffffffff;
            topx &= 0x7ff;
        }
        if ((topy & 0x7ff) -% 0x3be >= 0x43e - 0x3be) {
            if (ix == one_bits) return 1.0;
            if ((topy & 0x7ff) < 0x3be) return if (ix > one_bits) y + 1.0 else 1.0 - y;
            return if ((ix > one_bits) == (topy < 0x800)) u.inf else 0.0;
        }
        if (topx == 0) {
            ix = u.asU64(x * 0x1p52) & 0x7fffffffffffffff;
            ix -%= @as(u64, 52) << 52;
        }
    }
    var lo: f64 = undefined;
    const hi = logInline(ix, &lo);
    const ehi = y * hi;
    return expInline(ehi, hi, lo, y, sign_bias);
}
