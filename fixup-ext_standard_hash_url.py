#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/md5.c, sha1.c, crc32.c and
url.c (round 11, modules 3-6).

NOTE: c2rust names its output after the C file, so each transpile
lives at transpile/<module>/src/{md5,sha1,crc32,url}.rs; this fixup
loads those paths and writes src/<module>.rs.

1. Standard preamble drop.
2. Extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker, _zend_unserialize_data,
   _zend_serialize_data (same 5 in all four TUs).
3. _php_stream bitfields: drop the BitfieldStruct derive and the
   #[bitfield(...)] attributes, hand-write all 16 accessors (same
   layout table as fixup-main_streams.py). None of the four TUs
   calls an accessor — the full set is written anyway for
   consistency with the other stream modules.
4. url.c only: `zend_safe_address` (3 inline-asm blocks, x86-64
   mul/adc carry chain from Zend/zend_multiply.h) replaced
   wholesale with the checked-arithmetic version from round 3's
   fixup-zend_API.py (identical semantics), and the
   `use ::c2rust_asm_casts::AsmCastTrait;` + `use ::core::arch::asm;`
   imports dropped with it. url.c's SSE2 intrinsics
   (`_mm_*` from core::arch::x86, used by the URL parser) are
   stable Rust and stay.

Clean transpiles otherwise: 0 failed functions, 0 f128/intrinsics/
VaList/alloca sites (besides url's asm), no zend_ce_closure
importer-quirk functions.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

STREAM_FIELDS = [
    ("is_persistent", 0, 1),
    ("in_free", 1, 2),
    ("eof", 3, 1),
    ("__exposed", 4, 1),
    ("fclose_stdiocast", 5, 2),
    ("has_buffered_data", 7, 1),
    ("fclose_stdiocast_flush_in_progress", 8, 1),
    ("fatal_error", 9, 1),
]
STREAM_FLAGS = "is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
]

SAFE_ADDRESS_REPLACEMENT = """#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Faithful replacement for the x86-64 inline-asm version in
    // Zend/zend_multiply.h: res = nmemb * size + offset, with overflow
    // detected by the mul/adc carry chain. Checked arithmetic gives
    // exactly the same result (overflow iff the product or the sum wraps).
    // (Same replacement as round 3's fixup-zend_API.py.)
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0
        }
    }
}
"""

MODULES = {
    "ext_standard_md5": "md5",
    "ext_standard_sha1": "sha1",
    "ext_standard_crc32": "crc32",
    "ext_standard_url": "url",
}

for module, cfile in MODULES.items():
    src_path = f"/home/hatch/workspace/php-c2rust/transpile/{module}/src/{cfile}.rs"
    with open(src_path) as f:
        text = f.read()

    text = drop_preamble(text)
    text = opaque_types(text, EXTERN_TYPES)

    assert "c2rust_asm_casts" not in text or module == "ext_standard_url"
    assert "::f128::f128" not in text
    assert "core::intrinsics" not in text
    assert "zend_ce_closure" not in text
    assert "alloca(" not in text and "do_alloca" not in text and "__builtin_alloca" not in text
    assert "::core::ffi::VaListImpl" not in text
    print(f"{module}: no f128/intrinsics/alloca/VaList/closure-quirk sites")

    old_derive = "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct _php_stream {"
    assert text.count(old_derive) == 1, f"{module}: _php_stream derive not found"
    text = text.replace(
        old_derive,
        "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_stream {",
        1,
    )
    new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
    assert n == 8, f"{module}: expected 8 bitfield attributes, removed {n}"
    text = new_text
    assert "BitfieldStruct" not in text and "#[bitfield" not in text

    methods = []
    for name, lo, width in STREAM_FIELDS:
        mask = (1 << width) - 1
        methods.append(
            f"    pub fn {name}(&self) -> u16 {{\n"
            f"        (u16::from_le_bytes(self.{STREAM_FLAGS}) >> {lo}) & {mask}\n"
            f"    }}\n"
            f"    pub fn set_{name}(&mut self, value: u16) {{\n"
            f"        let mut bits = u16::from_le_bytes(self.{STREAM_FLAGS});\n"
            f"        bits = (bits & !({mask} << {lo})) | ((value & {mask}) << {lo});\n"
            f"        self.{STREAM_FLAGS} = bits.to_le_bytes();\n"
            f"    }}\n"
        )
    impl_block = (
        "\n// Hand-written bitfield accessors (round 11): the c2rust-bitfields\n"
        "// derive was dropped (the crate is not a dependency). Bit layout\n"
        "// mirrors main/php_streams.h; the storage field holds the u16\n"
        "// little-endian.\n"
        "impl _php_stream {\n" + "".join(methods) + "}\n"
    )
    marker = "pub type php_stream_wrapper = _php_stream_wrapper;"
    assert text.count(marker) == 1, f"{module}: marker not found"
    text = text.replace(marker, impl_block + marker, 1)
    print(f"{module}: hand-wrote all 16 _php_stream bitfield accessors")

    if module == "ext_standard_url":
        # __m128i_u (emmintrin.h: typedef __m128i __m128i_u) is used
        # by the packed __loadu_si128/__storeu_si128 structs, but
        # c2rust skipped the typedef; hand-write it as an alias of
        # the already-imported __m128i (same as zend_operators.rs).
        old = "#[cfg(target_arch = \"x86_64\")]\npub use ::core::arch::x86_64::{\n    __m128i, _mm_add_epi8, _mm_and_si128, _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmplt_epi8,\n    _mm_loadu_si128, _mm_movemask_epi8, _mm_or_si128, _mm_set1_epi8, _mm_set_epi8,\n    _mm_setzero_si128, _mm_storeu_si128,\n};\n"
        assert text.count(old) == 1, "x86_64 intrinsics import block not found"
        text = text.replace(
            old,
            old
            + "// __m128i_u is the unaligned 128-bit vector type from emmintrin.h\n"
            + "// (typedef __m128i __m128i_u); c2rust skipped the typedef as an\n"
            + "// alias of the already-imported __m128i (same as zend_operators.rs).\n"
            + "pub type __m128i_u = __m128i;\n",
            1,
        )
        print("ext_standard_url: added __m128i_u = __m128i typedef")
        old = "use ::c2rust_asm_casts::AsmCastTrait;\n"
        assert text.count(old) == 1
        text = text.replace(old, "", 1)
        old_asm = "use ::core::arch::asm;\n"
        assert text.count(old_asm) == 1
        text = text.replace(old_asm, "", 1)
        m = re.search(
            r"#\[inline\(always\)\]\nunsafe extern \"C\" fn zend_safe_address\(\n.*?^}\n",
            text,
            re.M | re.S,
        )
        assert m, "zend_safe_address not found"
        text = text[: m.start()] + SAFE_ADDRESS_REPLACEMENT + text[m.end():]
        assert "asm!" not in text and "c2rust_asm_casts" not in text
        print("ext_standard_url: replaced zend_safe_address asm with checked arithmetic")

    save(module, text)
    print(f"{module}: saved src/{module}.rs")
