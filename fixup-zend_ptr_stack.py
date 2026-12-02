#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_ptr_stack.c (round 5, module 7).

1. Standard preamble drop; no extern types in this TU.
2. VaList: `zend_ptr_stack_n_push` / `zend_ptr_stack_n_pop` clone the
   incoming `args` into a `VaListImpl` and read `*mut c_void` /
   `*mut *mut c_void` args. Same hand-written SysV struct as rounds 4
   (zend_API) and 5 (zend_ast); `::core::ffi::VaListImpl` is rewritten
   to the local type and the 2 `args.clone()` sites become
   `VaListImpl::from_va_list(args.clone())`.
3. No asm / intrinsics / f128 sites in this TU (verified: 0 matches).

117-line TU; it unblocks `startup_scanner()`
(`zend_ptr_stack_init` for the heredoc label stack).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, save

MODULE = "zend_ptr_stack"

text = load(MODULE)
text = drop_preamble(text)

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

helpers = '''
// ---------------------------------------------------------------------------
// Fixups (hand-written, round 5).
// ---------------------------------------------------------------------------

// SysV AMD64 va_list, by value (24 bytes). Same hand-written struct as
// rounds 4 (zend_API) and 5 (zend_ast); see fixup-zend_API.py for the
// verification notes. x86_64 SysV-specific.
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
assert "core::ffi::VaListImpl" not in text
assert "VaListImpl" in text
print("appended hand-written VaListImpl")

save(MODULE, text)
