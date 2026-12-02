#!/usr/bin/env python3
"""Fix up c2rust output for main/php_glob.c (round 8, module 13).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_php_glob/src/php_glob.rs; this fixup
loads that path and writes src/main_php_glob.rs.

1. Standard preamble drop.
2. Extern type `__dirstream` is an opaque forward declaration only
   (used as a pointer); replaced with an empty repr(C) struct via
   fixup_common.opaque_types.

Note on linking: this TU calls `reallocarray` (glibc, @@GLIBC_2.26 —
verified with `nm -D`, in gen-shim.py's LIBC set) plus the usual
libc names (malloc/calloc/free/getenv/qsort/memcpy/strcmp/strnlen/
strlcpy, all already in the LIBC set).

1145-line TU; defines `php_glob` / `php_globfree` — the engine
behind `glob()`. This is what makes the scandir/glob e2e test pass.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_php_glob"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_php_glob/src/php_glob.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 2. Opaque extern type.
text = opaque_types(text, ["__dirstream"])

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
# NB: "alloca" is a substring of "reallocarray" (used 3x here), so
# check for the actual c2rust alloca translation instead.
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("clean transpile: preamble + opaque type (as expected)")

save(MODULE, text)
