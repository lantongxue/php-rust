#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_extensions.c (round 5, module 18).

1. Standard preamble drop; 9 distinct extern types -> opaque structs
   (107 decls total; duplicates remain as extern decls, the established
   pattern — landed modules keep ~100 such decls and compile).
2. VaList: `zend_extension_message_dispatcher` takes a
   `::core::ffi::VaList` by value and calls `args.arg::<T>()` twice —
   `VaList::arg` does not exist on stable Rust 1.99. The fixup rebinds
   the parameter to the hand-written SysV `VaListImpl` (same struct as
   rounds 4 (zend_API) and 5 (zend_ast, zend_ptr_stack, zend_llist))
   and appends the struct. The `VaList` in the callback fn-pointer
   type and in `zend_extension_dispatch_message`'s transmute is left
   as-is (passing a received VaList straight through compiles).
3. No asm / intrinsics / f128 / alloca sites in this TU (verified:
   0 matches).

428-line TU; it unblocks the string-concat e2e test
(`zend_internal_run_time_cache_reserved_size`, called when an
op_array needs a run-time cache) and makes
`zend_reset_internal_run_time_cache` real (it was a gen-shim stub).
It also defines the `zend_extensions` llist global and
`zend_extension_flags` / `zend_op_array_extension_handles` /
`zend_internal_function_extension_handles`.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, load, save

MODULE = "zend_extensions"

text = load(MODULE)
text = drop_preamble(text)

text = opaque_types(text, [
    "_IO_codecvt",
    "_IO_marker",
    "_IO_wide_data",
    "_zend_encoding",
    "_zend_function_entry",
    "_zend_ini_entry",
    "_zend_ini_parser_param",
    "_zend_serialize_data",
    "_zend_unserialize_data",
])

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "core::intrinsics" not in text and "::f128::f128" not in text
assert "alloca" not in text
print("no asm/intrinsics/f128/alloca sites (as expected)")

# VaList: rebind the dispatcher's received VaList to VaListImpl so the
# two `.arg::<T>()` calls resolve to the hand-written SysV impl.
old = """    mut args: ::core::ffi::VaList,
) {
    let mut message: ::core::ffi::c_int = 0;"""
new = """    mut args: ::core::ffi::VaList,
) {
    let mut args = VaListImpl::from_va_list(args);
    let mut message: ::core::ffi::c_int = 0;"""
assert text.count(old) == 1, f"expected 1 dispatcher site, found {text.count(old)}"
text = text.replace(old, new)
print("rebound dispatcher VaList to VaListImpl::from_va_list")

helpers = '''
// ---------------------------------------------------------------------------
// Fixups (hand-written, round 5).
// ---------------------------------------------------------------------------

// SysV AMD64 va_list, by value (24 bytes). Same hand-written struct as
// rounds 4 (zend_API) and 5 (zend_ast, zend_ptr_stack, zend_llist); see
// fixup-zend_API.py for the verification notes. x86_64 SysV-specific.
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
assert "VaListImpl" in text
print("appended hand-written VaListImpl")

save(MODULE, text)
