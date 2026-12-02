#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_language_parser.c (round 4,
module 2b — the bison-generated parser).

The transpile was clean: 0 failed functions, 0 VaList / inline-asm /
intrinsics / f128 sites. Only the standard preamble drop and the same
10 extern-type replacements as zend_compile.c are needed.

The module's only exported function is `zendparse()` (bison entry
point). It calls `zendlex()` (the scanner, Zend/zend_language_scanner.c
— not translated yet, so gen-shim stubs it with an abort), which is
why `zend_compile_string` / `zend_compile_file` still cannot run
end-to-end: the scanner is the next module after this round.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_language_parser"
EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_encoding",
    "_zend_ini_parser_param",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "VaListImpl" not in text
assert "as_va_list" not in text
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert "pub unsafe extern \"C\" fn zendparse(" in text
print("no VaList/asm/intrinsics/f128 sites; zendparse present")

save(MODULE, text)
