#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/filestat.c (round 7, module 7
— stat-cache + file-status builtins).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_filestat/src/filestat.rs; this fixup
loads that path and writes src/ext_standard_filestat.rs.

1. Standard preamble drop.
2. 7 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data (Zend ones),
   php_unserialize_data, php_serialize_data (the typedef names this
   TU uses — earlier TUs used the _zend_-prefixed struct names).
   (No _zend_strtod_bigint / _zend_fiber / _zend_fiber_context in
   this TU, unlike the streams TUs.)
3. `c2rust-bitfields` fix (same as main_streams, file.c, string.c,
   basic_functions.c): two structs use `#[derive(BitfieldStruct)]` +
   `#[bitfield]` attributes but the crate is not a dependency.
   - `_php_stream` (8 u16 flag fields): this TU calls NO accessors,
     so drop the derive + the attributes and hand-write nothing.
   - `_realpath_cache_bucket` (1 u8 flag field `is_dir`, bit 0, in a
     `[u8; 1]` storage field, plus a `#[bitfield(padding)]` 3-byte
     pad): this TU calls the `is_dir()` getter once (line ~5795).
     Drop the derive + both attributes, keep the storage fields
     as-is (identical layout), and hand-write `is_dir()` /
     `set_is_dir()` in an `impl _realpath_cache_bucket` block.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca/VaList sites, no `zend_ce_closure` importer-quirk
functions.

1,143-line TU; defines `php_clear_stat_cache` (called from 4 sites
in plain_wrapper.c — the `file_put_contents` e2e test aborted on
its gen-shim stub) and the file-status builtins `file_exists`,
`is_dir`, `is_file`, `is_readable`, `is_writable`, `filesize`,
`filemtime`, `filetype`, `stat`, `lstat`, `touch`, `clearstatcache`,
`disk_free_space`, `disk_total_space`, `realpath`, `readlink`.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_filestat"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_filestat/src/filestat.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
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
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca/VaList/closure-quirk sites (as expected)")

# 3. Bitfields: drop both derives + all 10 #[bitfield] attributes
#    (8 _php_stream + is_dir + padding).
for struct in ("_php_stream", "_realpath_cache_bucket"):
    old = f"#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct {struct} {{"
    assert text.count(old) == 1, struct
    text = text.replace(old, f"#[derive(Copy, Clone)]\n#[repr(C)]\npub struct {struct} {{", 1)
new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
assert n == 10, f"expected 10 bitfield attributes, removed {n}"
text = new_text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
# _php_stream: no accessor called in this TU.
for name in ("is_persistent", "in_free", "eof", "__exposed", "fclose_stdiocast",
             "has_buffered_data", "fclose_stdiocast_flush_in_progress",
             "fatal_error", "set_is_persistent", "set_in_free", "set_eof",
             "set___exposed", "set_fclose_stdiocast", "set_has_buffered_data",
             "set_fclose_stdiocast_flush_in_progress", "set_fatal_error"):
    assert text.count(f".{name}(") == 0, f"unexpected _php_stream accessor {name}"
# _realpath_cache_bucket: only the is_dir() getter is called (1 site).
assert text.count(".is_dir(") == 1
assert text.count(".set_is_dir(") == 0
print("dropped both BitfieldStruct derives (1 _realpath_cache_bucket.is_dir() call)")

impl_block = (
    "\n// Hand-written bitfield accessor (round 7): the c2rust-bitfields\n"
    "// derive was dropped (the crate is not a dependency). `is_dir`\n"
    "// is bit 0 of the single-byte storage field.\n"
    "impl _realpath_cache_bucket {\n"
    "    pub fn is_dir(&self) -> u8 {\n"
    "        self.is_dir[0] & 1\n"
    "    }\n"
    "    pub fn set_is_dir(&mut self, value: u8) {\n"
    "        self.is_dir[0] = (self.is_dir[0] & !1) | (value & 1);\n"
    "    }\n"
    "}\n"
)
marker = "pub type realpath_cache_bucket = _realpath_cache_bucket;"
assert text.count(marker) == 1
text = text.replace(marker, impl_block + marker, 1)
print("hand-wrote _realpath_cache_bucket is_dir()/set_is_dir()")

# Sanity: the functions the round needs are really defined here.
for fn in ("php_clear_stat_cache", "zif_file_exists", "zif_is_dir", "zif_is_file"):
    assert f"pub unsafe extern \"C\" fn {fn}(" in text, fn
print("php_clear_stat_cache / zif_file_exists / zif_is_dir / zif_is_file defined")

save(MODULE, text)
