#!/usr/bin/env python3
"""Fix up c2rust output for main/streams/cast.c (round 16 — stream
casting, pulled in by the include/require path: zend_fopen ->
php_fopen_wrapper_for_zend -> _php_stream_open_wrapper_as_file,
which was a gen-shim abort stub).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_streams_cast/src/cast.rs; this fixup loads
that path and writes src/main_streams_cast.rs.

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data (Zend ones).
3. `c2rust-bitfields` fix (same as main_streams, filter.c): `_php_stream`
   uses `#[derive(BitfieldStruct)]` + 8 `#[bitfield]` attributes but
   the crate is not a dependency. This TU calls only the
   `fclose_stdiocast()` getter (1 site). The same 16-method impl
   block as main_streams.rs is generated from the layout table
   (unused accessors are dead code, allowed).

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca/VaList sites, no `zend_ce_closure` importer-quirk
functions.

413-line TU; defines `php_stream_mode_sanitize_fdopen_fopencookie`,
`_php_stream_cast`, `_php_stream_open_wrapper_as_file` (the one the
round needs — the zend_fopen target for include/require) and
`_php_stream_make_seekable`.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_streams_cast"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_streams_cast/src/cast.rs"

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
#    all 16 accessors (only fclose_stdiocast() is called, 1 site).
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
assert text.count(".fclose_stdiocast(") == 1
print("verified 1 _php_stream.fclose_stdiocast() call site")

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
    "\n// Hand-written bitfield accessors (round 16): the c2rust-bitfields\n"
    "// derive was dropped (the crate is not a dependency). Bit layout\n"
    "// mirrors main/php_streams.h; the storage field holds the u16\n"
    "// little-endian.\n"
    "impl _php_stream {\n" + "".join(methods) + "}\n"
)
marker = "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_stream_wrapper {"
assert text.count(marker) == 1
text = text.replace(marker, impl_block + marker, 1)
print("hand-wrote all 16 _php_stream bitfield accessors")

# 4. ssize_t/isize vs __ssize_t/c_long: the _IO_cookie_io_functions_t
#    fields (from glibc's _IO_cookie_io_functions_t) take
#    __ssize_t (c_long = i64), but this TU aliases ssize_t = isize,
#    so the reader/writer fns (returning ssize_t) do not coerce into
#    the struct fields. Retype the two fns + their `as` casts to
#    __ssize_t (ABI-identical on x86_64, matches the struct fields).
old_reader = """unsafe extern "C" fn stream_cookie_reader(
    mut cookie: *mut ::core::ffi::c_void,
    mut buffer: *mut ::core::ffi::c_char,
    mut size: size_t,
) -> ssize_t {
    let mut ret: ssize_t = 0;
    ret = _php_stream_read(cookie as *mut php_stream, buffer, size);
    return ret;
}"""
assert text.count(old_reader) == 1
text = text.replace(
    old_reader,
    old_reader.replace("-> ssize_t", "-> __ssize_t")
    .replace("let mut ret: ssize_t = 0;", "let mut ret: __ssize_t = 0;")
    .replace(
        "ret = _php_stream_read(cookie as *mut php_stream, buffer, size);",
        "ret = _php_stream_read(cookie as *mut php_stream, buffer, size) as __ssize_t;",
    ),
    1,
)
old_writer = """unsafe extern "C" fn stream_cookie_writer(
    mut cookie: *mut ::core::ffi::c_void,
    mut buffer: *const ::core::ffi::c_char,
    mut size: size_t,
) -> ssize_t {
    return _php_stream_write(
        cookie as *mut php_stream,
        buffer as *mut ::core::ffi::c_char,
        size,
    );
}"""
assert text.count(old_writer) == 1
text = text.replace(
    old_writer,
    old_writer.replace("-> ssize_t", "-> __ssize_t").replace(
        "    return _php_stream_write(\n        cookie as *mut php_stream,\n        buffer as *mut ::core::ffi::c_char,\n        size,\n    );",
        "    return _php_stream_write(\n        cookie as *mut php_stream,\n        buffer as *mut ::core::ffi::c_char,\n        size,\n    ) as __ssize_t;",
    ),
    1,
)
old_casts = """            stream_cookie_reader
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,"""
assert text.count(old_casts) == 1
text = text.replace(old_casts, old_casts.replace("-> ssize_t", "-> __ssize_t"), 1)
old_casts_w = """            stream_cookie_writer
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,"""
assert text.count(old_casts_w) == 1
text = text.replace(old_casts_w, old_casts_w.replace("-> ssize_t", "-> __ssize_t"), 1)
print("retyped cookie reader/writer to __ssize_t (matches struct fields)")

# Sanity: the function the round needs is really defined here.
assert "pub unsafe extern \"C\" fn _php_stream_open_wrapper_as_file(" in text
print("_php_stream_open_wrapper_as_file defined")

save(MODULE, text)
