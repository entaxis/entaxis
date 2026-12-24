//! `exp`: glibc 2.44 `sysdeps/ieee754/dbl-64/e_exp.c` (from Arm's optimized routines), as its
//! FMA build computes it (01 §10.1.12): e^x = 2^(k/N) e^r, N = 128, a table of 2^(k/N) and a
//! polynomial of degree 5. Each `fma` below is a multiply-add GCC fused in that build.

const u = @import("util.zig");
const d = @import("exp_data.zig");

pub const table_bits = 7;
pub const n = 1 << table_bits;

pub inline fn top12(x: f64) u32 {
    return @truncate(u.asU64(x) >> 52);
}

/// e^x where 2^(k/N) leaves the normal range: k > 0 by at most 460, or k < 0.
fn specialCase(tmp: f64, sbits0: u64, ki: u64) f64 {
    if (ki & 0x80000000 == 0) {
        const scale = u.asF64(sbits0 -% (@as(u64, 1009) << 52));
        return u.fma(tmp, scale, scale) * 0x1p1009;
    }
    const scale = u.asF64(sbits0 +% (@as(u64, 1022) << 52));
    const st = tmp * scale;
    var y = scale + st;
    if (y < 1.0) {
        const lo0 = st + (scale - y);
        const hi = y + 1.0;
        const lo = lo0 + (y + (1.0 - hi));
        y = (hi + lo) - 1.0;
        if (y == 0.0) return 0.0;
    }
    return y * 0x1p-1022;
}

/// e^x.
pub fn exp(x: f64) f64 {
    var abstop = top12(x) & 0x7ff;
    if (abstop -% top12(0x1p-54) >= top12(512.0) - top12(0x1p-54)) {
        if (abstop -% top12(0x1p-54) >= 0x80000000) return x + 1.0;
        if (abstop >= top12(1024.0)) {
            if (u.asU64(x) == 0xfff0000000000000) return 0.0;
            if (abstop >= top12(u.inf)) return x + 1.0;
            if (u.asU64(x) >> 63 != 0) return 0.0;
            return u.inf;
        }
        abstop = 0;
    }
    const kd0 = u.fma(d.invln2n, x, d.shift);
    const ki = u.asU64(kd0);
    const kd = kd0 - d.shift;
    const r = u.fma(d.negln2lon, kd, u.fma(d.negln2hin, kd, x));
    const idx: usize = @intCast(2 * (ki % n));
    const top = ki << (52 - table_bits);
    const tail = u.asF64(d.tab[idx]);
    const sbits = d.tab[idx + 1] +% top;
    const r2 = r * r;
    const p = u.fma(u.fma(d.c3, r, d.c2), r2, r + tail);
    const tmp = u.fma(r2 * r2, u.fma(d.c5, r, d.c4), p);
    if (abstop == 0) return specialCase(tmp, sbits, ki);
    const scale = u.asF64(sbits);
    return u.fma(tmp, scale, scale);
}
