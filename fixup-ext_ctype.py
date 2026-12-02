#!/usr/bin/env python3
"""Fix up c2rust output for ext/ctype/ctype.c (round 8 stretch, module 21).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_ctype/src/ctype.rs; this fixup
loads that path and writes src/ext_ctype.rs.

1. Standard preamble drop + extern-type replacement (2 types).

Note on linking: this TU calls the ctype family (isalnum/isalpha/
iscntrl/isdigit/islower/isgraph/isprint/ispunct/isspace/isupper/
isxdigit, `__ctype_b_loc`) — all real libc, in gen-shim.py's LIBC
set, so no stubs shadow them.

184-line TU; defines the 11 `ctype_*` functions (`ctype_alnum`,
`ctype_alpha`, `ctype_cntrl`, `ctype_digit`, `ctype_lower`,
`ctype_graph`, `ctype_print`, `ctype_punct`, `ctype_space`,
`ctype_upper`, `ctype_xdigit`). Landed via the round-8 stretch: the
C build was reconfigured with `--enable-ctype` (it was
`--disable-all` before, so ctype.c was not in compile_commands.json)
and rebuilt with bear, which also grew the DB from 268 to 327
entries.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_ctype"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_ctype/src/ctype.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 1. Opaque extern types.
text = opaque_types(text, [
    "_zend_unserialize_data",
    "_zend_serialize_data",
])

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text

# 2. Make the `ext_functions` table pub so the test harness can
# register it (same as round 7's `zend_init_exception_op` treatment:
# the harness mirrors the module's MINIT registration). ctype has no
# MINIT — the table IS the registration.
old = "static mut ext_functions: [zend_function_entry; 12]"
assert text.count(old) == 1
text = text.replace(old, "pub " + old, 1)
print("made ext_functions table pub for harness registration")

print("clean transpile: preamble + opaque types (as expected)")

save(MODULE, text)
