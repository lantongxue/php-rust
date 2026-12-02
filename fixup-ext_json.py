#!/usr/bin/env python3
"""Fix up c2rust output for ext/json/json.c (round 8 stretch, module 22).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_json/src/json.rs; this fixup
loads that path and writes src/ext_json.rs.

1. Standard preamble drop + extern-type replacement (2 types).

374-line TU; defines the `json_*` functions (`json_encode`,
`json_decode`, `json_validate`, `json_last_error`,
`json_last_error_msg`) — the encode/decode engines themselves live
in json_encoder.c / json_parser.tab.c / json_scanner.c (the encoder
is module 23; the parser/scanner are generated files, not
transpiled). Landed via the round-8 stretch: the C build was
reconfigured with `--enable-ctype` and rebuilt with bear, which grew
the DB from 268 to 327 entries and brought json.c into it (it was
already built in C — `json_encode()` worked in the oracle — but bear
had only captured 2 of its 4 TUs).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_json"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_json/src/json.rs"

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
# register it (same as round 7's `zend_init_exception_op` treatment).
# The json MINIT also registers the JsonSerializable/JsonException
# classes and the JSON_* constants (register_json_symbols) — done in
# round 9 via `zm_startup_json` below (step 3); the harness calls
# it directly after registering the function table.
old = "static mut ext_functions: [zend_function_entry; 6]"
assert text.count(old) == 1
text = text.replace(old, "pub " + old, 1)
print("made ext_functions table pub for harness registration")

# 3. (round 9) Make `zm_startup_json` (the MINIT) pub so the harness
# can call it: it registers the JsonSerializable/JsonException
# classes and the JSON_* constants. The full MINIT is not otherwise
# called (submodule MINITs live in untranslated TUs), so the
# harness calls this directly — the same pattern as round 9's
# `date_register_classes` + `register_php_date_symbols`.
old = """unsafe extern "C" fn zm_startup_json(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {"""
assert text.count(old) == 1
text = text.replace(old, "pub " + old, 1)
print("made zm_startup_json pub for harness registration")

print("clean transpile: preamble + opaque types (as expected)")

save(MODULE, text)
