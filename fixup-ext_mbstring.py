#!/usr/bin/env python3
"""Round 36: fixups for ext/mbstring (40 TUs, 32,280 C lines).

Transpiles were clean except 5 failed functions in 2 TUs (all
SIMD/CPUID builtins c2rust cannot translate) and 2 skipped vector
typedefs:

  - ext_mbstring_mbstring: `zend_cpu_supports_avx2`
    (__builtin_cpu_init), `zend_call_stack_position`
    (__builtin_frame_address), `mb_fast_check_utf8_default` +
    `mb_fast_check_utf8_avx2` (__builtin_ia32_psrldqi128_byteshift).
  - ext_mbstring_libmbfl_filters_mbfilter_utf16:
    `mb_utf16be_to_wchar_avx2` + `mb_utf16le_to_wchar_avx2`
    (__builtin_ia32_extract128i256).
  - Both TUs: the `__m128i_u` / `__m256i_u` typedefs were skipped
    (Unsupported type Vector).

Steps (all modules):
  1. Standard preamble drop (fixup_common.drop_preamble).
  2. Extern types -> empty repr(C) structs (opcache/pdo precedent).
     This covers the opaque oniguruma types (OnigRegex, OnigRegion,
     OnigEncodingType, ...) in php_mbregex.c — pointer-only uses.
  3. Bitfields (fix_bitfields, shared from fixup-ext_pdo.py).
  4. `__m128i_u` / `__m256i_u` type aliases (see below) where used.
  5. Hand-written private functions for the 5 failed functions
     (see below). No `::libc::` in any output (checked).
  6. `ext_functions` in mbstring.rs is `static mut` in the transpile
     — made `pub` so the harness can register the function table
     (PDO precedent).

Hand-writes:
  - `zend_cpu_supports_avx2` (both TUs): mirrors
    `__builtin_cpu_supports("avx2")` in Zend/zend_cpuinfo.h with the
    stable `__cpuid_count` / `_xgetbv` intrinsics — CPUID.7:EBX bit 5
    (AVX2) + CPUID.1:ECX bit 27 (OSXSAVE) + XCR0[2:1] (XMM+YMM).
    Same approach as round 7's `zend_cpu_supports_sse42` in
    ext_standard_string.rs. Private per TU (the inline lives in a
    header, so every TU has its own copy).
  - `zend_call_stack_position` (mbstring.rs only): the stack-slot
    stand-in from fixup-ext_json_encoder.py (round 9), inserted
    before its caller `zend_call_stack_overflowed`.
  - `mb_fast_check_utf8_default` + `mb_fast_check_utf8_avx2`
    (mbstring.rs only): scalar equivalents. Both answer the same
    question — "is this string valid UTF-8?"
    (`mb_check_str_encoding` returns the result directly) — and a
    scalar validator gives the identical bool for every input: it
    rejects 0x80-0xC1/0xF5-0xFF lead bytes, overlong forms,
    surrogates, code points > U+10FFFF and truncated sequences (the
    scan covers len+1 bytes, including the terminating NUL, like the
    vector version, so a multi-byte character cut off at the end of
    the string is caught). Same deliberate-scalar-fallback precedent
    as round 11's base64 AVX512 entry points.
  - `mb_utf16be_to_wchar_avx2` + `mb_utf16le_to_wchar_avx2`
    (mbfilter_utf16.rs only): delegate to the translated
    `mb_utf16be/le_to_wchar_default` — behavior-identical scalar
    conversion (same round-11 precedent).
  - `__m128i_u` / `__m256i_u`: aliased to the aligned `__m128i` /
    `__m256i` (imported from core::arch::x86_64 above). They are
    used only as cast targets for `_mm_storeu_si128` and in the
    packed `__storeu_si128` / `__loadu_si256` / `__storeu_si256`
    structs of the translated AVX2 bodies.

No per-module extras otherwise:
  - `mbstring_module_entry`, `zm_startup_mbstring` (MINIT),
    `zm_shutdown_mbstring`, `zm_activate_mbstring` (RINIT),
    `zm_deactivate_mbstring` (RSHUTDOWN), `zm_info_mbstring`
    (MINFO) and `zm_startup_mb_regex` (php_mbregex.rs) are already
    pub in the c2rust output.
  - onig_* calls in php_mbregex.rs stay extern declarations,
    resolved at link time via -lonig (crates/ext/build.rs) and the
    ONIG set in gen-shim.py (round 36).

Re-runnable: every step asserts its preconditions.
"""
import glob
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble

# fixup-ext_pdo.py has a hyphenated filename, so it cannot be
# imported by name; load it by path.
import importlib.util

_spec = importlib.util.spec_from_file_location(
    "fixup_ext_pdo", os.path.join(os.path.dirname(os.path.abspath(__file__)), "fixup-ext_pdo.py")
)
_fixup_pdo = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_fixup_pdo)
fix_bitfields = _fixup_pdo.fix_bitfields
fix_extern_types = _fixup_pdo.fix_extern_types

ROOT = "/home/hatch/workspace/php-c2rust"

CPU_SUPPORTS_AVX2 = """// `zend_cpu_supports_avx2` failed to translate (Unimplemented builtin
// `__builtin_cpu_init` in Zend/zend_cpuinfo.h). Hand-written (round 36),
// mirroring `__builtin_cpu_supports("avx2")`: CPUID.7:EBX bit 5 (AVX2) +
// CPUID.1:ECX bit 27 (OSXSAVE) + XCR0[2:1] (XMM+YMM state). Same
// stable-intrinsic approach as round 7's `zend_cpu_supports_sse42` in
// ext_standard_string.rs. Private per TU (the inline lives in a header,
// so every TU has its own copy).
#[inline(always)]
unsafe fn zend_cpu_supports_avx2() -> ::core::ffi::c_int {
    let cpuid7 = ::core::arch::x86_64::__cpuid_count(7, 0);
    if cpuid7.ebx & (1 << 5) == 0 {
        return 0;
    }
    let cpuid1 = ::core::arch::x86_64::__cpuid_count(1, 0);
    if cpuid1.ecx & (1 << 27) == 0 {
        return 0;
    }
    if ::core::arch::x86_64::_xgetbv(0) & 0x6 != 0x6 {
        return 0;
    }
    1
}

"""

CALL_STACK_POSITION = """// `zend_call_stack_position` failed to translate (Unimplemented builtin
// `__builtin_frame_address`). Private stub, same as round 3's
// `zend_object_handlers.rs` / round 6's `ext_standard_array.rs` / round
// 8's `zend_call_stack.rs` / round 9's `ext_json_encoder.rs`: the address
// of a stack slot is a faithful stand-in (round 1 already defines the
// `pub` version in zend_hash.rs; a second exported one would be a
// duplicate symbol). The caller is `zend_call_stack_overflowed` (the
// recursion guard).
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}

"""

UTF8_SCALAR = """// `mb_fast_check_utf8_default` and `mb_fast_check_utf8_avx2` failed to
// translate (SSE2/AVX2 vector bodies: Unimplemented builtin
// `__builtin_ia32_psrldqi128_byteshift`). Hand-written scalar equivalents
// (round 36): both answer the same question — "is this string valid
// UTF-8?" (`mb_check_str_encoding` returns the result directly) — and a
// scalar validator gives the identical bool for every input: it rejects
// 0x80-0xC1/0xF5-0xFF lead bytes, overlong forms, surrogates, code points
// > U+10FFFF and truncated sequences (the scan covers len+1 bytes,
// including the terminating NUL, like the vector version, so a
// multi-byte character cut off at the end of the string is caught). Same
// deliberate-scalar-fallback precedent as round 11's base64 AVX512 entry
// points.
unsafe extern "C" fn mb_fast_check_utf8_scalar(mut str: *mut zend_string) -> bool {
    let len = (*str).len;
    let bytes = std::slice::from_raw_parts(
        &raw const (*str).val as *const u8,
        len.wrapping_add(1),
    );
    let mut i: usize = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b < 0x80 {
            i += 1;
            continue;
        }
        let (need, min_cp): (usize, u32) = match b {
            0xC2..=0xDF => (1, 0x80),
            0xE0..=0xEF => (2, 0x800),
            0xF0..=0xF4 => (3, 0x10000),
            _ => return false,
        };
        if i + need >= bytes.len() {
            return false;
        }
        let mut cp: u32 = (b as u32) & (0x7F >> (need + 1));
        let mut j: usize = 1;
        while j <= need {
            let c = bytes[i + j];
            if c & 0xC0 != 0x80 {
                return false;
            }
            cp = (cp << 6) | ((c & 0x3F) as u32);
            j += 1;
        }
        if cp < min_cp {
            return false;
        }
        if (0xD800..0xE000).contains(&cp) {
            return false;
        }
        if cp > 0x10FFFF {
            return false;
        }
        i += need + 1;
    }
    true
}

unsafe extern "C" fn mb_fast_check_utf8_default(mut str: *mut zend_string) -> bool {
    return mb_fast_check_utf8_scalar(str);
}

unsafe extern "C" fn mb_fast_check_utf8_avx2(mut str: *mut zend_string) -> bool {
    return mb_fast_check_utf8_scalar(str);
}

"""

UTF16_AVX2 = """// `mb_utf16be_to_wchar_avx2` / `mb_utf16le_to_wchar_avx2` failed to
// translate (Unimplemented builtin `__builtin_ia32_extract128i256`).
// Hand-written scalar fallbacks (round 36): they delegate to the
// translated `_default` implementations — behavior-identical conversion,
// no AVX2. Same deliberate-scalar-fallback precedent as round 11's
// base64 AVX512 entry points.
unsafe extern "C" fn mb_utf16be_to_wchar_avx2(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    return mb_utf16be_to_wchar_default(in_0, in_len, buf, bufsize, state);
}

unsafe extern "C" fn mb_utf16le_to_wchar_avx2(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    return mb_utf16le_to_wchar_default(in_0, in_len, buf, bufsize, state);
}

"""

VECTOR_ALIASES = """// c2rust skipped the `__m128i_u` / `__m256i_u` typedefs (Unsupported
// type Vector), but the translated AVX2 bodies use them as cast targets
// for `_mm_storeu_si128` and in the packed `__storeu_si128` /
// `__loadu_si256` / `__storeu_si256` structs. The unaligned vector types
// are the aligned `__m128i` / `__m256i` (imported from core::arch::x86_64
// above) for these pointer-cast uses.
pub type __m128i_u = __m128i;
pub type __m256i_u = __m256i;

"""

MM_SUM_EPU8 = """// Hand-written (round 36): `static inline uint32_t _mm_sum_epu8`
// (mbstring.c:1791, SSE2) — c2rust imported the name but never
// emitted the function body (the static inline lives in the .c
// file, not a header). Faithful port of the C: _mm_sad_epu8 against
// zero sums the 16 unsigned bytes into two 16-bit lanes; the two
// lanes are extracted and added. SSE2 is x86_64 baseline, so no
// target_feature attribute is needed.
#[inline(always)]
unsafe fn _mm_sum_epu8(v: __m128i) -> u32 {
    let vsum = _mm_sad_epu8(v, _mm_setzero_si128());
    (_mm_cvtsi128_si32(vsum) + _mm_extract_epi16::<4>(vsum)) as u32
}

"""

# Pure-Rust replacement for c2rust's inline-asm rendering of
# Zend/zend_multiply.h:149 `zend_safe_address` (overflow-checked
# `nmemb * size + offset`). The transpile emits `mulq`/`adc` asm
# blocks via the `c2rust_asm_casts` crate, which does not exist.
# Checked arithmetic is exactly equivalent: C returns 0 and sets
# *overflow on overflow, else the product + offset with *overflow 0
# (the x86_64 branch; the i386 branch is the same shape).
SAFE_ADDRESS = """#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    match nmemb.checked_mul(size).and_then(|v| v.checked_add(offset)) {
        Some(v) => {
            *overflow = false;
            v
        }
        None => {
            *overflow = true;
            0
        }
    }
}
"""


# module -> transpile source file name (c2rust names output after the C file)
MODULES = {}
for d in sorted(glob.glob(os.path.join(ROOT, "transpile", "ext_mbstring_*"))):
    module = os.path.basename(d)
    srcs = glob.glob(os.path.join(d, "src", "*.rs"))
    assert len(srcs) == 1, f"{module}: expected 1 src, got {srcs}"
    MODULES[module] = os.path.basename(srcs[0])
assert len(MODULES) == 40, f"expected 40 mbstring modules, got {len(MODULES)}"

for module, srcfile in MODULES.items():
    src = os.path.join(ROOT, "transpile", module, "src", srcfile)
    with open(src) as f:
        text = f.read()
    print(f"{module}: {len(text.splitlines())} lines in")
    text = drop_preamble(text)
    text, n_ext = fix_extern_types(text)
    if n_ext:
        print(f"  fixed {n_ext} extern types -> empty repr(C) structs")
    text, n_bf = fix_bitfields(text)
    if n_bf:
        print(f"  fixed {n_bf} bitfield structs with hand-written accessors")
    assert "::libc::" not in text, f"{module}: ::libc:: reference left"
    assert "unimplemented" not in text, f"{module}: unimplemented marker left"
    # Vector typedef aliases where the skipped types are used.
    if "__m128i_u" in text or "__m256i_u" in text:
        assert "__m128i" in text and "__m256i" in text, f"{module}: no __m128i/__m256i to alias"
        assert "pub type __m128i_u" not in text
        marker = "extern \"C\" {\n"
        assert text.count(marker) == 1, f"{module}: extern block anchor not unique"
        text = text.replace(marker, VECTOR_ALIASES + marker, 1)
        print("  added __m128i_u/__m256i_u aliases")
    if module == "ext_mbstring_mbstring":
        assert "fn zend_cpu_supports_avx2(" not in text
        assert "fn zend_call_stack_position(" not in text
        assert "fn mb_fast_check_utf8_default(" not in text
        assert "fn mb_fast_check_utf8_avx2(" not in text
        anchor = "unsafe extern \"C\" fn init_check_utf8() {"
        assert text.count(anchor) == 1, "init_check_utf8 anchor not unique"
        text = text.replace(
            anchor,
            CPU_SUPPORTS_AVX2 + CALL_STACK_POSITION + UTF8_SCALAR + anchor,
            1,
        )
        print("  hand-wrote zend_cpu_supports_avx2 + zend_call_stack_position + mb_fast_check_utf8_default/avx2")
        # Function table must be pub for the harness to register it.
        old_fn = "static mut ext_functions: [zend_function_entry; 66]"
        assert text.count(old_fn) == 1
        text = text.replace(old_fn, "pub " + old_fn, 1)
        print("  made ext_functions pub")
        # Strip REGISTER_INI_ENTRIES() from zm_startup_mbstring
        # (round-20 pattern): the harness registers the ini table
        # Once in INI_INIT (with the GINIT first, round-33 pattern).
        old = (
            "    zend_register_ini_entries_ex(\n"
            "        &raw const ini_entries as *const zend_ini_entry_def,\n"
            "        module_number,\n"
            "        type_0,\n"
            "    );\n"
        )
        assert old in text, "ini registration call not found in zm_startup_mbstring"
        text = text.replace(old, "", 1)
        # The ini table + GINIT + symbol registrar must be pub for
        # the harness (INI_INIT Once + per-request symbols, pcre
        # pattern — the MINIT itself runs Once, see harness.rs).
        old_ini = "static mut ini_entries: [zend_ini_entry_def; 12]"
        assert text.count(old_ini) == 1
        text = text.replace(old_ini, "pub " + old_ini, 1)
        old_ginit = 'unsafe extern "C" fn zm_globals_ctor_mbstring('
        assert old_ginit in text
        text = text.replace(old_ginit, "pub " + old_ginit, 1)
        old_sym = 'unsafe extern "C" fn register_mbstring_symbols('
        assert old_sym in text
        text = text.replace(old_sym, "pub " + old_sym, 1)
        print("  stripped ini registration from MINIT; made ini_entries + zm_globals_ctor_mbstring + register_mbstring_symbols pub")
        # Split register_mbstring_symbols() out of zm_startup_mbstring
        # (pcre round-14 pattern): the MINIT runs Once, but the
        # constants vanish after the first request (round-12 lesson),
        # so the harness registers them per request — calling both
        # in one request double-registers the 9 MB_CASE_* /
        # MB_ONIGURUMA_VERSION constants ("already defined" warnings
        # on every CLI run, first seen in the round-36 probe).
        old_call = "    register_mbstring_symbols(module_number);\n"
        assert text.count(old_call) == 1, "register_mbstring_symbols call not unique"
        text = text.replace(old_call,
            "    // NOTE (round 36): register_mbstring_symbols() is NOT called\n"
            "    // here — the harness registers the 9 MB_* constants per\n"
            "    // request (round-12 lesson; the pcre round-14 pattern).\n", 1)
        print("  split register_mbstring_symbols out of MINIT")
        assert "pub static mut mbstring_module_entry:" in text
        assert 'pub unsafe extern "C" fn zm_startup_mbstring(' in text
        assert 'pub unsafe extern "C" fn zm_shutdown_mbstring(' in text
        assert 'pub unsafe extern "C" fn zm_activate_mbstring(' in text
        assert 'pub unsafe extern "C" fn zm_deactivate_mbstring(' in text
        assert 'pub unsafe extern "C" fn zm_info_mbstring(' in text
        print("  module entry + MINIT/MSHUTDOWN/RINIT/RSHUTDOWN/MINFO already pub")
        # Round 36, check-time fixes (15 errors in the first
        # `cargo check`, all in this TU or the two below):
        # (a) `_mm_sum_epu8` was imported but never defined.
        assert text.count("_mm_sum_epu8") == 4, text.count("_mm_sum_epu8")  # 2 imports + 2 calls
        text = text.replace("    _mm_slli_si128, _mm_sum_epu8, _mm_xor_si128,\n",
                            "    _mm_slli_si128, _mm_xor_si128,\n")
        assert text.count("_mm_sum_epu8") == 2, "import removal left stray _mm_sum_epu8"
        text = text.replace("    _mm_cvtsi128_si32, _mm_loadu_si128,",
                            "    _mm_cvtsi128_si32, _mm_extract_epi16, _mm_loadu_si128,")
        assert text.count("_mm_extract_epi16") == 2
        anchor = 'unsafe extern "C" fn mb_fast_strlen_utf8('
        assert text.count(anchor) == 1, "mb_fast_strlen_utf8 anchor not unique"
        text = text.replace(anchor, MM_SUM_EPU8 + anchor, 1)
        print("  hand-wrote _mm_sum_epu8; added _mm_extract_epi16 to imports")
        # (b) `as bool` on an i32 in the strwidth loop — c2rust
        # emitted a cast Rust rejects; the expression is an int
        # used as a bool, so `!= 0`.
        old_bool = "                    as bool;\n"
        assert text.count(old_bool) == 1, "as bool site not unique"
        text = text.replace(old_bool, "                    != 0;\n", 1)
        print("  fixed i32 as bool -> != 0")
        # (c) alloca fallback returns *mut u8 while the _emalloc_*
        # branches return *mut c_void — cast the pointer.
        old_alloc = "alloca_allocations.last_mut().unwrap().as_mut_ptr()\n"
        assert text.count(old_alloc) == 1, "alloca site not unique"
        text = text.replace(old_alloc,
                            "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void\n", 1)
        print("  fixed alloca branch pointer type")
        # (d) The four bundled-pcre2 extern decls (php_pcre2_*)
        # must map to the system libpcre2-8's _8 symbols, like
        # fixup-ext_pcre.py does in the main crate — the main
        # crate's definitions carry #[link_name], so a bare extern
        # decl here is an undefined symbol at link time (first
        # seen in the test_zend_strtod link). All four verified in
        # libpcre2-8.so.0 with `nm -D`. The sibling php_pcre_mctx /
        # php_pcre_cctx / php_pcre_create_match_data /
        # php_pcre_free_match_data need no mapping — they are plain
        # pub fns in the main crate's ext_pcre module.
        for rust_name, link_name in [
            ("php_pcre2_compile", "pcre2_compile_8"),
            ("php_pcre2_code_free", "pcre2_code_free_8"),
            ("php_pcre2_get_error_message", "pcre2_get_error_message_8"),
            ("php_pcre2_match", "pcre2_match_8"),
        ]:
            old_fn = f"    fn {rust_name}("
            assert text.count(old_fn) == 1, rust_name
            text = text.replace(old_fn, f'    #[link_name = "{link_name}"]\n' + old_fn, 1)
        print("  mapped php_pcre2_* externs to libpcre2-8 _8 symbols")
    if module == "ext_mbstring_libmbfl_filters_mbfilter_base64":
        # Round 36: c2rust rendered Zend's `zend_safe_address`
        # (zend_multiply.h:149) with inline asm via the nonexistent
        # `c2rust_asm_casts` crate — replace the whole function with
        # checked arithmetic and drop the asm imports.
        assert "c2rust_asm_casts" in text
        assert text.count("asm!") == 3
        import re as _re
        pat = _re.compile(
            r'unsafe extern "C" fn zend_safe_address\(\n.*?^}\n'
            r'(?=#\[inline\(always\)\]\nunsafe extern "C" fn zend_safe_address_guarded\()',
            _re.S | _re.M,
        )
        text, n = pat.subn(SAFE_ADDRESS, text, count=1)
        assert n == 1, "zend_safe_address replacement failed"
        text = text.replace("use ::c2rust_asm_casts::AsmCastTrait;\n", "")
        text = text.replace("use ::core::arch::asm;\n", "")
        assert "c2rust_asm_casts" not in text
        assert "asm!" not in text
        assert "fn zend_safe_address(" in text
        print("  replaced asm zend_safe_address with checked arithmetic")
    if module == "ext_mbstring_php_unicode":
        # Round 36: php_unicode_is_prop takes C variadic args;
        # c2rust emitted std VaListImpl + args.clone() — route
        # through the ext crate's hand-written VaListImpl
        # (fixup-ext_mysqli.py pattern, round 20).
        assert "::core::ffi::VaListImpl" in text
        text = text.replace("::core::ffi::VaListImpl", "VaListImpl")
        old = "    va = args.clone();"
        assert text.count(old) == 1
        text = text.replace(old, "    va = VaListImpl::from_va_list(args.clone());")
        marker = "use crate::valist::VaListImpl;\n"
        if marker not in text:
            lines = text.split("\n")
            idx = 0
            while idx < len(lines) and lines[idx].strip() == "":
                idx += 1
            lines.insert(idx, marker.rstrip("\n"))
            text = "\n".join(lines)
        assert "use crate::valist::VaListImpl;" in text
        assert "::core::ffi::VaListImpl" not in text
        print("  fixed php_unicode VaList via crate VaListImpl")
    if module == "ext_mbstring_libmbfl_filters_mbfilter_utf16":
        assert "fn zend_cpu_supports_avx2(" not in text
        assert "fn mb_utf16be_to_wchar_avx2(" not in text
        assert "fn mb_utf16le_to_wchar_avx2(" not in text
        assert "fn mb_utf16be_to_wchar_default(" in text
        assert "fn mb_utf16le_to_wchar_default(" in text
        anchor = "unsafe extern \"C\" fn mb_utf16be_to_wchar("
        assert text.count(anchor) == 1, "mb_utf16be_to_wchar anchor not unique"
        text = text.replace(anchor, CPU_SUPPORTS_AVX2 + UTF16_AVX2 + anchor, 1)
        print("  hand-wrote zend_cpu_supports_avx2 + mb_utf16be/le_to_wchar_avx2")
    if module == "ext_mbstring_php_mbregex":
        assert 'pub unsafe extern "C" fn zm_startup_mb_regex(' in text
        assert "onig_new" in text
        print("  zm_startup_mb_regex pub; onig_* extern decls present")
    dst = os.path.join(ROOT, "crates", "ext", "src", module + ".rs")
    with open(dst, "w") as f:
        f.write(text)
    print(f"  -> crates/ext/src/{module}.rs ({len(text.splitlines())} lines)")
print("done")
