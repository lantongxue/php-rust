#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/browscap.c (round 12).

Landed as a dependency of the ini wiring, not for get_browser():
the core ini table's `browscap` entry uses OnChangeBrowscap from
this TU, and the gen-shim abort stub for it killed request_startup
as soon as the core table was registered. At STARTUP stage the
real handler just returns SUCCESS ("value handled in browscap.c's
MINIT"), so registering the core table now works. The harness does
NOT call zm_startup_browscap (it would parse a browscap.ini file
via zend_parse_ini_file, a gen-shim abort stub — and there is no
browscap file configured here anyway); get_browser() stays
unreachable in the harness unless called.

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_browscap/src/browscap.rs (not
ext_standard_browscap.rs); this fixup loads that path and writes
src/ext_standard_browscap.rs.

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data.
3. alloca: c2rust translates the C `alloca()` branch to a Vec<u8>
   whose `as_mut_ptr()` is `*mut u8`, while the heap branch returns
   `_emalloc(...)` (`*mut c_void`) — E0308. Cast the stack branch
   to `*mut c_void`, exactly as rounds 1 (zend_hash.rs), 3
   (zend_object_handlers.rs), 4 (zend_API.rs) and 8 (main_main.rs)
   did. 2 sites.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList sites, no `zend_ce_closure` importer-quirk
functions, no `zend_call_stack_position`.

807-line TU; defines OnChangeBrowscap, zm_startup_browscap /
zm_deactivate_browscap / zm_shutdown_browscap and zif_get_browser.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_browscap"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_browscap/src/browscap.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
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
assert "zend_call_stack_position" not in text
print("no asm/f128/intrinsics/VaList/closure-quirk sites (as expected)")

# 3. alloca branch -> *mut c_void (2 sites).
old = "alloca_allocations.last_mut().unwrap().as_mut_ptr()"
assert text.count(old) == 2
text = text.replace(
    old,
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
)
print("cast 2 alloca branches to *mut c_void")

save(MODULE, text)
