#!/usr/bin/env python3
"""Fix up c2rust output for main/streams/glob_wrapper.c (round 18,
small-gaps item — the glob:// stream wrapper).

The transpile was clean: 0 failed functions, 0 VaList / inline-asm /
intrinsics / f128 sites. Only the standard preamble drop and the
opaque-type replacements are needed.

Exported: php_glob_stream_wrapper / php_glob_stream_ops (both
#[no_mangle] — ext/spl/spl_directory.c compares ops pointers
against php_glob_stream_ops, so the real symbols must replace the
gen-shim zeroed placeholders) and _php_glob_stream_get_path /
_get_pattern / _php_glob_stream_get_count.
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save


def strip_bitfields(text):
    # Copied from fixup-ext_opcache.py: the c2rust-bitfields crate is
    # not a dep. The only bitfield struct here is _php_stream's flags
    # word ([u8; 2] with accessor methods); nothing in this module
    # calls the accessors (verified by grep), so dropping the derive
    # + attributes leaves the layout-identical plain field.
    n_derive = text.count("BitfieldStruct")
    text = text.replace(
        "#[derive(Copy, Clone, BitfieldStruct)]", "#[derive(Copy, Clone)]"
    )
    text, n_attr = re.subn(r"#\[bitfield\(.*?\)\]\n", "", text, flags=re.DOTALL)
    assert "BitfieldStruct" not in text, "BitfieldStruct derive left"
    assert "#[bitfield(" not in text, "bitfield attribute left"
    if n_derive or n_attr:
        print(f"  stripped bitfields: {n_derive} derives, {n_attr} attrs")
    return text


MODULE = "main_streams_glob_wrapper"
EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)
text = strip_bitfields(text)

assert "VaListImpl" not in text
assert "as_va_list" not in text
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert "pub static mut php_glob_stream_wrapper:" in text
assert "pub static mut php_glob_stream_ops:" in text
print("no VaList/asm/intrinsics/f128 sites; php_glob_stream_wrapper/ops present")

save(MODULE, text)
