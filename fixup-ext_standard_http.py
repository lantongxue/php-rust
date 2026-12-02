#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/http.c (round 17 — http_build_query
and request_parse_body: zif_http_build_query and zif_request_parse_body were
gen-shim abort stubs).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_http/src/http.rs; this fixup loads
that path and writes src/ext_standard_http.rs.

1. Standard preamble drop.
2. 10 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (libc FILE internals),
   _zend_fiber, _zend_fiber_context, _zend_strtod_bigint,
   _zend_unserialize_data, _zend_serialize_data (Zend ones),
   php_serialize_data, php_unserialize_data.
3. `c2rust-bitfields` fix (same as main_streams, filter.c, cast.c):
   `_php_stream` uses `#[derive(BitfieldStruct)]` + 8 `#[bitfield]`
   attributes but the crate is not a dependency. This TU calls no
   `_php_stream` bitfield accessors, so the derive + attributes are
   dropped and no impl block is needed.
4. Hand-write `zend_call_stack_position` (the `static
   zend_always_inline` in Zend/zend_call_stack.h): c2rust fails it
   with "Unimplemented builtin __builtin_frame_address" and drops
   it entirely, so the call in `zend_call_stack_overflowed` (used by
   `php_url_check_stack_limit`) would not resolve. Same fix as
   fixup-ext_standard_array.py (round 6): the header's own fallback
   branch (used when PHP_HAVE_BUILTIN_FRAME_ADDRESS is undefined),
   the address of a stack local. Private `#[inline(always)]`, not
   `#[no_mangle]` — zend_hash.rs already defines the exported one.

Clean transpile otherwise: 0 asm/f128/intrinsics/alloca/VaList
sites, no `zend_ce_closure` importer-quirk functions.

396-line TU; defines `php_url_encode_hash_ex`, `zif_http_build_query`,
`zif_request_parse_body`, `zif_http_get_last_response_headers`,
`zif_http_clear_last_response_headers`.
"""
import sys
import os
import re

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_http"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_http/src/http.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_fiber",
    "_zend_fiber_context",
    "_zend_strtod_bigint",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "php_serialize_data",
    "php_unserialize_data",
]

CALL_STACK_POSITION = """#[inline(always)]
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    // Hand-written (round 17): c2rust cannot translate
    // `__builtin_frame_address(0)` in Zend/zend_call_stack.h. This is
    // the header's own fallback branch (used when
    // PHP_HAVE_BUILTIN_FRAME_ADDRESS is undefined): the address of a
    // stack local. The only caller, `zend_call_stack_overflowed`,
    // compares it against the stack limit, so any address inside the
    // current frame is a faithful stack-position approximation.
    // Same fix as fixup-ext_standard_array.py (round 6).
    let a: u8 = 0;
    &a as *const u8 as *mut ::core::ffi::c_void
}
"""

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

# 3. _php_stream bitfields: drop the derive + 8 attributes. No accessor
#    is called in this TU (verified: no `.is_persistent(` etc.), so no
#    hand-written impl block is needed. One attribute spans multiple
#    lines, so the regex must match across newlines ([^\]] does).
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
print("dropped _php_stream BitfieldStruct derive + 8 attributes (no accessors called)")

# 4. Hand-write zend_call_stack_position before zend_call_stack_overflowed.
marker = "#[inline(always)]\nunsafe extern \"C\" fn zend_call_stack_overflowed("
assert text.count(marker) == 1
assert "zend_call_stack_position" in text  # the caller references it
text = text.replace(marker, CALL_STACK_POSITION + marker, 1)
print("hand-wrote zend_call_stack_position (C fallback branch)")

# Sanity: the functions the round needs are really defined here.
assert 'pub unsafe extern "C" fn php_url_encode_hash_ex(' in text
assert 'pub unsafe extern "C" fn zif_http_build_query(' in text
assert 'pub unsafe extern "C" fn zif_request_parse_body(' in text
assert 'pub unsafe extern "C" fn zif_http_get_last_response_headers(' in text
assert 'pub unsafe extern "C" fn zif_http_clear_last_response_headers(' in text
print("php_url_encode_hash_ex + 4 zif_ functions defined")

save(MODULE, text)
