#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_stream.c (round 5, module 4).

1. Standard preamble drop + extern-type replacement (9 types,
   including `_zend_function_entry`, new in this TU).
2. No VaList / asm / intrinsics / f128 sites in this TU (verified:
   0 matches).

This TU unblocks `init_compiler()` (`zend_stream_init`) and the
`zend_stream_init_filename*` entry points used by `compile_file`.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_stream"
EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_function_entry",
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

save(MODULE, text)
