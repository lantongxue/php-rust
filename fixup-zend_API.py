#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_API.c (round 4, module 1).

1. Standard preamble drop + extern-type replacement (5 types).
2. `zend_safe_address` (3 inline-asm blocks, x86-64 mul/adc carry chain
   from Zend/zend_multiply.h) -> checked arithmetic, exactly the same
   overflow semantics (same replacement as round 2's fixup-zend_alloc.py).
   Also drops the `use ::c2rust_asm_casts::AsmCastTrait;` import.
3. `::core::intrinsics::atomic_load_acquire` -> stable
   `AtomicU32::from_ptr(...).load(Acquire)` (same as round 2).
4. VaList: stable Rust 1.99 has no `VaListImpl` (E0425) and no
   `VaList::arg` (E0599) — verified empirically in /tmp/vatest. This TU
   is the first one whose core function (`zend_parse_parameters`) READS
   variadic arguments, so it cannot use the round-3 "use the raw format
   string" compromise. Instead:
   - A hand-written `VaListImpl` (repr(C), 24 bytes: gp_offset,
     fp_offset, overflow_arg_area, reg_save_area) with a SysV AMD64
     `arg<T>` implementation (GP class from the register save area,
     FP class from the 16-byte xmm save slots, overflow area after
     the registers run out). Verified 2026-12-01: Rust's
     `std::ffi::VaList` on this target is exactly this 24-byte struct
     (sizeof == 24; gp_offset/fp_offset/overflow/reg_save at offsets
     0/4/8/16; varargs found in the register save area at the offsets
     the SysV ABI predicts), so `from_va_list` transmutes a received
     `VaList` into it and `as_va_list` transmutes it back.
   - `::core::ffi::VaListImpl` is replaced with the local `VaListImpl`
     everywhere; every `x = args.clone();` becomes
     `x = VaListImpl::from_va_list(args.clone());`.
   - `zend_argument_error_variadic` receives a real `VaList` and calls
     `zend_vspprintf(..., va.as_va_list())` — the `.as_va_list()`
     call is replaced with `va` (zend_vspprintf takes a VaList, so the
     received list is passed straight through, as in round 3). The
     three `zend_argument_error*` wrappers keep calling
     `va.as_va_list()` on the local type, which now resolves to the
     hand-written method.
   - Every va_arg in this TU is a pointer (GP class); the FP branch is
     implemented for completeness. Types > 8 bytes panic rather than
     silently misbehave (none occur in this TU).
5. `zend_get_callable_name_ex` failed to translate (name not declared:
   `zend_ce_closure`, defined in untranslated Zend/zend_closures.c).
   Hand-written faithful version appended (uses this module's own
   `zend_string_copy`, `zend_string_concat2`, `zend_hash_num_elements`,
   `zend_hash_index_find_deref`, `zval_get_string_func`,
   `zend_create_member_string` (real definition in zend_compile.c,
   translated in round 4 — the hand-written copy that lived here was
   deleted when that module landed) and the `zend_known_strings` extern
   static). The closure branch dereferences `zend_ce_closure` (extern
   static, zeroed by gen-shim.py until zend_closures.c lands) and
   calls `zend_get_closure_method_def` (extern fn, abort-stubbed by
   gen-shim.py) — unreachable while the static is NULL, exactly as in
   C with an unregistered closure class.
6. (Removed in round 4, second half: `zend_create_member_string`
   was a faithful `#[no_mangle]` implementation appended here while
   zend_compile.c was untranslated; the real translation in
   zend_compile.rs now provides it, so the copy was deleted. If this
   fixup is ever re-run from scratch, do not re-add it.)
7. (round 9) `do_register_internal_class` refreshes the ce cache
   slot (ZSTR_SET_CE_CACHE) for the class name after
   `zend_alloc_ce_cache`: the harness re-registers internal classes
   on every request_startup, but the slot in the interned name
   string survives, so without this `new DateTimeZone` keeps
   returning the first entry while the class table and the
   `date_ce_timezone` global move on — and DateTime::__construct's
   ZPP check fails with "must be of type ?DateTimeZone, DateTimeZone
   given". Real PHP never re-registers, so this is a no-op there.
"""
import re
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_API"
EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_fiber_stack",
    "_zend_encoding",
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

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

# 2a. Drop the c2rust asm-casts import.
old = "use ::c2rust_asm_casts::AsmCastTrait;\n"
assert text.count(old) == 1
text = text.replace(old, "")
print("dropped c2rust_asm_casts import")

# 2b. Replace zend_safe_address (inline asm) with checked arithmetic.
m = re.search(
    r"#\[inline\(always\)\]\nunsafe extern \"C\" fn zend_safe_address\(\n.*?^}\n",
    text,
    re.MULTILINE | re.DOTALL,
)
assert m, "zend_safe_address not found"
text = text[: m.start()] + SAFE_ADDRESS_REPLACEMENT + text[m.end():]
print("replaced zend_safe_address asm with checked arithmetic")

# 3. Stable atomic load.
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

# 4a. Local VaListImpl type everywhere.
assert "::core::ffi::VaListImpl" in text
text = text.replace("::core::ffi::VaListImpl", "VaListImpl")
print("replaced core::ffi::VaListImpl with local VaListImpl")

# 4b. `x = args.clone();` -> `x = VaListImpl::from_va_list(args.clone());`
n = text.count("= args.clone();")
assert n == 13, f"expected 13 args.clone() sites, found {n}"
text = text.replace(
    "= args.clone();", "= VaListImpl::from_va_list(args.clone());"
)
print("rewrote 13 args.clone() sites to VaListImpl::from_va_list")

# 4c. zend_argument_error_variadic: pass the received VaList straight
# through to zend_vspprintf (which takes a VaList).
old = "    zend_vspprintf(&raw mut message, 0 as size_t, format, va.as_va_list());"
assert text.count(old) == 1
text = text.replace(
    old,
    "    // NOTE (round 4): a received VaList is passed straight through;\n"
    "    // VaList::as_va_list() does not exist on stable Rust (E0599).\n"
    "    zend_vspprintf(&raw mut message, 0 as size_t, format, va);",
)
print("fixed zend_argument_error_variadic VaList pass-through")

# 4d. alloca: c2rust translates the C `alloca()` branch to a Vec<u8>
# whose `as_mut_ptr()` is `*mut u8`, while the heap branch returns
# `_emalloc(...)` (`*mut c_void`) — E0308. Cast the stack branch to
# `*mut c_void`, exactly as rounds 1 (zend_hash.rs) and 3
# (zend_object_handlers.rs) did.
n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 3, f"expected 3 alloca sites, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
)
print("cast 3 alloca branches to *mut c_void")

assert "c2rust_asm_casts" not in text and "asm!" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert "VaListImpl" in text and "core::ffi::VaListImpl" not in text
print("all asm/intrinsics/f128 sites handled")

# 5b. (Round 4, second half) The faithful `zend_create_member_string`
# definition that used to be appended below was deleted when
# zend_compile.c landed — the real definition now lives in
# zend_compile.rs. The extern decl for the same name in this module's
# extern block is therefore NEEDED (callers in this module resolve to
# it across modules by C symbol name), so it is kept as-is.
assert "    fn zend_create_member_string(" in text

# 5 + 4. Hand-written VaListImpl, zend_ce_closure decl, and
# zend_get_callable_name_ex, appended at the end.
helpers = '''
// ---------------------------------------------------------------------------
// Fixups (hand-written, round 4).
// ---------------------------------------------------------------------------

// SysV AMD64 va_list, by value (24 bytes): gp_offset, fp_offset,
// overflow_arg_area, reg_save_area. Verified 2026-12-01 (probe in
// /tmp/vatest): Rust's `std::ffi::VaList` on this target is exactly this
// struct (sizeof == 24; gp_offset/fp_offset/overflow/reg_save_area at
// offsets 0/4/8/16; varargs found in the register save area at the
// offsets the SysV ABI predicts), so `from_va_list` transmutes a
// received `VaList` into this struct and `as_va_list` transmutes it back.
// This is x86_64 SysV-specific; it must be revisited if the crate ever
// targets another ABI. Copy+Clone (round 8): a va_list is a 24-byte
// value type in C and callers routinely va_copy it (e.g.
// ap_php_vasprintf probes the size with a copy, then formats with the
// original), so the Rust mirror must be copyable too.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VaListImpl {
    gp_offset: u32,
    fp_offset: u32,
    overflow_arg_area: *mut ::core::ffi::c_void,
    reg_save_area: *mut ::core::ffi::c_void,
}

fn va_list_align_up(x: usize, a: usize) -> usize {
    (x + a - 1) & !(a - 1)
}

impl VaListImpl {
    pub unsafe fn from_va_list(ap: ::core::ffi::VaList<'_>) -> VaListImpl {
        ::std::mem::transmute(ap)
    }

    pub unsafe fn as_va_list(&mut self) -> ::core::ffi::VaList<'_> {
        ::std::mem::transmute_copy(self)
    }

    // SysV AMD64 va_arg (System V ABI section 3.5.7). GP-class values
    // (integer / pointer, at most 8 bytes) come from the register save
    // area while gp_offset < 48, then from the overflow area; FP-class
    // values (f32/f64) come from the 16-byte xmm save slots while
    // fp_offset < 48 + 16*16, then from the overflow area. Every va_arg
    // in this TU is a pointer (GP class); the FP branch is implemented
    // for completeness. Types larger than 8 bytes are not used by this
    // TU and panic rather than silently misbehave.
    pub unsafe fn arg<T: 'static>(&mut self) -> T {
        let size = ::std::mem::size_of::<T>();
        assert!(
            size <= 8,
            "php-c2rust VaListImpl::arg: type larger than 8 bytes is unsupported"
        );
        let is_fp = ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f64>()
            || ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f32>();
        if is_fp {
            if self.fp_offset + 16 <= 48 + 16 * 16 {
                let ptr =
                    (self.reg_save_area as *mut u8).add(self.fp_offset as usize) as *const T;
                self.fp_offset += 16;
                return ::std::ptr::read_unaligned(ptr);
            }
            let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
            self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
            return ::std::ptr::read_unaligned(ovf as *const T);
        }
        if self.gp_offset < 48 {
            let ptr = (self.reg_save_area as *mut u8).add(self.gp_offset as usize);
            self.gp_offset += 8;
            let mut out = ::std::mem::MaybeUninit::<T>::uninit();
            ::std::ptr::copy_nonoverlapping(ptr, out.as_mut_ptr() as *mut u8, size);
            return out.assume_init();
        }
        let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
        self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
        let mut out = ::std::mem::MaybeUninit::<T>::uninit();
        ::std::ptr::copy_nonoverlapping(ovf as *const u8, out.as_mut_ptr() as *mut u8, size);
        out.assume_init()
    }

    // C `long double` (x87 80-bit extended, 16-byte storage) is SysV
    // MEMORY class: always in the overflow area, 16-byte aligned, so
    // it can never be read with arg<T> (which asserts size <= 8).
    // snprintf.c's %Lf reads it and immediately casts to double
    // ((double) va_arg(ap, long double)), so this returns the f64 the
    // C code would have produced. Layout: bytes 0..8 mantissa (64-bit,
    // explicit integer bit), bytes 8..10 sign (bit 15) + exponent
    // (bits 0..15, bias 16383); value = mantissa * 2^(exp-16383-63).
    // Added round 8 for main/snprintf.c.
    pub unsafe fn arg_long_double(&mut self) -> f64 {
        let ovf = va_list_align_up(self.overflow_arg_area as usize, 16);
        self.overflow_arg_area = (ovf + 16) as *mut ::core::ffi::c_void;
        let raw = ::std::ptr::read_unaligned(ovf as *const [u8; 16]);
        let mantissa = u64::from_le_bytes(raw[0..8].try_into().unwrap());
        let sign_exp = u16::from_le_bytes(raw[8..10].try_into().unwrap());
        let sign = (sign_exp >> 15) != 0;
        let exp = (sign_exp & 0x7fff) as i32;
        let value = if exp == 0 {
            // Zero (mantissa 0) or denormal: exponent -16382, no
            // implicit leading bit. Either way the value underflows
            // to 0.0 as an f64 (the smallest long-double denormal is
            // ~1e-4932); the powi() call yields 0.0 here.
            (mantissa as f64) * 2f64.powi(-16382 - 63)
        } else if exp == 0x7fff {
            // Inf (mantissa == integer-bit only) or NaN.
            if mantissa == 0x8000_0000_0000_0000 {
                f64::INFINITY
            } else {
                f64::NAN
            }
        } else {
            (mantissa as f64) * 2f64.powi(exp - 16383 - 63)
        };
        if sign {
            -value
        } else {
            value
        }
    }
}

// zend_ce_closure is defined in Zend/zend_closures.c (not translated
// yet); gen-shim.py provides a zeroed static for it. The closure branch
// of zend_get_callable_name_ex below is unreachable while it is NULL.
extern "C" {
    static mut zend_ce_closure: *mut zend_class_entry;
}

// zend_get_callable_name_ex() failed to translate (name not declared:
// `zend_ce_closure`). Faithful hand-written version of
// Zend/zend_API.c:4110-4167, using this module's own helpers
// (zend_string_copy, zend_string_concat2, zend_hash_num_elements,
// zend_hash_index_find_deref, zval_get_string_func,
// zend_create_member_string) and the zend_known_strings extern static.
#[no_mangle]
pub unsafe extern "C" fn zend_get_callable_name_ex(
    mut callable: *mut zval,
    mut object: *mut zend_object,
) -> *mut zend_string {
    // `try_again:` label in the C version (IS_REFERENCE deref).
    loop {
        match zval_get_type(callable) as ::core::ffi::c_int {
            IS_STRING => {
                if !object.is_null() {
                    return zend_create_member_string(
                        (*(*object).ce).name,
                        (*callable).value.str_0,
                    );
                }
                return zend_string_copy((*callable).value.str_0);
            }
            IS_ARRAY => {
                let mut method: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
                if zend_hash_num_elements((*callable).value.arr as *const HashTable) == 2 {
                    obj = zend_hash_index_find_deref(
                        (*callable).value.arr as *const HashTable,
                        0,
                    );
                    method = zend_hash_index_find_deref(
                        (*callable).value.arr as *const HashTable,
                        1,
                    );
                }
                if obj.is_null()
                    || method.is_null()
                    || zval_get_type(method) as ::core::ffi::c_int != IS_STRING
                {
                    return *zend_known_strings
                        .offset(ZEND_STR_ARRAY_CAPITALIZED as ::core::ffi::c_int as isize);
                }
                if zval_get_type(obj) as ::core::ffi::c_int == IS_STRING {
                    return zend_create_member_string(
                        (*obj).value.str_0,
                        (*method).value.str_0,
                    );
                } else if zval_get_type(obj) as ::core::ffi::c_int == IS_OBJECT {
                    return zend_create_member_string(
                        (*(*(*obj).value.obj).ce).name,
                        (*method).value.str_0,
                    );
                } else {
                    return *zend_known_strings
                        .offset(ZEND_STR_ARRAY_CAPITALIZED as ::core::ffi::c_int as isize);
                }
            }
            IS_OBJECT => {
                let ce: *mut zend_class_entry = (*(*callable).value.obj).ce;
                if ce == zend_ce_closure {
                    let fn_: *const zend_function =
                        zend_get_closure_method_def((*callable).value.obj);
                    if (*fn_).common.fn_flags & ZEND_ACC_FAKE_CLOSURE as uint32_t != 0
                        && !(*fn_).common.scope.is_null()
                    {
                        return zend_create_member_string(
                            (*(*fn_).common.scope).name,
                            (*fn_).common.function_name,
                        );
                    }
                    return zend_string_copy((*fn_).common.function_name);
                }
                return zend_string_concat2(
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    (*(*ce).name).len,
                    b"::__invoke\\0" as *const u8 as *const ::core::ffi::c_char,
                    10 as size_t,
                );
            }
            IS_REFERENCE => {
                callable = &raw mut (*(*callable).value.ref_0).val;
                continue;
            }
            _ => {
                return zval_get_string_func(callable);
            }
        }
    }
}
'''

assert "fn zend_get_callable_name_ex(" not in text
assert "fn zend_safe_address(" in text
text = text.rstrip("\n") + "\n" + helpers
print("appended hand-written VaListImpl + zend_get_callable_name_ex")

# 7. (round 9) Refresh the ce cache slot in
# `do_register_internal_class`. The harness re-registers internal
# classes on every request_startup (no real MINIT/request lifecycle;
# the class table is rebuilt fresh each time), but the ce cache slot
# stored in the interned class-name string survives across requests:
# the first `new DateTimeZone` fills it with the first entry, and
# `zend_alloc_ce_cache` returns early on re-registration
# (zstr_has_ce_cache is already true), so the slot keeps pointing at
# the stale first entry while the class table and the
# `date_ce_timezone` global move on to the new entry. `new
# DateTimeZone` then returns the stale entry and the ZPP check in
# DateTime::__construct fails with "must be of type ?DateTimeZone,
# DateTimeZone given". Writing the new entry into the slot here
# (ZSTR_SET_CE_CACHE, validated as in zend_types.h) is what a fresh
# lookup would store. Real PHP never re-registers, so this is a
# no-op there; it only repairs the harness's repeated registration.
# This covers every internal class, not just the date ones.
old = """    zend_initialize_class_data(class_entry, 0 as ::core::ffi::c_int != 0);
    zend_alloc_ce_cache((*class_entry).name as *mut zend_string);
    (*class_entry).ce_flags = (*orig_class_entry).ce_flags"""
assert text.count(old) == 1, "do_register_internal_class anchor not found exactly once"
new = """    zend_initialize_class_data(class_entry, 0 as ::core::ffi::c_int != 0);
    zend_alloc_ce_cache((*class_entry).name as *mut zend_string);
    // NOTE (round 9): refresh the ce cache slot for this class name.
    // The harness re-registers internal classes on every
    // request_startup (it has no real MINIT/request lifecycle and
    // rebuilds the class table fresh each time), but the ce cache
    // slot stored in the interned class-name string survives across
    // requests: the first `new DateTimeZone` fills it with the first
    // entry, and `zend_alloc_ce_cache` returns early on
    // re-registration (zstr_has_ce_cache is already true), so the
    // slot keeps pointing at the stale first entry while the class
    // table and the `date_ce_timezone` global move on to the new
    // entry. `new DateTimeZone` then returns the stale entry and the
    // ZPP check in DateTime::__construct fails with "must be of type
    // ?DateTimeZone, DateTimeZone given". Writing the new entry into
    // the slot here (ZSTR_SET_CE_CACHE, validated as in
    // zend_types.h) is what a fresh lookup would store. Real PHP
    // never re-registers, so this is a no-op there; it only repairs
    // the harness's repeated registration. This covers every
    // internal class, not just the date ones.
    if zstr_has_ce_cache((*class_entry).name as *const zend_string)
        && (zend_gc_refcount(&raw mut (*(*class_entry).name).gc)
            .wrapping_sub(1 as uint32_t) as usize)
            .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            < compiler_globals.map_ptr_last
    {
        *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
            .offset(zend_gc_refcount(&raw mut (*(*class_entry).name).gc) as isize)
            as *mut *mut ::core::ffi::c_void as *mut *mut zend_class_entry) = class_entry;
    }
    (*class_entry).ce_flags = (*orig_class_entry).ce_flags"""
text = text.replace(old, new)
print("refreshed ce cache slot in do_register_internal_class")

save(MODULE, text)
