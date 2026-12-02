#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/user_filters.c (round 13).

Userland stream filters: php_user_filter / StreamBucket classes, stream_bucket_*(), stream_get_filters(), stream_filter_register() (+ zm_startup_user_filters, which registers the classes, the bucket/brigade resource destructors, and the PSFS_* constants). Harness wiring: zm_startup_user_filters(0, 0) PER REQUEST in request_startup (the dtors table is re-init'd per request, so the bucket ids must be re-registered; the class re-registration is tolerated like the date classes).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_user_filters/src/user_filters.rs (not ext_standard_user_filters.rs); this
fixup loads that path and writes src/ext_standard_user_filters.rs.

1. Standard preamble drop.
2. 11 extern types -> opaque structs (fixup_common.opaque_types):
   "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
    "_zend_encoding",
    "php_unserialize_data",
    "php_serialize_data",.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

3. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
   `#[bitfield]` attributes (the `c2rust-bitfields` crate is not a
   dependency). TWO accessors ARE called in this TU: `set___exposed(1)` (1 site) and `is_persistent()` (2 sites) — hand-write exactly those two in an `impl _php_stream` block (is_persistent = bit 0, __exposed = bit 4 of the little-endian u16 in the `[u8; 2]` storage field), same as round 7's fixup-ext_standard_file.py.
606-line TU; defines zim_php_user_filter_filter, zim_php_user_filter_onCreate, zim_php_user_filter_onClose, zm_startup_user_filters, zm_deactivate_user_filters, zif_stream_bucket_make_writeable, zif_stream_bucket_prepend, zif_stream_bucket_append, zif_stream_bucket_new, zif_stream_get_filters, zif_stream_filter_register.
"""
import sys
import os
import re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_user_filters"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_user_filters/src/user_filters.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
    "_zend_encoding",
    "php_unserialize_data",
    "php_serialize_data",
]

ACCESSORS_IMPL = """
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1
    }
    pub fn set___exposed(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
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
#    dependency). TWO accessors ARE called in this TU: `set___exposed(1)` (1 site) and `is_persistent()` (2 sites) — hand-write exactly those two in an `impl _php_stream` block (is_persistent = bit 0, __exposed = bit 4 of the little-endian u16 in the `[u8; 2]` storage field), same as round 7's fixup-ext_standard_file.py.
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
text = text.replace(marker, ACCESSORS_IMPL.strip() + "\n" + marker, 1)
assert text.count("is_persistent(") == 3, "expected 1 def + 2 call sites"
assert text.count("set___exposed") == 2, "expected 1 def + 1 call site"
print("dropped _php_stream BitfieldStruct derive + 8 bitfield attributes; hand-wrote is_persistent + set___exposed")




save(MODULE, text)
