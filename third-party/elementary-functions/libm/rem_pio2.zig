//! The reduction of a large argument by pi/2 for `sin`, `cos` and `tan` above 105414350 in
//! magnitude: glibc 2.44 `sysdeps/ieee754/dbl-64/e_rem_pio2.c` and `k_rem_pio2.c` (fdlibm),
//! built without FMA (01 §10.1.12).

const u = @import("util.zig");
const d = @import("rem_pio2_data.zig");

const pio2 = u.doubles(8, d.pio2_bits);

/// 2/pi in 24-bit pieces, 396 hex digits.
const two_over_pi = [66]i32{
    0xA2F983, 0x6E4E44, 0x1529FC, 0x2757D1, 0xF534DD, 0xC0DB62,
    0x95993C, 0x439041, 0xFE5163, 0xABDEBB, 0xC561B7, 0x246E3A,
    0x424DD2, 0xE00649, 0x2EEA09, 0xD1921C, 0xFE1DEB, 0x1CB129,
    0xA73EE8, 0x8235F5, 0x2EBB44, 0x84E99C, 0x7026B4, 0x5F7E41,
    0x3991D6, 0x398353, 0x39F49C, 0x845F8B, 0xBDF928, 0x3B1FF8,
    0x97FFDE, 0x05980F, 0xEF2F11, 0x8B5A0A, 0x6D1F6D, 0x367ECF,
    0x27CB09, 0xB74F46, 0x3F669E, 0x5FEA2D, 0x7527BA, 0xC7EBE5,
    0xF17B3D, 0x0739F7, 0x8A5292, 0xEA6BFB, 0x5FB11F, 0x8D5D08,
    0x560330, 0x46FC7B, 0x6BABF0, 0xCFBC20, 0x9AF436, 0x1DA9E3,
    0x91615E, 0xE61B08, 0x659985, 0x5F14A0, 0x68408D, 0xFFD880,
    0x4D7327, 0x310606, 0x1556CA, 0x73A8C9, 0x60E27B, 0xC08C6B,
};

/// fdlibm's `__kernel_rem_pio2` with `prec` 2 (53 bits, two doubles out).
fn kernel(x: []const f64, y: *[2]f64, e0: i32, nx: usize) i32 {
    const jk: usize = 4;
    const jp = jk;
    var iq: [20]i32 = undefined;
    var f: [20]f64 = undefined;
    var fq: [20]f64 = undefined;
    var q: [20]f64 = undefined;

    const jx: usize = nx - 1;
    var jv: i32 = @divTrunc(e0 - 3, 24);
    if (jv < 0) jv = 0;
    var q0: i32 = e0 - 24 * (jv + 1);

    var j: i32 = jv - @as(i32, @intCast(jx));
    const m = jx + jk;
    for (0..m + 1) |i| {
        f[i] = if (j < 0) 0.0 else @floatFromInt(two_over_pi[@intCast(j)]);
        j += 1;
    }
    for (0..jk + 1) |i| {
        var fw: f64 = 0.0;
        for (0..jx + 1) |jj| fw += x[jj] * f[jx + i - jj];
        q[i] = fw;
    }

    var jz: usize = jk;
    var z: f64 = undefined;
    var n: i32 = undefined;
    var ih: i32 = undefined;
    while (true) {
        // distill q[] into iq[] reversingly
        z = q[jz];
        {
            var i: usize = 0;
            var jj: usize = jz;
            while (jj > 0) : ({
                i += 1;
                jj -= 1;
            }) {
                const fw: f64 = @floatFromInt(u.toI32(d.twon24 * z));
                iq[i] = u.toI32(z - d.two24 * fw);
                z = q[jj - 1] + fw;
            }
        }
        z = u.scalbn(z, q0);
        z -= 8.0 * @floor(z * 0.125);
        n = u.toI32(z);
        z -= @floatFromInt(n);
        ih = 0;
        if (q0 > 0) {
            const sh: u5 = @intCast(24 - q0);
            const i = iq[jz - 1] >> sh;
            n += i;
            iq[jz - 1] -= i << sh;
            ih = iq[jz - 1] >> @intCast(23 - q0);
        } else if (q0 == 0) {
            ih = iq[jz - 1] >> 23;
        } else if (z >= 0.5) {
            ih = 2;
        }
        if (ih > 0) {
            n += 1;
            var carry: i32 = 0;
            for (0..jz) |i| {
                const jj = iq[i];
                if (carry == 0) {
                    if (jj != 0) {
                        carry = 1;
                        iq[i] = 0x1000000 - jj;
                    }
                } else {
                    iq[i] = 0xffffff - jj;
                }
            }
            if (q0 > 0) {
                switch (q0) {
                    1 => iq[jz - 1] &= 0x7fffff,
                    2 => iq[jz - 1] &= 0x3fffff,
                    else => {},
                }
            }
            if (ih == 2) {
                z = 1.0 - z;
                if (carry != 0) z -= u.scalbn(1.0, q0);
            }
        }
        // check if recomputation is needed
        if (z == 0.0) {
            var jj: i32 = 0;
            var i: usize = jz - 1;
            while (i >= jk) : (i -= 1) {
                jj |= iq[i];
                if (i == 0) break;
            }
            if (jj == 0) {
                var k: usize = 1;
                while (iq[jk - k] == 0) k += 1;
                for (jz + 1..jz + k + 1) |ii| {
                    f[jx + ii] = @floatFromInt(two_over_pi[@intCast(jv + @as(i32, @intCast(ii)))]);
                    var fw: f64 = 0.0;
                    for (0..jx + 1) |jjj| fw += x[jjj] * f[jx + ii - jjj];
                    q[ii] = fw;
                }
                jz += k;
                continue;
            }
        }
        break;
    }

    // chop off zero terms
    if (z == 0.0) {
        jz -= 1;
        q0 -= 24;
        while (iq[jz] == 0) {
            jz -= 1;
            q0 -= 24;
        }
    } else {
        z = u.scalbn(z, -q0);
        if (z >= d.two24) {
            const fw: f64 = @floatFromInt(u.toI32(d.twon24 * z));
            iq[jz] = u.toI32(z - d.two24 * fw);
            jz += 1;
            q0 += 24;
            iq[jz] = u.toI32(fw);
        } else {
            iq[jz] = u.toI32(z);
        }
    }

    // convert integer "bit" chunk to floating-point value
    var fw = u.scalbn(1.0, q0);
    {
        var i: usize = jz + 1;
        while (i > 0) {
            i -= 1;
            q[i] = fw * @as(f64, @floatFromInt(iq[i]));
            fw *= d.twon24;
        }
    }

    // compute PIo2[0,...,jp]*q[jz,...,0]
    {
        var i: usize = jz + 1;
        while (i > 0) {
            i -= 1;
            fw = 0.0;
            var k: usize = 0;
            while (k <= jp and k <= jz - i) : (k += 1) fw += pio2[k] * q[i + k];
            fq[jz - i] = fw;
        }
    }

    // compress fq[] into y[]
    var fv: f64 = 0.0;
    {
        var i: usize = jz + 1;
        while (i > 0) {
            i -= 1;
            fv = fv + fq[i];
        }
    }
    y[0] = if (ih == 0) fv else -fv;
    fv = fq[0] - fv;
    for (1..jz + 1) |i| fv = fv + fq[i];
    y[1] = if (ih == 0) fv else -fv;
    return n & 7;
}

/// x = n pi/2 + y[0] + y[1] for a finite x of magnitude at least 2^27 or so; returns n
/// (modulo 8, with x's sign).
pub fn remPio2(x: f64, y: *[2]f64) i32 {
    const hx = u.hi32(x);
    const ix = hx & 0x7fffffff;
    const low: u32 = @bitCast(u.lo32(x));
    const e0: i32 = (ix >> 20) - 1046;
    var z = u.asF64((@as(u64, @as(u32, @bitCast(ix - (e0 << 20)))) << 32) | low);
    var tx: [3]f64 = undefined;
    for (0..2) |i| {
        tx[i] = @floatFromInt(u.toI32(z));
        z = (z - tx[i]) * d.two24;
    }
    tx[2] = z;
    var nx: usize = 3;
    while (tx[nx - 1] == 0.0) nx -= 1;
    const n = kernel(tx[0..nx], y, e0, nx);
    if (hx < 0) {
        y[0] = -y[0];
        y[1] = -y[1];
        return -n;
    }
    return n;
}
