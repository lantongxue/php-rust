#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_opcode.c (round 5, module 14).

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_ini_entry, _zend_unserialize_data, _zend_serialize_data,
   _zend_encoding, _zend_ini_parser_param. Pointer-only uses; real
   definitions live in untranslated TUs (zend_ini.c, zend_var.c,
   zend_multibyte.c). Identical opaque placeholders already exist in
   earlier modules.
3. alloca: 1 site — the stack branch's `as_mut_ptr()` is `*mut u8`
   while the heap branch returns `_emalloc(...)` (`*mut c_void`) —
   E0308. Cast the stack branch to `*mut c_void`, exactly as rounds
   1/3/4/5 did.
4. No VaList / asm / intrinsics / f128 sites (verified: 0).

1,318-line TU; it unblocks `compile_string` (`init_op_array`) and
also provides the real `zend_function_dtor` / `destroy_zend_class`
(the function/class table dtors, which the harness currently passes
as NULL — see test_zend_language_scanner.rs).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_opcode"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_encoding",
    "_zend_ini_parser_param",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert "VaListImpl" not in text and "as_va_list" not in text
print("no VaList/asm/intrinsics/f128 sites (as expected)")

n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 1, f"expected 1 alloca site, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
)
print("cast 1 alloca branch to *mut c_void")

save(MODULE, text)
