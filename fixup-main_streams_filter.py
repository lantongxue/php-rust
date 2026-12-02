#!/usr/bin/env python3
"""Fix up c2rust output for main/streams/filter.c (round 7, module 9
— stream filter registry).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_streams_filter/src/filter.rs; this fixup
loads that path and writes src/main_streams_filter.rs.

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data (Zend ones).
   (No _zend_strtod_bigint / _zend_fiber / _zend_fiber_context in
   this TU, unlike the streams TUs.)
3. `c2rust-bitfields` fix (same as main_streams, file.c, string.c,
   basic_functions.c): `_php_stream` uses `#[derive(BitfieldStruct)]`
   + 8 `#[bitfield]` attributes but the crate is not a dependency.
   This TU calls only the `is_persistent()` getter (3 sites). The
   same 16-method impl block as main_streams.rs is generated from
   the layout table (unused accessors are dead code, allowed).

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca/VaList sites, no `zend_ce_closure` importer-quirk
functions.

524-line TU; defines `php_get_stream_filters_hash_global` (called
by `php_init_stream_wrappers` in streams.c — the harness's
request_startup aborted on its gen-shim stub) and
`_php_get_stream_filters_hash`, `php_stream_filter_register_factory`,
`php_stream_filter_unregister_factory`, `php_stream_filter_create`,
plus the filter-chain helpers. `stream_filter` resources are
registered by `php_init_stream_wrappers` as type "stream filter".
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_streams_filter"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_streams_filter/src/filter.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
]

# _php_stream flag bitfields (main/php_streams.h), (name, low bit, width).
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

# 3. _php_stream bitfields: drop the derive + 8 attributes, hand-write
#    all 16 accessors (only is_persistent() is called, 3 sites).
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
assert text.count(".is_persistent(") == 3
print("verified 3 _php_stream.is_persistent() call sites")

methods = []
for name, lo, width in STREAM_FIELDS:
    mask = (1 << width) - 1
    methods.append(
        f"    pub fn {name}(&self) -> u16 {{\n"
        f"        (u16::from_le_bytes(self.{STREAM_FLAGS}) >> {lo}) & {mask}\n"
        f"    }}\n"
        f"    pub fn set_{name}(&mut self, value: u16) {{\n"
        f"        let mut bits = u16::from_le_bytes(self.{STREAM_FLAGS});\n"
        f"        bits = (bits & !({mask} << {lo})) | ((value & {mask}) << {lo});\n"
        f"        self.{STREAM_FLAGS} = bits.to_le_bytes();\n"
        f"    }}\n"
    )
impl_block = (
    "\n// Hand-written bitfield accessors (round 7): the c2rust-bitfields\n"
    "// derive was dropped (the crate is not a dependency). Bit layout\n"
    "// mirrors main/php_streams.h; the storage field holds the u16\n"
    "// little-endian.\n"
    "impl _php_stream {\n" + "".join(methods) + "}\n"
)
marker = "pub type php_stream_filter = _php_stream_filter;"
assert text.count(marker) == 1
text = text.replace(marker, impl_block + marker, 1)
print("hand-wrote all 16 _php_stream bitfield accessors")

# Sanity: the function the round needs is really defined here.
assert "pub unsafe extern \"C\" fn php_get_stream_filters_hash_global(" in text
print("php_get_stream_filters_hash_global defined")

save(MODULE, text)
