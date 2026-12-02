#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_ast.c (round 5, module 2).

1. Standard preamble drop + extern-type replacement (8 types).
2. VaList: `zend_ast_create_va` takes `*mut VaListImpl` and reads
   children with `(*va).arg::<*mut zend_ast>()`; `zend_ast_create_n`
   / `zend_ast_create_ex_n` clone the incoming `args` into one. Stable
   Rust 1.99 has no `VaListImpl`/`VaList::arg`, so the hand-written
   SysV struct from round 4 (fixup-zend_API.py, verified empirically
   in /tmp/vatest) is appended here, `::core::ffi::VaListImpl` is
   rewritten to the local type, and the 2 `args.clone()` sites become
   `VaListImpl::from_va_list(args.clone())`. All va_args in this TU
   are `*mut zend_ast` pointers (GP class).
3. No asm / intrinsics / f128 sites in this TU (verified: 0 matches).

This TU is a hard prerequisite for end-to-end: the parser calls
`zend_ast_create_*` for every AST node, and until it lands every
`zend_compile_string` aborts in a gen-shim stub.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_ast"
EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_encoding",
    "_zend_ini_parser_param",
    "_zend_strtod_bigint",
    "_zend_fiber",
    "_zend_fiber_context",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
print("no asm/intrinsics/f128 sites (as expected)")

assert "::core::ffi::VaListImpl" in text
text = text.replace("::core::ffi::VaListImpl", "VaListImpl")
print("replaced core::ffi::VaListImpl with local VaListImpl")

n = text.count("= args.clone();")
assert n == 2, f"expected 2 args.clone() sites, found {n}"
text = text.replace(
    "= args.clone();", "= VaListImpl::from_va_list(args.clone());"
)
print("rewrote 2 args.clone() sites to VaListImpl::from_va_list")

# 4. alloca: c2rust translates the C `alloca()` branch to a Vec<u8>
# whose `as_mut_ptr()` is `*mut u8`, while the heap branch returns
# `_emalloc(...)` (`*mut c_void`) — E0308. Cast the stack branch to
# `*mut c_void`, exactly as rounds 1 (zend_hash.rs), 3
# (zend_object_handlers.rs) and 4 (zend_API.rs) did.
n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 1, f"expected 1 alloca site, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
)
print("cast 1 alloca branch to *mut c_void")

helpers = '''
// ---------------------------------------------------------------------------
// Fixups (hand-written, round 5).
// ---------------------------------------------------------------------------

// SysV AMD64 va_list, by value (24 bytes): gp_offset, fp_offset,
// overflow_arg_area, reg_save_area. Same hand-written struct as round 4
// (fixup-zend_API.py, verified 2026-12-01 in /tmp/vatest): Rust's
// `std::ffi::VaList` on this target is exactly this struct, so
// `from_va_list` transmutes a received `VaList` into this struct and
// `as_va_list` transmutes it back. x86_64 SysV-specific; revisit if the
// crate ever targets another ABI.
#[repr(C)]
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
    // for completeness. Types larger than 8 bytes panic rather than
    // silently misbehave.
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
}
'''

text += helpers
assert "core::ffi::VaListImpl" not in text
assert "VaListImpl" in text
print("appended hand-written VaListImpl")

save(MODULE, text)
