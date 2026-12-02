#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_alloc.c (round 2, module 1).

Mirrors the round-1 fixups (see src/zend_string.rs header):
1. Drop the `#![allow(...)]` / `#![feature(...)]` preamble and the asm
   imports (the crate root already allows the lints; stable Rust has no
   `extern_types` / nightly `asm` feature gates).
2. Replace the 9 `pub type X;` extern-type decls with opaque `#[repr(C)]`
   structs (pointer-only uses).
3. Replace `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry
   chain from Zend/zend_multiply.h) with checked arithmetic, which is
   exactly the same overflow semantics: res = nmemb*size+offset, overflow
   iff the product or the sum wraps.
"""
import re
import sys

SRC = "/home/hatch/workspace/php-c2rust/transpile/zend_alloc/src/zend_alloc.rs"
DST = "/home/hatch/workspace/php-c2rust/src/zend_alloc.rs"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
]

SAFE_ADDRESS_REPLACEMENT = """#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Faithful replacement for the x86-64 inline-asm version in
    // Zend/zend_multiply.h: res = nmemb * size + offset, with overflow
    // detected by the mul/adc carry chain. Checked arithmetic gives
    // exactly the same result (overflow iff the product or the sum wraps).
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0
        }
    }
}
"""

with open(SRC) as f:
    text = f.read()

# 1. Drop #![...] preamble lines and the asm imports.
lines = text.split("\n")
kept = []
i = 0
skipped_attrs = 0
while i < len(lines):
    line = lines[i]
    if line.startswith("#!["):
        # Skip the whole attribute; it may span lines (the #![allow(...)]
        # block) or close on the same line (the #![feature(...)] line).
        skipped_attrs += 1
        while not lines[i].rstrip().endswith(")]"):
            i += 1
        i += 1
        continue
    if line.startswith("use ::c2rust_asm_casts::AsmCastTrait;"):
        i += 1
        continue
    if line.startswith("use ::core::arch::asm;"):
        i += 1
        continue
    kept.append(line)
    i += 1
text = "\n".join(kept)
print(f"dropped preamble attributes: {skipped_attrs}, asm imports removed")

# 2. Replace extern types with opaque structs.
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
# Insert the opaque structs right before the `extern "C" {` block.
marker = 'extern "C" {'
idx = text.index(marker)
text = text[:idx] + "\n".join(opaque) + "\n" + text[idx:]
print(f"replaced {len(EXTERN_TYPES)} extern types with opaque structs")

# 3. Replace zend_safe_address wholesale.
start_marker = "#[inline(always)]\nunsafe extern \"C\" fn zend_safe_address("
end_marker = "#[inline(always)]\nunsafe extern \"C\" fn zend_ulong_ntz"
start = text.index(start_marker)
end = text.index(end_marker)
assert "asm!" in text[start:end], "expected asm blocks in zend_safe_address"
assert "c2rust_asm_casts" not in text[:start] + text[end:], "asm casts remain elsewhere"
text = text[:start] + SAFE_ADDRESS_REPLACEMENT + text[end:]
print("replaced zend_safe_address (3 asm blocks) with checked arithmetic")

with open(DST, "w") as f:
    f.write(text)
print(f"wrote {DST} ({len(text.splitlines())} lines)")

# --- additional stable-Rust fixes (applied to src/zend_alloc.rs) ---
with open(DST) as f:
    text = f.read()

# 4. max_align_t: ::f128::f128 does not exist on stable Rust (the f128 crate
#    is not a dependency). u128 has the same size (16) and alignment (16) as
#    __float128 on x86-64, so the layout of max_align_t is unchanged.
assert text.count("::f128::f128") == 1
text = text.replace(
    "pub __clang_max_align_nonce2: ::f128::f128,",
    "pub __clang_max_align_nonce2: u128, // was ::f128::f128 (no f128 crate)",
)

# 5. core::intrinsics::atomic_store_seqcst is nightly-only. Stable
#    equivalent: AtomicBool::from_ptr (stable since 1.83).
old_atomic = "    ::core::intrinsics::atomic_store_seqcst(&raw mut (*obj).value, desired);"
assert text.count(old_atomic) == 1
text = text.replace(
    old_atomic,
    "    // Stable equivalent of core::intrinsics::atomic_store_seqcst\n"
    "    // (nightly-only); AtomicBool::from_ptr is stable since 1.83.\n"
    "    ::core::sync::atomic::AtomicBool::from_ptr(&raw mut (*obj).value)\n"
    "        .store(desired, ::core::sync::atomic::Ordering::SeqCst);",
)

# 6. VaList handling: VaListImpl / VaList::clone() / VaList::as_va_list()
#    need nightly `c_variadic`. zend_mm_delayed_verror() already receives a
#    VaList, so pass it straight to vsnprintf. The two variadic wrappers
#    cannot forward their arguments on stable Rust, so they record/panic
#    with the raw format string instead of the formatted text (OOM path
#    only; see zend_mm_record_delayed_oom).
assert text.count("args.as_va_list()") == 1, "expected one args.as_va_list() (in verror)"
assert text.count("args_0.as_va_list()") == 3, "expected three args_0.as_va_list() (in the wrappers)"
text = text.replace("args.as_va_list()", "args", 1)  # inside verror only
assert "args.as_va_list()" not in text.split(
    "unsafe extern \"C\" fn zend_mm_delayed_error(")[0]

delayed_error_new = """unsafe extern "C" fn zend_mm_delayed_error(
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    // Stable-Rust limitation: a C-variadic function's arguments cannot be
    // forwarded without the nightly `c_variadic` feature, so the delayed
    // OOM message is the raw format string rather than the formatted text.
    // This path only runs when the memory limit is hit.
    zend_mm_record_delayed_oom(format);
}

unsafe extern "C" fn zend_mm_record_delayed_oom(mut format: *const ::core::ffi::c_char) {
    // Same state bookkeeping as zend_mm_delayed_verror(), but with the raw
    // format string as the message (see zend_mm_delayed_error). The script
    // filename is left null: resolving it needs zend_is_executing() from
    // Zend/zend_execute_API.c, which is not translated yet.
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return;
    }
    executor_globals.delayed_oom.message = zend_string_init(
        format,
        strlen(format),
        true_0 != 0,
    );
    executor_globals.delayed_oom.filename = ::core::ptr::null_mut::<zend_string>();
    executor_globals.delayed_oom.lineno = 0 as uint32_t;
    executor_globals.delayed_oom.state = ZEND_OOM_STATE_PENDING;
    zend_atomic_bool_store_ex(&raw mut executor_globals.vm_interrupt, true_0 != 0);
}

"""
start = text.index("unsafe extern \"C\" fn zend_mm_delayed_error(")
end = text.index(
    "#[no_mangle]\npub unsafe extern \"C\" fn zend_mm_delayed_error_or_panic("
)
text = text[:start] + delayed_error_new + text[end:]

or_panic_new = """#[no_mangle]
pub unsafe extern "C" fn zend_mm_delayed_error_or_panic(
    mut delay: bool,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    // Stable-Rust limitation: see zend_mm_delayed_error — the message is
    // the raw format string, not the formatted text.
    if delay {
        zend_mm_record_delayed_oom(format);
    } else {
        zend_mm_panic(format);
    }
}
"""
start = text.index(
    "#[no_mangle]\npub unsafe extern \"C\" fn zend_mm_delayed_error_or_panic("
)
end = text.index(
    "#[no_mangle]\npub unsafe extern \"C\" fn zend_mm_oom_info_dtor("
)
text = text[:start] + or_panic_new + text[end:]
assert "VaListImpl" not in text and "as_va_list" not in text
print("applied stable-Rust fixes: f128, atomic_store_seqcst, VaList")

with open(DST, "w") as f:
    f.write(text)
print(f"rewrote {DST} ({len(text.splitlines())} lines)")
