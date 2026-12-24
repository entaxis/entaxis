//! `tan`: glibc 2.44 `sysdeps/ieee754/dbl-64/s_tan.c` with `utan.h`, `utan.tbl` and `dla.h`
//! (IBM Accurate Mathematical Library), as its FMA build computes it (01 §10.1.12); above
//! 1e8 in magnitude the reduction of `rem_pio2.zig`.

const u = @import("util.zig");
const d = @import("tan_data.zig");
const remPio2 = @import("rem_pio2.zig").remPio2;

const xfg: [186][4]f64 = @bitCast(d.xfg_bits);

/// The odd polynomial of tan at a small a, without its first term.
inline fn poly(a2: f64) f64 {
    return u.fma(a2, u.fma(a2, u.fma(a2, u.fma(a2, d.d11, d.d9), d.d7), d.d5), d.d3);
}

/// Dekker's exact sum: z + zz = x + y.
inline fn eadd(x: f64, y: f64, zz: *f64) f64 {
    const z = x + y;
    zz.* = if (@abs(x) > @abs(y)) (x - z) + y else (y - z) + x;
    return z;
}

/// tan(a + da), or -cot(a + da) when `cot`, for |a + da| <= 0.787 after a reduction.
fn finish(a: f64, da: f64, cot: bool) f64 {
    const ya = @abs(a);
    const neg = a < 0.0;
    const yya = if (neg) -da else da;
    const sy: f64 = if (neg) -1 else 1;
    if (ya <= d.gy2) {
        const a2 = a * a;
        const t2 = u.fma(a * a2, poly(a2), da);
        const b = a + t2;
        if (!cot) return b;
        // -cot: 1 / (b + db) in double length (DIV2 of `dla.h`)
        const db = if (@abs(a) > @abs(t2)) (a - b) + t2 else (t2 - b) + a;
        const c = 1.0 / b;
        const t3 = c * b;
        const t4 = u.fma(c, b, -t3);
        const cc = u.fma(-db, c, ((1.0 - t3) - t4) + 0.0) / b;
        const z = c + cc;
        const zz = (c - z) + cc;
        return -(z + zz);
    }
    const i: usize = @intCast(u.toI32(u.fma(ya, 256.0, d.mfftnhf)));
    const z = yya + (ya - xfg[i][0]);
    const z2 = z * z;
    const pz = u.fma(z * z2, u.fma(z2, d.e1, d.e0), z);
    const fi = xfg[i][1];
    const gi = xfg[i][2];
    const p = pz * (fi + gi);
    if (cot) return -sy * (gi - p / (pz + fi));
    return sy * (fi + p / (gi - pz));
}

/// The tangent of x (radians).
pub fn tan(x: f64) f64 {
    const ux = u.hi32(x);
    if (ux & 0x7ff00000 == 0x7ff00000) return x - x;
    const w = if (x < 0.0) -x else x;
    if (w <= d.g1) return x;
    if (w <= d.g2) {
        const x2 = x * x;
        return u.fma(x * x2, poly(x2), x);
    }
    if (w <= d.g3) {
        const i: usize = @intCast(u.toI32(u.fma(w, 256.0, d.mfftnhf)));
        const z = w - xfg[i][0];
        const z2 = z * z;
        const s: f64 = if (x < 0.0) -1 else 1;
        const pz = u.fma(z * z2, u.fma(z2, d.e1, d.e0), z);
        const fi = xfg[i][1];
        const gi = xfg[i][2];
        const t2 = ((fi + gi) * pz) / (gi - pz);
        return s * (fi + t2);
    }
    if (w <= d.g4) {
        const t = u.fma(x, d.hpinv, d.toint);
        const xn = t - d.toint;
        const t1 = u.fma(-xn, d.mp2, u.fma(-xn, d.mp1, x));
        const n = u.lo32(t) & 1;
        const a = u.fma(-xn, d.mp3, t1);
        const da = u.fma(-xn, d.mp3, t1 - a);
        return finish(a, da, n != 0);
    }
    if (w <= d.g5) {
        const t = u.fma(x, d.hpinv, d.toint);
        const xn = t - d.toint;
        const t1 = u.fma(-xn, d.mp2, u.fma(-xn, d.mp1, x));
        const n = u.lo32(t) & 1;
        const tt = u.fma(-xn, d.pp3, t1);
        const da0 = u.fma(-xn, d.pp3, t1 - tt);
        const a0 = u.fma(-xn, d.pp4, tt);
        const da1 = u.fma(-xn, d.pp4, tt - a0) + da0;
        var da: f64 = undefined;
        const a = eadd(a0, da1, &da);
        return finish(a, da, n != 0);
    }
    var y: [2]f64 = undefined;
    const n = remPio2(x, &y) & 1;
    var da: f64 = undefined;
    const a = eadd(y[0], y[1], &da);
    return finish(a, da, n != 0);
}
