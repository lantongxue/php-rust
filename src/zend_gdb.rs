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
extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(__fd: ::core::ffi::c_int, __buf: *mut ::core::ffi::c_void, __nbytes: size_t)
        -> ssize_t;
    fn readlink(
        __path: *const ::core::ffi::c_char,
        __buf: *mut ::core::ffi::c_char,
        __len: size_t,
    ) -> ssize_t;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
}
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
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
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
#[no_mangle]
pub unsafe extern "C" fn zend_gdb_register_code(
    mut object: *const ::core::ffi::c_void,
    mut size: size_t,
) -> bool {
    let mut entry: *mut zend_gdbjit_code_entry = ::core::ptr::null_mut::<zend_gdbjit_code_entry>();
    entry = malloc((::core::mem::size_of::<zend_gdbjit_code_entry>() as size_t).wrapping_add(size))
        as *mut zend_gdbjit_code_entry;
    if crate::zend_type_core::ptr_is_absent(entry.is_null()) {
        return 0 as ::core::ffi::c_int != 0;
    }
    (*entry).symfile_addr = (entry as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<zend_gdbjit_code_entry>() as usize as isize);
    (*entry).symfile_size = size as uint64_t;
    memcpy(
        (*entry).symfile_addr as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        object,
        size,
    );
    (*entry).prev_entry = ::core::ptr::null_mut::<_zend_gdbjit_code_entry>();
    (*entry).next_entry = __jit_debug_descriptor.first_entry;
    if crate::zend_type_core::ptr_is_present((*entry).next_entry.is_null()) {
        (*(*entry).next_entry).prev_entry = entry as *mut _zend_gdbjit_code_entry;
    }
    __jit_debug_descriptor.first_entry = entry as *mut _zend_gdbjit_code_entry;
    __jit_debug_descriptor.relevant_entry = entry as *mut _zend_gdbjit_code_entry;
    __jit_debug_descriptor.action_flag = ZEND_GDBJIT_REGISTER as ::core::ffi::c_int as uint32_t;
    __jit_debug_register_code();
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_gdb_unregister_all() {
    let mut entry: *mut zend_gdbjit_code_entry = ::core::ptr::null_mut::<zend_gdbjit_code_entry>();
    __jit_debug_descriptor.action_flag = ZEND_GDBJIT_UNREGISTER as ::core::ffi::c_int as uint32_t;
    loop {
        entry = __jit_debug_descriptor.first_entry as *mut zend_gdbjit_code_entry;
        if crate::zend_type_core::ptr_is_absent(entry.is_null()) {
            break;
        }
        __jit_debug_descriptor.first_entry = (*entry).next_entry;
        if crate::zend_type_core::ptr_is_present((*entry).next_entry.is_null()) {
            (*(*entry).next_entry).prev_entry = ::core::ptr::null_mut::<_zend_gdbjit_code_entry>();
        }
        __jit_debug_descriptor.relevant_entry = entry as *mut _zend_gdbjit_code_entry;
        __jit_debug_register_code();
        free(entry as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_gdb_present() -> bool {
    let mut ret: bool = 0 as ::core::ffi::c_int != 0;
    let mut fd: ::core::ffi::c_int = open(
        b"/proc/self/status\0" as *const u8 as *const ::core::ffi::c_char,
        O_RDONLY,
    );
    if fd >= 0 as ::core::ffi::c_int {
        let mut buf: [::core::ffi::c_char; 1024] = [0; 1024];
        let mut n: ssize_t = read(
            fd,
            &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut pid: pid_t = 0;
        if crate::zend_type_core::value_is_positive(n) {
            buf[n as usize] = 0 as ::core::ffi::c_char;
            s = strstr(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"TracerPid:\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if crate::zend_type_core::ptr_is_present(s.is_null()) {
                s = s.offset(
                    (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                        .wrapping_sub(1 as usize) as isize,
                );
                while *s as ::core::ffi::c_int == ' ' as i32
                    || *s as ::core::ffi::c_int == '\t' as i32
                {
                    s = s.offset(1);
                }
                pid = atoi(s) as pid_t;
                if crate::zend_type_core::value_is_nonzero(pid) {
                    let mut out: [::core::ffi::c_char; 1024] = [0; 1024];
                    snprintf(
                        &raw mut buf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
                        b"/proc/%d/exe\0" as *const u8 as *const ::core::ffi::c_char,
                        pid,
                    );
                    if readlink(
                        &raw mut buf as *mut ::core::ffi::c_char,
                        &raw mut out as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) > 0 as ssize_t
                    {
                        if !strstr(
                            &raw mut out as *mut ::core::ffi::c_char,
                            b"gdb\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                        {
                            ret = 1 as ::core::ffi::c_int != 0;
                        }
                    }
                }
            }
        }
        close(fd);
    }
    return ret;
}
pub const O_RDONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
