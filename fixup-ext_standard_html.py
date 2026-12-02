#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/html.c (round 12).

htmlspecialchars()/htmlspecialchars_decode()/html_entity_decode()/
htmlentities()/get_html_translation_table() (+ the shared
php_escape_html_entities / php_unescape_html_entities used by
info.c's phpinfo()). No MINIT (the standard extension's MINIT
does not register anything for html.c).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_html/src/html.rs (not
ext_standard_html.rs); this fixup loads that path and writes
src/ext_standard_html.rs. The file is large (90,663 lines, 3.4 MB
— the HTML4 entity tables are giant static arrays).

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data.
   (No _zend_strtod_bigint / _zend_encoding / _zend_fiber here.)
3. `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry
   chain from Zend/zend_multiply.h) -> checked arithmetic:
   res = nmemb * size + offset, overflow iff the product or the
   sum wraps. Same replacement as round 3's fixup-zend_API.py
   (reused verbatim from fixup-ext_standard_math.py); also drop
   the `use ::c2rust_asm_casts::AsmCastTrait;` import (1 site).
4. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
   `#[bitfield]` attributes (the `c2rust-bitfields` crate is not a
   dependency). NO accessor is called in this TU (verified by
   grep: no set___exposed/is_persistent/set_eof/set_in_free
   calls), so none is hand-written — same as round 12's
   fixup-ext_standard_exec.py.

Clean transpile otherwise: 0 failed functions, 0 f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

1,594-line TU; defines php_next_utf8_char, php_utf32_utf8,
php_unescape_html_entities, php_escape_html_entities,
php_escape_html_entities_ex, zif_htmlspecialchars,
zif_htmlspecialchars_decode, zif_html_entity_decode,
zif_htmlentities, zif_get_html_translation_table.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_html"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_html/src/html.rs"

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

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
print("no f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

# 3. zend_safe_address asm -> checked arithmetic.
old_import = "use ::c2rust_asm_casts::AsmCastTrait;\n"
assert text.count(old_import) == 1, f"asm-casts import count: {text.count(old_import)}"
text = text.replace(old_import, "")
assert text.count("asm!") == 3, f"expected 3 asm blocks, found {text.count('asm!')}"
m = re.search(
    r"#\[inline\(always\)\]\nunsafe extern \"C\" fn zend_safe_address\(\n.*?^}\n",
    text,
    re.MULTILINE | re.DOTALL,
)
assert m, "zend_safe_address not found"
text = text[: m.start()] + SAFE_ADDRESS_REPLACEMENT + text[m.end():]
assert "asm!" not in text and "c2rust_asm_casts" not in text
print("replaced zend_safe_address asm with checked arithmetic")

# 4. _php_stream bitfields: drop the derive + attributes; no
#    accessor is called in this TU, so none is hand-written.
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
assert ".set___exposed(" not in text and ".is_persistent(" not in text
assert ".set_is_persistent(" not in text and ".set_eof(" not in text
assert ".set_in_free(" not in text
print("dropped _php_stream BitfieldStruct derive + 8 bitfield attributes (no accessors called)")

save(MODULE, text)
