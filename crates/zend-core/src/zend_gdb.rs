#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(asm, raw_ref_op)]
use ::core::arch::asm;
use php_zend_helpers::sys::{open, snprintf};
use php_zend_helpers::sys::{close, free, malloc, memcpy, read, readlink, strstr};

pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __pid_t = ::core::ffi::c_int;
pub type pid_t = __pid_t;
pub type ssize_t = isize;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub const ZEND_GDBJIT_REGISTER: C2RustUnnamed = 1;
pub type zend_gdbjit_descriptor = _zend_gdbjit_descriptor;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_gdbjit_descriptor {
    pub version: uint32_t,
    pub action_flag: uint32_t,
    pub relevant_entry: *mut _zend_gdbjit_code_entry,
    pub first_entry: *mut _zend_gdbjit_code_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_gdbjit_code_entry {
    pub next_entry: *mut _zend_gdbjit_code_entry,
    pub prev_entry: *mut _zend_gdbjit_code_entry,
    pub symfile_addr: *const ::core::ffi::c_char,
    pub symfile_size: uint64_t,
}
pub const ZEND_GDBJIT_NOACTION: C2RustUnnamed = 0;
pub type zend_gdbjit_code_entry = _zend_gdbjit_code_entry;
pub const ZEND_GDBJIT_UNREGISTER: C2RustUnnamed = 2;
pub type C2RustUnnamed = ::core::ffi::c_uint;
use php_zend_helpers::atoi;

#[no_mangle]
pub static mut __jit_debug_descriptor: zend_gdbjit_descriptor = _zend_gdbjit_descriptor {
    version: 1 as uint32_t,
    action_flag: ZEND_GDBJIT_NOACTION as ::core::ffi::c_int as uint32_t,
    relevant_entry: ::core::ptr::null::<_zend_gdbjit_code_entry>() as *mut _zend_gdbjit_code_entry,
    first_entry: ::core::ptr::null::<_zend_gdbjit_code_entry>() as *mut _zend_gdbjit_code_entry,
};
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn __jit_debug_register_code() {
    asm!("\n", options(preserves_flags, att_syntax));
}



pub const O_RDONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
