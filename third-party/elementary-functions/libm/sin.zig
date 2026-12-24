//! `sin` and `cos`: glibc 2.44 `sysdeps/ieee754/dbl-64/s_sin.c` with `usncs.h` and
//! `sincostab.c` (IBM Accurate Mathematical Library), as its FMA build computes them
//! (01 §10.1.12); above 105414350 in magnitude the reduction of `rem_pio2.zig`.

const u = @import("util.zig");
const d = @import("sin_data.zig");
const remPio2 = @import("rem_pio2.zig").remPio2;

const tab = u.doubles(440, d.sincostab_bits);

/// sin(x + dx) by its Taylor series, |x| < 0.126.
inline fn taylorSin(xx: f64, x: f64, dx: f64) f64 {
    const p = u.fma(xx, u.fma(xx, u.fma(xx, u.fma(xx, d.s5, d.s4), d.s3), d.s2), d.s1);
    const t = u.fma(xx, u.fma(p, x, -(dx * 0.5)), dx);
    return t + x;
}

/// The table entry of `big + |x|`: sin(Xi), its correction, cos(Xi), its correction.
inline fn entry(ux: f64) [4]f64 {
    const k: usize = @as(u32, @truncate(u.asU64(ux))) << 2;
    return .{ tab[k], tab[k + 1], tab[k + 2], tab[k + 3] };
}

/// cos(x + dx) from the table and the Taylor series of sin and cos at the remainder.
fn doCos(x: f64, dx0: f64) f64 {
    const dx = if (x < 0) -dx0 else dx0;
    const ax = @abs(x);
    const ux = ax + d.big;
    const xr = (ax - (ux - d.big)) + dx;
    const xx = xr * xr;
    const s = u.fma(xr * xx, u.fma(xx, d.sn5, d.sn3), xr);
    const c = xx * u.fma(xx, u.fma(xx, d.cs6, d.cs4), d.cs2);
    const t = entry(ux);
    const sn = t[0];
    const ssn = t[1];
    const cs = t[2];
    const ccs = t[3];
    const cor = u.fma(-s, sn, u.fma(-c, cs, u.fma(-s, ssn, ccs)));
    return cs + cor;
}

/// sin(x + dx) from the table and the Taylor series of sin and cos at the remainder.
fn doSin(x: f64, dx0: f64) f64 {
    const ax = @abs(x);
    if (ax < 0.126) return taylorSin(x * x, x, dx0);
    const dx = if (x <= 0) -dx0 else dx0;
    const ux = ax + d.big;
    const xr = ax - (ux - d.big);
    const xx = xr * xr;
    const s = xr + u.fma(xr * xx, u.fma(xx, d.sn5, d.sn3), dx);
    const c = u.fma(xr, dx, xx * u.fma(xx, u.fma(xx, d.cs6, d.cs4), d.cs2));
    const t = entry(ux);
    const sn = t[0];
    const ssn = t[1];
    const cs = t[2];
    const ccs = t[3];
    const cor = u.fma(s, cs, u.fma(-c, sn, u.fma(s, ccs, ssn)));
    return copySign(sn + cor, x);
}

fn copySign(x: f64, s: f64) f64 {
    return u.asF64((u.asU64(x) & 0x7fffffffffffffff) | (u.asU64(s) & 0x8000000000000000));
}

const Reduced = struct { a: f64, da: f64, n: i32 };

/// x = n pi/2 + a + da for |x| < 105414350, to 136 bits.
inline fn reduce(x: f64) Reduced {
    const t = u.fma(x, d.hpinv, d.toint);
    const xn = t - d.toint;
    const y = u.fma(-xn, d.mp2, u.fma(-xn, d.mp1, x));
    const n: i32 = u.lo32(t) & 3;
    const t2 = u.fma(-xn, d.pp3, y);
    const db0 = u.fma(-xn, d.pp3, y - t2);
    const b = u.fma(-xn, d.pp4, t2);
    const db = db0 + u.fma(-xn, d.pp4, t2 - b);
    return .{ .a = b, .da = db, .n = n };
}

/// sin or cos of a + da by the quadrant n.
fn doSinCos(a: f64, da: f64, n: i32) f64 {
    const r = if (n & 1 != 0) doCos(a, da) else doSin(a, da);
    return if (n & 2 != 0) -r else r;
}

/// The sine of x (radians).
pub fn sin(x: f64) f64 {
    const k = u.hi32(x) & 0x7fffffff;
    if (k < 0x3e500000) return x;
    if (k < 0x3feb6000) return doSin(x, 0);
    if (k < 0x400368fd) return copySign(doCos(d.hp0 - @abs(x), d.hp1), x);
    if (k < 0x419921FB) {
        const r = reduce(x);
        return doSinCos(r.a, r.da, r.n);
    }
    if (k < 0x7ff00000) {
        var y: [2]f64 = undefined;
        const n = remPio2(x, &y);
        return doSinCos(y[0], y[1], n);
    }
    return x / x;
}

/// The cosine of x (radians).
pub fn cos(x: f64) f64 {
    const k = u.hi32(x) & 0x7fffffff;
    if (k < 0x3e400000) return 1.0;
    if (k < 0x3feb6000) return doCos(x, 0);
    if (k < 0x400368fd) {
        const y = d.hp0 - @abs(x);
        const a = y + d.hp1;
        const da = (y - a) + d.hp1;
        return doSin(a, da);
    }
    if (k < 0x419921FB) {
        const r = reduce(x);
        return doSinCos(r.a, r.da, r.n + 1);
    }
    if (k < 0x7ff00000) {
        var y: [2]f64 = undefined;
        const n = remPio2(x, &y);
        return doSinCos(y[0], y[1], n + 1);
    }
    return x / x;
}
