#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/array.c (round 6, module 9 —
the first ext/ module).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_array/src/array.rs (not
ext_standard_array.rs); this fixup loads that path and writes
src/ext_standard_array.rs.

1. Standard preamble drop.
2. 7 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_unserialize_data, _zend_serialize_data, _zend_strtod_bigint,
   _zend_fiber, _zend_fiber_context (familiar Zend ones),
   php_unserialize_data, php_serialize_data (main/php_var.h —
   pointer-only uses in this TU).
3. Hand-write `zend_call_stack_position` (the `static
   zend_always_inline` in Zend/zend_call_stack.h): c2rust fails it
   with "Unimplemented builtin __builtin_frame_address". The
   function is only used by `zend_call_stack_overflowed` (also in
   the header, translated fine) to approximate the current stack
   position for the overflow check. The hand-written version is the
   C fallback branch of the same header (used when
   PHP_HAVE_BUILTIN_FRAME_ADDRESS is undefined): the address of a
   stack local. That is a valid stack position for the `<=
   stack_limit` comparison, exactly as C does without the builtin.
5. `ZEND_BITSET_ELM_SIZE` is declared `c_ulong` but c2rust
   emitted `size_of::<zend_ulong>()` (usize) without a cast —
   E0308. Add the `as c_ulong` cast (the value is 8 either way).

Clean transpile otherwise: 0 asm/f128/intrinsics/VaList/Bitfield
sites, no E0054 bool casts.

7,261-line TU; defines `zif_count`, `zif_array_map`,
`zif_array_filter`, `zif_sort`/`rsort`/`asort`/`ksort` and friends,
`php_array_merge`/`php_array_merge_recursive`, plus
`PHP_MINIT_FUNCTION(array)` (globals init only). Registration of
these functions in the global function table is NOT done here:
ext/standard's module entry (`basic_functions_module`,
ext/standard/basic_functions.c) carries the generated
`ext_functions[]` table — landing basic_functions.c and calling
its MINIT is the round-7 step that makes `count()` callable from
PHP. Until then this module is unit-tested by calling `zif_count`
directly (see tests/test_zend_round6.rs).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_array"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_array/src/array.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
    "php_unserialize_data",
    "php_serialize_data",
]

CALL_STACK_POSITION = """#[inline(always)]
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    // Hand-written (round 6): c2rust cannot translate
    // `__builtin_frame_address(0)` in Zend/zend_call_stack.h. This is
    // the header's own fallback branch (used when
    // PHP_HAVE_BUILTIN_FRAME_ADDRESS is undefined): the address of a
    // stack local. The only caller, `zend_call_stack_overflowed`,
    // compares it against the stack limit, so any address inside the
    // current frame is a faithful stack-position approximation.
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
assert "VaList" not in text
assert "BitfieldStruct" not in text
print("no asm/f128/intrinsics/VaList/Bitfield sites (as expected)")

# 3. Hand-write zend_call_stack_position before zend_call_stack_overflowed.
marker = "#[inline(always)]\nunsafe extern \"C\" fn zend_call_stack_overflowed("
assert text.count(marker) == 1
assert "zend_call_stack_position" in text  # the caller references it
text = text.replace(marker, CALL_STACK_POSITION + marker, 1)
print("hand-wrote zend_call_stack_position (C fallback branch)")

# 4. Alloca emulation: 1 site misses the `as *mut c_void` cast.
old_ptr = "alloca_allocations.last_mut().unwrap().as_mut_ptr()\n"
assert text.count(old_ptr) == 1
text = text.replace(
    old_ptr,
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void\n",
)
print("added missing *mut c_void cast to 1 alloca branch")

# 5. ZEND_BITSET_ELM_SIZE: c_ulong const, usize value — add the cast.
old_const = "pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>();"
assert text.count(old_const) == 1
text = text.replace(
    old_const,
    "pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;",
)
print("added c_ulong cast to ZEND_BITSET_ELM_SIZE")

save(MODULE, text)
