#!/usr/bin/env python3
"""Fix up c2rust output for main/php_ini.c (round 8, module 15).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_php_ini/src/php_ini.rs; this fixup
loads that path and writes src/main_php_ini.rs.

1. Standard preamble drop + extern-type replacement (8 types).
2. Make `configuration_hash` pub so the test harness can init it
   (round 9): `cfg_get_entry("date.timezone")` — called by
   `guess_timezone()` whenever the default timezone was never set —
   does `zend_hash_str_find(&configuration_hash, ...)` on the
   zero-initialized static (nTableMask 0, arData NULL), which reads
   `((uint32_t*)NULL)[hash]` and segfaults at a fixed wild address
   (0xd2974ff0 = hash("date.timezone") * 4). The harness inits it
   with `zend_hash_init(&configuration_hash, 8, NULL,
   config_zval_dtor, true)` (php_ini.c:418), mirroring
   `php_init_config`'s hash setup without parsing any php.ini.

Note on linking: this TU calls `strlcat` (glibc, @@GLIBC_2.38 —
verified with `nm -D`, in gen-shim.py's LIBC set) plus the usual
libc names (all already in the LIBC set). `zend_parse_ini_file` /
`zend_parse_ini_string` / `zend_alter_ini_entry_ex` /
`zend_ini_string_ex` live in Zend/zend_ini.c (not translated yet) —
they are extern decls here, so `php_init_config` would abort on the
gen-shim stub if called; the harness does not call it.

943-line TU; defines the php.ini layer: `php_init_config` /
`php_shutdown_config`, `php_ini_activate_config` (+ per-dir/per-host
variants), `cfg_get_entry(_ex)` / `cfg_get_long` / `cfg_get_double` /
`cfg_get_string` (the `cfg_get_entry_ex` stub is gone — this is what
makes `ini_get()`-style lookups possible once the ini system is
started), `display_ini_entries`, `php_parse_user_ini_file`.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_php_ini"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_php_ini/src/php_ini.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 1. Opaque extern types.
text = opaque_types(text, [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
])

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("clean transpile: preamble + opaque types (as expected)")

# 2. Make `configuration_hash` pub for the harness (round 9; see
# the module docstring — cfg_get_entry segfaults on it uninitialized).
old = "static mut configuration_hash: HashTable"
assert text.count(old) == 1, text.count(old)
text = text.replace(old, "pub " + old, 1)
print("made configuration_hash pub for harness init")

save(MODULE, text)
