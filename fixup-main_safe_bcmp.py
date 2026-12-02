#!/usr/bin/env python3
"""Fix up c2rust output for main/safe_bcmp.c (round 12).

Landed as a dependency of password.c: password_verify calls
php_safe_bcmp (constant-time compare), which was a gen-shim abort
stub until this TU landed.

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_safe_bcmp/src/safe_bcmp.rs (not
main_safe_bcmp.rs); this fixup loads that path and writes
src/main_safe_bcmp.rs.

1. Standard preamble drop only — no extern types, no asm/f128/
   intrinsics/VaList/alloca sites, no `zend_ce_closure`
   importer-quirk functions, no `zend_call_stack_position`.

NOTE on volatile: the C code reads through `const volatile
unsigned char *` so the compiler cannot turn the loop into an
early-exit memcmp. c2rust drops the qualifier (plain reads), but
the loop still accumulates `r |= ua[i] ^ ub[i]` over the full
length with no data-dependent branch or early exit, so the
constant-time property is preserved.

44-line TU; defines exactly one function, php_safe_bcmp.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, save

MODULE = "main_safe_bcmp"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_safe_bcmp/src/safe_bcmp.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

save(MODULE, text)
