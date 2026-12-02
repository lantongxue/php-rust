#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/assert.c (round 13).

assert()/assert_options() (+ the module MINIT that inits the
assert globals and registers the 5 ini entries: assert.active,
assert.bail, assert.warning, assert.callback, assert.exception).
The ASSERT_* constants are NOT registered here — they come from
the generated `register_basic_functions_symbols`
(basic_functions_arginfo.h), which the harness already calls per
request. EG(assertions) comes from the Zend ini table
(`zend.assertions`, zend.c:264, registered in INI_INIT round 12).

Harness wiring (tests/test_zend_language_scanner.rs): Once-guarded
`zm_startup_assert(0, 0)` next to the exec/password MINITs — it
inits the globals and registers the ini entries (same pattern as
zm_startup_password, whose constants were stripped from the
MINIT for the per-request table reason; assert has no constants
in its MINIT, so nothing to strip).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_assert/src/assert.rs (not
ext_standard_assert.rs); this fixup loads that path and writes
src/ext_standard_assert.rs.

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_fiber, _zend_fiber_context.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca/bitfield sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

364-line TU; defines zm_startup_assert, zm_shutdown_assert,
zm_deactivate_assert, zm_info_assert, zif_assert,
zif_assert_options.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_assert"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_assert/src/assert.rs"

EXTERN_TYPES = [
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
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk/bitfield sites (as expected)")

save(MODULE, text)
