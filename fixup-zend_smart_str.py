#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_smart_str.c (round 8, module 6).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/zend_smart_str/src/zend_smart_str.rs; this fixup
loads that path and writes src/zend_smart_str.rs.

1. Standard preamble drop.
2. 6 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_ini_entry, _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_fiber, _zend_fiber_context.
3. VaList: stable Rust 1.99 has no `VaListImpl` (E0425). Same fix
   as main_streams.rs (round 7): reuse round 4's hand-written
   `VaListImpl` (pub, repr(C) 24-byte SysV va_list) via
   `use crate::zend_API::VaListImpl;`: `::core::ffi::VaListImpl`
   -> `VaListImpl`, and `arg = args.clone();` ->
   `arg = VaListImpl::from_va_list(args.clone());` (2 sites, in
   `smart_str_append_printf` / `smart_string_append_printf`).

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca sites, no `zend_ce_closure` importer-quirk
functions, no bitfields, no `zend_call_stack_position`.

285-line TU; defines the smart_str / smart_string builders
(`smart_str_append_printf`, `smart_str_append_escaped`,
`smart_str_append_zval`, `smart_str_append_scalar`, the
`_smart_string_alloc` family). Used pervasively by the engine
for string building (compiler, executor, var export).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "zend_smart_str"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/zend_smart_str/src/zend_smart_str.rs"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
]

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "zend_ce_closure" not in text
assert "alloca" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no asm/f128/intrinsics/alloca/closure-quirk/bitfield sites (as expected)")

# 3. VaList: reuse zend_API's hand-written VaListImpl.
assert text.count("::core::ffi::VaListImpl") == 2
text = text.replace("::core::ffi::VaListImpl", "VaListImpl")
assert text.count("arg = args.clone();") == 2
text = text.replace(
    "arg = args.clone();",
    "arg = VaListImpl::from_va_list(args.clone());",
)
anchor = 'extern "C" {'
assert text.count(anchor) == 1
text = text.replace(
    anchor,
    "// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs)\n"
    "// instead of another local copy; stable Rust has no VaListImpl.\n"
    "use crate::zend_API::VaListImpl;\n\n" + anchor,
    1,
)
print("reused zend_API::VaListImpl (2 sites)")

save(MODULE, text)
