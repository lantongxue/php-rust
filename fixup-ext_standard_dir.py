#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/dir.c (round 8, module 2).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_dir/src/dir.rs (not
ext_standard_dir.rs); this fixup loads that path and writes
src/ext_standard_dir.rs.

1. Standard preamble drop.
2. 10 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data, _zend_strtod_bigint,
   _zend_fiber, _zend_fiber_context (Zend ones),
   php_unserialize_data, php_serialize_data (main/php_var.h).
   (Same set as file.c / string.c.)
3. `c2rust-bitfields` fix: `_php_stream` (main/php_streams.h) uses
   `#[derive(BitfieldStruct)]` + 8 `#[bitfield]` attributes for the
   flag fields packed into a u16, but the `c2rust-bitfields` crate is
   not a dependency. Drop the derive + the attributes and keep the
   `[u8; 2]` storage field as-is (identical layout). Same as
   file.c / string.c.
4. Hand-write the one bitfield accessor this TU calls:
   `set___exposed` (2 sites, in the `dir()` implementation that
   marks the stream exposed). Bit layout mirrors
   main/php_streams.h: `__exposed` is bit 4 of the little-endian
   u16 in the storage field. (Unlike file.c, this TU never calls
   `is_persistent()`, so only the setter is written.)

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

571-line TU; defines 10 `zif_*` directory functions
(`zif_opendir`, `zif_dir`, `zif_closedir`, `zif_rewinddir`,
`zif_readdir`, `zif_chroot`, `zif_chdir`, `zif_getcwd`,
`zif_glob`, `zif_scandir`) plus `zm_activate_dir` /
`zm_startup_dir` (the dir submodule MINIT/RINIT). Landing it
makes `opendir`/`readdir`/`scandir`/`glob`/`getcwd` callable from
PHP scripts end-to-end (entries already in the `ext_functions`
table, currently backed by gen-shim abort stubs).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_dir"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_dir/src/dir.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
    "php_unserialize_data",
    "php_serialize_data",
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
assert "alloca" not in text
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

# 4. Hand-write the one bitfield accessor this TU calls.
STREAM_FLAGS = "is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error"
assert text.count(STREAM_FLAGS) == 1, f"expected 1 storage field, found {text.count(STREAM_FLAGS)}"
assert text.count(".set___exposed(") == 2, f"expected 2 set___exposed sites, found {text.count('.set___exposed(')}"
assert text.count(".is_persistent()") == 0
impl_block = f'''
// Hand-written bitfield accessor (round 8): the c2rust-bitfields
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
