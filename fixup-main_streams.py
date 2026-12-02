#!/usr/bin/env python3
"""Fix up c2rust output for main/streams/streams.c (round 7, module 4 —
the streams core: `_php_stream_open_wrapper_ex`, the wrapper
registry, stream contexts, `php_stream_*` helpers).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_streams/src/streams.rs (not
main_streams.rs); this fixup loads that path and writes
src/main_streams.rs.

1. Standard preamble drop.
2. 8 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data, _zend_strtod_bigint,
   _zend_fiber, _zend_fiber_context (Zend ones).
3. VaList: stable Rust 1.99 has no `VaListImpl` (E0425). Same fix as
   round 4's zend_API.rs, but reusing that TU's hand-written
   `VaListImpl` (pub, repr(C) 24-byte SysV va_list) via
   `use crate::zend_API::VaListImpl;` instead of a 7th local copy:
   `::core::ffi::VaListImpl` -> `VaListImpl`, and
   `x = args.clone();` -> `x = VaListImpl::from_va_list(args.clone());`
   (2 sites: `php_stream_wrapper_log_error`, `_php_stream_printf`).
4. `c2rust-bitfields` fix: `_php_stream` (main/php_streams.h) uses
   `#[derive(BitfieldStruct)]` + 8 `#[bitfield]` attributes for the
   flag fields packed into a u16, but the `c2rust-bitfields` crate is
   not a dependency. This TU calls 14 of the generated accessors
   (6 getters + 8 setters), so drop the derive + the attributes,
   keep the `[u8; 2]` storage field as-is (identical layout), and
   hand-write all 16 accessors (8 getters + 8 setters) in an
   `impl _php_stream` block, generated from the layout table below
   (bit layout mirrors php_streams.h).

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca sites, no `zend_ce_closure` importer-quirk
functions, no `zend_call_stack_position`. (`__builtin` hits are
just the `__builtin_va_list` type alias, harmless.)

2,629-line TU; defines the streams core: `_php_stream_open_wrapper_ex`
(the function file.c's `fopen`/`file_get_contents`/`file_put_contents`
call), `php_stream_locate_url_wrapper`, `php_stream_mkdir` /
`php_stream_rename` / `php_stream_unlink` (the dispatch behind
file.c's mkdir/rename/unlink), stream contexts
(`php_stream_context_alloc`/`_free`/`_get_option`/`_set_option`),
`_php_stream_printf`, `php_stream_read_to_str`,
`php_stream_get_record`, plus the wrapper-errors list. The plain-file
wrapper itself (`main/streams/plain_wrapper.c`, `file://`) is still
untranslated — landing it is what actually opens files end-to-end.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_streams"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_streams/src/streams.rs"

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
assert "alloca" not in text
print("no asm/f128/intrinsics/alloca/closure-quirk sites (as expected)")

# 3. VaList: reuse zend_API's hand-written VaListImpl.
assert text.count("::core::ffi::VaListImpl") == 2
text = text.replace("::core::ffi::VaListImpl", "VaListImpl")
for old in ("args_0 = args.clone();", "ap = args.clone();"):
    assert text.count(old) == 1, f"expected 1 occurrence of {old!r}"
    text = text.replace(old, old.replace("args.clone()", "VaListImpl::from_va_list(args.clone())"))
anchor = 'extern "C" {'
assert text.count(anchor) == 1
text = text.replace(
    anchor,
    "// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs)\n"
    "// instead of a 7th local copy; stable Rust has no VaListImpl.\n"
    "use crate::zend_API::VaListImpl;\n\n" + anchor,
    1,
)
print("reused zend_API::VaListImpl (2 sites)")

# 4. _php_stream bitfields: drop the BitfieldStruct derive and the
#    #[bitfield(...)] attributes (multi-line form included), then
#    hand-write all 16 accessors.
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
# Verify the accessor call sites match the expected set.
expected_getters = {"eof": 12, "fatal_error": 2, "fclose_stdiocast": 4,
                    "fclose_stdiocast_flush_in_progress": 1, "in_free": 4,
                    "is_persistent": 7}
expected_setters = {"set___exposed": 2, "set_eof": 6, "set_fatal_error": 5,
                    "set_fclose_stdiocast": 1,
                    "set_fclose_stdiocast_flush_in_progress": 2,
                    "set_has_buffered_data": 3, "set_in_free": 3,
                    "set_is_persistent": 1}
for name, count in expected_getters.items():
    assert text.count(f".{name}(") == count, f"getter {name}: expected {count}"
for name, count in expected_setters.items():
    assert text.count(f".{name}(") == count, f"setter {name}: expected {count}"
print("verified 14 bitfield accessor call sites (6 getters + 8 setters)")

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
marker = "pub type php_stream_wrapper = _php_stream_wrapper;"
assert text.count(marker) == 1
text = text.replace(marker, impl_block + marker, 1)
print("hand-wrote all 16 _php_stream bitfield accessors")

save(MODULE, text)
