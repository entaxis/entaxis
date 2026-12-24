//! `atan2`: glibc 2.44 `sysdeps/ieee754/dbl-64/e_atan2.c` with `atnat2.h`, `uatan.tbl` and
//! `dla.h` (IBM Accurate Mathematical Library), as its FMA build computes it (01 §10.1.12).

const u = @import("util.zig");
const d = @import("atan2_data.zig");
const at = @import("atan.zig");

const cij = at.cij;

fn copySign(x: f64, s: f64) f64 {
    return u.asF64((u.asU64(x) & 0x7fffffffffffffff) | (u.asU64(s) & 0x8000000000000000));
}

/// The polynomial of a table row at v, from its third coefficient on.
inline fn rowPoly(i: usize, v: f64) f64 {
    return u.fma(u.fma(u.fma(u.fma(cij[i][6], v, cij[i][5]), v, cij[i][4]), v, cij[i][3]), v, cij[i][2]);
}

/// The angle of the point (x, y) from the positive x axis, in [-pi, pi].
pub fn atan2(y: f64, x: f64) f64 {
    const ux = u.hi32(x);
    const dx = u.lo32(x);
    if (ux & 0x7ff00000 == 0x7ff00000 and ((ux & 0x000fffff) | dx) != 0) return u.addNan(x, y);
    const uy = u.hi32(y);
    const dy = u.lo32(y);
    if (uy & 0x7ff00000 == 0x7ff00000 and ((uy & 0x000fffff) | dy) != 0) return y + y;
    const uxu: u32 = @bitCast(ux);
    const uyu: u32 = @bitCast(uy);

    // y = +-0
    if (uyu == 0x00000000 and dy == 0) return if (ux >= 0) 0.0 else d.opi;
    if (uyu == 0x80000000 and dy == 0) return if (ux >= 0) -0.0 else d.mopi;
    // x = +-0
    if (x == 0) return if (uy >= 0) d.hpi else d.mhpi;
    // x = +-inf
    if (uxu == 0x7ff00000 and dx == 0) {
        if (uyu == 0x7ff00000) {
            if (dy == 0) return d.qpi;
        } else if (uyu == 0xfff00000) {
            if (dy == 0) return d.mqpi;
        } else {
            return if (uy >= 0) 0.0 else -0.0;
        }
    } else if (uxu == 0xfff00000 and dx == 0) {
        if (uyu == 0x7ff00000) {
            if (dy == 0) return d.tqpi;
        } else if (uyu == 0xfff00000) {
            if (dy == 0) return d.mtqpi;
        } else {
            return if (uy >= 0) d.opi else d.mopi;
        }
    }
    // y = +-inf
    if (uyu == 0x7ff00000) {
        if (dy == 0) return d.hpi;
    } else if (uyu == 0xfff00000) {
        if (dy == 0) return d.mhpi;
    }

    var ax = if (x < 0) -x else x;
    var ay = if (y < 0) -y else y;
    const de = (uy & 0x7ff00000) - (ux & 0x7ff00000);
    if (de >= 59768832) return if (y > 0) d.hpi else d.mhpi;
    if (de <= -59768832) {
        if (x > 0) return copySign(ay / ax, y);
        return if (y > 0) d.opi else d.mopi;
    }
    if (ax < d.twom500 or ay < d.twom500) {
        ax *= d.two500;
        ay *= d.two500;
    }
    if (ax > d.two500 or ay > d.two500) {
        ax *= d.twom500;
        ay *= d.twom500;
    }

    var uq: f64 = undefined;
    var du: f64 = undefined;
    if (ay < ax) {
        uq = ay / ax;
        const v = uq * ax;
        const vv = u.fma(uq, ax, -v);
        du = ((ay - v) - vv) / ax;
    } else {
        uq = ax / ay;
        const v = uq * ay;
        const vv = u.fma(uq, ay, -v);
        du = ((ax - v) - vv) / ay;
    }

    if (x > 0) {
        if (ay < ax) {
            // (i) atan(ay/ax)
            if (uq < d.inv16) {
                const v = uq * uq;
                const zz = u.fma(uq * v, at.poly(v), du);
                return copySign(uq + zz, y);
            }
            const i = at.row(uq);
            const t3 = uq - cij[i][0];
            const v = du + t3;
            const dv = if (@abs(t3) > @abs(du)) (t3 - v) + du else (du - v) + t3;
            const t1 = cij[i][1];
            const t2 = cij[i][2];
            const p = u.fma(u.fma(u.fma(cij[i][6], v, cij[i][5]), v, cij[i][4]), v, cij[i][3]);
            const zz = u.fma(v, t2, u.fma(dv, t2, (v * v) * p));
            return copySign(t1 + zz, y);
        }
        // (ii) pi/2 - atan(ax/ay)
        if (uq < d.inv16) {
            const v = uq * uq;
            const zz = (uq * v) * at.poly(v);
            const t2 = d.hpi - uq;
            const cor = if (@abs(uq) < d.hpi) (d.hpi - t2) - uq else d.hpi - (uq + t2);
            const t3 = ((cor + d.hpi1) - du) - zz;
            return copySign(t2 + t3, y);
        }
        const i = at.row(uq);
        const v = (uq - cij[i][0]) + du;
        const zz = u.fma(-rowPoly(i, v), v, d.hpi1);
        return copySign(zz + (d.hpi - cij[i][1]), y);
    }
    if (ax < ay) {
        // (iii) pi/2 + atan(ax/ay)
        if (uq < d.inv16) {
            const v = uq * uq;
            const zz = (uq * v) * at.poly(v);
            const t2 = uq + d.hpi;
            const cor = if (@abs(uq) < d.hpi) (d.hpi - t2) + uq else (uq - t2) + d.hpi;
            const t3 = ((cor + d.hpi1) + du) + zz;
            return copySign(t2 + t3, y);
        }
        const i = at.row(uq);
        const v = (uq - cij[i][0]) + du;
        const zz = u.fma(rowPoly(i, v), v, d.hpi1);
        return copySign(zz + (cij[i][1] + d.hpi), y);
    }
    // (iv) pi - atan(ax/ay)
    if (uq < d.inv16) {
        const v = uq * uq;
        const zz = (uq * v) * at.poly(v);
        const t2 = d.opi - uq;
        const cor = if (@abs(uq) < d.opi) (d.opi - t2) - uq else d.opi - (uq + t2);
        const t3 = ((cor + d.opi1) - du) - zz;
        return copySign(t2 + t3, y);
    }
    const i = at.row(uq);
    const v = (uq - cij[i][0]) + du;
    const zz = u.fma(-rowPoly(i, v), v, d.opi1);
    return copySign(zz + (d.opi - cij[i][1]), y);
}
