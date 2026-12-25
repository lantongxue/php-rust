extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn lseek(
        __fd: ::core::ffi::c_int,
        __offset: __off_t,
        __whence: ::core::ffi::c_int,
    ) -> __off_t;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    fn fstat(__fd: ::core::ffi::c_int, __buf: *mut stat) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __int64_t = i64;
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
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type uintptr_t = usize;
pub type zend_off_t = int64_t;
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
pub struct buffer {
    pub fd: ::core::ffi::c_int,
    pub st: zend_stat_t,
    pub fbuf: *const ::core::ffi::c_void,
    pub flen: size_t,
    pub eoff: zend_off_t,
    pub ebuf: *mut ::core::ffi::c_void,
    pub elen: size_t,
}
pub const FILE_BADSIZE: size_t = !(0 as ::core::ffi::c_ulong) as size_t;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[used]
static mut rcsid: [::core::ffi::c_char; 62] = unsafe {
    ::core::mem::transmute::<
        [u8; 62],
        [::core::ffi::c_char; 62],
    >(*b"@(#)$File: buffer.c,v 1.13 2023/07/02 12:48:39 christos Exp $\0")
};
#[no_mangle]
pub unsafe extern "C" fn buffer_init(
    mut b: *mut buffer,
    mut fd: ::core::ffi::c_int,
    mut st: *const zend_stat_t,
    mut data: *const ::core::ffi::c_void,
    mut len: size_t,
) {
    (*b).fd = fd;
    if php_zend_type_core::ptr_is_present(st.is_null()) {
        memcpy(
            &raw mut (*b).st as *mut ::core::ffi::c_void,
            st as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_stat_t>() as size_t,
        );
    } else if (*b).fd == -(1 as ::core::ffi::c_int)
        || fstat((*b).fd, &raw mut (*b).st) == -(1 as ::core::ffi::c_int)
    {
        memset(
            &raw mut (*b).st as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_stat_t>() as size_t,
        );
    }
    (*b).fbuf = data;
    (*b).flen = len;
    (*b).eoff = 0 as zend_off_t;
    (*b).ebuf = NULL;
    (*b).elen = 0 as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn buffer_fini(mut b: *mut buffer) {
    _efree((*b).ebuf);
    (*b).ebuf = NULL;
    (*b).elen = 0 as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn buffer_fill(mut bb: *const buffer) -> ::core::ffi::c_int {
    let mut b: *mut buffer = bb as uintptr_t as *mut buffer;
    if php_zend_type_core::value_is_nonzero((*b).elen) {
        return if (*b).elen == FILE_BADSIZE {
            -(1 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        };
    }
    if (*b).st.st_mode & __S_IFMT as __mode_t == 0o100000 as __mode_t {
        (*b).elen = if ((*b).st.st_size as size_t) < (*b).flen {
            (*b).st.st_size as size_t
        } else {
            (*b).flen
        };
        if php_zend_type_core::value_is_zero((*b).elen) {
            _efree((*b).ebuf);
            (*b).ebuf = NULL;
            return 0 as ::core::ffi::c_int;
        }
        (*b).ebuf = if 0 != 0 {
            if (*b).elen <= 8 as size_t {
                _emalloc_8()
            } else if (*b).elen <= 16 as size_t {
                _emalloc_16()
            } else if (*b).elen <= 24 as size_t {
                _emalloc_24()
            } else if (*b).elen <= 32 as size_t {
                _emalloc_32()
            } else if (*b).elen <= 40 as size_t {
                _emalloc_40()
            } else if (*b).elen <= 48 as size_t {
                _emalloc_48()
            } else if (*b).elen <= 56 as size_t {
                _emalloc_56()
            } else if (*b).elen <= 64 as size_t {
                _emalloc_64()
            } else if (*b).elen <= 80 as size_t {
                _emalloc_80()
            } else if (*b).elen <= 96 as size_t {
                _emalloc_96()
            } else if (*b).elen <= 112 as size_t {
                _emalloc_112()
            } else if (*b).elen <= 128 as size_t {
                _emalloc_128()
            } else if (*b).elen <= 160 as size_t {
                _emalloc_160()
            } else if (*b).elen <= 192 as size_t {
                _emalloc_192()
            } else if (*b).elen <= 224 as size_t {
                _emalloc_224()
            } else if (*b).elen <= 256 as size_t {
                _emalloc_256()
            } else if (*b).elen <= 320 as size_t {
                _emalloc_320()
            } else if (*b).elen <= 384 as size_t {
                _emalloc_384()
            } else if (*b).elen <= 448 as size_t {
                _emalloc_448()
            } else if (*b).elen <= 512 as size_t {
                _emalloc_512()
            } else if (*b).elen <= 640 as size_t {
                _emalloc_640()
            } else if (*b).elen <= 768 as size_t {
                _emalloc_768()
            } else if (*b).elen <= 896 as size_t {
                _emalloc_896()
            } else if (*b).elen <= 1024 as size_t {
                _emalloc_1024()
            } else if (*b).elen <= 1280 as size_t {
                _emalloc_1280()
            } else if (*b).elen <= 1536 as size_t {
                _emalloc_1536()
            } else if (*b).elen <= 1792 as size_t {
                _emalloc_1792()
            } else if (*b).elen <= 2048 as size_t {
                _emalloc_2048()
            } else if (*b).elen <= 2560 as size_t {
                _emalloc_2560()
            } else if (*b).elen <= 3072 as size_t {
                _emalloc_3072()
            } else if (*b).elen <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large((*b).elen)
            } else {
                _emalloc_huge((*b).elen)
            }
        } else {
            _emalloc((*b).elen)
        };
        if php_zend_type_core::ptr_is_present((*b).ebuf.is_null()) {
            (*b).eoff = ((*b).st.st_size as size_t).wrapping_sub((*b).elen)
                as zend_off_t;
            if lseek((*b).fd, (*b).eoff as __off_t, SEEK_SET) as zend_off_t
                == -(1 as ::core::ffi::c_int) as zend_off_t
                || read((*b).fd, (*b).ebuf, (*b).elen) != (*b).elen as ssize_t
            {
                _efree((*b).ebuf);
                (*b).ebuf = NULL;
            } else {
                return 0 as ::core::ffi::c_int
            }
        }
    }
    (*b).elen = FILE_BADSIZE;
    return -(1 as ::core::ffi::c_int);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
