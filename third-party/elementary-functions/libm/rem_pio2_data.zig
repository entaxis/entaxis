//! Generated from glibc 2.44 `sysdeps/ieee754/dbl-64/k_rem_pio2.c` (bits of each double).

pub const two24: f64 = @bitCast(@as(u64, 0x4170000000000000)); // 0x1p+24
pub const twon24: f64 = @bitCast(@as(u64, 0x3e70000000000000)); // 0x1p-24
pub const pio2_bits = [8]u64{
    0x3ff921fb40000000,
    0x3e74442d00000000,
    0x3cf8469880000000,
    0x3b78cc5160000000,
    0x39f01b8380000000,
    0x387a252040000000,
    0x36e3822280000000,
    0x3569f31d00000000,
};
