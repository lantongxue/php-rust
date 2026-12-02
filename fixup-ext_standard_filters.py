#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/filters.c (round 13).

The standard stream filters (string.rot13/toupper/tolower, convert.*, etc.) + zm_startup_standard_filters, which registers the factories into the global filters hash. Harness wiring: zm_startup_standard_filters(0, 0) PER REQUEST in request_startup (php_init_stream_wrappers re-inits the global hash every request, so the factories must be re-registered each time — same reason proc_open's MINIT is per request).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_filters/src/filters.rs (not ext_standard_filters.rs); this
fixup loads that path and writes src/ext_standard_filters.rs.

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

3. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
   `#[bitfield]` attributes (the `c2rust-bitfields` crate is not a
   dependency). ONE accessor IS called in this TU: `is_persistent()` (2 sites) — hand-write exactly that getter in an `impl _php_stream` block (is_persistent = bit 0 of the little-endian u16 in the `[u8; 2]` storage field), same as round 7's fixup-ext_standard_file.py.
1938-line TU; defines zm_startup_standard_filters, zm_shutdown_standard_filters.
"""
import sys
import os
import re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_filters"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_filters/src/filters.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
]

IS_PERSISTENT_IMPL = """
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1
    }
}
"""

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

# 3. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
#    `#[bitfield]` attributes (the `c2rust-bitfields` crate is not a
#    dependency). ONE accessor IS called in this TU: `is_persistent()` (2 sites) — hand-write exactly that getter in an `impl _php_stream` block (is_persistent = bit 0 of the little-endian u16 in the `[u8; 2]` storage field), same as round 7's fixup-ext_standard_file.py.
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
marker = "pub type php_stream_wrapper = _php_stream_wrapper;"
assert text.count(marker) == 1
text = text.replace(marker, IS_PERSISTENT_IMPL.strip() + "\n" + marker, 1)
assert text.count("is_persistent(") == 3, "expected 1 def + 2 call sites"
print("dropped _php_stream BitfieldStruct derive + 8 bitfield attributes; hand-wrote is_persistent")




save(MODULE, text)
