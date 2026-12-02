#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/file.c (round 7, module 3).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_file/src/file.rs (not
ext_standard_file.rs); this fixup loads that path and writes
src/ext_standard_file.rs.

1. Standard preamble drop.
2. 10 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data, _zend_strtod_bigint,
   _zend_fiber, _zend_fiber_context (Zend ones),
   php_unserialize_data, php_serialize_data (main/php_var.h).
   (No `_zend_encoding` this time — this TU never declares it.)
3. `c2rust-bitfields` fix: `_php_stream` (main/php_streams.h) uses
   `#[derive(BitfieldStruct)]` + 8 `#[bitfield]` attributes for the
   flag fields packed into a u16, but the `c2rust-bitfields` crate is
   not a dependency. Unlike basic_functions.c / string.c, this TU
   *does* call two of the generated accessors — `set___exposed`
   (3 sites) and `is_persistent()` (1 site) — so drop the derive +
   the attributes, keep the `[u8; 2]` storage field as-is (identical
   layout), and hand-write exactly those two accessors in an
   `impl _php_stream` block (bit layout mirrors php_streams.h:
   `is_persistent` bit 0, `__exposed` bit 4 of the little-endian
   u16 in the storage field).

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

4. Round 12: the file `ini_entries` table (5 entries,
   default_socket_timeout "60" etc.) is made `pub` so the harness
   can register it via `zend_register_ini_entries_ex` (mirroring
   the file MINIT's REGISTER_INI_ENTRIES, which the harness does
   not call as a whole).

2,293-line TU; defines ~35 `zif_*` file functions
(`zif_file_get_contents`, `zif_file_put_contents`, `zif_fopen`,
`zif_fclose`, `zif_fgets`, `zif_fwrite`, `zif_mkdir`, `zif_rmdir`,
`zif_rename`, `zif_unlink`, `zif_readfile`, `zif_tempnam`,
`zif_tmpfile`, `zif_flock`, ...) plus the `php_*` helpers
(`php_copy_file`, `php_fputcsv`, ...) and `zm_startup_file` (the
file submodule MINIT, called by `zm_startup_basic`).
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_file"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_file/src/file.rs"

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

# 3b. Hand-write the two bitfield accessors this TU calls.
STREAM_FLAGS = "is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error"
assert text.count(STREAM_FLAGS) == 1, f"expected 1 storage field, found {text.count(STREAM_FLAGS)}"
assert text.count(".set___exposed(") == 3
assert text.count(".is_persistent()") == 1
impl_block = f'''
// Hand-written bitfield accessors (round 7): the c2rust-bitfields
// derive was dropped (the crate is not a dependency); these two are
// the only accessors this TU calls. Bit layout mirrors
// main/php_streams.h: `is_persistent` is bit 0, `__exposed` is bit 4
// of the little-endian u16 in the [u8; 2] storage field.
impl _php_stream {{
    pub fn is_persistent(&self) -> u16 {{
        (u16::from_le_bytes(self.{STREAM_FLAGS}) >> 0) & 1
    }}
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
print("hand-wrote _php_stream is_persistent()/set___exposed() accessors")

# 4. Round 12: make the file `ini_entries` table pub (see docstring).
old = "static mut ini_entries: [zend_ini_entry_def; 5] = [_zend_ini_entry_def {"
assert text.count(old) == 1
text = text.replace(old, "pub " + old, 1)
print("made file ini_entries table pub (round 12)")

# 5. Round 13: publish register_file_symbols for the harness: it
#    registers the SEEK_*/LOCK_*/STREAM_NOTIFY_* constants (19).
#    The harness cannot run the full zm_startup_file (it would
#    also re-register the file ini entries — already wired via
#    zend_ini_startup in round 12 — and file_globals_ctor would
#    reset def_chunk_size, which the harness sets to 8192), so
#    the harness calls this directly per request (constants
#    belong per request — the round-12 password lesson). Kept in
#    sync by hand (same as round 12's zend_version_info pub
#    change in fixup-zend.py step 9).
old_rfs = 'unsafe extern "C" fn register_file_symbols(mut module_number: ::core::ffi::c_int) {'
assert text.count(old_rfs) == 1
text = text.replace(old_rfs, 'pub ' + old_rfs, 1)
print("made register_file_symbols pub (round 13)")

save(MODULE, text)
