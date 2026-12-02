#!/usr/bin/env python3
"""Fix up c2rust output for main/streams/transports.c (round 7,
module 8 — stream transport (xport) registry).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_streams_transports/src/transports.rs; this
fixup loads that path and writes src/main_streams_transports.rs.

1. Standard preamble drop.
2. 8 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data, _zend_strtod_bigint,
   _zend_fiber, _zend_fiber_context (Zend ones).
3. `c2rust-bitfields` fix (same as main_streams, file.c, string.c,
   basic_functions.c): two structs use `#[derive(BitfieldStruct)]` +
   `#[bitfield]` attributes but the crate is not a dependency.
   - `_php_stream` (8 u16 flag fields): no accessor called.
   - `_php_stream_xport_param` (4 c_uint flag fields + 1 padding):
     this TU calls the 4 setters (12 sites), no getter. All 8
     accessors are hand-written from the layout table.
   Drop both derives + all 13 attributes; the storage fields stay
   as-is (identical layout).

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca/VaList sites, no `zend_ce_closure` importer-quirk
functions.

525-line TU; defines `php_stream_xport_register` (called by
`php_init_stream_wrappers` in streams.c for tcp/udp/unix/udg —
landing this TU is what makes that init function callable instead
of aborting on the gen-shim stub) plus the xport client/server
helpers (`php_stream_xport_create`, `php_stream_xport_bind`,
`php_stream_xport_listen`, `php_stream_xport_accept`,
`php_stream_xport_connect`, `php_stream_xport_get_name`, ...).
`php_stream_generic_socket_factory` itself lives in xp_socket.c
(still untranslated) — it is only passed as a function *pointer*
by the init function, never called on the plain-file paths.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_streams_transports"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_streams_transports/src/transports.rs"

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

# 3. Bitfields: drop both derives + all 13 #[bitfield] attributes
#    (8 _php_stream + 4 _php_stream_xport_param + 1 padding).
for struct in ("_php_stream", "_php_stream_xport_param"):
    old = f"#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct {struct} {{"
    assert text.count(old) == 1, struct
    text = text.replace(old, f"#[derive(Copy, Clone)]\n#[repr(C)]\npub struct {struct} {{", 1)
new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
assert n == 13, f"expected 13 bitfield attributes, removed {n}"
text = new_text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
# No _php_stream accessor is called in this TU.
for name in ("is_persistent", "in_free", "eof", "__exposed", "fclose_stdiocast",
             "has_buffered_data", "fclose_stdiocast_flush_in_progress",
             "fatal_error", "set_is_persistent", "set_in_free", "set_eof",
             "set___exposed", "set_fclose_stdiocast", "set_has_buffered_data",
             "set_fclose_stdiocast_flush_in_progress", "set_fatal_error"):
    assert text.count(f".{name}(") == 0, f"unexpected _php_stream accessor {name}"
# _php_stream_xport_param: the 4 setters are called (12 sites), no
# getter is. Hand-write all 8 accessors (bit layout mirrors
# main/streams/transports.c; storage is a single byte holding a u32).
for name, count in {"set_want_addr": 4, "set_want_textaddr": 3,
                    "set_want_errortext": 4, "set_how": 1}.items():
    assert text.count(f".{name}(") == count, f"xport accessor {name}: expected {count}"
for name in ("want_addr", "want_textaddr", "want_errortext", "how"):
    assert text.count(f".{name}(") == 0, f"unexpected xport getter {name}"
print("dropped both BitfieldStruct derives (12 _php_stream_xport_param setter calls)")

XPORT_FIELDS = [
    ("want_addr", 0, 1),
    ("want_textaddr", 1, 1),
    ("want_errortext", 2, 1),
    ("how", 3, 2),
]
XPORT_FLAGS = "want_addr_want_textaddr_want_errortext_how"
methods = []
for name, lo, width in XPORT_FIELDS:
    mask = (1 << width) - 1
    methods.append(
        f"    pub fn {name}(&self) -> ::core::ffi::c_uint {{\n"
        f"        (self.{XPORT_FLAGS}[0] as ::core::ffi::c_uint >> {lo}) & {mask}\n"
        f"    }}\n"
        f"    pub fn set_{name}(&mut self, value: ::core::ffi::c_uint) {{\n"
        f"        self.{XPORT_FLAGS}[0] = ((self.{XPORT_FLAGS}[0] as ::core::ffi::c_uint & !({mask} << {lo})) | ((value & {mask}) << {lo})) as u8;\n"
        f"    }}\n"
    )
impl_block = (
    "\n// Hand-written bitfield accessors (round 7): the c2rust-bitfields\n"
    "// derive was dropped (the crate is not a dependency). Bit layout\n"
    "// mirrors main/streams/transports.c; the storage field holds the\n"
    "// low byte of the u32.\n"
    "impl _php_stream_xport_param {\n" + "".join(methods) + "}\n"
)
marker = "pub type C2RustUnnamed_18 = ::core::ffi::c_uint;"
assert text.count(marker) == 1
text = text.replace(marker, impl_block + marker, 1)
print("hand-wrote all 8 _php_stream_xport_param accessors")

# Sanity: the function the round needs is really defined here.
assert "pub unsafe extern \"C\" fn php_stream_xport_register(" in text
print("php_stream_xport_register defined")

save(MODULE, text)
