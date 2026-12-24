//! `log10`: glibc 2.44 `sysdeps/ieee754/dbl-64/e_log10.c` (fdlibm) behind its wrapper
//! `math/w_log10_compat.c`, built without FMA, over the `log` of `log.zig` (01 §10.1.12).

const u = @import("util.zig");
const d = @import("log10_data.zig");
const log = @import("log.zig").log;

/// The base-10 logarithm of x.
pub fn log10(x0: f64) f64 {
    if (x0 <= 0.0) return if (x0 == 0.0) -u.inf else u.nan;
    var x = x0;
    var hx: i64 = @bitCast(u.asU64(x));
    var k: i32 = 0;
    if (hx < 0x0010000000000000) {
        if (hx & 0x7fffffffffffffff == 0) return -u.inf;
        if (hx < 0) return u.invalid(x);
        k -= 54;
        x *= d.two54;
        hx = @bitCast(u.asU64(x));
    }
    if (hx >= 0x7ff0000000000000) return x + x;
    k += @as(i32, @intCast((hx >> 52) - 1023));
    const i: i64 = if (k < 0) 1 else 0;
    hx = (hx & 0x000fffffffffffff) | ((0x3ff - i) << 52);
    const y: f64 = @floatFromInt(k + @as(i32, @intCast(i)));
    x = u.asF64(@bitCast(hx));
    const z = y * d.log10_2lo + d.ivln10 * log(x);
    return z + y * d.log10_2hi;
}
