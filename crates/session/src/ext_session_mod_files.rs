#[repr(C)]
pub struct __dirstream {
    _private: [u8; 0],
}
extern "C" {
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn access(
        __name: *const ::core::ffi::c_char,
        __type: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn pread(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
        __offset: __off_t,
    ) -> ssize_t;
    fn pwrite(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
        __offset: __off_t,
    ) -> ssize_t;
    fn getuid() -> __uid_t;
    fn geteuid() -> __uid_t;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn ftruncate(__fd: ::core::ffi::c_int, __length: __off_t) -> ::core::ffi::c_int;
    static mut zend_empty_string: *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn fstat(__fd: ::core::ffi::c_int, __buf: *mut stat) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn utime(
        __file: *const ::core::ffi::c_char,
        __file_times: *const utimbuf,
    ) -> ::core::ffi::c_int;
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn closedir(__dirp: *mut DIR) -> ::core::ffi::c_int;
    fn opendir(__name: *const ::core::ffi::c_char) -> *mut DIR;
    fn readdir(__dirp: *mut DIR) -> *mut dirent;
    fn fcntl(
        __fd: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn flock(
        __fd: ::core::ffi::c_int,
        __operation: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn time(__timer: *mut time_t) -> time_t;
    fn php_session_create_id(
        mod_data: *mut *mut ::core::ffi::c_void,
    ) -> *mut zend_string;
    fn php_session_valid_key_ex(key: *const zend_string) -> zend_result;
    fn php_get_temporary_directory() -> *const ::core::ffi::c_char;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
pub type zend_string = _zend_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string {
    pub gc: zend_refcounted_h,
    pub h: zend_ulong,
    pub len: size_t,
    pub val: [::core::ffi::c_char; 1],
}
pub type zend_refcounted_h = _zend_refcounted_h;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted_h {
    pub refcount: uint32_t,
    pub u: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct utimbuf {
    pub actime: __time_t,
    pub modtime: __time_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dirent {
    pub d_ino: __ino_t,
    pub d_off: __off_t,
    pub d_reclen: ::core::ffi::c_ushort,
    pub d_type: ::core::ffi::c_uchar,
    pub d_name: [::core::ffi::c_char; 256],
}
pub type DIR = __dirstream;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ps_module_struct {
    pub s_name: *const ::core::ffi::c_char,
    pub s_open: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> zend_result,
    >,
    pub s_close: Option<
        unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> zend_result,
    >,
    pub s_read: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
    pub s_write: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
    pub s_destroy: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
        ) -> zend_result,
    >,
    pub s_gc: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            zend_long,
            *mut zend_long,
        ) -> zend_long,
    >,
    pub s_create_sid: Option<
        unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> *mut zend_string,
    >,
    pub s_validate_sid: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
        ) -> zend_result,
    >,
    pub s_update_timestamp: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
}
pub type ps_module = ps_module_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ps_files {
    pub last_key: *mut zend_string,
    pub basedir: *mut zend_string,
    pub dirdepth: size_t,
    pub st_size: size_t,
    pub filemode: ::core::ffi::c_int,
    pub fd: ::core::ffi::c_int,
}
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if 0 != 0 {
        if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_init(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len
        && php_zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || php_zend_type_core::value_is_nonzero(zend_string_equal_content(s1, s2) as ::core::ffi::c_int);
}
pub const PHP_DIR_SEPARATOR: ::core::ffi::c_int = '/' as i32;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const FD_CLOEXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const LOCK_EX: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const FILE_PREFIX: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"sess_\0")
};
#[no_mangle]
pub static mut ps_mod_files: ps_module = unsafe {
    ps_module_struct {
        s_name: b"files\0" as *const u8 as *const ::core::ffi::c_char,
        s_open: Some(
            ps_open_files
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                ) -> zend_result,
        ),
        s_close: Some(
            ps_close_files
                as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> zend_result,
        ),
        s_read: Some(
            ps_read_files
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                    *mut *mut zend_string,
                    zend_long,
                ) -> zend_result,
        ),
        s_write: Some(
            ps_write_files
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                    *mut zend_string,
                    zend_long,
                ) -> zend_result,
        ),
        s_destroy: Some(
            ps_delete_files
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                ) -> zend_result,
        ),
        s_gc: Some(
            ps_gc_files
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    zend_long,
                    *mut zend_long,
                ) -> zend_long,
        ),
        s_create_sid: Some(
            ps_create_sid_files
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                ) -> *mut zend_string,
        ),
        s_validate_sid: Some(
            ps_validate_sid_files
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                ) -> zend_result,
        ),
        s_update_timestamp: Some(
            ps_update_timestamp_files
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                    *mut zend_string,
                    zend_long,
                ) -> zend_result,
        ),
    }
};
unsafe extern "C" fn ps_files_path_create(
    mut buf: *mut ::core::ffi::c_char,
    mut buflen: size_t,
    mut data: *mut ps_files,
    mut key: *const zend_string,
) -> *mut ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_int = 0;
    let mut n: size_t = 0;
    if php_zend_type_core::ptr_is_absent(data.is_null()) || (*key).len <= (*data).dirdepth
        || buflen
            < (*(*data).basedir)
                .len
                .wrapping_add((2 as size_t).wrapping_mul((*data).dirdepth))
                .wrapping_add((*key).len)
                .wrapping_add(5 as size_t)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
                )
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    p = &raw const (*key).val as *const ::core::ffi::c_char;
    memcpy(
        buf as *mut ::core::ffi::c_void,
        &raw mut (*(*data).basedir).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*(*data).basedir).len,
    );
    n = (*(*data).basedir).len;
    let fresh0 = n;
    n = n.wrapping_add(1);
    *buf.offset(fresh0 as isize) = PHP_DIR_SEPARATOR as ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_int;
    while i < (*data).dirdepth as ::core::ffi::c_int {
        let fresh1 = p;
        p = p.offset(1);
        let fresh2 = n;
        n = n.wrapping_add(1);
        *buf.offset(fresh2 as isize) = *fresh1;
        let fresh3 = n;
        n = n.wrapping_add(1);
        *buf.offset(fresh3 as isize) = PHP_DIR_SEPARATOR as ::core::ffi::c_char;
        i += 1;
    }
    memcpy(
        buf.offset(n as isize) as *mut ::core::ffi::c_void,
        FILE_PREFIX.as_ptr() as *const ::core::ffi::c_void,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    n = (n as ::core::ffi::c_ulong)
        .wrapping_add(
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        buf.offset(n as isize) as *mut ::core::ffi::c_void,
        &raw const (*key).val as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*key).len,
    );
    n = n.wrapping_add((*key).len);
    *buf.offset(n as isize) = '\0' as i32 as ::core::ffi::c_char;
    return buf;
}
unsafe extern "C" fn ps_files_close(mut data: *mut ps_files) {
    if (*data).fd != -(1 as ::core::ffi::c_int) {
        close((*data).fd);
        (*data).fd = -(1 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn ps_files_open(mut data: *mut ps_files, mut key: *mut zend_string) {
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut sbuf: stat = stat {
        st_dev: 0 as __dev_t,
        st_ino: 0,
        st_nlink: 0,
        st_mode: 0,
        st_uid: 0,
        st_gid: 0,
        __pad0: 0,
        st_rdev: 0,
        st_size: 0,
        st_blksize: 0,
        st_blocks: 0,
        st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
        __glibc_reserved: [0; 3],
    };
    let mut ret: ::core::ffi::c_int = 0;
    if (*data).fd < 0 as ::core::ffi::c_int || php_zend_type_core::ptr_is_absent((*data).last_key.is_null())
        || !zend_string_equals(key, (*data).last_key)
    {
        if php_zend_type_core::ptr_is_present((*data).last_key.is_null()) {
            zend_string_release_ex((*data).last_key as *mut zend_string, false_0 != 0);
            (*data).last_key = ::core::ptr::null_mut::<zend_string>();
        }
        ps_files_close(data);
        if php_session_valid_key_ex(key) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Session ID is too long or contains illegal characters. Only the A-Z, a-z, 0-9, \"-\", and \",\" characters are allowed\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        if ps_files_path_create(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
                data,
                key,
            )
            .is_null()
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed to create session data file path. Too short session ID, invalid save_path or path length exceeds %d characters\0"
                    as *const u8 as *const ::core::ffi::c_char,
                MAXPATHLEN,
            );
            return;
        }
        (*data).last_key = zend_string_copy(key as *mut zend_string) as *mut zend_string;
        (*data).fd = open(
            &raw mut buf as *mut ::core::ffi::c_char,
            0o100 as ::core::ffi::c_int | 0o2 as ::core::ffi::c_int
                | 0 as ::core::ffi::c_int | 0o400000 as ::core::ffi::c_int,
            (*data).filemode,
        );
        if (*data).fd != -(1 as ::core::ffi::c_int) {
            if fstat((*data).fd, &raw mut sbuf) != 0
                || php_zend_type_core::value_is_nonzero(sbuf.st_uid) && sbuf.st_uid != getuid()
                    && sbuf.st_uid != geteuid() && php_zend_type_core::value_is_nonzero(getuid())
            {
                close((*data).fd);
                (*data).fd = -(1 as ::core::ffi::c_int);
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Session data file is not created by your uid\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            loop {
                ret = flock((*data).fd, LOCK_EX);
                if !(ret == -(1 as ::core::ffi::c_int) && *__errno_location() == EINTR) {
                    break;
                }
            }
            if fcntl((*data).fd, F_SETFD, FD_CLOEXEC) != 0 {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"fcntl(%d, F_SETFD, FD_CLOEXEC) failed: %s (%d)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*data).fd,
                    strerror(*__errno_location()),
                    *__errno_location(),
                );
            }
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"open(%s, O_RDWR) failed: %s (%d)\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
                strerror(*__errno_location()),
                *__errno_location(),
            );
        }
    }
}
unsafe extern "C" fn ps_files_write(
    mut data: *mut ps_files,
    mut key: *mut zend_string,
    mut val: *mut zend_string,
) -> zend_result {
    let mut n: size_t = 0 as size_t;
    ps_files_open(data, key);
    if (*data).fd < 0 as ::core::ffi::c_int {
        return FAILURE;
    }
    if ftruncate((*data).fd, 0 as __off_t) != 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"ftruncate() failed: %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
        return FAILURE;
    }
    n = pwrite(
        (*data).fd,
        &raw mut (*val).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*val).len,
        0 as __off_t,
    ) as size_t;
    if n != (*val).len {
        if n == -(1 as ::core::ffi::c_int) as size_t {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Write failed: %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
                *__errno_location(),
            );
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Write wrote less bytes than requested\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn ps_files_cleanup_dir(
    mut dirname: *const zend_string,
    mut maxlifetime: zend_long,
) -> ::core::ffi::c_int {
    let mut dir: *mut DIR = ::core::ptr::null_mut::<DIR>();
    let mut entry: *mut dirent = ::core::ptr::null_mut::<dirent>();
    let mut sbuf: zend_stat_t = stat {
        st_dev: 0 as __dev_t,
        st_ino: 0,
        st_nlink: 0,
        st_mode: 0,
        st_uid: 0,
        st_gid: 0,
        __pad0: 0,
        st_rdev: 0,
        st_size: 0,
        st_blksize: 0,
        st_blocks: 0,
        st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
        __glibc_reserved: [0; 3],
    };
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut now: time_t = 0;
    let mut nrdels: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    dir = opendir(&raw const (*dirname).val as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(dir.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"ps_files_cleanup_dir: opendir(%s) failed: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw const (*dirname).val as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
        return -(1 as ::core::ffi::c_int);
    }
    time(&raw mut now);
    if (*dirname).len >= MAXPATHLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"ps_files_cleanup_dir: dirname(%s) is too long\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw const (*dirname).val as *const ::core::ffi::c_char,
        );
        closedir(dir);
        return -(1 as ::core::ffi::c_int);
    }
    memcpy(
        &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw const (*dirname).val as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*dirname).len,
    );
    buf[(*dirname).len as usize] = PHP_DIR_SEPARATOR as ::core::ffi::c_char;
    loop {
        entry = readdir(dir);
        if php_zend_type_core::ptr_is_absent(entry.is_null()) {
            break;
        }
        if strncmp(
            &raw mut (*entry).d_name as *mut ::core::ffi::c_char,
            FILE_PREFIX.as_ptr(),
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
        {
            let mut entry_len: size_t = strlen(
                &raw mut (*entry).d_name as *mut ::core::ffi::c_char,
            );
            if entry_len.wrapping_add((*dirname).len).wrapping_add(2 as size_t)
                < MAXPATHLEN as size_t
            {
                memcpy(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset((*dirname).len as isize)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_void,
                    &raw mut (*entry).d_name as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    entry_len,
                );
                buf[(*dirname).len.wrapping_add(entry_len).wrapping_add(1 as size_t)
                    as usize] = '\0' as i32 as ::core::ffi::c_char;
                if stat(&raw mut buf as *mut ::core::ffi::c_char, &raw mut sbuf)
                    == 0 as ::core::ffi::c_int
                    && now as zend_long - sbuf.st_mtim.tv_sec as zend_long > maxlifetime
                {
                    unlink(&raw mut buf as *mut ::core::ffi::c_char);
                    nrdels += 1;
                }
            }
        }
    }
    closedir(dir);
    return nrdels;
}
unsafe extern "C" fn ps_files_key_exists(
    mut data: *mut ps_files,
    mut key: *const zend_string,
) -> zend_result {
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut sbuf: zend_stat_t = stat {
        st_dev: 0 as __dev_t,
        st_ino: 0,
        st_nlink: 0,
        st_mode: 0,
        st_uid: 0,
        st_gid: 0,
        __pad0: 0,
        st_rdev: 0,
        st_size: 0,
        st_blksize: 0,
        st_blocks: 0,
        st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
        __glibc_reserved: [0; 3],
    };
    if php_zend_type_core::ptr_is_absent(key.is_null())
        || ps_files_path_create(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
                data,
                key,
            )
            .is_null()
    {
        return FAILURE;
    }
    if stat(&raw mut buf as *mut ::core::ffi::c_char, &raw mut sbuf) != 0 {
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_open_files(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut save_path: *const ::core::ffi::c_char,
    mut session_name: *const ::core::ffi::c_char,
) -> zend_result {
    let mut data: *mut ps_files = ::core::ptr::null_mut::<ps_files>();
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut last: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut argv: [*const ::core::ffi::c_char; 3] = [::core::ptr::null::<
        ::core::ffi::c_char,
    >(); 3];
    let mut argc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut dirdepth: size_t = 0 as size_t;
    let mut filemode: ::core::ffi::c_int = 0o600 as ::core::ffi::c_int;
    if *save_path as ::core::ffi::c_int == '\0' as i32 {
        save_path = php_get_temporary_directory();
        if php_check_open_basedir(save_path) != 0 {
            return FAILURE;
        }
    }
    last = save_path;
    p = strchr(save_path, ';' as i32);
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        let fresh4 = argc;
        argc = argc + 1;
        argv[fresh4 as usize] = last;
        p = p.offset(1);
        last = p;
        p = strchr(p, ';' as i32);
        if argc > 1 as ::core::ffi::c_int {
            break;
        }
    }
    let fresh5 = argc;
    argc = argc + 1;
    argv[fresh5 as usize] = last;
    if argc > 1 as ::core::ffi::c_int {
        *__errno_location() = 0 as ::core::ffi::c_int;
        dirdepth = strtoll(
            argv[0 as ::core::ffi::c_int as usize],
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as size_t;
        if *__errno_location() == ERANGE {
            zend_error(
                E_WARNING,
                b"The first parameter in session.save_path is invalid\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
    }
    if argc > 2 as ::core::ffi::c_int {
        *__errno_location() = 0 as ::core::ffi::c_int;
        filemode = strtoll(
            argv[1 as ::core::ffi::c_int as usize],
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            8 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
        if *__errno_location() == ERANGE || filemode < 0 as ::core::ffi::c_int
            || filemode > 0o7777 as ::core::ffi::c_int
        {
            zend_error(
                E_WARNING,
                b"The second parameter in session.save_path is invalid\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
    }
    save_path = argv[(argc - 1 as ::core::ffi::c_int) as usize];
    data = _ecalloc(1 as size_t, ::core::mem::size_of::<ps_files>() as size_t)
        as *mut ps_files;
    (*data).fd = -(1 as ::core::ffi::c_int);
    (*data).dirdepth = dirdepth;
    (*data).filemode = filemode;
    (*data).basedir = zend_string_init(save_path, strlen(save_path), false_0 != 0)
        as *mut zend_string;
    if php_zend_type_core::ptr_is_present((*mod_data).is_null()) {
        ps_close_files(mod_data);
    }
    *mod_data = data as *mut ::core::ffi::c_void;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_close_files(
    mut mod_data: *mut *mut ::core::ffi::c_void,
) -> zend_result {
    let mut data: *mut ps_files = *mod_data as *mut ps_files;
    ps_files_close(data);
    if php_zend_type_core::ptr_is_present((*data).last_key.is_null()) {
        zend_string_release_ex((*data).last_key as *mut zend_string, false_0 != 0);
        (*data).last_key = ::core::ptr::null_mut::<zend_string>();
    }
    zend_string_release_ex((*data).basedir as *mut zend_string, false_0 != 0);
    _efree(data as *mut ::core::ffi::c_void);
    *mod_data = ::core::ptr::null_mut::<::core::ffi::c_void>();
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_read_files(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
    mut val: *mut *mut zend_string,
    mut maxlifetime: zend_long,
) -> zend_result {
    let mut n: zend_long = 0 as zend_long;
    let mut sbuf: zend_stat_t = stat {
        st_dev: 0 as __dev_t,
        st_ino: 0,
        st_nlink: 0,
        st_mode: 0,
        st_uid: 0,
        st_gid: 0,
        __pad0: 0,
        st_rdev: 0,
        st_size: 0,
        st_blksize: 0,
        st_blocks: 0,
        st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
        __glibc_reserved: [0; 3],
    };
    let mut data: *mut ps_files = *mod_data as *mut ps_files;
    ps_files_open(data, key);
    if (*data).fd < 0 as ::core::ffi::c_int {
        return FAILURE;
    }
    if fstat((*data).fd, &raw mut sbuf) != 0 {
        return FAILURE;
    }
    (*data).st_size = sbuf.st_size as size_t;
    if php_zend_type_core::value_is_zero(sbuf.st_size) {
        *val = zend_empty_string as *mut zend_string;
        return SUCCESS;
    }
    *val = zend_string_alloc(sbuf.st_size as size_t, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    n = pread(
        (*data).fd,
        &raw mut (**val).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        (**val).len,
        0 as __off_t,
    ) as zend_long;
    if n != sbuf.st_size as zend_long {
        if n == -(1 as ::core::ffi::c_int) as zend_long {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Read failed: %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
                *__errno_location(),
            );
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Read returned less bytes than requested\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        zend_string_release_ex(*val, 0 as ::core::ffi::c_int != 0);
        *val = zend_empty_string as *mut zend_string;
        return FAILURE;
    }
    *(&raw mut (**val).val as *mut ::core::ffi::c_char).offset((**val).len as isize) = '\0'
        as i32 as ::core::ffi::c_char;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_write_files(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
    mut val: *mut zend_string,
    mut maxlifetime: zend_long,
) -> zend_result {
    let mut data: *mut ps_files = *mod_data as *mut ps_files;
    return ps_files_write(data, key, val);
}
#[no_mangle]
pub unsafe extern "C" fn ps_update_timestamp_files(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
    mut val: *mut zend_string,
    mut maxlifetime: zend_long,
) -> zend_result {
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut ret: ::core::ffi::c_int = 0;
    let mut data: *mut ps_files = *mod_data as *mut ps_files;
    if ps_files_path_create(
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
            data,
            key,
        )
        .is_null()
    {
        return FAILURE;
    }
    ret = utime(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::ptr::null::<utimbuf>(),
    );
    if ret == -(1 as ::core::ffi::c_int) {
        return ps_files_write(data, key, val);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_delete_files(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
) -> zend_result {
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut data: *mut ps_files = *mod_data as *mut ps_files;
    if ps_files_path_create(
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
            data,
            key,
        )
        .is_null()
    {
        return FAILURE;
    }
    if (*data).fd != -(1 as ::core::ffi::c_int) {
        ps_files_close(data);
        if unlink(&raw mut buf as *mut ::core::ffi::c_char) == -(1 as ::core::ffi::c_int)
        {
            if access(&raw mut buf as *mut ::core::ffi::c_char, 0 as ::core::ffi::c_int)
                == 0
            {
                return FAILURE;
            }
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_gc_files(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut maxlifetime: zend_long,
    mut nrdels: *mut zend_long,
) -> zend_long {
    let mut data: *mut ps_files = *mod_data as *mut ps_files;
    if php_zend_type_core::value_is_zero((*data).dirdepth) {
        *nrdels = ps_files_cleanup_dir((*data).basedir, maxlifetime) as zend_long;
    } else {
        *nrdels = -(1 as ::core::ffi::c_int) as zend_long;
    }
    return *nrdels;
}
#[no_mangle]
pub unsafe extern "C" fn ps_create_sid_files(
    mut mod_data: *mut *mut ::core::ffi::c_void,
) -> *mut zend_string {
    let mut sid: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut maxfail: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
    let mut data: *mut ps_files = *mod_data as *mut ps_files;
    loop {
        sid = php_session_create_id(&raw mut data as *mut *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_absent(sid.is_null()) {
            maxfail -= 1;
            if maxfail < 0 as ::core::ffi::c_int {
                return ::core::ptr::null_mut::<zend_string>();
            }
        } else if php_zend_type_core::ptr_is_present(data.is_null())
            && ps_files_key_exists(data, sid) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
        {
            zend_string_release_ex(
                sid as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            sid = ::core::ptr::null_mut::<zend_string>();
            maxfail -= 1;
            if maxfail < 0 as ::core::ffi::c_int {
                return ::core::ptr::null_mut::<zend_string>();
            }
        }
        if php_zend_type_core::ptr_is_present(sid.is_null()) {
            break;
        }
    }
    return sid;
}
#[no_mangle]
pub unsafe extern "C" fn ps_validate_sid_files(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
) -> zend_result {
    let mut data: *mut ps_files = *mod_data as *mut ps_files;
    return ps_files_key_exists(data, key);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
