#!/usr/bin/env python3
"""Fix up c2rust output for ext/date/php_date.c (round 9, ext/date).

php_date.c is 6,128 C lines (the date extension itself: `date()`,
`time()`, `strtotime()`, `DateTime`/`DateTimeZone` classes, plus the
generated php_date_arginfo.h which holds the `ext_functions` table,
`date_register_classes()` and `register_php_date_symbols()`).

1. Standard preamble drop + extern-type replacement (6 types, all
   pointer-only in this TU).
2. Make the `ext_functions` table pub so the test harness can register
   it (same as round 7/8's ctype/json treatment: the harness mirrors
   the module's MINIT registration).
3. Make `date_register_classes()` and `register_php_date_symbols()`
   pub so the harness can call them directly (the full MINIT
   `zm_startup_date` also calls REGISTER_INI_ENTRIES(), which needs
   the ini hash the harness does not set up; the two pieces the
   harness needs are the class registration and the DATE_* constants).
4. Round 16: make the 6-entry `ini_entries` table pub so the harness
   can register it in INI_INIT (the ini hash HAS been set up since
   round 12, so the round-9 caveat in step 3 no longer applies).
   Without it `-d date.timezone=...` fails ("cannot set ini") and
   .phpt --INI-- date.timezone lines are dropped.

c2rust names its output after the C file, so this fixup loads
transpile/ext_date/src/php_date.rs and writes src/ext_date.rs.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_date"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_date/src/php_date.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 1. Opaque extern types.
text = opaque_types(text, [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_fiber",
    "_zend_fiber_context",
])

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text

# 2. Make the `ext_functions` table pub for harness registration.
old = "static mut ext_functions: [zend_function_entry; 49]"
assert text.count(old) == 1, text.count(old)
text = text.replace(old, "pub " + old, 1)
print("made ext_functions table pub for harness registration")

# 3. Make the class/constant registrars pub for the harness.
old = "unsafe extern \"C\" fn date_register_classes()"
assert text.count(old) == 1, text.count(old)
text = text.replace(old, "pub " + old, 1)
old = "unsafe extern \"C\" fn register_php_date_symbols(mut module_number: ::core::ffi::c_int)"
assert text.count(old) == 1, text.count(old)
text = text.replace(old, "pub " + old, 1)
print("made date_register_classes + register_php_date_symbols pub")

# 4. Round 16: make the `ini_entries` table pub (see docstring).
old = "static mut ini_entries: [zend_ini_entry_def; 6]"
assert text.count(old) == 1, text.count(old)
text = text.replace(old, "pub " + old, 1)
print("made ini_entries table pub (round 16)")

print("clean transpile: preamble + opaque types + 3 pubs (as expected)")

save(MODULE, text)
