#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/http_fopen_wrapper.c and
ext/standard/ftp_fopen_wrapper.c (round 11, modules 1-2).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/<module>/src/{http,ftp}_fopen_wrapper.rs; this
fixup loads those paths and writes src/<module>.rs.

1. Standard preamble drop.
2. Extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker, _zend_unserialize_data,
   _zend_serialize_data (+ php_unserialize_data, php_serialize_data
   in the http TU only).
3. _php_stream bitfields: drop the BitfieldStruct derive and the
   #[bitfield(...)] attributes, hand-write all 16 accessors (same
   layout table as fixup-main_streams.py). http calls only
   .is_persistent() once; ftp calls none — the full set is written
   anyway for consistency with the other stream modules.

Clean transpiles otherwise: 0 failed functions, 0 f128/intrinsics/
VaList/alloca/asm sites, no zend_ce_closure importer-quirk
functions, no zend_safe_address.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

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

MODULES = {
    "ext_standard_http_fopen_wrapper": (
        "/home/hatch/workspace/php-c2rust/transpile/ext_standard_http_fopen_wrapper/src/http_fopen_wrapper.rs",
        ["_IO_wide_data", "_IO_codecvt", "_IO_marker",
         "_zend_unserialize_data", "_zend_serialize_data",
         "php_unserialize_data", "php_serialize_data"],
    ),
    "ext_standard_ftp_fopen_wrapper": (
        "/home/hatch/workspace/php-c2rust/transpile/ext_standard_ftp_fopen_wrapper/src/ftp_fopen_wrapper.rs",
        ["_IO_wide_data", "_IO_codecvt", "_IO_marker",
         "_zend_unserialize_data", "_zend_serialize_data"],
    ),
}

for module, (src_path, extern_types) in MODULES.items():
    with open(src_path) as f:
        text = f.read()

    text = drop_preamble(text)
    text = opaque_types(text, extern_types)

    assert "asm!" not in text and "c2rust_asm_casts" not in text
    assert "::f128::f128" not in text
    assert "core::intrinsics" not in text
    assert "zend_ce_closure" not in text
    assert "alloca" not in text
    assert "::core::ffi::VaListImpl" not in text
    print(f"{module}: no asm/f128/intrinsics/alloca/VaList/closure-quirk sites")

    old_derive = "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct _php_stream {"
    assert text.count(old_derive) == 1, f"{module}: _php_stream derive not found"
    text = text.replace(
        old_derive,
        "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_stream {",
        1,
    )
    new_text, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", text)
    assert n == 8, f"{module}: expected 8 bitfield attributes, removed {n}"
    text = new_text
    assert "BitfieldStruct" not in text and "#[bitfield" not in text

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
        "\n// Hand-written bitfield accessors (round 11): the c2rust-bitfields\n"
        "// derive was dropped (the crate is not a dependency). Bit layout\n"
        "// mirrors main/php_streams.h; the storage field holds the u16\n"
        "// little-endian.\n"
        "impl _php_stream {\n" + "".join(methods) + "}\n"
    )
    marker = "pub type php_stream_wrapper = _php_stream_wrapper;"
    assert text.count(marker) == 1, f"{module}: marker not found"
    text = text.replace(marker, impl_block + marker, 1)
    print(f"{module}: hand-wrote all 16 _php_stream bitfield accessors")

    save(module, text)
    print(f"{module}: saved src/{module}.rs")
