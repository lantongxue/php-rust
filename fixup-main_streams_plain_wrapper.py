#!/usr/bin/env python3
"""Fix up c2rust output for main/streams/plain_wrapper.c (round 7,
module 5 — the `file://` plain-file wrapper: `php_plain_files_wrapper`,
`php_stream_stdio_ops`, `_php_stream_fopen*`).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_streams_plain_wrapper/src/plain_wrapper.rs;
this fixup loads that path and writes src/main_streams_plain_wrapper.rs.

1. Standard preamble drop.
2. 9 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data, _zend_strtod_bigint,
   _zend_fiber, _zend_fiber_context (Zend ones), __dirstream (libc
   DIR internals).
3. `c2rust-bitfields` fix (same as main_streams, file.c, string.c,
   basic_functions.c): two structs use `#[derive(BitfieldStruct)]` +
   `#[bitfield]` attributes but the crate is not a dependency.
   - `_php_stream` (8 u16 flag fields, `[u8; 2]` storage): this TU
     calls 3 accessors (eof, is_persistent, set_eof). The same
     16-method impl block as main_streams.rs is generated from the
     layout table.
   - `php_stdio_stream_data` (7 c_uint flag fields, `[u8; 4]`
     storage): this TU calls 4 getters (is_process_pipe,
     cached_fstat, no_forced_fstat, is_seekable) and 6 setters
     (set_is_process_pipe, set_is_pipe, set_cached_fstat,
     set_is_pipe_blocking, set_no_forced_fstat, set_is_seekable).
     All 14 accessors are hand-written from the layout table.
   Both structs keep their storage fields as-is (identical layout).

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca/VaList sites, no `zend_ce_closure` importer-quirk
functions.

1,810-line TU; defines the plain-file wrapper (`php_plain_files_wrapper`
+ `php_plain_files_wrapper_ops`, the `file://` scheme) and the stdio
ops (`php_stream_stdio_ops`), plus `_php_stream_fopen`,
`_php_stream_fopen_with_path`, `_php_stream_fopen_from_file`,
`_php_stream_fopen_from_fd`, `_php_stream_fopen_from_pipe`,
`_php_stream_fopen_tmpfile`, `_php_stream_fopen_temporary_file`,
`php_stream_parse_fopen_modes`. main_streams.rs (streams.c) already
declares `php_plain_files_wrapper` / `php_stream_stdio_ops` extern
and `php_stream_locate_url_wrapper` falls back to the plain wrapper
for scheme-less paths, so landing this TU is what makes
`fopen`/`file_get_contents`/`file_put_contents` work end-to-end.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_streams_plain_wrapper"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_streams_plain_wrapper/src/plain_wrapper.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
    "__dirstream",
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

# php_stdio_stream_data flag bitfields (main/streams/plain_wrapper.c),
# (name, low bit, width). Storage is a u32 (c_uint) in [u8; 4].
STDIO_FIELDS = [
    ("is_process_pipe", 0, 1),
    ("is_pipe", 1, 1),
    ("cached_fstat", 2, 1),
    ("is_pipe_blocking", 3, 1),
    ("no_forced_fstat", 4, 1),
    ("is_seekable", 5, 1),
    ("_reserved", 6, 26),
]
STDIO_FLAGS = "is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved"


def impl_block(struct, fields, flags_field, ty, int_ty):
    methods = []
    for name, lo, width in fields:
        mask = (1 << width) - 1
        methods.append(
            f"    pub fn {name}(&self) -> {ty} {{\n"
            f"        ({int_ty}::from_le_bytes(self.{flags_field}) >> {lo}) & {mask}\n"
            f"    }}\n"
            f"    pub fn set_{name}(&mut self, value: {ty}) {{\n"
            f"        let mut bits = {int_ty}::from_le_bytes(self.{flags_field});\n"
            f"        bits = (bits & !({mask} << {lo})) | ((value & {mask}) << {lo});\n"
            f"        self.{flags_field} = bits.to_le_bytes();\n"
            f"    }}\n"
        )
    return (
        "\n// Hand-written bitfield accessors (round 7): the c2rust-bitfields\n"
        "// derive was dropped (the crate is not a dependency). Bit layout\n"
        "// mirrors the C header; the storage field holds the integer\n"
        "// little-endian.\n"
        f"impl {struct} {{\n" + "".join(methods) + "}\n"
    )


with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text  # bare "alloca" also matches "Unable to allocate stream"
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca/VaList/closure-quirk sites (as expected)")

# 3. Bitfields: drop both derives + all 15 #[bitfield] attributes.
for struct in ("_php_stream", "php_stdio_stream_data"):
    old = f"#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct {struct} {{"
    assert text.count(old) == 1, struct
    text = text.replace(old, f"#[derive(Copy, Clone)]\n#[repr(C)]\npub struct {struct} {{", 1)
new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
assert n == 15, f"expected 15 bitfield attributes, removed {n}"
text = new_text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
# Verify the accessor call sites match the expected sets.
for name, count in {"eof": 1, "is_persistent": 1, "set_eof": 3}.items():
    assert text.count(f".{name}(") == count, f"_php_stream accessor {name}: expected {count}"
for name, count in {"is_process_pipe": 1, "cached_fstat": 1, "no_forced_fstat": 1,
                    "is_seekable": 3, "set_is_process_pipe": 3, "set_is_pipe": 4,
                    "set_cached_fstat": 1, "set_is_pipe_blocking": 1,
                    "set_no_forced_fstat": 1, "set_is_seekable": 7}.items():
    assert text.count(f".{name}(") == count, f"stdio accessor {name}: expected {count}"
print("verified 13 bitfield accessor call sites (3 _php_stream + 10 stdio)")

text += impl_block("_php_stream", STREAM_FIELDS, STREAM_FLAGS, "u16", "u16")
text += impl_block("php_stdio_stream_data", STDIO_FIELDS, STDIO_FLAGS,
                   "::core::ffi::c_uint", "u32")
print("hand-wrote 16 _php_stream + 14 php_stdio_stream_data accessors")

save(MODULE, text)
