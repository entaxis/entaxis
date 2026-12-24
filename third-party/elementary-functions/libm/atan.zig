//! `atan`: glibc 2.44 `sysdeps/ieee754/dbl-64/s_atan.c` with `atnat.h`, `uatan.tbl` and `dla.h`
//! (IBM Accurate Mathematical Library), as its FMA build computes it (01 §10.1.12).

const u = @import("util.zig");
const d = @import("atan_data.zig");

pub const cij: [241][7]f64 = @bitCast(d.cij_bits);
const two52 = 0x1p52;

/// The odd polynomial of atan at a small value, without its first term, at v = its square.
pub inline fn poly(v: f64) f64 {
    return u.fma(v, u.fma(v, u.fma(v, u.fma(v, u.fma(v, d.d13, d.d11), d.d9), d.d7), d.d5), d.d3);
}

/// The table row of a value in [1/16, 1): floor(256 w + 0.5) - 16.
pub inline fn row(w: f64) usize {
    return @intCast(u.toI32(u.fma(w, 256.0, two52) - two52) - 16);
}

fn copySign(x: f64, s: f64) f64 {
    return u.asF64((u.asU64(x) & 0x7fffffffffffffff) | (u.asU64(s) & 0x8000000000000000));
}

/// The arc tangent of x, in [-pi/2, pi/2].
pub fn atan(x: f64) f64 {
    const ux = u.hi32(x);
    const dx = u.lo32(x);
    if (ux & 0x7ff00000 == 0x7ff00000 and ((ux & 0x000fffff) | dx) != 0) return x + x;
    const a = if (x < 0) -x else x;
    if (a < d.c) {
        if (a < d.b) {
            if (a < d.a) return x;
            const v = x * x;
            return u.fma(x * v, poly(v), x);
        }
        const i = row(a);
        const z = a - cij[i][0];
        var yy = u.fma(cij[i][6], z, cij[i][5]);
        yy = u.fma(z, yy, cij[i][4]);
        yy = u.fma(z, yy, cij[i][3]);
        yy = u.fma(z, yy, cij[i][2]);
        return copySign(u.fma(z, yy, cij[i][1]), x);
    }
    if (a < d.d) {
        const w = 1 / a;
        const t1 = w * a;
        const t2 = u.fma(w, a, -t1);
        const i = row(w);
        const z = u.fma((1 - t1) - t2, w, w - cij[i][0]);
        var yy = u.fma(cij[i][6], z, cij[i][5]);
        yy = u.fma(z, yy, cij[i][4]);
        yy = u.fma(z, yy, cij[i][3]);
        yy = u.fma(z, yy, cij[i][2]);
        yy = u.fma(-z, yy, d.hpi1);
        return copySign(yy + (d.hpi - cij[i][1]), x);
    }
    if (a < d.e) {
        const w = 1 / a;
        const v = w * w;
        const t1 = w * a;
        const t2 = u.fma(w, a, -t1);
        const p = poly(v);
        const wv = w * v;
        const t3 = d.hpi - w;
        const cor = (d.hpi - t3) - w;
        const yy = u.fma(-wv, p, u.fma(-((1 - t1) - t2), w, cor + d.hpi1));
        return copySign(t3 + yy, x);
    }
    return if (x > 0) d.hpi else d.mhpi;
}
