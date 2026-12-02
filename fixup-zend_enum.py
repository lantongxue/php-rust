#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_enum.c (round 6, module 4).

1. Standard preamble drop.
2. 7 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_ini_entry, _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_encoding, _zend_ini_parser_param,
   _zend_fiber_stack. Pointer-only uses; real definitions live in
   untranslated TUs (zend_ini.c, zend_var.c, zend_multibyte.c) or in
   zend_fibers.rs (_zend_fiber_stack, real there).
3. Replace `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc
   carry chain from Zend/zend_multiply.h) with the checked-arithmetic
   version from round 2 (fixup-zend_alloc.py): res = nmemb*size+offset,
   overflow iff the product or the sum wraps. Also drops the now-unused
   `use ::c2rust_asm_casts::AsmCastTrait;` import.

Clean transpile otherwise: 0 failed functions, no f128/intrinsics/
alloca/VaList sites, no E0054 bool casts.

637-line TU; defines `zend_ce_unit_enum` / `zend_ce_backed_enum`
and `zend_register_enum_ce()` (which registers UnitEnum,
BackedEnum and the enum helper functions `cases`/`from`/`tryFrom`).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_enum"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_ini_parser_param",
    "_zend_fiber_stack",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "alloca" not in text
assert "VaList" not in text
print("no f128/intrinsics/alloca/VaList sites (as expected)")

# 3. Replace zend_safe_address wholesale (see header, item 3).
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
    // (Same replacement as round 2's fixup-zend_alloc.py.)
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
start_marker = "#[inline(always)]\nunsafe extern \"C\" fn zend_safe_address("
end_marker = "#[inline(always)]\nunsafe extern \"C\" fn zend_arena_alloc("
start = text.index(start_marker)
end = text.index(end_marker)
assert "asm!" in text[start:end]
text = text[:start] + SAFE_ADDRESS_REPLACEMENT + text[end:]
assert "asm!" not in text
print("replaced zend_safe_address asm with checked arithmetic")

# The AsmCastTrait import is only used by the asm blocks.
old_import = "use ::c2rust_asm_casts::AsmCastTrait;\n"
assert text.count(old_import) == 1
text = text.replace(old_import, "", 1)
assert "c2rust_asm_casts" not in text
print("dropped unused AsmCastTrait import")

save(MODULE, text)
