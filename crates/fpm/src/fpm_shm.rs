// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn mmap(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
        __flags: ::core::ffi::c_int,
        __fd: ::core::ffi::c_int,
        __offset: __off_t,
    ) -> *mut ::core::ffi::c_void;
    fn munmap(__addr: *mut ::core::ffi::c_void, __len: size_t) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
}
pub type __off_t = ::core::ffi::c_long;
pub type size_t = usize;
pub const ZLOG_ERROR: C2RustUnnamed = 4;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed = 5;
pub const ZLOG_WARNING: C2RustUnnamed = 3;
pub const ZLOG_NOTICE: C2RustUnnamed = 2;
pub const ZLOG_DEBUG: C2RustUnnamed = 1;
pub const PROT_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PROT_WRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const MAP_SHARED: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const MAP_ANONYMOUS: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const MAP_FAILED: *mut ::core::ffi::c_void = -(1 as ::core::ffi::c_int)
    as *mut ::core::ffi::c_void;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
static mut fpm_shm_size: size_t = 0 as size_t;
#[no_mangle]
pub unsafe extern "C" fn fpm_shm_alloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut mem: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    mem = mmap(
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        size,
        PROT_READ | PROT_WRITE,
        MAP_ANONYMOUS | MAP_SHARED,
        -(1 as ::core::ffi::c_int),
        0 as __off_t,
    );
    if mem == MAP_FAILED {
        zlog_ex(
            b"fpm_shm_alloc\0" as *const u8 as *const ::core::ffi::c_char,
            26 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"unable to allocate %zu bytes in shared memory: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            size,
            strerror(*__errno_location()),
        );
        return NULL;
    }
    if php_zend_type_core::ptr_is_absent(mem.is_null()) {
        zlog_ex(
            b"fpm_shm_alloc\0" as *const u8 as *const ::core::ffi::c_char,
            32 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"unable to allocate %zu bytes in shared memory\0" as *const u8
                as *const ::core::ffi::c_char,
            size,
        );
        return NULL;
    }
    fpm_shm_size = fpm_shm_size.wrapping_add(size);
    return mem;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_shm_free(
    mut mem: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(mem.is_null()) {
        zlog_ex(
            b"fpm_shm_free\0" as *const u8 as *const ::core::ffi::c_char,
            44 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"mem is NULL\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    if munmap(mem, size) == -(1 as ::core::ffi::c_int) {
        zlog_ex(
            b"fpm_shm_free\0" as *const u8 as *const ::core::ffi::c_char,
            49 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
            b"Unable to free shm\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    if fpm_shm_size > size {
        fpm_shm_size = fpm_shm_size.wrapping_sub(size);
    } else {
        fpm_shm_size = 0 as size_t;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_shm_get_size_allocated() -> size_t {
    return fpm_shm_size;
}
