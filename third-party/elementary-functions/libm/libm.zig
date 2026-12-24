//! The elementary functions of 01 §10.1.12, our own implementation: bit for bit the results of
//! glibc 2.44's `libm` on x86-64 in its FMA build (`sysdeps/ieee754/dbl-64/`, compiled with
//! `-mfma -mavx2` and GCC's `-ffp-contract=fast`), on every host. Each file ports one source
//! of that directory; every multiply-add GCC fused there is an `@mulAdd` here (`util.fma`),
//! every other operation rounds on its own. The tables are glibc's, as the bits of each double.
//!
//! The results match the C library's symbols the reference calls (`exp@GLIBC_2.29`,
//! `log@GLIBC_2.29`, `pow@GLIBC_2.29`, `log2@GLIBC_2.29`, `log10`, `sin`, `cos`, `tan`, `asin`,
//! `acos`, `atan`, `atan2` of `GLIBC_2.2.5`), their wrappers included (a domain error of
//! `log10`, `asin`, `acos` is a NaN with no sign).

pub const exp = @import("exp.zig").exp;
pub const log = @import("log.zig").log;
pub const log2 = @import("log2.zig").log2;
pub const log10 = @import("log10.zig").log10;
pub const pow = @import("pow.zig").pow;
pub const sin = @import("sin.zig").sin;
pub const cos = @import("sin.zig").cos;
pub const tan = @import("tan.zig").tan;
pub const asin = @import("asin.zig").asin;
pub const acos = @import("asin.zig").acos;
pub const atan = @import("atan.zig").atan;
pub const atan2 = @import("atan2.zig").atan2;

test {
    _ = @import("tests.zig");
}
