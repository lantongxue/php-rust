extern "C" {
    fn mkstemp(__template: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn ftruncate(__fd: ::core::ffi::c_int, __length: __off_t) -> ::core::ffi::c_int;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn mmap(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
        __flags: ::core::ffi::c_int,
        __fd: ::core::ffi::c_int,
        __offset: __off_t,
    ) -> *mut ::core::ffi::c_void;
    fn munmap(__addr: *mut ::core::ffi::c_void, __len: size_t) -> ::core::ffi::c_int;
    fn madvise(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __advice: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __int64_t = i64;
pub type __off_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
pub type zend_long = int64_t;
pub const MAP_NOSYNC: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn apc_mmap_hugepage_flags(
    mut size: size_t,
    mut hugepage_size: zend_long,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_zero(hugepage_size) {
        return 0 as ::core::ffi::c_int;
    }
    if size.wrapping_rem(hugepage_size as size_t) != 0 {
        zend_error_noreturn(
            E_CORE_ERROR,
            b"apc.shm_size must be a multiple of apc.mmap_hugepage_size\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    let mut page_size: zend_long = hugepage_size;
    let mut log2_page_size: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    while php_zend_type_core::value_is_nonzero(page_size) {
        page_size >>= 1 as ::core::ffi::c_int;
        log2_page_size += 1;
    }
    if php_zend_type_core::value_is_zero(log2_page_size) || log2_page_size & MAP_HUGE_MASK != log2_page_size {
        zend_error_noreturn(
            E_CORE_ERROR,
            b"Invalid hugepage size: %ld\0" as *const u8 as *const ::core::ffi::c_char,
            hugepage_size,
        );
    }
    return (MAP_HUGETLB as ::core::ffi::c_uint
        | (log2_page_size as ::core::ffi::c_uint) << MAP_HUGE_SHIFT)
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn apc_mmap(
    mut file_mask: *mut ::core::ffi::c_char,
    mut size: size_t,
    mut hugepage_size: zend_long,
) -> *mut ::core::ffi::c_void {
    let mut shmaddr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut flags: ::core::ffi::c_int = MAP_SHARED | MAP_NOSYNC;
    if php_zend_type_core::ptr_is_absent(file_mask.is_null()) || php_zend_type_core::ptr_is_present(file_mask.is_null()) && strlen(file_mask) == 0 {
        fd = -(1 as ::core::ffi::c_int);
        flags = MAP_SHARED | MAP_ANON;
    } else if strcmp(
        file_mask,
        b"/dev/zero\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        fd = open(
            b"/dev/zero\0" as *const u8 as *const ::core::ffi::c_char,
            O_RDWR,
            S_IRUSR | S_IWUSR,
        );
        if fd == -(1 as ::core::ffi::c_int) {
            zend_error_noreturn(
                E_CORE_ERROR,
                b"apc_mmap: open on /dev/zero failed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    } else {
        fd = mkstemp(file_mask);
        if fd == -(1 as ::core::ffi::c_int) {
            zend_error_noreturn(
                E_CORE_ERROR,
                b"apc_mmap: mkstemp on %s failed\0" as *const u8
                    as *const ::core::ffi::c_char,
                file_mask,
            );
        }
        if ftruncate(fd, size as __off_t) < 0 as ::core::ffi::c_int {
            close(fd);
            unlink(file_mask);
            zend_error_noreturn(
                E_CORE_ERROR,
                b"apc_mmap: ftruncate failed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        unlink(file_mask);
    }
    flags |= apc_mmap_hugepage_flags(size, hugepage_size);
    shmaddr = mmap(NULL, size, PROT_READ | PROT_WRITE, flags, fd, 0 as __off_t);
    if shmaddr as ::core::ffi::c_long
        == -(1 as ::core::ffi::c_int) as ::core::ffi::c_long
    {
        if php_zend_type_core::value_is_nonzero(hugepage_size) {
            zend_error_noreturn(
                E_CORE_ERROR,
                b"apc_mmap: Failed to mmap %zu bytes with hugepage size %ld. apc.shm_size may be too large, apc.mmap_hugepage_size may be invalid, or the system lacks sufficient reserved hugepages.\0"
                    as *const u8 as *const ::core::ffi::c_char,
                size,
                hugepage_size,
            );
        } else {
            zend_error_noreturn(
                E_CORE_ERROR,
                b"apc_mmap: Failed to mmap %zu bytes. apc.shm_size may be too large.\0"
                    as *const u8 as *const ::core::ffi::c_char,
                size,
            );
        }
    }
    if php_zend_type_core::value_is_zero(hugepage_size) {
        madvise(shmaddr, size, MADV_HUGEPAGE);
    }
    if fd != -(1 as ::core::ffi::c_int) {
        close(fd);
    }
    return shmaddr;
}
#[no_mangle]
pub unsafe extern "C" fn apc_unmap(
    mut shmaddr: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    if munmap(shmaddr, size) < 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"apc_unmap: munmap failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
pub const O_RDWR: ::core::ffi::c_int = 0o2 as ::core::ffi::c_int;
pub const S_IRUSR: ::core::ffi::c_int = __S_IREAD;
pub const S_IWUSR: ::core::ffi::c_int = __S_IWRITE;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __S_IREAD: ::core::ffi::c_int = 0o400 as ::core::ffi::c_int;
pub const __S_IWRITE: ::core::ffi::c_int = 0o200 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_long;
pub const PROT_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PROT_WRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const MAP_SHARED: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const MAP_ANONYMOUS: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const MAP_ANON: ::core::ffi::c_int = MAP_ANONYMOUS;
pub const MAP_HUGE_SHIFT: ::core::ffi::c_int = 26 as ::core::ffi::c_int;
pub const MAP_HUGE_MASK: ::core::ffi::c_int = 0x3f as ::core::ffi::c_int;
pub const MADV_HUGEPAGE: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const MAP_HUGETLB: ::core::ffi::c_int = 0x40000 as ::core::ffi::c_int;
