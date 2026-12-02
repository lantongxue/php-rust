#!/usr/bin/env python3
"""Fix up c2rust output for main/getopt.c (round 17 — php_getopt was a
gen-shim abort stub, which broke ext/standard/tests/general_functions/
getopt_009.phpt; zif_getopt in ext_standard_basic_functions.rs calls it).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_getopt/src/getopt.rs; this fixup loads
that path and writes src/main_getopt.rs.

Clean transpile: 0 failed functions, 0 asm/f128/intrinsics/alloca/
VaList/bitfield/__builtin/target_feature/zend_ce_closure sites.

1. Standard preamble drop (fixup_common.drop_preamble).
2. 3 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals).

Idempotent: the extern-type step is skipped once the decls are gone
(the opaque structs are then asserted present instead), and
drop_preamble is a no-op on the second run, so re-running rewrites
byte-identical output.

198-line TU; defines php_getopt + php_optidx, with the file-static
helper php_opt_error (C: getopt.c:36) and the opt_struct type
(C: main/php_getopt.h).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_getopt"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_getopt/src/getopt.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
]

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 2. Extern types -> opaque structs (idempotent: skip once converted).
remaining = [n for n in EXTERN_TYPES if f"    pub type {n};\n" in text]
if remaining:
    text = opaque_types(text, remaining)
for name in EXTERN_TYPES:
    assert f"pub struct {name} {{" in text, f"opaque struct missing: {name}"
print("extern types converted to opaque structs (or already present)")

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "VaList" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
assert "__builtin" not in text
assert "target_feature" not in text
print("no asm/f128/intrinsics/alloca/VaList/bitfield/builtin/target_feature/closure-quirk sites (as expected)")

# Sanity: the functions/symbols the round needs are really defined here.
assert 'pub unsafe extern "C" fn php_getopt(' in text
assert "pub static mut php_optidx" in text
assert "pub struct _opt_struct {" in text
assert "pub type opt_struct = _opt_struct;" in text
assert "pub const PHP_GETOPT_INVALID_ARG" in text
print("php_getopt/php_optidx/opt_struct/PHP_GETOPT_INVALID_ARG defined")

save(MODULE, text)
