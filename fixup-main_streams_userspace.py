#!/usr/bin/env python3
"""Fix up c2rust output for main/streams/userspace.c (round 8, module 16).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_streams_userspace/src/userspace.rs; this fixup
loads that path and writes src/main_streams_userspace.rs.

1. Standard preamble drop + extern-type replacement (8 types).
2. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
   `#[bitfield]` attributes and hand-write the one accessor this TU
   calls (`set_eof`, 3 sites) — same pattern as round 7's
   fixup-main_streams.py (bit layout mirrors php_streams.h: `eof` is
   bit 3 of the little-endian u16 in the [u8; 2] storage field).

1491-line TU; defines the userspace stream wrapper
(`zm_startup_user_streams`, `zif_stream_wrapper_register` /
`_unregister` / `_restore`) — the `stream_wrapper_register()` API and
the userspace wrapper ops behind `php://` filters and custom wrappers.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_streams_userspace"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_streams_userspace/src/userspace.rs"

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

# 2. _php_stream bitfields.
STREAM_FIELDS = [
    ("is_persistent", 0, 1),
    ("in_free", 1, 2),
    ("eof", 3, 1),
    ("__exposed", 4, 1),
    ("fclose_stdiocast", 5, 2),
    ("has_buffered_data", 7, 1),
    ("fclose_stdiocast_flush_in_progress", 8, 1),
    ("fatal_error", 9, 1),
]
STREAM_FLAGS = "is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error"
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

# Only set_eof is called in this TU (3 sites).
assert text.count(".set_eof(") == 3
assert text.count(".eof(") == 0
methods = []
for name, lo, width in STREAM_FIELDS:
    if name != "eof":
        continue
    mask = (1 << width) - 1
    methods.append(
        f"    pub fn set_{name}(&mut self, value: u16) {{\n"
        f"        let mut bits = u16::from_le_bytes(self.{STREAM_FLAGS});\n"
        f"        bits = (bits & !({mask} << {lo})) | ((value & {mask}) << {lo});\n"
        f"        self.{STREAM_FLAGS} = bits.to_le_bytes();\n"
        f"    }}\n"
    )
impl_block = (
    "\n// Hand-written bitfield accessor (round 8): the c2rust-bitfields\n"
    "// derive was dropped (the crate is not a dependency). Bit layout\n"
    "// mirrors main/php_streams.h; the storage field holds the u16\n"
    "// little-endian.\n"
    "impl _php_stream {\n" + "".join(methods) + "}\n"
)
marker = "pub type php_stream_wrapper = _php_stream_wrapper;"
assert text.count(marker) == 1
text = text.replace(marker, impl_block + marker, 1)
print("hand-wrote _php_stream set_eof() accessor")

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
print("clean transpile: preamble + opaque types + bitfields (as expected)")

save(MODULE, text)
