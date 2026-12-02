#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/mail.c (round 13).

mail() over popen(sendmail) (+ the shared php_mail / php_mail_build_headers helpers). No MINIT (only zm_info_mail).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_mail/src/mail.rs (not ext_standard_mail.rs); this
fixup loads that path and writes src/ext_standard_mail.rs.

1. Standard preamble drop.
2. 8 extern types -> opaque structs (fixup_common.opaque_types):
   "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/VaList/alloca sites, no `zend_ce_closure`
importer-quirk functions, no `zend_call_stack_position`.

3. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
   `#[bitfield]` attributes (the `c2rust-bitfields` crate is not a
   dependency). NO accessor is called in this TU (verified by grep), so none is hand-written — same as round 12's fixup-ext_standard_html.py.
723-line TU; defines php_mail_build_headers, zif_mail, php_mail, zm_info_mail.
"""
import sys
import os
import re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_mail"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_mail/src/mail.rs"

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
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca_allocations" not in text
print("no asm/f128/intrinsics/VaList/alloca/closure-quirk sites (as expected)")

# 3. `_php_stream` bitfields: drop the BitfieldStruct derive + the 8
#    `#[bitfield]` attributes (the `c2rust-bitfields` crate is not a
#    dependency). NO accessor is called in this TU (verified by grep), so none is hand-written — same as round 12's fixup-ext_standard_html.py.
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
assert ".set___exposed(" not in text and ".is_persistent(" not in text
assert ".set_is_persistent(" not in text and ".set_eof(" not in text
assert ".set_in_free(" not in text
print("dropped _php_stream BitfieldStruct derive + 8 bitfield attributes (no accessors called)")


save(MODULE, text)
