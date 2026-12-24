# Third-party code in the released archives

The archives of Entaxis carry a file `THIRD-PARTY-NOTICES`. It does not name the parts below, which
the archives hold as well. This page names them, with their licences, for every release that is out.
`LICENSE` of an archive (Apache-2.0) covers the archive's own code and does not cover these parts.

## Which archives

- `entaxis` 0.5.0, 0.5.2, 0.6.0, 0.6.1, 0.6.2, 0.6.3, 0.7.0, 0.7.1, 0.7.2, 0.7.3, 0.7.4 and 0.7.5, on every
  platform: `bin/entaxis-systems`, `bin/entaxis-realize` and, from 0.6.3, `lib/entaxis_systems.wasm`.
- `entaxis-ui` 0.4.0, 0.5.0, 0.5.1 and 0.6.0, on every platform:
  `browser/website/runtime/entaxis_systems.wasm.gz`.

`entaxis` 0.2.0 to 0.4.0, `entaxis-ui` 0.3.0, `entaxis-dev-tools` and `entaxis-spec` do not hold the
elementary functions of part 1.

## 1. Elementary functions from the GNU C Library 2.44

`exp`, `ln`, `log2`, `pow`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan` and `atan2` are a translation to
Zig of files in `sysdeps/ieee754/dbl-64/` of the GNU C Library 2.44, with their tables. The
translation is a work based on that library, under the GNU Lesser General Public License, version 2.1
or (at your option) any later version: [`licenses/LGPL-2.1.txt`](licenses/LGPL-2.1.txt).

- `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, from `s_sin.c`, `s_tan.c`, `e_asin.c`, `s_atan.c`,
  `e_atan2.c` and the tables beside them: IBM Accurate Mathematical Library, written by
  International Business Machines Corp. Copyright (C) 2001-2026 Free Software Foundation, Inc.
- `exp`, `ln`, `log2`, `pow`, from `e_exp.c`, `e_log.c`, `e_log2.c`, `e_pow.c` and their `_data.c` files:
  Copyright (C) 2018-2026 Free Software Foundation, Inc.

`log10` and the reduction of large arguments by pi/2, from `e_log10.c`, `e_rem_pio2.c` and
`k_rem_pio2.c` of the same directory, carry this notice:

```text
Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.

Developed at SunPro, a Sun Microsystems, Inc. business.
Permission to use, copy, modify, and distribute this
software is freely granted, provided that this notice
is preserved.
```

The source of the translation stands in [`elementary-functions/libm/`](elementary-functions/libm/),
the files that 0.6.0 and every later release were built from. Each file names the file of the GNU C
Library that it translates. They were changed from C to Zig in December 2026, and each fused
multiply-add that GCC makes there is written out. In 0.5.0 and 0.5.2 one line of `util.zig` differs: the last
line of `toI32` was `return @intFromFloat(x);`. The files need one function of the rest of the
program, `clampInt(i32, x)`, which converts a number to an integer, stops at the type's
bounds and gives 0 for NaN. The original is in the GNU C Library 2.44, <https://ftp.gnu.org/gnu/glibc/>.

You may change these files and use them under that licence.

## 2. Error function and gamma function from FreeBSD and musl

`erf`, `erfc` and `lgamma` follow `s_erf.c` and `e_lgamma_r.c` of FreeBSD's `lib/msun/src`, with kernels
from `e_exp.c`, `e_pow.c`, `e_log.c`, `k_log.h`, `k_sin.c` and `k_cos.c` there. They carry this notice (in
`e_lgamma_r.c`, `e_log.c`, `k_log.h`, `k_sin.c` and `k_cos.c` the second line reads "Developed at SunSoft"; in
`e_exp.c` and `e_pow.c` the year is 2004 and the second line is missing):

```text
Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.

Developed at SunPro, a Sun Microsystems, Inc. business.
Permission to use, copy, modify, and distribute this
software is freely granted, provided that this notice
is preserved.
```

`gamma` follows `src/math/tgamma.c` of musl, under musl's MIT licence, whose text stands in the
`THIRD-PARTY-NOTICES` of each archive and in
[`tools/spec-release/notices/musl.txt`](../tools/spec-release/notices/musl.txt).

## 3. Unicode data

The tables of letters, digits and case in the same files are made from the Unicode Character Database, under the
Unicode License V3: [`licenses/Unicode-3.0.txt`](licenses/Unicode-3.0.txt).
