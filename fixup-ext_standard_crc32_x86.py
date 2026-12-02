#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/crc32_x86.c (round 11,
module 12).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_crc32_x86/src/crc32_x86.rs; this
fixup loads that path and writes src/ext_standard_crc32_x86.rs.

1. Standard preamble drop.
2. `__m128i_u` (emmintrin.h: typedef __m128i __m128i_u) is used by
   the packed `__loadu_si128` struct, but c2rust skipped the
   typedef ("Unsupported type Vector"); hand-write it as an alias
   of the already-imported __m128i (same as zend_operators.rs /
   ext_standard_url.rs).
3. PCLMUL batch functions: c2rust FAILED to translate
   `crc32_pclmul_batch` / `crc32_pclmul_reflected_batch`
   ("Unimplemented builtin __builtin_ia32_pclmulqdq128"), so both
   were dropped and `crc32_sse42_pclmul_update` references them.
   The SIMD entry point is replaced with a deliberate scalar
   fallback returning 0 ("0 bytes processed by SIMD"), which makes
   php_crc32_bulk_update (crc32.c) run its scalar table loop over
   the whole input — exactly the path C takes on a CPU without
   PCLMUL. CRC results are identical; only the acceleration is
   missing. The MINIT (`zm_startup_crc32_x86_intrin`, made pub
   below) can still be called: it just points the dispatch at the
   fallback. Re-enable by hand-writing the two batch functions
   with #[target_feature(enable = "pclmulqdq")] if speed matters.
4. Make `zm_startup_crc32_x86_intrin` (the MINIT) pub so the
   harness can call it — same pattern as round 7's
   `zm_startup_string_intrin` (BASIC_MINIT_SUBMODULE
   (crc32_x86_intrin) in basic_functions.c:321).

Clean transpile otherwise: 0 f128/VaList/alloca/asm sites, no
bitfields, no zend_ce_closure importer-quirk functions. The C
build uses ZEND_INTRIN_SSE4_2_PCLMUL_FUNC_PTR (not ifunc), so the
dispatch is a plain function pointer — no ifunc handling needed.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, save

MODULE = "ext_standard_crc32_x86"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_crc32_x86/src/crc32_x86.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "zend_ce_closure" not in text
assert "alloca(" not in text and "do_alloca" not in text
assert "::core::ffi::VaListImpl" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print(f"{MODULE}: no asm/f128/intrinsics/alloca/VaList/bitfield/closure-quirk sites")

# 2b. The MINIT calls `zend_cpu_supports_sse42()`, but c2rust
# dropped that function (and its decl) from this TU along with
# `__builtin_cpu_init`. The real definition now lives pub in
# zend_cpuinfo.rs (round 11); declare it here so the call links.
old = """extern "C" {
    fn zend_cpu_supports(feature: zend_cpu_feature) -> ::core::ffi::c_int;
}
"""
assert text.count(old) == 1, "extern block not found"
text = text.replace(
    old,
    old[:-2]
    + "    fn zend_cpu_supports_sse42() -> ::core::ffi::c_int;\n}\n",
    1,
)
print(f"{MODULE}: added zend_cpu_supports_sse42 extern decl")

# 2. __m128i_u typedef, appended after the x86_64 import block.
old = """#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128i, _mm_cvtsi32_si128, _mm_loadu_si128, _mm_move_epi64, _mm_setzero_si128,
    _mm_shuffle_epi8, _mm_slli_si128, _mm_xor_si128,
};
"""
assert text.count(old) == 1, "x86_64 intrinsics import block not found"
text = text.replace(
    old,
    old
    + "// __m128i_u is the unaligned 128-bit vector type from emmintrin.h\n"
    + "// (typedef __m128i __m128i_u); c2rust skipped the typedef\n"
    + "// (\"Unsupported type Vector\"); alias of the already-imported\n"
    + "// __m128i (same as zend_operators.rs / ext_standard_url.rs).\n"
    + "pub type __m128i_u = __m128i;\n",
    1,
)
print(f"{MODULE}: added __m128i_u = __m128i typedef")

# 3. SIMD entry point -> deliberate scalar fallback (see docstring).
m = re.search(
    r"#\[no_mangle\]\npub unsafe extern \"C\" fn crc32_sse42_pclmul_update\(\n.*?^}\n",
    text,
    re.M | re.S,
)
assert m, "crc32_sse42_pclmul_update not found"
fallback = """#[no_mangle]
pub unsafe extern "C" fn crc32_sse42_pclmul_update(
    type_0: X86_CRC32_TYPE,
    crc: *mut uint32_t,
    p: *const ::core::ffi::c_uchar,
    nr: size_t,
) -> size_t {
    // Deliberate scalar fallback (round 11): the PCLMUL batch
    // functions (crc32_pclmul_batch / crc32_pclmul_reflected_batch)
    // could not be translated — c2rust fails on
    // __builtin_ia32_pclmulqdq128 ("Unimplemented builtin"), so
    // both were dropped. Returning 0 means "0 bytes processed by
    // SIMD", and php_crc32_bulk_update (crc32.c) then runs the
    // scalar table loop over the whole input — exactly the path C
    // takes on a CPU without PCLMUL. CRC results are identical;
    // only the acceleration is missing.
    let _ = (type_0, crc, p, nr);
    0 as size_t
}
"""
text = text[: m.start()] + fallback + text[m.end():]
assert "crc32_pclmul_batch(crc" not in text
assert "crc32_pclmul_reflected_batch(crc" not in text
print(f"{MODULE}: replaced SIMD entry point with scalar fallback")

# 4. The MINIT is already pub in the transpile output (unlike
# zm_startup_json / zm_startup_uri, which needed making pub) —
# verify and leave it.
old2 = 'pub unsafe extern "C" fn zm_startup_crc32_x86_intrin('
assert text.count(old2) == 1, "zm_startup_crc32_x86_intrin not found/pub"
print(f"{MODULE}: zm_startup_crc32_x86_intrin already pub")

save(MODULE, text)
print(f"{MODULE}: saved src/{MODULE}.rs")
