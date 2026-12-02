#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/exec.c (round 12).

exec() / system() / passthru() / shell_exec() / escapeshellcmd() /
escapeshellarg() / proc_nice() / php_exec() / php_escape_shell_cmd /
php_escape_shell_arg. The harness calls zm_startup_exec once
(Once-guarded): it sets cmd_max_len via sysconf(_SC_ARG_MAX).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_exec/src/exec.rs (not
ext_standard_exec.rs); this fixup loads that path and writes
src/ext_standard_exec.rs.

1. Standard preamble drop.
2. 5 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_unserialize_data, _zend_serialize_data.
   (No _zend_strtod_bigint / _zend_encoding / _zend_fiber here.)

3. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
   `#[bitfield]` attributes (the `c2rust-bitfields` crate is not a
   dependency) and keep the `[u8; 2]` storage field as-is — this TU
   calls NONE of the generated accessors, so no hand-written
   accessor is needed (unlike file.c, which calls set___exposed /
   is_persistent). Bit layout mirrors php_streams.h.

560-line TU; defines zm_startup_exec, php_exec, zif_exec,
zif_system, zif_passthru, php_escape_shell_cmd/arg,
zif_escapeshellcmd/arg, zif_shell_exec, zif_proc_nice.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_exec"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_exec/src/exec.rs"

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
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

# 3. _php_stream bitfields: drop the BitfieldStruct derive and the
#    #[bitfield(...)] attributes (multi-line form included). This TU
#    calls no generated accessor, so none is hand-written.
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
assert ".set___exposed(" not in text and ".is_persistent()" not in text
print("dropped _php_stream BitfieldStruct derive + 8 bitfield attributes (no accessors called)")

save(MODULE, text)
