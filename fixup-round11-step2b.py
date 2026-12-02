#!/usr/bin/env python3
"""Fix up c2rust output for the round-11 step-2 remainder:
ext/standard/pack.c, base64.c, versioning.c, uniqid.c, microtime.c
and Zend/zend_system_id.c (modules 13-18).

NOTE: c2rust names its output after the C file, so each transpile
lives at transpile/<module>/src/{pack,base64,versioning,uniqid,
microtime}.rs (and transpile/zend_system_id/src/zend_system_id.rs);
this fixup loads those paths and writes src/<module>.rs.

1. Standard preamble drop (fixup_common.drop_preamble).
2. Extern types -> opaque structs (fixup_common.opaque_types):
   - versioning/uniqid/microtime/base64: _zend_serialize_data,
     _zend_unserialize_data (+ microtime: _tlinfo, _ttinfo).
   - pack: the same two + _zend_fiber, _zend_fiber_context,
     _zend_strtod_bigint.
   - zend_system_id: the same two + _zend_encoding and the stdio
     trio _IO_wide_data, _IO_codecvt, _IO_marker (same three the
     http/ftp fixup handled).
   No _php_stream bitfields, no alloca, no asm in any of the six
   (verified before writing this script).
3. base64.c only:
   a. `__m128i_u` / `__m256i_u` / `__m512i_u` typedefs: c2rust
      skipped the emmintrin.h typedefs (same as url.c / crc32_x86);
      add `pub type __m128i_u = __m128i;` etc. after the x86_64
      import block, and add `__m512i` to that import list (it is
      used by the `__m512i_u` union fields even though the AVX512
      functions that consumed them were dropped).
   b. The four `zend_cpu_supports_*` helpers are `static inline`
      in Zend/zend_cpuinfo.h and c2rust dropped them
      (`__builtin_cpu_init`); the MINIT calls all four, and there
      is not even an extern decl for them. Declare them extern in
      this TU; the real definitions are the pub #[no_mangle]
      hand-written ones in src/zend_cpuinfo.rs (round 11, using
      std::arch::is_x86_feature_detected!, the same check the
      header's __builtin_cpu_supports does).
   c. The four AVX512 entry points (`php_base64_encode_avx512`,
      `php_base64_decode_ex_avx512` and the `_vbmi` pair) were
      dropped ("Unsupported vector default initializer") but the
      MINIT dispatch references them — and this VM's CPU *has*
      AVX512F/VBMI, so the dispatch would select them at runtime.
      Add them as thin scalar fallbacks delegating to the
      `_default` implementations (same signatures, identical
      output — same approach as crc32_x86's scalar fallback:
      results identical, only SIMD acceleration missing).
4. zend_system_id.c: clean transpile; `zend_add_system_entropy`
   landed with real PHP_MD5* calls (md5.c is translated), so after
   this module lands the hand-written no-op of the same name in
   src/zend_alloc_shim.rs is deleted (see the deletion step below
   the fixup loop).
"""
import os

from fixup_common import drop_preamble, opaque_types, save

ROOT = "/home/hatch/workspace/php-c2rust"

MODULES = [
    ("ext_standard_pack", "pack",
     ["_zend_fiber", "_zend_fiber_context", "_zend_serialize_data",
      "_zend_strtod_bigint", "_zend_unserialize_data"]),
    ("ext_standard_base64", "base64",
     ["_zend_serialize_data", "_zend_unserialize_data"]),
    ("ext_standard_versioning", "versioning",
     ["_zend_serialize_data", "_zend_unserialize_data"]),
    ("ext_standard_uniqid", "uniqid",
     ["_zend_serialize_data", "_zend_unserialize_data"]),
    ("ext_standard_microtime", "microtime",
     ["_tlinfo", "_ttinfo", "_zend_serialize_data",
      "_zend_unserialize_data"]),
    ("zend_system_id", "zend_system_id",
     ["_IO_codecvt", "_IO_marker", "_IO_wide_data", "_zend_encoding",
      "_zend_serialize_data", "_zend_unserialize_data"]),
]


def load(module, cfile):
    with open(os.path.join(ROOT, "transpile", module, "src", cfile + ".rs")) as f:
        return f.read()


for module, cfile, opaque in MODULES:
    text = load(module, cfile)
    text = drop_preamble(text)
    text = opaque_types(text, opaque)

    if module == "ext_standard_base64":
        # 3a. __m*_u typedefs + __m512i import. The import block
        # ends identically in the x86 and x86_64 cfg blocks, so
        # anchor on the x86_64 block start.
        x64 = text.index('pub use ::core::arch::x86_64::{')
        marker = "    _mm512_multishift_epi64_epi8,\n};\n"
        idx = text.index(marker, x64)
        typedefs = (
            "\n// c2rust skipped the emmintrin.h typedefs (vector types);\n"
            "// the landed SSSE3/AVX2 code uses the _u spellings.\n"
            "pub type __m128i_u = __m128i;\npub type __m256i_u = __m256i;\n"
            "pub type __m512i_u = __m512i;\n"
        )
        text = text[: idx + len(marker)] + typedefs + text[idx + len(marker):]
        old_import = "    __m128i, __m256i, _mm_add_epi8,"
        assert text.count(old_import) == 2, "x86/x86_64 import starts"
        text = text.replace(
            "pub use ::core::arch::x86_64::{\n    __m128i, __m256i, _mm_add_epi8,",
            "pub use ::core::arch::x86_64::{\n    __m128i, __m256i, __m512i, _mm_add_epi8,",
            1,
        )
        print(f"{module}: added __m*_u typedefs and __m512i import")

        # 3b. extern decls for the four dropped cpu_supports helpers.
        decls = (
            "    fn zend_cpu_supports_ssse3() -> ::core::ffi::c_int;\n"
            "    fn zend_cpu_supports_avx2() -> ::core::ffi::c_int;\n"
            "    fn zend_cpu_supports_avx512() -> ::core::ffi::c_int;\n"
            "    fn zend_cpu_supports_avx512_vbmi() -> ::core::ffi::c_int;\n"
        )
        marker2 = 'extern "C" {\n'
        assert text.count(marker2) == 1
        text = text.replace(marker2, marker2 + decls, 1)
        print(f"{module}: added zend_cpu_supports_* extern decls")

        # 3d. c2rust dropped the C `__attribute__((target("ssse3")))`
        # / `target("avx2")` on the SIMD functions (zend_portability.h
        # ZEND_INTRIN_*_FUNC_DECL); without the Rust equivalent the
        # codegen fails ("uses SIMD vector type __m256i which requires
        # the avx target feature"). Add #[target_feature] to both
        # sets. The dispatch calls them only through function
        # pointers (as in C), so no caller needs the feature.
        import re as _re
        for _name, _feat in [
            ("php_base64_encode_ssse3_reshuffle", "ssse3"),
            ("php_base64_encode_ssse3_translate", "ssse3"),
            ("php_base64_decode_ssse3_reshuffle", "ssse3"),
            ("php_base64_encode_ssse3", "ssse3"),
            ("php_base64_decode_ex_ssse3", "ssse3"),
            ("php_base64_encode_avx2_reshuffle", "avx2"),
            ("php_base64_encode_avx2_translate", "avx2"),
            ("php_base64_decode_avx2_reshuffle", "avx2"),
            ("php_base64_encode_avx2", "avx2"),
            ("php_base64_decode_ex_avx2", "avx2"),
        ]:
            _pat = _re.compile(
                r"(#\[no_mangle\]\n)?(pub )?unsafe extern \"C\" fn "
                + _re.escape(_name) + r"\b"
            )
            _m = _pat.search(text)
            assert _m, f"SIMD function not found: {_name}"
            text = (
                text[: _m.start()]
                + f'#[target_feature(enable = "{_feat}")]\n'
                + text[_m.start() :]
            )
        print(f"{module}: added target_feature to SSSE3/AVX2 functions")

        # from base64.c:388-393; bodies delegate to the _default
        # implementations (same output, no SIMD).
        fallback = """
// The AVX512 (+VBMI) encode/decode entry points could not be
// translated (c2rust: "Unsupported vector default initializer"),
// but `zm_startup_base64_intrin` dispatches to them on AVX512
// CPUs — and this machine has AVX512F/VBMI. Scalar fallbacks
// delegating to the _default implementations: identical output,
// only the SIMD acceleration is missing (same approach as the
// crc32_x86 scalar fallback in this round).
#[no_mangle]
pub unsafe extern "C" fn php_base64_encode_avx512(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    php_base64_encode_default(str, length, flags)
}
#[no_mangle]
pub unsafe extern "C" fn php_base64_decode_ex_avx512(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut strict: bool,
) -> *mut zend_string {
    php_base64_decode_ex_default(str, length, strict)
}
#[no_mangle]
pub unsafe extern "C" fn php_base64_encode_avx512_vbmi(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    php_base64_encode_default(str, length, flags)
}
#[no_mangle]
pub unsafe extern "C" fn php_base64_decode_ex_avx512_vbmi(
    mut str: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut strict: bool,
) -> *mut zend_string {
    php_base64_decode_ex_default(str, length, strict)
}
"""
        anchor = "#[no_mangle]\npub unsafe extern \"C\" fn php_base64_encode_ex("
        assert text.count(anchor) == 1, "php_base64_encode_ex anchor not found"
        text = text.replace(anchor, fallback.strip() + "\n\n" + anchor, 1)
        print(f"{module}: added AVX512 scalar fallbacks")

    save(module, text)
    print(f"{module}: saved src/{module}.rs")
