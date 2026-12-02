#!/usr/bin/env python3
"""Fix up c2rust output for main/output.c (round 9, follow-up 2).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/main_output/src/output.rs; this fixup
loads that path and writes src/main_output.rs.

1. Standard preamble drop + extern-type replacement (8 types, same
   set as fixup-main_streams.py).
2. `c2rust-bitfields` fix, two structs:
   - `_php_output_buffer` (main/php_output.h): 1-bit `free` flag in
     a u32. 7 getter + 8 setter call sites, so drop the derive +
     the attributes, keep the `[u8; 4]` storage field as-is
     (identical layout), and hand-write `free()` / `set_free()`.
   - `_php_stream` (main/php_streams.h): the same 8-field bitfield
     struct as in fixup-main_streams.py, but this TU calls NONE of
     its accessors, so just drop the derive + the 8 attributes and
     write no accessors.
3. Make the `php_output_direct` static pub: the harness points it
   at its capture function (the C default, `php_output_stdout`,
   writes to the real process stdout, which the harness cannot
   capture). The PHPAPI functions (`php_output_startup`,
   `php_output_activate`, `php_output_write`, `php_output_write_unbuffered`,
   `php_output_discard_all`, `php_output_get_level`, ...) are
   already pub in the c2rust output.

Clean transpile otherwise: 0 failed functions, 0 asm/f128/
intrinsics/alloca sites, no `zend_ce_closure` importer-quirk
functions, no VaList sites.

1,629-line TU; defines the output buffering layer: `php_output_startup`
/ `php_output_activate` / `php_output_write` (the `zend_write` the
harness routes echo through), the handler stack, and the ob_*
functions' engine (`php_output_start_user`, `php_output_get_contents`,
`php_output_discard_all`). The ob_* PHP_FUNCTIONs themselves are
already registered via the basic_functions table (round 7) — they
call into here, so translating this TU is what makes ob_start() /
ob_get_contents() / ob_end_clean() actually work instead of
aborting on a gen-shim stub.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "main_output"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/main_output/src/output.rs"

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
assert "zend_ce_closure" not in text
assert "alloca" not in text
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca/closure-quirk/VaList sites (as expected)")

def strip_bitfield_attrs(text, struct_name, expected):
    """Remove the #[bitfield(...)] attribute lines inside one struct's
    definition only (from its `pub struct <name> {` line to the
    closing `}`), and return the new text."""
    start = text.index(f"pub struct {struct_name} {{")
    end = text.index("\n}\n", start) + 3
    span = text[start:end]
    new_span, n = re.subn(r"    #\[bitfield\([^\]]*?\)\]\n", "", span)
    assert n == expected, f"{struct_name}: expected {expected} bitfield attributes, removed {n}"
    return text[:start] + new_span + text[end:]

# 2a. _php_output_buffer bitfield: drop the derive + the 3
# attributes, hand-write free()/set_free(). Storage field
# `free__reserved: [u8; 4]` holds the u32 little-endian; `free`
# is bit 0 (php_output.h).
old_derive = "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct _php_output_buffer {"
assert text.count(old_derive) == 1
text = text.replace(
    old_derive,
    "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_output_buffer {",
    1,
)
text = strip_bitfield_attrs(text, "_php_output_buffer", 3)
assert text.count(".free()") == 7, f"free() getters: {text.count('.free()')}"
assert text.count(".set_free(") == 8, f"set_free() setters: {text.count('.set_free(')}"
print("verified 15 _php_output_buffer bitfield accessor call sites (7 getters + 8 setters)")
impl_block = """
// Hand-written bitfield accessors (round 9): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors main/php_output.h; the storage field holds the u32
// little-endian, `free` is bit 0.
impl _php_output_buffer {
    pub fn free(&self) -> u32 {
        u32::from_le_bytes(self.free__reserved) & 1
    }
    pub fn set_free(&mut self, value: u32) {
        let mut bits = u32::from_le_bytes(self.free__reserved);
        bits = (bits & !1) | (value & 1);
        self.free__reserved = bits.to_le_bytes();
    }
}
"""
marker = "pub type php_output_buffer = _php_output_buffer;"
assert text.count(marker) == 1
text = text.replace(marker, impl_block + marker, 1)
print("hand-wrote _php_output_buffer free()/set_free()")

# 2b. _php_stream bitfields: drop the derive + the 8 attributes.
# This TU calls none of the accessors, so no impl block is needed.
old_derive = "#[derive(Copy, Clone, BitfieldStruct)]\n#[repr(C)]\npub struct _php_stream {"
assert text.count(old_derive) == 1
text = text.replace(
    old_derive,
    "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_stream {",
    1,
)
text = strip_bitfield_attrs(text, "_php_stream", 8)
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("dropped _php_stream bitfield derive + attributes (0 accessor call sites)")

# 3. Make php_output_direct pub so the harness can point it at its
# capture function (see module docstring).
old = "static mut php_output_direct: Option<"
assert text.count(old) == 1
text = text.replace(old, "pub " + old, 1)
print("made php_output_direct pub")

save(MODULE, text)
