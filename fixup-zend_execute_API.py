#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_execute_API.c (round 3, module 1).

1. Drop the `#![allow(...)]` / `#![feature(...)]` preamble (stable Rust).
2. Replace the 7 `pub type X;` extern-type decls with opaque `#[repr(C)]`
   structs (pointer-only uses).
3. `core::intrinsics::atomic_*` is nightly-only. Stable equivalents via
   `::core::sync::atomic::AtomicBool/AtomicU32::from_ptr` (stable since
   1.83), same pattern as fixup-zend_alloc.py (round 2):
   - zend_atomic_bool_exchange_ex: atomic_xchg_seqcst -> swap(SeqCst)
   - zend_atomic_bool_load_ex: atomic_load_seqcst -> load(SeqCst)
   - zend_atomic_bool_store_ex: atomic_store_seqcst -> store(SeqCst)
   - zend_atomic_load_acquire_32: atomic_load_acquire -> load(Acquire)
4. VaList: `core::ffi::VaListImpl` does not exist on stable Rust 1.99
   (verified: E0425), so `zend_throw_or_error` cannot forward its
   variadic arguments to `zend_vspprintf`. Rewritten to pass the raw
   format string as the message (same compromise class as round 2's
   zend_mm_delayed_error rewrite): the throw-vs-fatal control flow is
   preserved, but `%s` substitutions in the message are lost (the raw
   format string is reported instead). Callers are the zend_fetch_class*
   failure paths ("Class \"%s\" not found" etc.); there is no VM yet to
   observe the message, so this is acceptable for now. Revisit when the
   compiler/VM lands and a real throw can be caught.
5. Make the `executor_globals` / `compiler_globals` extern statics `pub`,
   so tests can read EG fields through this module's types (same as
   fixup-zend_operators.py, round 2).

NOT deleted here (handled at integration time in lib.rs / the shim):
- `zend_is_executing`, `zend_get_executed_filename_ex`,
  `zend_get_executed_lineno` are now real definitions here; the shim's
  copies must be deleted when this module is wired in.
- `zend_error_noreturn`, `zend_throw_error`, `zend_vspprintf`,
  `zend_interrupt_function`, `zend_on_timeout` are extern decls here
  and are defined by Zend/zend.c (round 3, module 3) — the shim stubs
  cover them until then.
- `zend_execute`, `zend_fiber_init/shutdown`, `zend_lazy_objects_*`,
  `zend_weakrefs_*`, `zend_close_rsrc_list`, `zend_stream_shutdown`,
  `zend_observer_fcall_*`, `zend_ast_evaluate_ex`, `zend_get_constant_ex`
  and the zend_API.c / zend_execute.c / zend_compile.c family are extern
  decls here and are NOT translated yet — the shim gains abort-stubs for
  them (see the shim's round-3 section), deleted as those TUs land.
"""
SRC = "/home/hatch/workspace/php-c2rust/transpile/zend_execute_API/src/zend_execute_API.rs"
DST = "/home/hatch/workspace/php-c2rust/src/zend_execute_API.rs"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_ini_parser_param",
    "_zend_fiber_stack",
]

with open(SRC) as f:
    text = f.read()

# 1. Drop the preamble attributes.
lines = text.split("\n")
kept = []
i = 0
skipped = 0
while i < len(lines):
    line = lines[i]
    if line.startswith("#!["):
        skipped += 1
        while not lines[i].rstrip().endswith(")]"):
            i += 1
        i += 1
        continue
    kept.append(line)
    i += 1
text = "\n".join(kept)
print(f"dropped preamble attributes: {skipped}")
assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "f128" not in text

# 2. Extern types -> opaque structs.
opaque = []
for name in EXTERN_TYPES:
    decl = f"    pub type {name};\n"
    assert decl in text, f"extern type decl not found: {name}"
    text = text.replace(decl, "", 1)
    opaque.append(
        f"// Opaque forward declaration (c2rust emitted this as an extern type,\n"
        f"// which is unstable on stable Rust; an empty repr(C) struct is equivalent\n"
        f"// for the pointer-only uses in this translation).\n"
        f"#[repr(C)]\npub struct {name} {{\n    _private: [u8; 0],\n}}\n"
    )
marker = 'extern "C" {'
idx = text.index(marker)
text = text[:idx] + "\n".join(opaque) + "\n" + text[idx:]
print(f"replaced {len(EXTERN_TYPES)} extern types with opaque structs")

# 3. core::intrinsics atomics -> stable std atomics.
atomics = [
    (
        "    return ::core::intrinsics::atomic_xchg_seqcst(&raw mut (*obj).value, desired);",
        "    // Stable equivalent of core::intrinsics::atomic_xchg_seqcst\n"
        "    // (nightly-only); AtomicBool::from_ptr is stable since 1.83.\n"
        "    return ::core::sync::atomic::AtomicBool::from_ptr(&raw mut (*obj).value)\n"
        "        .swap(desired, ::core::sync::atomic::Ordering::SeqCst);",
    ),
    (
        "    return ::core::intrinsics::atomic_load_seqcst(&raw const (*obj).value);",
        "    // Stable equivalent of core::intrinsics::atomic_load_seqcst\n"
        "    // (nightly-only); AtomicBool::from_ptr is stable since 1.83.\n"
        "    return ::core::sync::atomic::AtomicBool::from_ptr(\n"
        "        &raw mut (*(obj as *mut zend_atomic_bool)).value as *mut bool,\n"
        "    )\n"
        "    .load(::core::sync::atomic::Ordering::SeqCst);",
    ),
    (
        "    ::core::intrinsics::atomic_store_seqcst(&raw mut (*obj).value, desired);",
        "    // Stable equivalent of core::intrinsics::atomic_store_seqcst\n"
        "    // (nightly-only); AtomicBool::from_ptr is stable since 1.83.\n"
        "    ::core::sync::atomic::AtomicBool::from_ptr(&raw mut (*obj).value)\n"
        "        .store(desired, ::core::sync::atomic::Ordering::SeqCst);",
    ),
    (
        "    return ::core::intrinsics::atomic_load_acquire(ptr);",
        "    // Stable equivalent of core::intrinsics::atomic_load_acquire\n"
        "    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.\n"
        "    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)\n"
        "        .load(::core::sync::atomic::Ordering::Acquire);",
    ),
]
for old, new in atomics:
    assert text.count(old) == 1, f"atomic pattern not found exactly once: {old[:60]}"
    text = text.replace(old, new)
print("replaced 4 core::intrinsics atomic calls with stable equivalents")

# 4. zend_throw_or_error: cannot forward variadic args on stable Rust
# (VaListImpl does not exist; verified E0425 on rustc 1.99). Rewrite to
# pass the raw format string as the message, preserving throw-vs-fatal.
old_throw_or_error = '''unsafe extern "C" fn zend_throw_or_error(
    mut fetch_type: ::core::ffi::c_int,
    mut exception_ce: *mut zend_class_entry,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut va: ::core::ffi::VaListImpl;
    let mut message: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    va = args.clone();
    zend_vspprintf(&raw mut message, 0 as size_t, format, va.as_va_list());
    if fetch_type & ZEND_FETCH_CLASS_EXCEPTION != 0 {
        zend_throw_error(
            exception_ce as *mut zend_class_entry,
            b"%s\\0" as *const u8 as *const ::core::ffi::c_char,
            message,
        );
    } else {
        zend_error_noreturn(
            E_ERROR,
            b"%s\\0" as *const u8 as *const ::core::ffi::c_char,
            message,
        );
    }
    _efree(message as *mut ::core::ffi::c_void);
}'''
new_throw_or_error = '''// NOTE (round 3): the C version formats `format` with the variadic
// arguments via zend_vspprintf. Stable Rust cannot forward a variadic
// argument list (the forwarding type does not exist on stable), so this
// passes the raw format string as the message instead. The throw-vs-fatal
// control flow is preserved; only the %s substitutions are lost. Revisit
// when the VM lands and throw paths become observable.
unsafe extern "C" fn zend_throw_or_error(
    mut fetch_type: ::core::ffi::c_int,
    mut exception_ce: *mut zend_class_entry,
    mut format: *const ::core::ffi::c_char,
    mut _args: ...
) {
    if fetch_type & ZEND_FETCH_CLASS_EXCEPTION != 0 {
        zend_throw_error(exception_ce as *mut zend_class_entry, format);
    } else {
        zend_error_noreturn(E_ERROR, format);
    }
}'''
assert text.count(old_throw_or_error) == 1, "zend_throw_or_error body not found"
text = text.replace(old_throw_or_error, new_throw_or_error)
assert "VaListImpl" not in text and "as_va_list" not in text
print("rewrote zend_throw_or_error (no VaList forwarding on stable Rust)")

# 5. Make executor_globals / compiler_globals extern statics pub.
for g in ("executor_globals", "compiler_globals"):
    old = f"    static mut {g}:"
    assert text.count(old) == 1, f"extern static not found: {g}"
    text = text.replace(old, f"    pub static mut {g}:", 1)
print("made executor_globals / compiler_globals extern statics pub")

with open(DST, "w") as f:
    f.write(text)
print(f"rewrote {DST} ({len(text.splitlines())} lines)")
