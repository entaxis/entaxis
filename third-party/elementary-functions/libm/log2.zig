//! `log2`: glibc 2.44 `sysdeps/ieee754/dbl-64/e_log2.c` (from Arm's optimized routines), as its
//! FMA build computes it (01 §10.1.12): log2(x) = k + log2(c) + log2(z/c) from a table of
//! N = 64 subintervals, and a polynomial of degree 11 near 1.

const u = @import("util.zig");
const d = @import("log2_data.zig");

const n = 1 << 6;
const off: u64 = 0x3fe6000000000000;
const poly = u.doubles(6, d.poly_bits);
const b = u.doubles(10, d.poly1_bits);
const tab: [n][2]f64 = @bitCast(d.tab_bits);

/// The base-2 logarithm of x.
pub fn log2(x: f64) f64 {
    var ix = u.asU64(x);
    const top: u32 = @truncate(ix >> 48);
    const lo_bound = u.asU64(1.0 - 0x1.5b51p-5);
    const hi_bound = u.asU64(1.0 + 0x1.6ab2p-5);
    if (ix -% lo_bound < hi_bound - lo_bound) {
        if (ix == u.asU64(1.0)) return 0;
        const r = x - 1.0;
        const hi = d.invln2hi * r;
        const lo0 = u.fma(d.invln2lo, r, u.fma(d.invln2hi, r, -hi));
        const r2 = r * r;
        const r4 = r2 * r2;
        const q = u.fma(b[1], r, b[0]);
        const y = u.fma(q, r2, hi);
        const lo1 = u.fma(q, r2, hi - y) + lo0;
        const p1 = u.fma(u.fma(b[5], r, b[4]), r2, u.fma(b[3], r, b[2]));
        const p2 = u.fma(u.fma(b[9], r, b[8]), r2, u.fma(b[7], r, b[6]));
        const lo = u.fma(u.fma(p2, r4, p1), r4, lo1);
        return y + lo;
    }
    if (top -% 0x0010 >= 0x7ff0 - 0x0010) {
        if (ix *% 2 == 0) return -u.inf;
        if (ix == u.asU64(u.inf)) return x;
        if (top & 0x8000 != 0 or top & 0x7ff0 == 0x7ff0) return u.invalid(x);
        ix = u.asU64(x * 0x1p52) -% (@as(u64, 52) << 52);
    }
    const tmp = ix -% off;
    const i: usize = @intCast((tmp >> (52 - 6)) % n);
    const k: i64 = @as(i64, @bitCast(tmp)) >> 52;
    const iz = ix -% (tmp & (@as(u64, 0xfff) << 52));
    const invc = tab[i][0];
    const logc = tab[i][1];
    const z = u.asF64(iz);
    const kd: f64 = @floatFromInt(k);
    const r = u.fma(invc, z, -1.0);
    const t1 = d.invln2hi * r;
    const t2 = u.fma(d.invln2lo, r, u.fma(d.invln2hi, r, -t1));
    const t3 = logc + kd;
    const hi = t1 + t3;
    const lo = ((t3 - hi) + t1) + t2;
    const r2 = r * r;
    const r4 = r2 * r2;
    const p = u.fma(u.fma(poly[5], r, poly[4]), r4, u.fma(u.fma(poly[3], r, poly[2]), r2, u.fma(poly[1], r, poly[0])));
    return u.fma(r2, p, lo) + hi;
}
