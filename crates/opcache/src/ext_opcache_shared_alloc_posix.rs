extern "C" {
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn getpid() -> __pid_t;
    fn ftruncate(__fd: ::core::ffi::c_int, __length: __off_t) -> ::core::ffi::c_int;
    fn mmap(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
        __flags: ::core::ffi::c_int,
        __fd: ::core::ffi::c_int,
        __offset: __off_t,
    ) -> *mut ::core::ffi::c_void;
    fn munmap(__addr: *mut ::core::ffi::c_void, __len: size_t) -> ::core::ffi::c_int;
    fn shm_open(
        __name: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        __mode: mode_t,
    ) -> ::core::ffi::c_int;
    fn shm_unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __mode_t = ::core::ffi::c_uint;
pub type __off_t = ::core::ffi::c_long;
pub type __pid_t = ::core::ffi::c_int;
pub type mode_t = __mode_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_shared_segment {
    pub size: size_t,
    pub end: size_t,
    pub pos: size_t,
    pub p: *mut ::core::ffi::c_void,
}
pub type zend_shared_segment = _zend_shared_segment;
pub type create_segments_t = Option<
    unsafe extern "C" fn(
        size_t,
        *mut *mut *mut zend_shared_segment,
        *mut ::core::ffi::c_int,
        *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type detach_segment_t =
    Option<unsafe extern "C" fn(*mut zend_shared_segment) -> ::core::ffi::c_int>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_shared_memory_handlers {
    pub create_segments: create_segments_t,
    pub detach_segment: detach_segment_t,
    pub segment_type_size: Option<unsafe extern "C" fn() -> size_t>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_shared_segment_posix {
    pub common: zend_shared_segment,
    pub shm_fd: ::core::ffi::c_int,
}
pub const ALLOC_FAILURE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ALLOC_SUCCESS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MAP_FAILED: *mut ::core::ffi::c_void =
    -(1 as ::core::ffi::c_int) as *mut ::core::ffi::c_void;
pub const O_RDWR: ::core::ffi::c_int = 0o2 as ::core::ffi::c_int;
pub const O_CREAT: ::core::ffi::c_int = 0o100 as ::core::ffi::c_int;
pub const O_TRUNC: ::core::ffi::c_int = 0o1000 as ::core::ffi::c_int;
unsafe extern "C" fn create_segments(
    mut requested_size: size_t,
    mut shared_segments_p: *mut *mut *mut zend_shared_segment_posix,
    mut shared_segments_count: *mut ::core::ffi::c_int,
    mut error_in: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut shared_segment: *mut zend_shared_segment_posix =
        ::core::ptr::null_mut::<zend_shared_segment_posix>();
    let mut shared_segment_name: [::core::ffi::c_char; 38] = [0; 38];
    let mut shared_segment_flags: ::core::ffi::c_int = O_RDWR | O_CREAT | O_TRUNC;
    let mut shared_segment_mode: mode_t = 0o600 as mode_t;
    *shared_segments_count = 1 as ::core::ffi::c_int;
    *shared_segments_p = calloc(
        1 as size_t,
        (::core::mem::size_of::<zend_shared_segment_posix>() as size_t)
            .wrapping_add(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
    ) as *mut *mut zend_shared_segment_posix;
    if php_zend_type_core::ptr_is_absent((*shared_segments_p).is_null()) {
        *error_in = b"calloc\0" as *const u8 as *const ::core::ffi::c_char;
        return ALLOC_FAILURE;
    }
    shared_segment = (*shared_segments_p as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize as isize)
        as *mut zend_shared_segment_posix;
    let ref mut fresh0 = *(*shared_segments_p).offset(0 as ::core::ffi::c_int as isize);
    *fresh0 = shared_segment;
    snprintf(
        &raw mut shared_segment_name as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 38]>() as size_t,
        b"/ZendAccelerator.%d\0" as *const u8 as *const ::core::ffi::c_char,
        getpid(),
    );
    (*shared_segment).shm_fd = shm_open(
        &raw mut shared_segment_name as *mut ::core::ffi::c_char,
        shared_segment_flags,
        shared_segment_mode,
    );
    if (*shared_segment).shm_fd == -(1 as ::core::ffi::c_int) {
        *error_in = b"shm_open\0" as *const u8 as *const ::core::ffi::c_char;
        return ALLOC_FAILURE;
    }
    if ftruncate((*shared_segment).shm_fd, requested_size as __off_t) != 0 as ::core::ffi::c_int {
        *error_in = b"ftruncate\0" as *const u8 as *const ::core::ffi::c_char;
        shm_unlink(&raw mut shared_segment_name as *mut ::core::ffi::c_char);
        return ALLOC_FAILURE;
    }
    (*shared_segment).common.p = mmap(
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        requested_size,
        PROT_READ | PROT_WRITE,
        MAP_SHARED,
        (*shared_segment).shm_fd,
        0 as __off_t,
    );
    if (*shared_segment).common.p == MAP_FAILED {
        *error_in = b"mmap\0" as *const u8 as *const ::core::ffi::c_char;
        shm_unlink(&raw mut shared_segment_name as *mut ::core::ffi::c_char);
        return ALLOC_FAILURE;
    }
    shm_unlink(&raw mut shared_segment_name as *mut ::core::ffi::c_char);
    (*shared_segment).common.pos = 0 as size_t;
    (*shared_segment).common.size = requested_size;
    return ALLOC_SUCCESS;
}
unsafe extern "C" fn detach_segment(
    mut shared_segment: *mut zend_shared_segment_posix,
) -> ::core::ffi::c_int {
    munmap((*shared_segment).common.p, (*shared_segment).common.size);
    close((*shared_segment).shm_fd);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn segment_type_size() -> size_t {
    return ::core::mem::size_of::<zend_shared_segment_posix>() as size_t;
}
#[no_mangle]
pub static mut zend_alloc_posix_handlers: zend_shared_memory_handlers = unsafe {
    zend_shared_memory_handlers {
        create_segments: ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    size_t,
                    *mut *mut *mut zend_shared_segment_posix,
                    *mut ::core::ffi::c_int,
                    *mut *const ::core::ffi::c_char,
                ) -> ::core::ffi::c_int,
            >,
            create_segments_t,
        >(Some(
            create_segments
                as unsafe extern "C" fn(
                    size_t,
                    *mut *mut *mut zend_shared_segment_posix,
                    *mut ::core::ffi::c_int,
                    *mut *const ::core::ffi::c_char,
                ) -> ::core::ffi::c_int,
        )),
        detach_segment: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_shared_segment_posix) -> ::core::ffi::c_int>,
            detach_segment_t,
        >(Some(
            detach_segment
                as unsafe extern "C" fn(*mut zend_shared_segment_posix) -> ::core::ffi::c_int,
        )),
        segment_type_size: Some(segment_type_size as unsafe extern "C" fn() -> size_t),
    }
};
pub const PROT_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PROT_WRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const MAP_SHARED: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
