#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/string.c (round 7, module 2).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_string/src/string.rs (not
ext_standard_string.rs); this fixup loads that path and writes
src/ext_standard_string.rs.

1. Standard preamble drop.
2. 11 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data, _zend_strtod_bigint,
   _zend_encoding, _zend_fiber, _zend_fiber_context (Zend ones),
   php_unserialize_data, php_serialize_data (main/php_var.h).
   (Same set as basic_functions.c — the same headers are pulled in.)
3. `c2rust-bitfields` fix: `_php_stream` (main/php_streams.h) uses
   `#[derive(BitfieldStruct)]` + 8 `#[bitfield]` attributes for the
   flag fields packed into a u16, but the `c2rust-bitfields` crate is
   not a dependency. The accessors are never called in this TU, so
   drop the derive + the attributes and keep the `[u8; 2]` storage
   field as-is (identical layout). Same as basic_functions.c.
4. `__m128i_u` typedef: c2rust skipped it ("Unsupported type
   Vector") — it is the unaligned `__m128i` variant from
   <immintrin.h>, used by the `__loadu_si128` / `__storeu_si128`
   packed structs in `php_strtr_ex` and by `_mm_storeu_si128`
   casts. Add `pub type __m128i_u = __m128i;` (layout-identical;
   the `_u` variant only relaxes alignment, and `__m128i` is the
   same 16-byte vector type).
5. Hand-write `zend_cpu_supports_sse42`: c2rust failed it with
   "Unimplemented builtin __builtin_cpu_init" (Zend/zend_cpuinfo.h
   static inline, `__builtin_cpu_supports("sse4.2")`). The
   hand-written version uses the stable `__cpuid_count` intrinsic
   (same approach as round 6's zend_cpuinfo.rs): CPUID.1:ECX bit 20
   is SSE4.2. It is called once, from `zm_startup_string_intrin`,
   to pick the `php_addslashes_sse42` vs `php_addslashes_default`
   implementation.
6. `#[target_feature(enable = "sse4.2")]` on
   `php_addslashes_sse42`: it is the only function using an
   SSE4.2-only intrinsic (`_mm_cmpestrm`); the other `_mm_*` uses
   (`php_strtr_ex`) are SSE2, which is baseline on x86_64. Without
   the attribute rustc refuses the intrinsic. The function is only
   ever called through the `php_addslashes_ptr` function pointer,
   set by `zm_startup_string_intrin` after the CPUID check.

7. Alloca emulation: 2 sites miss the `as *mut c_void` cast —
   the `if` branch of the alloca emulation yields `*mut c_void`
   (heap path) while the `else` branch yields `*mut u8`, so the
   `if`/`else` types mismatch (E0308). Same fix as array.c.

Clean transpile otherwise: 0 asm/f128/intrinsics/VaList sites, no
`zend_ce_closure` importer-quirk functions, no
`zend_call_stack_position`.

6,474-line TU; defines 70 `zif_*` string functions (`zif_strpos`,
`zif_substr`, `zif_explode`, `zif_implode`, `zif_trim`,
`zif_strtoupper`, `zif_str_repeat`, `zif_str_pad`, `zif_strrev` and
friends; `strlen` itself is a Zend builtin in
zend_builtin_functions.c, round 5) plus the `php_*` helpers
(`php_strtr`, `php_explode`,
`php_implode`, `php_addslashes` + the SSE4.2/default variants,
`php_strip_tags`, ...) and `zm_startup_string_intrin` (the
string-intrin submodule MINIT, called by `zm_startup_basic`).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_string"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_string/src/string.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_fiber",
    "_zend_fiber_context",
    "php_unserialize_data",
    "php_serialize_data",
]

CPU_SUPPORTS_SSE42 = """#[inline(always)]
unsafe fn zend_cpu_supports_sse42() -> ::core::ffi::c_int {
    // Hand-written (round 7): c2rust cannot translate
    // `__builtin_cpu_init` / `__builtin_cpu_supports` in
    // Zend/zend_cpuinfo.h. Equivalent check: CPUID.1:ECX bit 20 is
    // SSE4.2, via the stable `__cpuid_count` intrinsic (same approach
    // as round 6's zend_cpuinfo.rs).
    let cpuid = ::core::arch::x86_64::__cpuid_count(1, 0);
    ((cpuid.ecx >> 20) & 1) as ::core::ffi::c_int
}
"""

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
print("no asm/f128/intrinsics/VaList/closure-quirk sites (as expected)")

# 3. _php_stream bitfields: drop the BitfieldStruct derive and the
#    #[bitfield(...)] attributes (multi-line form included).
old_derive = "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct _php_stream {"
assert text.count(old_derive) == 1
text = text.replace(
    old_derive,
    "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_stream {",
    1,
)
new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
assert n == 8, f"expected 8 bitfield attributes, removed {n}"
text = new_text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("dropped _php_stream BitfieldStruct derive + 8 bitfield attributes")

# 4. __m128i_u: alias the unaligned vector type to __m128i.
assert "__m128i_u" in text and "pub type __m128i_u" not in text
anchor = 'extern "C" {'
assert text.count(anchor) == 1
text = text.replace(
    anchor,
    "// c2rust skipped the __m128i_u typedef (unsupported Vector\n"
    "// type); it is the unaligned __m128i variant from <immintrin.h>,\n"
    "// layout-identical to __m128i (same 16-byte vector).\n"
    "pub type __m128i_u = __m128i;\n\n" + anchor,
    1,
)
print("aliased __m128i_u to __m128i")

# 5. Hand-write zend_cpu_supports_sse42 before its only caller.
marker = "#[no_mangle]\npub unsafe extern \"C\" fn zm_startup_string_intrin("
assert text.count(marker) == 1
assert "zend_cpu_supports_sse42" in text  # the caller references it
text = text.replace(marker, CPU_SUPPORTS_SSE42 + marker, 1)
print("hand-wrote zend_cpu_supports_sse42 (CPUID.1:ECX bit 20)")

# 6. SSE4.2 target feature on php_addslashes_sse42 (only user of
#    _mm_cmpestrm in this TU).
marker2 = "#[no_mangle]\npub unsafe extern \"C\" fn php_addslashes_sse42("
assert text.count(marker2) == 1
text = text.replace(
    marker2,
    "#[no_mangle]\n#[target_feature(enable = \"sse4.2\")]\npub unsafe extern \"C\" fn php_addslashes_sse42(",
    1,
)
print("added #[target_feature(enable = \"sse4.2\")] to php_addslashes_sse42")

# 7. Alloca emulation: 2 sites miss the `as *mut c_void` cast.
old_ptr = "alloca_allocations.last_mut().unwrap().as_mut_ptr()\n"
assert text.count(old_ptr) == 2, f"expected 2 alloca sites, found {text.count(old_ptr)}"
text = text.replace(
    old_ptr,
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void\n",
)
print("added missing *mut c_void cast to 2 alloca branches")

save(MODULE, text)
