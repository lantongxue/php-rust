#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_execute.c (round 4, module 3 —
the executor, CALL-kind VM).

Transpile notes (see NOTES.md for the full story): the TU only parses
under clang with `-U__GNUC__` as an extra clang arg. Without it, clang
pretends to be GCC 4.2, so `ZEND_GCC_VERSION` is 4002 < 4008 and the
global-register VM path is disabled — but `ZEND_VM_KIND` still selects
HYBRID (via `HAVE_GCC_GLOBAL_REGS` from php_config.h), an inconsistent
configuration that clang rejects (`void (*)(void)` handler called with
2 args, `return <value>` in a void function). With `-U__GNUC__`,
`ZEND_GCC_VERSION` is 0 and the kind falls through to CALL — the only
VM kind c2rust can translate anyway (HYBRID needs computed goto, which
Rust has no equivalent for; the CALL dispatch is semantically identical
and is what the Rust executor runs). Run the transpile as:
    EXTRA_CLANG_ARGS='-U__GNUC__' ./transpile-one.sh zend_execute Zend/zend_execute.c
The transpile itself was clean apart from this: 198,545 lines, 88 pub
fns, 0 failed functions except `zend_call_stack_position`.

Fixups:
1. Standard preamble drop + extern-type replacement (8 types).
2. `core::intrinsics::atomic_*` (unstable on stable Rust) → stable
   `AtomicBool` / `AtomicU32` loads/stores (same as rounds 2–4).
3. `zend_call_stack_position` failed to translate (Unimplemented
   builtin `__builtin_frame_address`). Private stub, same as rounds
   3–4: the address of a stack slot is a faithful stand-in (round 1
   already defines the `#[no_mangle] pub` version in zend_hash.rs).
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_execute"
EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_fiber_stack",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "VaListImpl" not in text
assert "as_va_list" not in text
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
print("no VaList/asm/f128 sites (as expected)")

# 2. Atomic intrinsics → stable atomics.
old = "    return ::core::intrinsics::atomic_load_seqcst(&raw const (*obj).value);"
assert text.count(old) == 1
text = text.replace(
    old,
    "    // obj is *const, so cast to *mut first: `&raw mut` through a\n"
    "    // *const deref is rejected (E0596). `value` is the struct's\n"
    "    // only field, so the cast is layout-safe.\n"
    "    let obj_mut = obj as *mut zend_atomic_bool;\n"
    "    return ::core::sync::atomic::AtomicBool::from_ptr(&raw mut (*obj_mut).value)\n"
    "        .load(::core::sync::atomic::Ordering::SeqCst);",
)
old = "    ::core::intrinsics::atomic_store_seqcst(&raw mut (*obj).value, desired);"
assert text.count(old) == 1
text = text.replace(
    old,
    "    ::core::sync::atomic::AtomicBool::from_ptr(&raw mut (*obj).value as *mut bool)\n        .store(desired, ::core::sync::atomic::Ordering::SeqCst);",
)
old = "    return ::core::intrinsics::atomic_load_acquire(ptr);"
assert text.count(old) == 1
text = text.replace(
    old,
    "    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)\n        .load(::core::sync::atomic::Ordering::Acquire);",
)
assert "core::intrinsics" not in text
print("replaced 3 atomic intrinsics with stable atomics")

# 3. Private zend_call_stack_position stub.
helpers = """
// ---------------------------------------------------------------------------
// Fixups (hand-written, round 4).
// ---------------------------------------------------------------------------

// `zend_call_stack_position` failed to translate (Unimplemented builtin
// `__builtin_frame_address`). Private stub, same as rounds 3–4: the
// address of a stack slot is a faithful stand-in (round 1 already
// defines the `#[no_mangle] pub` version in zend_hash.rs; a second
// exported one would be a duplicate symbol).
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}
"""
assert "fn zend_call_stack_position(" not in text
text = text.rstrip("\n") + "\n" + helpers
print("appended zend_call_stack_position stub")

save(MODULE, text)
