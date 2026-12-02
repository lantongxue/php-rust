#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_constants.c (round 5, module 12).

1. Standard preamble drop.
2. 8 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_ini_entry, _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_encoding, _zend_ini_parser_param,
   _zend_fiber, _zend_fiber_context. Pointer-only uses; real
   definitions live in untranslated TUs (zend_ini.c, zend_var.c,
   zend_multibyte.c) or in zend_fibers.rs (_zend_fiber /
   _zend_fiber_context, real there). Identical opaque placeholders
   already exist in earlier modules.
3. Atomic intrinsic: `zend_atomic_load_acquire_32` uses
   `::core::intrinsics::atomic_load_acquire` (nightly-only). Replaced
   with the stable `AtomicU32::from_ptr(...).load(Ordering::Acquire)`
   form, exactly as rounds 3/4 did in zend.rs / zend_API.rs
   (AtomicU32::from_ptr is stable since 1.83).
4. alloca: 1 site — the stack branch's `as_mut_ptr()` is `*mut u8`
   while the heap branch returns `_emalloc(...)` (`*mut c_void`) —
   E0308. Cast the stack branch to `*mut c_void`, exactly as rounds
   1/3/4/5 did (zend_hash, zend_object_handlers, zend_API, zend_ast).

580-line TU; it unblocks `init_executor()` — the harness calls its
own `zend_startup_constants()` (mallocs + inits EG(zend_constants))
followed by `zend_register_standard_constants()` (TRUE/FALSE/NULL,
PHP_VERSION, ...), mirroring zend_startup (Zend/zend.c:1017-1065).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_constants"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_ini_parser_param",
    "_zend_fiber",
    "_zend_fiber_context",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
print("no asm/f128 sites (as expected)")

n = text.count("return ::core::intrinsics::atomic_load_acquire(ptr);")
assert n == 1, f"expected 1 atomic_load_acquire site, found {n}"
text = text.replace(
    "return ::core::intrinsics::atomic_load_acquire(ptr);",
    "    // Stable equivalent of the atomic_load_acquire intrinsic\n"
    "    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.\n"
    "    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)\n"
    "        .load(::core::sync::atomic::Ordering::Acquire);",
)
print("replaced atomic_load_acquire intrinsic with stable AtomicU32 load")

n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 1, f"expected 1 alloca site, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
)
print("cast 1 alloca branch to *mut c_void")

assert "core::intrinsics" not in text
assert "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut" in text
print("no remaining intrinsics / uncast alloca sites")

save(MODULE, text)
