#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_virtual_cwd.c (round 6, module 7).

1. Standard preamble drop.
2. 4 extern types -> opaque structs (fixup_common.opaque_types):
   _IO_wide_data, _IO_codecvt, _IO_marker (glibc stdio internals,
   pointer-only), __dirstream (opaque DIR internals, pointer-only).
3. `virtual_open` is C-variadic (`mut args: ...`); c2rust emitted
   `::core::ffi::VaListImpl`, which does not exist on stable Rust
   1.99. Add the local hand-written `VaListImpl` (same struct as
   rounds 4-5: zend_API.rs, zend_ast.rs, zend_extensions.rs,
   zend_llist.rs, zend_ptr_stack.rs — x86_64 SysV 24-byte va_list)
   and rewrite the two lines in `virtual_open` to the established
   pattern `arg = VaListImpl::from_va_list(args.clone());`.

The 6 `alloca` sites need NO fixup: c2rust 0.22 already translated
them into the heap `alloca_allocations: Vec<Vec<u8>>` emulation,
which compiles as-is — except that 2 of them are missing the
`as *mut c_void` cast on the `as_mut_ptr()` branch that every other
module's emulation has (the `_emalloc_*()` branches return
`*mut c_void`, the bare `as_mut_ptr()` returns `*mut u8` -> E0308);
the fixup appends the cast.
4. `c2rust-bitfields` fix: `_realpath_cache_bucket` uses
`#[derive(BitfieldStruct)]` + `#[bitfield]` for the 1-bit `is_dir`
field, but the `c2rust-bitfields` crate is not a dependency (and
the crate is stdlib-only). The C field is `uint8_t is_dir:1` in a
byte of its own, written only as 0/1 (`bucket->is_dir = is_dir > 0`)
and read only against 0, so a plain `u8` field has identical layout
(offset 44, size 48 with the 3 padding bytes) and semantics:
drop the derive/attributes, make `is_dir: u8`, and rewrite the
3 generated accessor calls (`set_is_dir(...)` -> direct assign,
`is_dir()` -> field read).

Clean transpile otherwise: 0 failed functions, no asm/f128/
intrinsics sites.

1,768-line TU; defines the virtual-CWD layer (`virtual_getcwd`,
`virtual_chdir`, `virtual_realpath`, `virtual_fopen`, `virtual_open`,
`virtual_stat`/`lstat`/`unlink`/`rename`, the realpath cache) that
`zend_stream` / `main` use for every file operation.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_virtual_cwd"

EXTERN_TYPES = [
    "_IO_wide_data",
    "_IO_codecvt",
    "_IO_marker",
    "__dirstream",
]

VALIST_IMPL = """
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
"""

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "asm!" not in text

# 3. VaListImpl: add the struct, rewrite the two lines in virtual_open.
old_decl = "        let mut arg: ::core::ffi::VaListImpl;\n"
assert text.count(old_decl) == 1
text = text.replace(old_decl, "        let mut arg: VaListImpl;\n", 1)
old_init = "        arg = args.clone();\n"
assert text.count(old_init) == 1
text = text.replace(
    old_init, "        arg = VaListImpl::from_va_list(args.clone());\n", 1
)
assert "::core::ffi::VaListImpl" not in text
marker = 'extern "C" {'
idx = text.index(marker)
text = text[:idx] + VALIST_IMPL + "\n" + text[idx:]
print("added local VaListImpl and rewrote virtual_open's va_list use")

# 4. c2rust-bitfields: replace the 1-bit `is_dir` field with a plain u8.
old_derive = "#[derive(Copy, Clone, BitfieldStruct)]\n"
assert text.count(old_derive) == 1
text = text.replace(old_derive, "#[derive(Copy, Clone)]\n", 1)
old_field = (
    '    #[bitfield(name = "is_dir", ty = "uint8_t", bits = "0..=0")]\n'
    "    pub is_dir: [u8; 1],\n"
    "    #[bitfield(padding)]\n"
    "    pub c2rust_padding: [u8; 3],\n"
)
assert text.count(old_field) == 1
text = text.replace(
    old_field, "    pub is_dir: u8,\n    pub c2rust_padding: [u8; 3],\n", 1
)
old_set = (
    "        (*bucket).set_is_dir(\n"
    "            (is_dir > 0 as ::core::ffi::c_int) as ::core::ffi::c_int as uint8_t as uint8_t,\n"
    "        );\n"
)
assert text.count(old_set) == 1
text = text.replace(
    old_set,
    "        (*bucket).is_dir = (is_dir > 0 as ::core::ffi::c_int) as uint8_t;\n",
    1,
)
assert text.count("(*bucket).is_dir() == 0") == 1
text = text.replace("(*bucket).is_dir() == 0", "(*bucket).is_dir == 0", 1)
assert text.count("(*bucket).is_dir() as ::core::ffi::c_int") == 1
text = text.replace(
    "(*bucket).is_dir() as ::core::ffi::c_int",
    "(*bucket).is_dir as ::core::ffi::c_int",
    1,
)
assert "BitfieldStruct" not in text and "#[bitfield" not in text
assert "set_is_dir" not in text and ".is_dir()" not in text
print("replaced BitfieldStruct is_dir with a plain u8 field")

# 5. Alloca emulation: 2 sites miss the `as *mut c_void` cast on the
# `as_mut_ptr()` branch (every other module's emulation has it).
old_ptr = "alloca_allocations.last_mut().unwrap().as_mut_ptr()\n"
assert text.count(old_ptr) == 2
text = text.replace(
    old_ptr,
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void\n",
)
print("added missing *mut c_void cast to 2 alloca branches")

save(MODULE, text)
