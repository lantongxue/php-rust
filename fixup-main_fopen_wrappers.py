#!/usr/bin/env python3
"""Fix up c2rust output for main/fopen_wrappers.c (round 7, module 6 —
open_basedir checks, path resolution, primary-script opening).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_fopen_wrappers/src/fopen_wrappers.rs; this
fixup loads that path and writes src/main_fopen_wrappers.rs.

1. Standard preamble drop.
2. 8 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data, _zend_strtod_bigint,
   _zend_fiber, _zend_fiber_context (Zend ones).
3. `c2rust-bitfields` fix (same as main_streams, file.c, string.c,
   basic_functions.c): `_php_stream` uses `#[derive(BitfieldStruct)]`
   + 8 `#[bitfield]` attributes but the crate is not a dependency.
   This TU calls NO `_php_stream` accessors, so drop the derive +
   the attributes and hand-write nothing (the `[u8; 2]` storage
   field stays as-is, identical layout).

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca/VaList sites, no `zend_ce_closure` importer-quirk
functions.

870-line TU; defines `php_check_open_basedir` /
`php_check_open_basedir_ex` (called from 8 sites in
plain_wrapper.c — the `file_put_contents` e2e test aborted on the
gen-shim stub for the first one), `php_check_specific_open_basedir`,
`OnUpdateBaseDir`, `php_fopen_primary_script`, `php_resolve_path`,
`php_fopen_with_path`, `php_strip_url_passwd`, `expand_filepath`.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_fopen_wrappers"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_fopen_wrappers/src/fopen_wrappers.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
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
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca/VaList/closure-quirk sites (as expected)")

# 3. _php_stream bitfields: drop the derive + 8 attributes. No
#    accessor is called in this TU (verified below), so no impl block.
old_derive = "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct _php_stream {"
assert text.count(old_derive) == 1
text = text.replace(
    old_derive,
    "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_stream {",
    1,
)
new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
assert n == 8, f"expected 8 bitfield attributes, removed {n}"
text = new_text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
for name in ("is_persistent", "in_free", "eof", "__exposed", "fclose_stdiocast",
             "has_buffered_data", "fclose_stdiocast_flush_in_progress",
             "fatal_error", "set_is_persistent", "set_in_free", "set_eof",
             "set___exposed", "set_fclose_stdiocast", "set_has_buffered_data",
             "set_fclose_stdiocast_flush_in_progress", "set_fatal_error"):
    assert text.count(f".{name}(") == 0, f"unexpected _php_stream accessor {name}"
print("dropped _php_stream BitfieldStruct (no accessors called in this TU)")

# Sanity: the functions the round needs are really defined here.
for fn in ("php_check_open_basedir", "php_check_open_basedir_ex",
           "php_fopen_primary_script", "php_resolve_path"):
    assert f"pub unsafe extern \"C\" fn {fn}(" in text, fn
print("php_check_open_basedir(_ex) / php_fopen_primary_script / php_resolve_path defined")

save(MODULE, text)
