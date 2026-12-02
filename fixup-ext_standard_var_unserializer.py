#!/usr/bin/env python3
"""Fix up c2rust output for ext/standard/var_unserializer.c (round 8, module 12).

NOTE: c2rust names its output after the C file, so the transpile
lives at transpile/ext_standard_var_unserializer/src/var_unserializer.rs;
this fixup loads that path and writes src/ext_standard_var_unserializer.rs.

1. Standard preamble drop + extern-type replacement (7 types).
2. `core::intrinsics::atomic_load_acquire` -> stable
   `AtomicU32::from_ptr(...).load(Acquire)` (same as rounds 2/4).
   The C function is `zend_atomic_load_acquire_32` (from
   Zend/zend_atomic.h), used by the unserializer's interned-string
   fast path.

Note on linking: this TU calls `strcasecmp` (libc IFUNC,
@@GLIBC_2.2.5 — in gen-shim.py's LIBC set) and the translated
`zend_error`, `_emalloc` family, `object_init_ex`,
`_call_user_function_impl`, `zend_lazy_object_get_property_info_for_slot`.

1978-line TU; defines the `unserialize()` engine
(`php_var_unserialize_init` / `php_var_unserialize` /
`php_var_unserialize_destroy`, plus the allowed-classes / max-depth
accessors). This is what makes `unserialize(serialize($x))` round-trip
end-to-end.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, save

MODULE = "ext_standard_var_unserializer"
SRC_PATH = "/home/hatch/workspace/php-c2rust/transpile/ext_standard_var_unserializer/src/var_unserializer.rs"

with open(SRC_PATH) as f:
    text = f.read()

text = drop_preamble(text)

# 1. Opaque extern types.
text = opaque_types(text, [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_fiber",
    "_zend_fiber_context",
    "php_serialize_data",
])

# 2. atomic_load_acquire -> stable AtomicU32 (same as rounds 2/4).
old = "    return ::core::intrinsics::atomic_load_acquire(ptr);"
assert text.count(old) == 1
text = text.replace(
    old,
    "    // Stable equivalent of the atomic_load_acquire intrinsic\n"
    "    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.\n"
    "    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)\n"
    "        .load(::core::sync::atomic::Ordering::Acquire);",
)
print("replaced core::intrinsics::atomic_load_acquire")

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "VaList" not in text
assert "zend_ce_closure" not in text
assert "alloca" not in text
assert "BitfieldStruct" not in text and "#[bitfield" not in text
print("clean transpile: preamble + opaque types + atomics (as expected)")

save(MODULE, text)
