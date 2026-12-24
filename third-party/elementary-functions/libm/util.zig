//! Bit access shared by the functions of `libm.zig`.

pub inline fn asU64(x: f64) u64 {
    return @bitCast(x);
}

pub inline fn asF64(i: u64) f64 {
    return @bitCast(i);
}

/// The high 32 bits of a double, as the IBM routines read them (`u.i[HIGH_HALF]`).
pub inline fn hi32(x: f64) i32 {
    return @bitCast(@as(u32, @truncate(asU64(x) >> 32)));
}

/// The low 32 bits of a double (`u.i[LOW_HALF]`).
pub inline fn lo32(x: f64) i32 {
    return @bitCast(@as(u32, @truncate(asU64(x))));
}

/// a * b + c rounded once.
pub inline fn fma(a: f64, b: f64, c: f64) f64 {
    return @mulAdd(f64, a, b, c);
}

pub const inf: f64 = @bitCast(@as(u64, 0x7ff0000000000000));

/// The quiet NaN x86-64 produces for an invalid operation (sign set), as `(x - x) / (x - x)`
/// gives for a finite x.
pub const default_nan: f64 = @bitCast(@as(u64, 0xfff8000000000000));

/// The quiet NaN with no sign that the C library's wrappers return for a domain error.
pub const nan: f64 = @bitCast(@as(u64, 0x7ff8000000000000));

/// `__math_invalid`: (x - x) / (x - x), NaN with x's payload for a NaN x, else `default_nan`.
pub fn invalid(x: f64) f64 {
    if (x != x) return x + x;
    return default_nan;
}

/// a + b where a or b is NaN, as x86-64's `addsd` with a as its first operand gives it (the
/// C library's `x + y` of `pow` and `atan2`): a's NaN when a is one, else b's, quieted.
pub fn addNan(a: f64, b: f64) f64 {
    const ia = asU64(a);
    const quiet: u64 = 0x0008000000000000;
    if (ia & 0x7fffffffffffffff > 0x7ff0000000000000) return asF64(ia | quiet);
    return asF64(asU64(b) | quiet);
}

/// x * 2^n, rounded once (the multiplications before the last are exact).
pub fn scalbn(x: f64, n0: i32) f64 {
    var y = x;
    var n = n0;
    if (n > 1023) {
        y *= 0x1p1023;
        n -= 1023;
        if (n > 1023) {
            y *= 0x1p1023;
            n -= 1023;
            if (n > 1023) n = 1023;
        }
    } else if (n < -1022) {
        // two steps keep the last n below -53: no double rounding into the subnormal range
        y *= 0x1p-1022 * 0x1p53;
        n += 1022 - 53;
        if (n < -1022) {
            y *= 0x1p-1022 * 0x1p53;
            n += 1022 - 53;
            if (n < -1022) n = -1022;
        }
    }
    return y * asF64(@as(u64, @intCast(0x3ff + n)) << 52);
}

/// Converts a double to int32 as C's `(int)` does on x86-64 (`cvttsd2si`): toward zero, and
/// 0x80000000 where the value has no int32.
pub inline fn toI32(x: f64) i32 {
    if (!(x > -2147483649.0 and x < 2147483648.0)) return std_min_i32;
    return @import("value").number.clampInt(i32, x);
}

const std_min_i32: i32 = -2147483648;

/// The table of a `[N]u64` of bits as doubles.
pub fn doubles(comptime n: usize, comptime b: [n]u64) [n]f64 {
    return @bitCast(b);
}
