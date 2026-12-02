#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/proc_open.c (round 12).

proc_open() / proc_close() / proc_terminate() / proc_get_status().
The harness calls zm_startup_proc_open on every request_startup
(not Once): it registers the "process" resource destructor, and the
harness re-inits the destructors table per request via
zend_init_rsrc_list_dtors() — same pattern as php_init_stream_wrappers
re-registering the stream types with stable ids.

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_proc_open/src/proc_open.rs (not
ext_standard_proc_open.rs); this fixup loads that path and writes
src/ext_standard_proc_open.rs.

1. Standard preamble drop.
2. 6 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data, __spawn_action
   (posix_spawn.h; proc_open uses posix_spawn on Linux — the
   first build failed on it: `extern types are experimental`).
3. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
   `#[bitfield]` attributes (the `c2rust-bitfields` crate is not a
   dependency) and hand-write the one accessor this TU calls
   (`set___exposed`, 1 site) — same as round 7's
   fixup-ext_standard_file.py (bit layout mirrors php_streams.h:
   `__exposed` is bit 4 of the little-endian u16 in the [u8; 2]
   storage field).

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.
(The 3 "alloca" grep hits are `__allocated` field names.)

1,606-line TU; defines zm_startup_proc_open, zif_proc_terminate,
zif_proc_close, zif_proc_get_status, zif_proc_open.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_proc_open"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_proc_open/src/proc_open.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "__spawn_action",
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

# 3. _php_stream bitfields: drop the BitfieldStruct derive and the
#    #[bitfield(...)] attributes (multi-line form included).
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
print("dropped _php_stream BitfieldStruct derive + 8 bitfield attributes")

# 3b. Hand-write the one bitfield accessor this TU calls.
STREAM_FLAGS = "is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error"
assert text.count(STREAM_FLAGS) == 1
assert text.count(".set___exposed(") == 1
impl_block = f'''
// Hand-written bitfield accessor (round 12): the c2rust-bitfields
// derive was dropped (the crate is not a dependency); this is the
// only accessor this TU calls. Bit layout mirrors
// main/php_streams.h: `__exposed` is bit 4 of the little-endian u16
// in the [u8; 2] storage field.
impl _php_stream {{
    pub fn set___exposed(&mut self, value: u16) {{
        let mut bits = u16::from_le_bytes(self.{STREAM_FLAGS});
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.{STREAM_FLAGS} = bits.to_le_bytes();
    }}
}}
'''
marker = "pub type php_stream_wrapper = _php_stream_wrapper;"
assert text.count(marker) == 1
text = text.replace(marker, impl_block + marker, 1)
print("hand-wrote _php_stream set___exposed() accessor")

save(MODULE, text)
