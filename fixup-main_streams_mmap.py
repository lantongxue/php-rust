#!/usr/bin/env python3
"""Fix up c2rust output for main/streams/mmap.c (round 17 — the stream
mmap range API: _php_stream_mmap_range was a gen-shim abort stub, which
broke copy() and the file tests that mmap their input).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_streams_mmap/src/mmap.rs; this fixup loads
that path and writes src/main_streams_mmap.rs.

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data (Zend ones).
3. `c2rust-bitfields` fix (same as main_streams, filter.c, cast.c):
   `_php_stream` uses `#[derive(BitfieldStruct)]` + 8 `#[bitfield]`
   attributes but the crate is not a dependency. This TU calls no
   `_php_stream` bitfield accessors, so the derive + attributes are
   dropped and no impl block is needed.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca/VaList sites, no `zend_ce_closure` importer-quirk
functions.

56-line TU; defines `_php_stream_mmap_range`,
`_php_stream_mmap_unmap`, `_php_stream_mmap_unmap_ex`.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_streams_mmap"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_streams_mmap/src/mmap.rs"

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
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca/VaList/closure-quirk sites (as expected)")

# 3. _php_stream bitfields: drop the derive + 8 attributes. No accessor
#    is called in this TU (verified: no `.is_persistent(` etc.), so no
#    hand-written impl block is needed. One attribute spans multiple
#    lines, so the regex must match across newlines ([^\]] does).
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
print("dropped _php_stream BitfieldStruct derive + 8 attributes (no accessors called)")

# Sanity: the functions the round needs are really defined here.
assert 'pub unsafe extern "C" fn _php_stream_mmap_range(' in text
assert 'pub unsafe extern "C" fn _php_stream_mmap_unmap(' in text
assert 'pub unsafe extern "C" fn _php_stream_mmap_unmap_ex(' in text
print("_php_stream_mmap_range/_unmap/_unmap_ex defined")

save(MODULE, text)
