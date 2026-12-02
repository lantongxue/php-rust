#!/usr/bin/env python3
"""Fix up c2rust output for main/streams/xp_socket.c (round 8, module 18).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_streams_xp_socket/src/xp_socket.rs; this fixup
loads that path and writes src/main_streams_xp_socket.rs.

1. Standard preamble drop + extern-type replacement (14 types: the
   5 standard ones plus 9 sockaddr_* variants, all pointer-only uses).
2. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
   `#[bitfield]` attributes and hand-write the accessors this TU
   calls (`eof` getter x1, `has_buffered_data` getter x1,
   `is_persistent` getter x1, `set_eof` x2) — same pattern as round
   7's fixup-main_streams.py.

Note on linking: this TU calls the socket family (socket/bind/send/
recv/sendto/recvfrom/listen/shutdown/poll — all real libc, in
gen-shim.py's LIBC set) and the `php_network_*` family, which lives
in main/network.c (translated this round, module 19) — so
`php_stream_generic_socket_factory` can actually connect once the
xport table (transports.c, round 7) hands it a socket address.

1003-line TU; defines `php_stream_generic_socket_factory` — the
tcp/udp/unix socket factory behind `fopen('tcp://...')`,
`stream_socket_client()` and friends.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_streams_xp_socket"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_streams_xp_socket/src/xp_socket.rs"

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
    "sockaddr_x25",
    "sockaddr_ns",
    "sockaddr_iso",
    "sockaddr_ipx",
    "sockaddr_inarp",
    "sockaddr_eon",
    "sockaddr_dl",
    "sockaddr_ax25",
    "sockaddr_at",
])

# 2. _php_stream bitfields + _php_stream_xport_param bitfields.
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
for struct in ("_php_stream", "_php_stream_xport_param"):
    old_derive = (
        "#[derive(Copy, Clone, BitfieldStruct)]\n"
        "#[repr(C)]\n"
        f"pub struct {struct} {{"
    )
    assert text.count(old_derive) == 1, f"derive not found: {struct}"
    text = text.replace(
        old_derive,
        "#[derive(Copy, Clone)]\n#[repr(C)]\n" f"pub struct {struct} {{",
        1,
    )
# 8 _php_stream attrs (one spans 4 lines) + 5 _php_stream_xport_param
# attrs (want_addr, want_textaddr, want_errortext, how, padding).
new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
assert n == 13, f"expected 13 bitfield attributes, removed {n}"
text = new_text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("dropped BitfieldStruct derives + 13 bitfield attributes")

# Accessors called in this TU: eof() x1, has_buffered_data() x1,
# is_persistent() x1, set_eof() x2.
assert text.count(".eof(") == 1
assert text.count(".has_buffered_data(") == 1
assert text.count(".is_persistent(") == 1
assert text.count(".set_eof(") == 2
needed = {"is_persistent": ("get",), "eof": ("get", "set"), "has_buffered_data": ("get",)}
methods = []
for name, lo, width in STREAM_FIELDS:
    if name not in needed:
        continue
    mask = (1 << width) - 1
    if "get" in needed[name]:
        methods.append(
            f"    pub fn {name}(&self) -> u16 {{\n"
            f"        (u16::from_le_bytes(self.{STREAM_FLAGS}) >> {lo}) & {mask}\n"
            f"    }}\n"
        )
    if "set" in needed[name]:
        methods.append(
            f"    pub fn set_{name}(&mut self, value: u16) {{\n"
            f"        let mut bits = u16::from_le_bytes(self.{STREAM_FLAGS});\n"
            f"        bits = (bits & !({mask} << {lo})) | ((value & {mask}) << {lo});\n"
            f"        self.{STREAM_FLAGS} = bits.to_le_bytes();\n"
            f"    }}\n"
        )
impl_block = (
    "\n// Hand-written bitfield accessors (round 8): the c2rust-bitfields\n"
    "// derive was dropped (the crate is not a dependency). Bit layout\n"
    "// mirrors main/php_streams.h; the storage field holds the u16\n"
    "// little-endian.\n"
    "impl _php_stream {\n" + "".join(methods) + "}\n"
)
marker = "pub type php_stream_wrapper = _php_stream_wrapper;"
assert text.count(marker) == 1
text = text.replace(marker, impl_block + marker, 1)
print("hand-wrote _php_stream eof()/has_buffered_data()/is_persistent()/set_eof() accessors")

# 2b. _php_stream_xport_param getters (getters only: how() x1,
# want_addr() x8, want_errortext() x9, want_textaddr() x4). Storage is
# a single byte; the declared ty is c_uint, so the getters return
# c_uint. Layout mirrors php_streams.h: want_addr bit 0, want_textaddr
# bit 1, want_errortext bit 2, how bits 3..=4.
assert text.count(".how(") == 1
assert text.count(".want_addr(") == 8
assert text.count(".want_errortext(") == 9
assert text.count(".want_textaddr(") == 4
XPORT_FLAGS = "want_addr_want_textaddr_want_errortext_how"
xport_methods = []
for name, lo, width in [
    ("want_addr", 0, 1),
    ("want_textaddr", 1, 1),
    ("want_errortext", 2, 1),
    ("how", 3, 2),
]:
    mask = (1 << width) - 1
    xport_methods.append(
        f"    pub fn {name}(&self) -> ::core::ffi::c_uint {{\n"
        f"        ((self.{XPORT_FLAGS}[0] >> {lo}) & {mask}) as ::core::ffi::c_uint\n"
        f"    }}\n"
    )
xport_block = (
    "\n// Hand-written bitfield getters (round 8): the c2rust-bitfields\n"
    "// derive was dropped (the crate is not a dependency). Only getters\n"
    "// are called in this TU; no setters are hand-written.\n"
    "impl _php_stream_xport_param {\n" + "".join(xport_methods) + "}\n"
)
xmarker = "pub type php_stream_xport_param = _php_stream_xport_param;"
assert text.count(xmarker) == 1
text = text.replace(xmarker, xport_block + xmarker, 1)
print("hand-wrote _php_stream_xport_param getters")

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
print("clean transpile: preamble + opaque types + bitfields (as expected)")

save(MODULE, text)
