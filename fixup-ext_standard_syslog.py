#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/syslog.c (round 13).

openlog()/closelog()/syslog() over libc syslog. The MINIT is a no-op (returns SUCCESS) — no harness wiring.

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_syslog/src/syslog.rs (not ext_standard_syslog.rs); this
fixup loads that path and writes src/ext_standard_syslog.rs.

1. Standard preamble drop.
2. 4 extern types -> opaque structs (fixup_common.opaque_types):
   "_zend_unserialize_data",
    "_zend_serialize_data",
    "php_unserialize_data",
    "php_serialize_data",.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

115-line TU; defines zm_startup_syslog, zm_deactivate_syslog, zif_openlog, zif_closelog, zif_syslog.
"""
import sys
import os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_syslog"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_syslog/src/syslog.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "php_unserialize_data",
    "php_serialize_data",
]

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

save(MODULE, text)
