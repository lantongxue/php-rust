#!/usr/bin/env python3
"""Fix up c2rust output for ext/random/csprng.c (round 11, module 19).

Dependency of uniqid.c: `uniqid(..., more_entropy: true)` calls
`php_random_bytes_silent` (a static inline in
php_random_csprng.h), which calls `php_random_bytes` here.
csprng.c is 275 C lines: getrandom(2) syscall with a /dev/urandom
fallback, plus php_random_int and the shutdown hook.

1. Standard preamble drop.
2. Extern types -> opaque structs: _zend_serialize_data,
   _zend_unserialize_data. No bitfields, no alloca, no asm.
3. Notes: `syscall` stays an extern variadic decl (libc);
   `SYS_getrandom` came through as a const; the zend_atomic_*
   helpers translated (c2rust handled the __atomic builtins).
   `random_ce_Random_RandomException` is an extern static from
   the untranslated ext/random MINIT — gen-shim stubs it zeroed;
   it is only dereferenced on the failure+should_throw path of
   php_random_bytes (never taken by uniqid's silent call, and the
   userland random_bytes() builtin is not wired in the harness),
   so it is safe as a stub for now.
3. Atomic builtins: c2rust emitted `::core::intrinsics::atomic_*`
   calls, which do not exist on stable Rust. The two translated
   helpers are rewritten to the stable `AtomicI32::from_ptr`
   pattern used elsewhere in this crate, and the dropped
   `zend_atomic_int_exchange` is hand-written the same way.
"""
from fixup_common import drop_preamble, opaque_types, save
import os

ROOT = "/home/hatch/workspace/php-c2rust"

with open(os.path.join(ROOT, "transpile", "ext_random_csprng", "src", "csprng.rs")) as f:
    text = f.read()

text = drop_preamble(text)
text = opaque_types(text, ["_zend_serialize_data", "_zend_unserialize_data"])

# 3. c2rust translated the zend_atomic.h __atomic builtins to
# `::core::intrinsics::atomic_*`, which do not exist on stable Rust
# (the crate drops c2rust's `#![feature(...)]` preamble). Replace
# with the stable pattern already used elsewhere in this crate
# (zend.rs, zend_API.rs): `AtomicI32::from_ptr(...).load(...)` /
# `.compare_exchange(...)`. The header's helpers are
# __ATOMIC_SEQ_CST, so SeqCst/SeqCst matches exactly.
old_cxchg = """    let fresh0 = ::core::intrinsics::atomic_cxchg_seqcst_seqcst(
        &raw mut (*obj).value,
        *expected,
        desired,
    );
    *expected = fresh0.0;
    return fresh0.1;"""
assert text.count(old_cxchg) == 1, "atomic_cxchg body not found"
text = text.replace(
    old_cxchg,
    """    // Stable replacement for ::core::intrinsics::atomic_cxchg_seqcst_seqcst
    // (see fixup-ext_random_csprng.py).
    let result = ::core::sync::atomic::AtomicI32::from_ptr(
        &raw mut (*obj).value,
    )
    .compare_exchange(
        *expected,
        desired,
        ::core::sync::atomic::Ordering::SeqCst,
        ::core::sync::atomic::Ordering::SeqCst,
    );
    match result {
        Ok(v) => {
            *expected = v;
            return true;
        }
        Err(v) => {
            *expected = v;
            return false;
        }
    }""",
    1,
)
old_load = """    return ::core::intrinsics::atomic_load_seqcst(&raw const (*obj).value);"""
assert text.count(old_load) == 1, "atomic_load body not found"
text = text.replace(
    old_load,
    """    // Stable replacement for ::core::intrinsics::atomic_load_seqcst
    // (see fixup-ext_random_csprng.py).
    return ::core::sync::atomic::AtomicI32::from_ptr(
        &raw const (*obj).value as *mut ::core::ffi::c_int,
    )
    .load(::core::sync::atomic::Ordering::SeqCst);""",
    1,
)
print("ext_random_csprng: replaced atomic intrinsics with stable AtomicI32")

# 4. `zend_atomic_int_exchange` (zend_atomic.h static inline) was
# dropped entirely — only an extern decl survived. Remove the decl
# and define it next to the other two helpers; it is called only by
# php_random_csprng_shutdown (module shutdown, never in tests).
old_decl = """    fn zend_atomic_int_exchange(
        obj: *mut zend_atomic_int,
        desired: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
"""
assert text.count(old_decl) == 1, "atomic exchange decl not found"
text = text.replace(old_decl, "", 1)
anchor = "#[inline(always)]\nunsafe extern \"C\" fn zend_atomic_int_load_ex("
assert text.count(anchor) == 1, "load_ex anchor not found"
text = text.replace(
    anchor,
    """#[inline(always)]
unsafe extern "C" fn zend_atomic_int_exchange(
    mut obj: *mut zend_atomic_int,
    mut desired: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    // Hand-written (round 11): stable replacement for the dropped
    // __atomic_exchange_n(..., __ATOMIC_SEQ_CST).
    ::core::sync::atomic::AtomicI32::from_ptr(&raw mut (*obj).value)
        .swap(desired, ::core::sync::atomic::Ordering::SeqCst)
}
"""
    + anchor,
    1,
)
print("ext_random_csprng: added hand-written zend_atomic_int_exchange")

# 5. `__msan_unpoison` (csprng.c, `#if __has_feature(memory_sanitizer)`
# — true under the transpile's -fsanitize=memory flag) is a
# MemorySanitizer runtime annotation, semantically a no-op, and
# there is no MSan runtime in this build. Drop the call and its
# extern decl; the gen-shim stub for it aborted uniqid().
old_msan_decl = "    fn __msan_unpoison(a: *const ::core::ffi::c_void, size: size_t);\n"
assert text.count(old_msan_decl) == 1, "__msan_unpoison decl not found"
text = text.replace(old_msan_decl, "", 1)
old_msan_call = "                __msan_unpoison(bytes.offset(read_bytes as isize), n as size_t);\n"
assert text.count(old_msan_call) == 1, "__msan_unpoison call not found"
text = text.replace(old_msan_call, "", 1)
print("ext_random_csprng: dropped __msan_unpoison (MSan no-op)")

save("ext_random_csprng", text)
print("ext_random_csprng: saved src/ext_random_csprng.rs")
