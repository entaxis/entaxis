//! The functions of `libm.zig` against the result bits of glibc 2.44's FMA build
//! (`vectors.zig`): equal bit for bit, a NaN equal to any NaN (its payload is the host's).

const std = @import("std");
const libm = @import("libm.zig");
const v = @import("vectors.zig");

fn same(want: u64, got: f64) bool {
    const w: f64 = @bitCast(want);
    if (w != w) return got != got;
    return want == @as(u64, @bitCast(got));
}

fn check1(name: []const u8, f: *const fn (f64) f64, cases: []const [2]u64) !void {
    var bad: usize = 0;
    for (cases) |c| {
        const got = f(@bitCast(c[0]));
        if (!same(c[1], got)) {
            bad += 1;
            std.debug.print("{s}(0x{x:0>16}): want 0x{x:0>16}, got 0x{x:0>16}\n", .{ name, c[0], c[1], @as(u64, @bitCast(got)) });
        }
    }
    try std.testing.expectEqual(@as(usize, 0), bad);
}

fn check2(name: []const u8, f: *const fn (f64, f64) f64, cases: []const [3]u64) !void {
    var bad: usize = 0;
    for (cases) |c| {
        const got = f(@bitCast(c[0]), @bitCast(c[1]));
        if (!same(c[2], got)) {
            bad += 1;
            std.debug.print("{s}(0x{x:0>16}, 0x{x:0>16}): want 0x{x:0>16}, got 0x{x:0>16}\n", .{ name, c[0], c[1], c[2], @as(u64, @bitCast(got)) });
        }
    }
    try std.testing.expectEqual(@as(usize, 0), bad);
}

test "exp" {
    try check1("exp", &libm.exp, &v.exp);
}

test "log" {
    try check1("log", &libm.log, &v.log);
}

test "log2" {
    try check1("log2", &libm.log2, &v.log2);
}

test "log10" {
    try check1("log10", &libm.log10, &v.log10);
}

test "pow" {
    try check2("pow", &libm.pow, &v.pow);
}

test "sin" {
    try check1("sin", &libm.sin, &v.sin);
}

test "cos" {
    try check1("cos", &libm.cos, &v.cos);
}

test "tan" {
    try check1("tan", &libm.tan, &v.tan);
}

test "asin" {
    try check1("asin", &libm.asin, &v.asin);
}

test "acos" {
    try check1("acos", &libm.acos, &v.acos);
}

test "atan" {
    try check1("atan", &libm.atan, &v.atan);
}

test "atan2" {
    try check2("atan2", &libm.atan2, &v.atan2);
}

/// An input, the reference's result (`query`, the clean binary) and the result of the other
/// reading of the place.
const Reading = struct { x: f64, y: f64 = 0, want: f64, other: f64 };

fn checkReading(name: []const u8, f: anytype, cases: []const Reading) !void {
    for (cases) |c| {
        const got = if (@TypeOf(f) == *const fn (f64) f64) f(c.x) else f(c.y, c.x);
        if (@as(u64, @bitCast(got)) != @as(u64, @bitCast(c.want))) {
            std.debug.print("{s}({e}): want {e}, got {e}\n", .{ name, c.x, c.want, got });
            return error.TestUnexpectedResult;
        }
        try std.testing.expect(c.other != c.want);
    }
}

test "the four places where the fusion readings of 01 §10.1.12 decide (probed)" {
    // `s_sin.c` `do_sin`: `c = fma(x, dx, xx * fma(xx, fma(xx, cs6, cs4), cs2))`; the other
    // reading fuses the second product, `fma(xx, .., x * dx)`. `cos` for 0.855469 <= |x| <
    // 2.426265, `sin` past the reduction by pi/2.
    try checkReading("cos", &libm.cos, &.{
        .{ .x = -9.714337118253557e-1, .want = 0.5641163021688759, .other = 0.564116302168876 },
        .{ .x = -1.738654188787556, .want = -0.16707070392497034, .other = -0.1670707039249703 },
        .{ .x = -1.2569730174992815, .want = 0.3086974637388769, .other = 0.30869746373887696 },
        .{ .x = 2.121901945051386, .want = -0.5236294759500818, .other = -0.5236294759500817 },
    });
    try checkReading("sin", &libm.sin, &.{
        .{ .x = 4.24873797678715e4, .want = 0.46241833331340226, .other = 0.4624183333134023 },
        .{ .x = 9.359365114536248e4, .want = -0.626605864810255, .other = -0.6266058648102549 },
        .{ .x = 3.0627854073247392e4, .want = -0.45047151119116297, .other = -0.4504715111911629 },
    });
    // `e_atan2.c` (i), |y| / x >= 1/16: `fma(v, t2, fma(dv, t2, (v * v) * p))`; the other
    // reading `fma(v, t2, fma(v * v, p, dv * t2))`.
    try checkReading("atan2", &libm.atan2, &.{
        .{ .y = 5.024416588111834e2, .x = 8.901992919751838e2, .want = 0.5138428392729127, .other = 0.5138428392729126 },
        .{ .y = 1.7820527961254864e1, .x = 7.19244400235168e1, .want = 0.24287624485204581, .other = 0.2428762448520458 },
        .{ .y = -9.512788972010359e-3, .x = 4.472684948263824e-2, .want = -0.20956365513214567, .other = -0.20956365513214564 },
    });
    // `e_asin.c` `acos`, 0.96875 <= |x| < 1: `py = p (y + cc)` hoisted and rounded; the other
    // reading fuses it into each arm.
    try checkReading("acos", &libm.acos, &.{
        .{ .x = 9.698922650298707e-1, .want = 0.24600828886294654, .other = 0.2460082888629465 },
        .{ .x = -9.716050891664691e-1, .want = 2.902718978944121, .other = 2.9027189789441206 },
        .{ .x = 9.749796646969904e-1, .want = 0.2241667829483445, .other = 0.22416678294834447 },
        .{ .x = -9.73027661761662e-1, .want = 2.9088074772651327, .other = 2.908807477265133 },
    });
    // `s_atan.c`, 16 <= |x| < 1/1.9e-16: `ESUB`'s branch gone, `ww` and `yy * (w v)` fused;
    // the other reading keeps the branch, `((HPI1 + cor) - w ((1 - t1) - t2)) - p (w v)`.
    try checkReading("atan", &libm.atan, &.{
        .{ .x = -1.942302423285116e1, .want = -1.5193564576815046, .other = -1.5193564576815044 },
        .{ .x = -1.6191492230721085e1, .want = -1.5091138443477166, .other = -1.5091138443477163 },
        .{ .x = 1.9735183189970385e1, .want = 1.5201687010538216, .other = 1.5201687010538214 },
        .{ .x = 4.014318409959719e1, .want = 1.5458906485432926, .other = 1.5458906485432924 },
    });
}

test "the values of 01 §10.1.12 and §10.3" {
    try std.testing.expectEqual(@as(f64, 0.40489178628508343), libm.atan2(3, 7));
    try std.testing.expectEqual(@as(f64, 2.718281828459045), libm.exp(1));
    try std.testing.expectEqual(@as(f64, 0.7853981633974483), libm.atan2(1, 1));
    try std.testing.expectEqual(@as(f64, 3.141592653589793), libm.atan2(0, -1));
    try std.testing.expectEqual(@as(f64, 1e16), libm.pow(10, 16));
    try std.testing.expectEqual(@as(f64, -8), libm.pow(-2, 3));
    try std.testing.expect(std.math.isNan(libm.pow(-8, 1.0 / 3.0)));
    try std.testing.expectEqual(@as(f64, 0x1p-1074), libm.exp(-744.44007192138126231410729));
}
