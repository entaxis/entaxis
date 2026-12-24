//! `log` (`ln`): glibc 2.44 `sysdeps/ieee754/dbl-64/e_log.c` (from Arm's optimized routines), as
//! its FMA build computes it (01 §10.1.12): log(x) = k ln2 + log(c) + log1p(z/c - 1) from a
//! table of N = 128 subintervals, and a polynomial of degree 11 near 1.

const u = @import("util.zig");
const d = @import("log_data.zig");

const n = 1 << 7;
const off: u64 = 0x3fe6000000000000;
const poly = u.doubles(5, d.poly_bits);
const b = u.doubles(11, d.poly1_bits);
const tab: [n][2]f64 = @bitCast(d.tab_bits);

/// The natural logarithm of x.
pub fn log(x: f64) f64 {
    var ix = u.asU64(x);
    const top: u32 = @truncate(ix >> 48);
    const lo_bound = u.asU64(1.0 - 0x1p-4);
    const hi_bound = u.asU64(1.0 + 0x1.09p-4);
    if (ix -% lo_bound < hi_bound - lo_bound) {
        if (ix == u.asU64(1.0)) return 0;
        const r = x - 1.0;
        const r2 = r * r;
        const r3 = r * r2;
        const p1 = u.fma(b[3], r2, u.fma(b[2], r, b[1]));
        const p2 = u.fma(b[6], r2, u.fma(b[5], r, b[4]));
        const p3 = u.fma(b[10], r3, u.fma(b[9], r2, u.fma(b[8], r, b[7])));
        const p = u.fma(u.fma(p3, r3, p2), r3, p1);
        const w0 = u.fma(r, 0x1p27, r);
        const rhi = u.fma(-r, 0x1p27, w0);
        const rlo = r - rhi;
        const w = rhi * rhi;
        const hi = u.fma(w, b[0], r);
        const lo0 = u.fma(w, b[0], r - hi);
        const lo = u.fma(b[0] * rlo, r + rhi, lo0);
        const y = u.fma(p, r3, lo);
        return hi + y;
    }
    if (top -% 0x0010 >= 0x7ff0 - 0x0010) {
        if (ix *% 2 == 0) return -u.inf;
        if (ix == u.asU64(u.inf)) return x;
        if (top & 0x8000 != 0 or top & 0x7ff0 == 0x7ff0) return u.invalid(x);
        ix = u.asU64(x * 0x1p52) -% (@as(u64, 52) << 52);
    }
    const tmp = ix -% off;
    const i: usize = @intCast((tmp >> (52 - 7)) % n);
    const k: i64 = @as(i64, @bitCast(tmp)) >> 52;
    const iz = ix -% (tmp & (@as(u64, 0xfff) << 52));
    const invc = tab[i][0];
    const logc = tab[i][1];
    const z = u.asF64(iz);
    const r = u.fma(invc, z, -1.0);
    const kd: f64 = @floatFromInt(k);
    const w = u.fma(d.ln2hi, kd, logc);
    const hi = r + w;
    const lo = u.fma(d.ln2lo, kd, (w - hi) + r);
    const r2 = r * r;
    const a = u.fma(poly[0], r2, lo);
    const p = u.fma(u.fma(poly[4], r, poly[3]), r2, u.fma(poly[2], r, poly[1]));
    return u.fma(r * r2, p, a) + hi;
}
