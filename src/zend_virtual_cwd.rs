// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct __dirstream {
    _private: [u8; 0],
}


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

extern "C" {
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn lstat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn chmod(__file: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;
    fn mkdir(__path: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn rename(
        __old: *const ::core::ffi::c_char,
        __new: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn popen(
        __command: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn creat(__file: *const ::core::ffi::c_char, __mode: mode_t) -> ::core::ffi::c_int;
    fn time(__timer: *mut time_t) -> time_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn access(__name: *const ::core::ffi::c_char, __type: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    fn chown(
        __file: *const ::core::ffi::c_char,
        __owner: __uid_t,
        __group: __gid_t,
    ) -> ::core::ffi::c_int;
    fn lchown(
        __file: *const ::core::ffi::c_char,
        __owner: __uid_t,
        __group: __gid_t,
    ) -> ::core::ffi::c_int;
    fn getcwd(__buf: *mut ::core::ffi::c_char, __size: size_t) -> *mut ::core::ffi::c_char;
    fn readlink(
        __path: *const ::core::ffi::c_char,
        __buf: *mut ::core::ffi::c_char,
        __len: size_t,
    ) -> ssize_t;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn rmdir(__path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn opendir(__name: *const ::core::ffi::c_char) -> *mut DIR;
    fn utime(
        __file: *const ::core::ffi::c_char,
        __file_times: *const utimbuf,
    ) -> ::core::ffi::c_int;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type __uint8_t = u8;
pub type __uint16_t = u16;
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
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type mode_t = __mode_t;
pub type uid_t = __uid_t;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type size_t = usize;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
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
pub type __gnuc_va_list = __builtin_va_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type va_list = __gnuc_va_list;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct utimbuf {
    pub actime: __time_t,
    pub modtime: __time_t,
}
pub type DIR = __dirstream;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _cwd_state {
    pub cwd: *mut ::core::ffi::c_char,
    pub cwd_length: size_t,
}
pub type cwd_state = _cwd_state;
pub type verify_path_func = Option<unsafe extern "C" fn(*const cwd_state) -> ::core::ffi::c_int>;
pub type virtual_cwd_globals = _virtual_cwd_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _virtual_cwd_globals {
    pub cwd: cwd_state,
    pub realpath_cache_size: zend_long,
    pub realpath_cache_size_limit: zend_long,
    pub realpath_cache_ttl: zend_long,
    pub realpath_cache: [*mut realpath_cache_bucket; 1024],
}
pub type realpath_cache_bucket = _realpath_cache_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _realpath_cache_bucket {
    pub key: zend_ulong,
    pub path: *mut ::core::ffi::c_char,
    pub realpath: *mut ::core::ffi::c_char,
    pub next: *mut _realpath_cache_bucket,
    pub expires: time_t,
    pub path_len: uint16_t,
    pub realpath_len: uint16_t,
    pub is_dir: u8,
    pub c2rust_padding: [u8; 3],
}
pub const O_CREAT: ::core::ffi::c_int = 0o100 as ::core::ffi::c_int;
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const CWD_EXPAND: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const CWD_FILEPATH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const CWD_REALPATH: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const REALPATH_CACHE_TTL: ::core::ffi::c_int =
    2 as ::core::ffi::c_int * 60 as ::core::ffi::c_int;
pub const REALPATH_CACHE_SIZE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut cwd_globals: virtual_cwd_globals = _virtual_cwd_globals {
    cwd: _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    },
    realpath_cache_size: 0,
    realpath_cache_size_limit: 0,
    realpath_cache_ttl: 0,
    realpath_cache: [::core::ptr::null::<realpath_cache_bucket>() as *mut realpath_cache_bucket;
        1024],
};
static mut main_cwd_state: cwd_state = _cwd_state {
    cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    cwd_length: 0,
};
unsafe extern "C" fn php_is_dir_ok(mut state: *const cwd_state) -> ::core::ffi::c_int {
    let mut buf: zend_stat_t = stat {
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
        st_atim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_mtim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_ctim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        __glibc_reserved: [0; 3],
    };
    if stat((*state).cwd, &raw mut buf) == 0 as ::core::ffi::c_int
        && buf.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_is_file_ok(mut state: *const cwd_state) -> ::core::ffi::c_int {
    let mut buf: zend_stat_t = stat {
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
        st_atim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_mtim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_ctim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        __glibc_reserved: [0; 3],
    };
    if stat((*state).cwd, &raw mut buf) == 0 as ::core::ffi::c_int
        && buf.st_mode & __S_IFMT as __mode_t == 0o100000 as __mode_t
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn cwd_globals_ctor(mut cwd_g: *mut virtual_cwd_globals) {
    (*cwd_g).cwd.cwd_length = main_cwd_state.cwd_length;
    (*cwd_g).cwd.cwd = (if 0 != 0 {
        if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(main_cwd_state.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(main_cwd_state.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(main_cwd_state.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        (*cwd_g).cwd.cwd as *mut ::core::ffi::c_void,
        main_cwd_state.cwd as *const ::core::ffi::c_void,
        main_cwd_state.cwd_length.wrapping_add(1 as size_t),
    );
    (*cwd_g).realpath_cache_size = 0 as zend_long;
    (*cwd_g).realpath_cache_size_limit = REALPATH_CACHE_SIZE as zend_long;
    (*cwd_g).realpath_cache_ttl = REALPATH_CACHE_TTL as zend_long;
    memset(
        &raw mut (*cwd_g).realpath_cache as *mut *mut realpath_cache_bucket
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[*mut realpath_cache_bucket; 1024]>() as size_t,
    );
}
unsafe extern "C" fn realpath_cache_clean_helper(
    mut max_entries: uint32_t,
    mut cache: *mut *mut realpath_cache_bucket,
    mut cache_size: *mut zend_long,
) {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < max_entries {
        let mut p: *mut realpath_cache_bucket = *cache.offset(i as isize);
        while !p.is_null() {
            let mut r: *mut realpath_cache_bucket = p;
            p = (*p).next as *mut realpath_cache_bucket;
            free(r as *mut ::core::ffi::c_void);
        }
        let ref mut fresh0 = *cache.offset(i as isize);
        *fresh0 = ::core::ptr::null_mut::<realpath_cache_bucket>();
        i = i.wrapping_add(1);
    }
    *cache_size = 0 as zend_long;
}
unsafe extern "C" fn cwd_globals_dtor(mut cwd_g: *mut virtual_cwd_globals) {
    realpath_cache_clean_helper(
        (::core::mem::size_of::<[*mut realpath_cache_bucket; 1024]>() as usize)
            .wrapping_div(::core::mem::size_of::<*mut realpath_cache_bucket>() as usize)
            as uint32_t,
        &raw mut (*cwd_g).realpath_cache as *mut *mut realpath_cache_bucket,
        &raw mut (*cwd_g).realpath_cache_size,
    );
}
#[no_mangle]
pub unsafe extern "C" fn virtual_cwd_main_cwd_init(mut reinit: uint8_t) {
    let mut cwd: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut result: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if reinit != 0 {
        free(main_cwd_state.cwd as *mut ::core::ffi::c_void);
    }
    result = getcwd(
        &raw mut cwd as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
    );
    if result.is_null() {
        cwd[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    main_cwd_state.cwd_length = strlen(&raw mut cwd as *mut ::core::ffi::c_char);
    main_cwd_state.cwd = strdup(&raw mut cwd as *mut ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn virtual_cwd_startup() {
    virtual_cwd_main_cwd_init(0 as uint8_t);
    cwd_globals_ctor(&raw mut cwd_globals);
}
#[no_mangle]
pub unsafe extern "C" fn virtual_cwd_shutdown() {
    cwd_globals_dtor(&raw mut cwd_globals);
    free(main_cwd_state.cwd as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn virtual_cwd_activate() {
    if cwd_globals.cwd.cwd.is_null() {
        cwd_globals.cwd.cwd_length = main_cwd_state.cwd_length;
        cwd_globals.cwd.cwd = (if 0 != 0 {
            if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if main_cwd_state.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(main_cwd_state.cwd_length.wrapping_add(1 as size_t))
            } else {
                _emalloc_huge(main_cwd_state.cwd_length.wrapping_add(1 as size_t))
            }
        } else {
            _emalloc(main_cwd_state.cwd_length.wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char;
        memcpy(
            cwd_globals.cwd.cwd as *mut ::core::ffi::c_void,
            main_cwd_state.cwd as *const ::core::ffi::c_void,
            main_cwd_state.cwd_length.wrapping_add(1 as size_t),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn virtual_cwd_deactivate() {
    if !cwd_globals.cwd.cwd.is_null() {
        _efree(cwd_globals.cwd.cwd as *mut ::core::ffi::c_void);
        cwd_globals.cwd.cwd_length = 0 as size_t;
        cwd_globals.cwd.cwd = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn virtual_getcwd_ex(mut length: *mut size_t) -> *mut ::core::ffi::c_char {
    let mut state: *mut cwd_state = ::core::ptr::null_mut::<cwd_state>();
    state = &raw mut cwd_globals.cwd;
    if (*state).cwd_length == 0 as size_t {
        let mut retval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *length = 1 as size_t;
        retval = (if 0 != 0 {
            if 2 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if 2 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if 2 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if 2 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if 2 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if 2 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if 2 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if 2 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if 2 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if 2 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if 2 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if 2 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if 2 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if 2 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if 2 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if 2 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if 2 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if 2 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if 2 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if 2 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if 2 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if 2 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if 2 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if 2 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if 2 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if 2 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if 2 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if 2 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if 2 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if 2 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if 2 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(2 as size_t)
            } else {
                _emalloc_huge(2 as size_t)
            }
        } else {
            _emalloc(2 as size_t)
        }) as *mut ::core::ffi::c_char;
        *retval.offset(0 as ::core::ffi::c_int as isize) = DEFAULT_SLASH as ::core::ffi::c_char;
        *retval.offset(1 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
        return retval;
    }
    if (*state).cwd.is_null() {
        *length = 0 as size_t;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    *length = (*state).cwd_length;
    return _estrdup((*state).cwd);
}
#[no_mangle]
pub unsafe extern "C" fn virtual_getcwd(
    mut buf: *mut ::core::ffi::c_char,
    mut size: size_t,
) -> *mut ::core::ffi::c_char {
    let mut length: size_t = 0;
    let mut cwd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    cwd = virtual_getcwd_ex(&raw mut length);
    if buf.is_null() {
        return cwd;
    }
    if length > size.wrapping_sub(1 as size_t) {
        _efree(cwd as *mut ::core::ffi::c_void);
        *__errno_location() = ERANGE;
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if cwd.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    memcpy(
        buf as *mut ::core::ffi::c_void,
        cwd as *const ::core::ffi::c_void,
        length.wrapping_add(1 as size_t),
    );
    _efree(cwd as *mut ::core::ffi::c_void);
    return buf;
}
#[inline]
unsafe extern "C" fn realpath_cache_key(
    mut path: *const ::core::ffi::c_char,
    mut path_len: size_t,
) -> zend_ulong {
    let mut h: zend_ulong = 0;
    let mut e: *const ::core::ffi::c_char = path.offset(path_len as isize);
    h = 2166136261 as ::core::ffi::c_ulong as zend_ulong;
    while path < e {
        h = (h as ::core::ffi::c_ulong).wrapping_mul(16777619 as ::core::ffi::c_ulong) as zend_ulong
            as zend_ulong;
        let fresh6 = path;
        path = path.offset(1);
        h ^= *fresh6 as zend_ulong;
    }
    return h;
}
#[no_mangle]
pub unsafe extern "C" fn realpath_cache_clean() {
    realpath_cache_clean_helper(
        (::core::mem::size_of::<[*mut realpath_cache_bucket; 1024]>() as usize)
            .wrapping_div(::core::mem::size_of::<*mut realpath_cache_bucket>() as usize)
            as uint32_t,
        &raw mut cwd_globals.realpath_cache as *mut *mut realpath_cache_bucket,
        &raw mut cwd_globals.realpath_cache_size,
    );
}
#[no_mangle]
pub unsafe extern "C" fn realpath_cache_del(
    mut path: *const ::core::ffi::c_char,
    mut path_len: size_t,
) {
    let mut key: zend_ulong = realpath_cache_key(path, path_len);
    let mut n: zend_ulong = key.wrapping_rem(
        (::core::mem::size_of::<[*mut realpath_cache_bucket; 1024]>() as zend_ulong)
            .wrapping_div(::core::mem::size_of::<*mut realpath_cache_bucket>() as zend_ulong),
    );
    let mut bucket: *mut *mut realpath_cache_bucket =
        (&raw mut cwd_globals.realpath_cache as *mut *mut realpath_cache_bucket).offset(n as isize)
            as *mut *mut realpath_cache_bucket;
    while !(*bucket).is_null() {
        if key == (**bucket).key
            && path_len == (**bucket).path_len as size_t
            && memcmp(
                path as *const ::core::ffi::c_void,
                (**bucket).path as *const ::core::ffi::c_void,
                path_len,
            ) == 0 as ::core::ffi::c_int
        {
            let mut r: *mut realpath_cache_bucket = *bucket;
            *bucket = (**bucket).next as *mut realpath_cache_bucket;
            if (*r).path == (*r).realpath {
                cwd_globals.realpath_cache_size =
                    (cwd_globals.realpath_cache_size as ::core::ffi::c_ulong).wrapping_sub(
                        (::core::mem::size_of::<realpath_cache_bucket>() as usize)
                            .wrapping_add((*r).path_len as usize)
                            .wrapping_add(1 as usize)
                            as ::core::ffi::c_ulong,
                    ) as zend_long as zend_long;
            } else {
                cwd_globals.realpath_cache_size =
                    (cwd_globals.realpath_cache_size as ::core::ffi::c_ulong).wrapping_sub(
                        (::core::mem::size_of::<realpath_cache_bucket>() as usize)
                            .wrapping_add((*r).path_len as usize)
                            .wrapping_add(1 as usize)
                            .wrapping_add((*r).realpath_len as usize)
                            .wrapping_add(1 as usize)
                            as ::core::ffi::c_ulong,
                    ) as zend_long as zend_long;
            }
            free(r as *mut ::core::ffi::c_void);
            return;
        } else {
            bucket = &raw mut (**bucket).next as *mut *mut realpath_cache_bucket;
        }
    }
}
#[inline]
unsafe extern "C" fn realpath_cache_add(
    mut path: *const ::core::ffi::c_char,
    mut path_len: size_t,
    mut realpath: *const ::core::ffi::c_char,
    mut realpath_len: size_t,
    mut is_dir: ::core::ffi::c_int,
    mut t: time_t,
) {
    let mut size: zend_long = (::core::mem::size_of::<realpath_cache_bucket>() as usize)
        .wrapping_add(path_len as usize)
        .wrapping_add(1 as usize) as zend_long;
    let mut same: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if realpath_len != path_len
        || memcmp(
            path as *const ::core::ffi::c_void,
            realpath as *const ::core::ffi::c_void,
            path_len,
        ) != 0 as ::core::ffi::c_int
    {
        size = (size as size_t).wrapping_add(realpath_len.wrapping_add(1 as size_t)) as zend_long
            as zend_long;
        same = 0 as ::core::ffi::c_int;
    }
    if cwd_globals.realpath_cache_size + size <= cwd_globals.realpath_cache_size_limit {
        let mut bucket: *mut realpath_cache_bucket =
            malloc(size as size_t) as *mut realpath_cache_bucket;
        let mut n: zend_ulong = 0;
        if bucket.is_null() {
            return;
        }
        (*bucket).key = realpath_cache_key(path, path_len);
        (*bucket).path = (bucket as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<realpath_cache_bucket>() as usize as isize);
        memcpy(
            (*bucket).path as *mut ::core::ffi::c_void,
            path as *const ::core::ffi::c_void,
            path_len.wrapping_add(1 as size_t),
        );
        (*bucket).path_len = path_len as uint16_t;
        if same != 0 {
            (*bucket).realpath = (*bucket).path;
        } else {
            (*bucket).realpath = (*bucket)
                .path
                .offset(path_len.wrapping_add(1 as size_t) as isize);
            memcpy(
                (*bucket).realpath as *mut ::core::ffi::c_void,
                realpath as *const ::core::ffi::c_void,
                realpath_len.wrapping_add(1 as size_t),
            );
        }
        (*bucket).realpath_len = realpath_len as uint16_t;
        (*bucket).is_dir = (is_dir > 0 as ::core::ffi::c_int) as uint8_t;
        (*bucket).expires = (t as zend_long + cwd_globals.realpath_cache_ttl) as time_t;
        n = (*bucket).key.wrapping_rem(
            (::core::mem::size_of::<[*mut realpath_cache_bucket; 1024]>() as zend_ulong)
                .wrapping_div(::core::mem::size_of::<*mut realpath_cache_bucket>() as zend_ulong),
        );
        (*bucket).next = cwd_globals.realpath_cache[n as usize] as *mut _realpath_cache_bucket;
        cwd_globals.realpath_cache[n as usize] = bucket;
        cwd_globals.realpath_cache_size += size;
    }
}
#[inline]
unsafe extern "C" fn realpath_cache_find(
    mut path: *const ::core::ffi::c_char,
    mut path_len: size_t,
    mut t: time_t,
) -> *mut realpath_cache_bucket {
    let mut key: zend_ulong = realpath_cache_key(path, path_len);
    let mut n: zend_ulong = key.wrapping_rem(
        (::core::mem::size_of::<[*mut realpath_cache_bucket; 1024]>() as zend_ulong)
            .wrapping_div(::core::mem::size_of::<*mut realpath_cache_bucket>() as zend_ulong),
    );
    let mut bucket: *mut *mut realpath_cache_bucket =
        (&raw mut cwd_globals.realpath_cache as *mut *mut realpath_cache_bucket).offset(n as isize)
            as *mut *mut realpath_cache_bucket;
    while !(*bucket).is_null() {
        if cwd_globals.realpath_cache_ttl != 0 && (**bucket).expires < t {
            let mut r: *mut realpath_cache_bucket = *bucket;
            *bucket = (**bucket).next as *mut realpath_cache_bucket;
            if (*r).path == (*r).realpath {
                cwd_globals.realpath_cache_size =
                    (cwd_globals.realpath_cache_size as ::core::ffi::c_ulong).wrapping_sub(
                        (::core::mem::size_of::<realpath_cache_bucket>() as usize)
                            .wrapping_add((*r).path_len as usize)
                            .wrapping_add(1 as usize)
                            as ::core::ffi::c_ulong,
                    ) as zend_long as zend_long;
            } else {
                cwd_globals.realpath_cache_size =
                    (cwd_globals.realpath_cache_size as ::core::ffi::c_ulong).wrapping_sub(
                        (::core::mem::size_of::<realpath_cache_bucket>() as usize)
                            .wrapping_add((*r).path_len as usize)
                            .wrapping_add(1 as usize)
                            .wrapping_add((*r).realpath_len as usize)
                            .wrapping_add(1 as usize)
                            as ::core::ffi::c_ulong,
                    ) as zend_long as zend_long;
            }
            free(r as *mut ::core::ffi::c_void);
        } else if key == (**bucket).key
            && path_len == (**bucket).path_len as size_t
            && memcmp(
                path as *const ::core::ffi::c_void,
                (**bucket).path as *const ::core::ffi::c_void,
                path_len,
            ) == 0 as ::core::ffi::c_int
        {
            return *bucket;
        } else {
            bucket = &raw mut (**bucket).next as *mut *mut realpath_cache_bucket;
        }
    }
    return ::core::ptr::null_mut::<realpath_cache_bucket>();
}
#[no_mangle]
pub unsafe extern "C" fn realpath_cache_lookup(
    mut path: *const ::core::ffi::c_char,
    mut path_len: size_t,
    mut t: time_t,
) -> *mut realpath_cache_bucket {
    return realpath_cache_find(path, path_len, t);
}
#[no_mangle]
pub unsafe extern "C" fn realpath_cache_size() -> zend_long {
    return cwd_globals.realpath_cache_size;
}
#[no_mangle]
pub unsafe extern "C" fn realpath_cache_max_buckets() -> zend_long {
    return (::core::mem::size_of::<[*mut realpath_cache_bucket; 1024]>() as usize)
        .wrapping_div(::core::mem::size_of::<*mut realpath_cache_bucket>() as usize)
        as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn realpath_cache_get_buckets() -> *mut *mut realpath_cache_bucket {
    return &raw mut cwd_globals.realpath_cache as *mut *mut realpath_cache_bucket;
}
pub const LINK_MAX: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
unsafe extern "C" fn tsrm_realpath_r(
    mut path: *mut ::core::ffi::c_char,
    mut start: size_t,
    mut len: size_t,
    mut ll: *mut ::core::ffi::c_int,
    mut t: *mut time_t,
    mut use_realpath: ::core::ffi::c_int,
    mut is_dir: bool,
    mut link_is_dir: *mut ::core::ffi::c_int,
) -> size_t {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut directory: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut save: ::core::ffi::c_int = 0;
    let mut st: zend_stat_t = stat {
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
        st_atim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_mtim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_ctim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        __glibc_reserved: [0; 3],
    };
    let mut bucket: *mut realpath_cache_bucket = ::core::ptr::null_mut::<realpath_cache_bucket>();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut use_heap: bool = false;
    loop {
        if len <= start {
            if !link_is_dir.is_null() {
                *link_is_dir = 1 as ::core::ffi::c_int;
            }
            return start;
        }
        i = len;
        while i > start
            && !(*path.offset(i.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '/' as i32)
        {
            i = i.wrapping_sub(1);
        }
        if i == len
            || i.wrapping_add(1 as size_t) == len
                && *path.offset(i as isize) as ::core::ffi::c_int == '.' as i32
        {
            len = if (i > 0 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                i.wrapping_sub(1 as size_t)
            } else {
                0 as size_t
            };
            is_dir = 1 as ::core::ffi::c_int != 0;
        } else {
            if i.wrapping_add(2 as size_t) == len
                && *path.offset(i as isize) as ::core::ffi::c_int == '.' as i32
                && *path.offset(i.wrapping_add(1 as size_t) as isize) as ::core::ffi::c_int
                    == '.' as i32
            {
                is_dir = 1 as ::core::ffi::c_int != 0;
                if !link_is_dir.is_null() {
                    *link_is_dir = 1 as ::core::ffi::c_int;
                }
                if i <= start.wrapping_add(1 as size_t) {
                    return if start != 0 { start } else { len };
                }
                j = tsrm_realpath_r(
                    path,
                    start,
                    i.wrapping_sub(1 as size_t),
                    ll,
                    t,
                    use_realpath,
                    1 as ::core::ffi::c_int != 0,
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                );
                if j > start && j != -(1 as ::core::ffi::c_int) as size_t {
                    j = j.wrapping_sub(1);
                    while j > start
                        && !(*path.offset(j as isize) as ::core::ffi::c_int == '/' as i32)
                    {
                        j = j.wrapping_sub(1);
                    }
                    if start == 0 {
                        if j == 0 as size_t
                            && *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                == '.' as i32
                            && *path.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                == '.' as i32
                            && *path.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                == '/' as i32
                        {
                            *path.offset(3 as ::core::ffi::c_int as isize) =
                                '.' as i32 as ::core::ffi::c_char;
                            *path.offset(4 as ::core::ffi::c_int as isize) =
                                '.' as i32 as ::core::ffi::c_char;
                            *path.offset(5 as ::core::ffi::c_int as isize) =
                                DEFAULT_SLASH as ::core::ffi::c_char;
                            j = 5 as size_t;
                        } else if j > 0 as size_t
                            && *path.offset(j.wrapping_add(1 as size_t) as isize)
                                as ::core::ffi::c_int
                                == '.' as i32
                            && *path.offset(j.wrapping_add(2 as size_t) as isize)
                                as ::core::ffi::c_int
                                == '.' as i32
                            && *path.offset(j.wrapping_add(3 as size_t) as isize)
                                as ::core::ffi::c_int
                                == '/' as i32
                        {
                            j = j.wrapping_add(4 as size_t);
                            let fresh3 = j;
                            j = j.wrapping_add(1);
                            *path.offset(fresh3 as isize) = '.' as i32 as ::core::ffi::c_char;
                            let fresh4 = j;
                            j = j.wrapping_add(1);
                            *path.offset(fresh4 as isize) = '.' as i32 as ::core::ffi::c_char;
                            *path.offset(j as isize) = DEFAULT_SLASH as ::core::ffi::c_char;
                        }
                    }
                } else if start == 0 && j == 0 {
                    *path.offset(0 as ::core::ffi::c_int as isize) =
                        '.' as i32 as ::core::ffi::c_char;
                    *path.offset(1 as ::core::ffi::c_int as isize) =
                        '.' as i32 as ::core::ffi::c_char;
                    *path.offset(2 as ::core::ffi::c_int as isize) =
                        DEFAULT_SLASH as ::core::ffi::c_char;
                    j = 2 as size_t;
                }
                return j;
            }
            *path.offset(len as isize) = 0 as ::core::ffi::c_char;
            save = (use_realpath != CWD_EXPAND) as ::core::ffi::c_int;
            if start != 0 && save != 0 && cwd_globals.realpath_cache_size_limit != 0 {
                if *t == 0 {
                    *t = time(::core::ptr::null_mut::<time_t>());
                }
                bucket = realpath_cache_find(path, len, *t);
                if !bucket.is_null() {
                    if is_dir as ::core::ffi::c_int != 0 && (*bucket).is_dir == 0 {
                        return -(1 as ::core::ffi::c_int) as size_t;
                    } else {
                        if !link_is_dir.is_null() {
                            *link_is_dir = (*bucket).is_dir as ::core::ffi::c_int;
                        }
                        memcpy(
                            path as *mut ::core::ffi::c_void,
                            (*bucket).realpath as *const ::core::ffi::c_void,
                            ((*bucket).realpath_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                as size_t,
                        );
                        return (*bucket).realpath_len as size_t;
                    }
                }
            }
            if save != 0 && lstat(path, &raw mut st) < 0 as ::core::ffi::c_int {
                if use_realpath == CWD_REALPATH {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
                save = 0 as ::core::ffi::c_int;
            }
            use_heap = (len.wrapping_add(1 as size_t)
                > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0;
            tmp = (if use_heap as ::core::ffi::c_int != 0 {
                if 0 != 0 {
                    if len.wrapping_add(1 as size_t) <= 8 as size_t {
                        _emalloc_8()
                    } else if len.wrapping_add(1 as size_t) <= 16 as size_t {
                        _emalloc_16()
                    } else if len.wrapping_add(1 as size_t) <= 24 as size_t {
                        _emalloc_24()
                    } else if len.wrapping_add(1 as size_t) <= 32 as size_t {
                        _emalloc_32()
                    } else if len.wrapping_add(1 as size_t) <= 40 as size_t {
                        _emalloc_40()
                    } else if len.wrapping_add(1 as size_t) <= 48 as size_t {
                        _emalloc_48()
                    } else if len.wrapping_add(1 as size_t) <= 56 as size_t {
                        _emalloc_56()
                    } else if len.wrapping_add(1 as size_t) <= 64 as size_t {
                        _emalloc_64()
                    } else if len.wrapping_add(1 as size_t) <= 80 as size_t {
                        _emalloc_80()
                    } else if len.wrapping_add(1 as size_t) <= 96 as size_t {
                        _emalloc_96()
                    } else if len.wrapping_add(1 as size_t) <= 112 as size_t {
                        _emalloc_112()
                    } else if len.wrapping_add(1 as size_t) <= 128 as size_t {
                        _emalloc_128()
                    } else if len.wrapping_add(1 as size_t) <= 160 as size_t {
                        _emalloc_160()
                    } else if len.wrapping_add(1 as size_t) <= 192 as size_t {
                        _emalloc_192()
                    } else if len.wrapping_add(1 as size_t) <= 224 as size_t {
                        _emalloc_224()
                    } else if len.wrapping_add(1 as size_t) <= 256 as size_t {
                        _emalloc_256()
                    } else if len.wrapping_add(1 as size_t) <= 320 as size_t {
                        _emalloc_320()
                    } else if len.wrapping_add(1 as size_t) <= 384 as size_t {
                        _emalloc_384()
                    } else if len.wrapping_add(1 as size_t) <= 448 as size_t {
                        _emalloc_448()
                    } else if len.wrapping_add(1 as size_t) <= 512 as size_t {
                        _emalloc_512()
                    } else if len.wrapping_add(1 as size_t) <= 640 as size_t {
                        _emalloc_640()
                    } else if len.wrapping_add(1 as size_t) <= 768 as size_t {
                        _emalloc_768()
                    } else if len.wrapping_add(1 as size_t) <= 896 as size_t {
                        _emalloc_896()
                    } else if len.wrapping_add(1 as size_t) <= 1024 as size_t {
                        _emalloc_1024()
                    } else if len.wrapping_add(1 as size_t) <= 1280 as size_t {
                        _emalloc_1280()
                    } else if len.wrapping_add(1 as size_t) <= 1536 as size_t {
                        _emalloc_1536()
                    } else if len.wrapping_add(1 as size_t) <= 1792 as size_t {
                        _emalloc_1792()
                    } else if len.wrapping_add(1 as size_t) <= 2048 as size_t {
                        _emalloc_2048()
                    } else if len.wrapping_add(1 as size_t) <= 2560 as size_t {
                        _emalloc_2560()
                    } else if len.wrapping_add(1 as size_t) <= 3072 as size_t {
                        _emalloc_3072()
                    } else if len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                        _emalloc_large(len.wrapping_add(1 as size_t))
                    } else {
                        _emalloc_huge(len.wrapping_add(1 as size_t))
                    }
                } else {
                    _emalloc(len.wrapping_add(1 as size_t))
                }
            } else {
                alloca_allocations.push(::std::vec::from_elem(
                    0,
                    len.wrapping_add(1 as size_t) as usize,
                ));
                alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
            }) as *mut ::core::ffi::c_char;
            memcpy(
                tmp as *mut ::core::ffi::c_void,
                path as *const ::core::ffi::c_void,
                len.wrapping_add(1 as size_t),
            );
            if save != 0 && st.st_mode & __S_IFMT as __mode_t == 0o120000 as __mode_t {
                *ll += 1;
                if *ll > LINK_MAX || {
                    j = readlink(tmp, path, 4096 as size_t) as size_t;
                    j == -(1 as ::core::ffi::c_int) as size_t
                } {
                    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        _efree(tmp as *mut ::core::ffi::c_void);
                    }
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
                *path.offset(j as isize) = 0 as ::core::ffi::c_char;
                if *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '/' as i32
                {
                    j = tsrm_realpath_r(
                        path,
                        1 as size_t,
                        j,
                        ll,
                        t,
                        use_realpath,
                        is_dir,
                        &raw mut directory,
                    );
                    if j == -(1 as ::core::ffi::c_int) as size_t {
                        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            _efree(tmp as *mut ::core::ffi::c_void);
                        }
                        return -(1 as ::core::ffi::c_int) as size_t;
                    }
                } else {
                    if i.wrapping_add(j) >= (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t {
                        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            _efree(tmp as *mut ::core::ffi::c_void);
                        }
                        return -(1 as ::core::ffi::c_int) as size_t;
                    }
                    memmove(
                        path.offset(i as isize) as *mut ::core::ffi::c_void,
                        path as *const ::core::ffi::c_void,
                        j.wrapping_add(1 as size_t),
                    );
                    memcpy(
                        path as *mut ::core::ffi::c_void,
                        tmp as *const ::core::ffi::c_void,
                        i.wrapping_sub(1 as size_t),
                    );
                    *path.offset(i.wrapping_sub(1 as size_t) as isize) =
                        DEFAULT_SLASH as ::core::ffi::c_char;
                    j = tsrm_realpath_r(
                        path,
                        start,
                        i.wrapping_add(j),
                        ll,
                        t,
                        use_realpath,
                        is_dir,
                        &raw mut directory,
                    );
                    if j == -(1 as ::core::ffi::c_int) as size_t {
                        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            _efree(tmp as *mut ::core::ffi::c_void);
                        }
                        return -(1 as ::core::ffi::c_int) as size_t;
                    }
                }
                if !link_is_dir.is_null() {
                    *link_is_dir = directory;
                }
            } else {
                if save != 0 {
                    directory = (st.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t)
                        as ::core::ffi::c_int;
                    if !link_is_dir.is_null() {
                        *link_is_dir = directory;
                    }
                    if is_dir as ::core::ffi::c_int != 0 && directory == 0 {
                        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            _efree(tmp as *mut ::core::ffi::c_void);
                        }
                        return -(1 as ::core::ffi::c_int) as size_t;
                    }
                }
                if i <= start.wrapping_add(1 as size_t) {
                    j = start;
                } else {
                    j = tsrm_realpath_r(
                        path,
                        start,
                        i.wrapping_sub(1 as size_t),
                        ll,
                        t,
                        if save != 0 {
                            CWD_FILEPATH
                        } else {
                            use_realpath
                        },
                        1 as ::core::ffi::c_int != 0,
                        ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    );
                    if j > start && j != -(1 as ::core::ffi::c_int) as size_t {
                        let fresh5 = j;
                        j = j.wrapping_add(1);
                        *path.offset(fresh5 as isize) = DEFAULT_SLASH as ::core::ffi::c_char;
                    }
                }
                if j == -(1 as ::core::ffi::c_int) as size_t
                    || j.wrapping_add(len)
                        >= ((MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t).wrapping_add(i)
                {
                    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        _efree(tmp as *mut ::core::ffi::c_void);
                    }
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
                memcpy(
                    path.offset(j as isize) as *mut ::core::ffi::c_void,
                    tmp.offset(i as isize) as *const ::core::ffi::c_void,
                    len.wrapping_sub(i).wrapping_add(1 as size_t),
                );
                j = j.wrapping_add(len.wrapping_sub(i));
            }
            if save != 0 && start != 0 && cwd_globals.realpath_cache_size_limit != 0 {
                realpath_cache_add(tmp, len, path, j, directory, *t);
            }
            if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                _efree(tmp as *mut ::core::ffi::c_void);
            }
            return j;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn virtual_file_ex(
    mut state: *mut cwd_state,
    mut path: *const ::core::ffi::c_char,
    mut verify_path: verify_path_func,
    mut use_realpath: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut path_length: size_t = strlen(path);
    let mut resolved_path: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut start: size_t = 1 as size_t;
    let mut ll: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut t: time_t = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut add_slash: bool = false;
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if path_length == 0 || path_length >= (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t {
        *__errno_location() = EINVAL;
        return 1 as ::core::ffi::c_int;
    }
    if !(*path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32) {
        if (*state).cwd_length == 0 as size_t {
            start = 0 as size_t;
            memcpy(
                &raw mut resolved_path as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                path as *const ::core::ffi::c_void,
                path_length.wrapping_add(1 as size_t),
            );
        } else {
            let mut state_cwd_length: size_t = (*state).cwd_length;
            if path_length
                .wrapping_add(state_cwd_length)
                .wrapping_add(1 as size_t)
                >= (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t
            {
                *__errno_location() = ENAMETOOLONG;
                return 1 as ::core::ffi::c_int;
            }
            memcpy(
                &raw mut resolved_path as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                (*state).cwd as *const ::core::ffi::c_void,
                state_cwd_length,
            );
            if resolved_path[state_cwd_length.wrapping_sub(1 as size_t) as usize]
                as ::core::ffi::c_int
                == DEFAULT_SLASH
            {
                memcpy(
                    (&raw mut resolved_path as *mut ::core::ffi::c_char)
                        .offset(state_cwd_length as isize)
                        as *mut ::core::ffi::c_void,
                    path as *const ::core::ffi::c_void,
                    path_length.wrapping_add(1 as size_t),
                );
                path_length = path_length.wrapping_add(state_cwd_length);
            } else {
                resolved_path[state_cwd_length as usize] = DEFAULT_SLASH as ::core::ffi::c_char;
                memcpy(
                    (&raw mut resolved_path as *mut ::core::ffi::c_char)
                        .offset(state_cwd_length as isize)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_void,
                    path as *const ::core::ffi::c_void,
                    path_length.wrapping_add(1 as size_t),
                );
                path_length = path_length.wrapping_add(state_cwd_length.wrapping_add(1 as size_t));
            }
        }
    } else {
        memcpy(
            &raw mut resolved_path as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            path as *const ::core::ffi::c_void,
            path_length.wrapping_add(1 as size_t),
        );
    }
    add_slash = use_realpath != CWD_REALPATH
        && path_length > 0 as size_t
        && resolved_path[path_length.wrapping_sub(1 as size_t) as usize] as ::core::ffi::c_int
            == '/' as i32;
    t = (if cwd_globals.realpath_cache_ttl != 0 {
        0 as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    }) as time_t;
    path_length = tsrm_realpath_r(
        &raw mut resolved_path as *mut ::core::ffi::c_char,
        start,
        path_length,
        &raw mut ll,
        &raw mut t,
        use_realpath,
        0 as ::core::ffi::c_int != 0,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    if path_length == -(1 as ::core::ffi::c_int) as size_t {
        *__errno_location() = ENOENT;
        return 1 as ::core::ffi::c_int;
    }
    if start == 0 && path_length == 0 {
        let fresh1 = path_length;
        path_length = path_length.wrapping_add(1);
        resolved_path[fresh1 as usize] = '.' as i32 as ::core::ffi::c_char;
    }
    if add_slash as ::core::ffi::c_int != 0
        && path_length != 0
        && !(resolved_path[path_length.wrapping_sub(1 as size_t) as usize] as ::core::ffi::c_int
            == '/' as i32)
    {
        if path_length >= (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t {
            return -(1 as ::core::ffi::c_int);
        }
        let fresh2 = path_length;
        path_length = path_length.wrapping_add(1);
        resolved_path[fresh2 as usize] = DEFAULT_SLASH as ::core::ffi::c_char;
    }
    resolved_path[path_length as usize] = 0 as ::core::ffi::c_char;
    if verify_path.is_some() {
        let mut old_state: cwd_state = _cwd_state {
            cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            cwd_length: 0,
        };
        old_state.cwd_length = (*state).cwd_length;
        old_state.cwd = (if 0 != 0 {
            if (*state).cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if (*state).cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large((*state).cwd_length.wrapping_add(1 as size_t))
            } else {
                _emalloc_huge((*state).cwd_length.wrapping_add(1 as size_t))
            }
        } else {
            _emalloc((*state).cwd_length.wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char;
        memcpy(
            old_state.cwd as *mut ::core::ffi::c_void,
            (*state).cwd as *const ::core::ffi::c_void,
            (*state).cwd_length.wrapping_add(1 as size_t),
        );
        (*state).cwd_length = path_length;
        tmp = _erealloc(
            (*state).cwd as *mut ::core::ffi::c_void,
            (*state).cwd_length.wrapping_add(1 as size_t),
        );
        (*state).cwd = tmp as *mut ::core::ffi::c_char;
        memcpy(
            (*state).cwd as *mut ::core::ffi::c_void,
            &raw mut resolved_path as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            (*state).cwd_length.wrapping_add(1 as size_t),
        );
        if verify_path.expect("non-null function pointer")(state) != 0 {
            _efree((*state).cwd as *mut ::core::ffi::c_void);
            (*state).cwd_length = 0 as size_t;
            *state = old_state;
            ret = 1 as ::core::ffi::c_int;
        } else {
            _efree(old_state.cwd as *mut ::core::ffi::c_void);
            old_state.cwd_length = 0 as size_t;
            ret = 0 as ::core::ffi::c_int;
        }
    } else {
        (*state).cwd_length = path_length;
        tmp = _erealloc(
            (*state).cwd as *mut ::core::ffi::c_void,
            (*state).cwd_length.wrapping_add(1 as size_t),
        );
        (*state).cwd = tmp as *mut ::core::ffi::c_char;
        memcpy(
            (*state).cwd as *mut ::core::ffi::c_void,
            &raw mut resolved_path as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            (*state).cwd_length.wrapping_add(1 as size_t),
        );
        ret = 0 as ::core::ffi::c_int;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_chdir(mut path: *const ::core::ffi::c_char) -> zend_result {
    return (if virtual_file_ex(
        &raw mut cwd_globals.cwd,
        path,
        Some(php_is_dir_ok as unsafe extern "C" fn(*const cwd_state) -> ::core::ffi::c_int),
        CWD_REALPATH,
    ) != 0
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_chdir_file(
    mut path: *const ::core::ffi::c_char,
    mut p_chdir: Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int>,
) -> ::core::ffi::c_int {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut length: size_t = strlen(path);
    let mut temp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut retval: ::core::ffi::c_int = 0;
    let mut use_heap: bool = false;
    if length == 0 as size_t {
        return 1 as ::core::ffi::c_int;
    }
    loop {
        length = length.wrapping_sub(1);
        if !(length < SIZE_MAX as size_t
            && !(*path.offset(length as isize) as ::core::ffi::c_int == '/' as i32))
        {
            break;
        }
    }
    if length == SIZE_MAX as size_t {
        *__errno_location() = ENOENT;
        return -(1 as ::core::ffi::c_int);
    }
    if length == 0 as size_t
        && *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
    {
        length = length.wrapping_add(1);
    }
    use_heap = (length.wrapping_add(1 as size_t)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    temp = (if use_heap as ::core::ffi::c_int != 0 {
        if 0 != 0 {
            if length.wrapping_add(1 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if length.wrapping_add(1 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if length.wrapping_add(1 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if length.wrapping_add(1 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if length.wrapping_add(1 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if length.wrapping_add(1 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if length.wrapping_add(1 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if length.wrapping_add(1 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if length.wrapping_add(1 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if length.wrapping_add(1 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if length.wrapping_add(1 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if length.wrapping_add(1 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if length.wrapping_add(1 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if length.wrapping_add(1 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if length.wrapping_add(1 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if length.wrapping_add(1 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if length.wrapping_add(1 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if length.wrapping_add(1 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if length.wrapping_add(1 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if length.wrapping_add(1 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if length.wrapping_add(1 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if length.wrapping_add(1 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if length.wrapping_add(1 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if length.wrapping_add(1 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if length.wrapping_add(1 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if length.wrapping_add(1 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if length.wrapping_add(1 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if length.wrapping_add(1 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if length.wrapping_add(1 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if length.wrapping_add(1 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(length.wrapping_add(1 as size_t))
            } else {
                _emalloc_huge(length.wrapping_add(1 as size_t))
            }
        } else {
            _emalloc(length.wrapping_add(1 as size_t))
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            length.wrapping_add(1 as size_t) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_char;
    memcpy(
        temp as *mut ::core::ffi::c_void,
        path as *const ::core::ffi::c_void,
        length,
    );
    *temp.offset(length as isize) = 0 as ::core::ffi::c_char;
    retval = p_chdir.expect("non-null function pointer")(temp);
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(temp as *mut ::core::ffi::c_void);
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_realpath(
    mut path: *const ::core::ffi::c_char,
    mut real_path: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut retval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut cwd: [::core::ffi::c_char; 4096] = [0; 4096];
    if *path == 0 {
        new_state.cwd = (if 0 != 0 {
            if 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if 1 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if 1 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if 1 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if 1 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if 1 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if 1 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if 1 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if 1 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if 1 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if 1 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if 1 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if 1 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if 1 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if 1 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if 1 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if 1 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if 1 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if 1 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if 1 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if 1 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if 1 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if 1 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if 1 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if 1 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if 1 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if 1 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if 1 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if 1 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if 1 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if 1 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(1 as size_t)
            } else {
                _emalloc_huge(1 as size_t)
            }
        } else {
            _emalloc(1 as size_t)
        }) as *mut ::core::ffi::c_char;
        *new_state.cwd.offset(0 as ::core::ffi::c_int as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        new_state.cwd_length = 0 as size_t;
        if !getcwd(&raw mut cwd as *mut ::core::ffi::c_char, 4096 as size_t).is_null() {
            path = &raw mut cwd as *mut ::core::ffi::c_char;
        }
    } else if !(*path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32)
    {
        new_state.cwd_length = cwd_globals.cwd.cwd_length;
        new_state.cwd = (if 0 != 0 {
            if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
            } else {
                _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
            }
        } else {
            _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char;
        memcpy(
            new_state.cwd as *mut ::core::ffi::c_void,
            cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
            cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
        );
    } else {
        new_state.cwd = (if 0 != 0 {
            if 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if 1 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if 1 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if 1 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if 1 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if 1 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if 1 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if 1 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if 1 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if 1 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if 1 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if 1 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if 1 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if 1 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if 1 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if 1 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if 1 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if 1 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if 1 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if 1 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if 1 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if 1 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if 1 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if 1 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if 1 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if 1 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if 1 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if 1 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if 1 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if 1 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if 1 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(1 as size_t)
            } else {
                _emalloc_huge(1 as size_t)
            }
        } else {
            _emalloc(1 as size_t)
        }) as *mut ::core::ffi::c_char;
        *new_state.cwd.offset(0 as ::core::ffi::c_int as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        new_state.cwd_length = 0 as size_t;
    }
    if virtual_file_ex(&raw mut new_state, path, None, CWD_REALPATH) == 0 as ::core::ffi::c_int {
        let mut len: size_t =
            if new_state.cwd_length > (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t {
                (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t
            } else {
                new_state.cwd_length
            };
        memcpy(
            real_path as *mut ::core::ffi::c_void,
            new_state.cwd as *const ::core::ffi::c_void,
            len,
        );
        *real_path.offset(len as isize) = '\0' as i32 as ::core::ffi::c_char;
        retval = real_path;
    } else {
        retval = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_filepath_ex(
    mut path: *const ::core::ffi::c_char,
    mut filepath: *mut *mut ::core::ffi::c_char,
    mut verify_path: verify_path_func,
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut retval: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    retval = virtual_file_ex(&raw mut new_state, path, verify_path, CWD_FILEPATH);
    *filepath = new_state.cwd;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_filepath(
    mut path: *const ::core::ffi::c_char,
    mut filepath: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return virtual_filepath_ex(
        path,
        filepath,
        Some(php_is_file_ok as unsafe extern "C" fn(*const cwd_state) -> ::core::ffi::c_int),
    );
}
#[no_mangle]
pub unsafe extern "C" fn virtual_fopen(
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
) -> *mut FILE {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut f: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32 {
        return ::core::ptr::null_mut::<FILE>();
    }
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, path, None, CWD_EXPAND) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return ::core::ptr::null_mut::<FILE>();
    }
    f = fopen(new_state.cwd, mode) as *mut FILE;
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return f;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_access(
    mut pathname: *const ::core::ffi::c_char,
    mut mode: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut ret: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, pathname, None, CWD_REALPATH) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    ret = access(new_state.cwd, mode);
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_utime(
    mut filename: *const ::core::ffi::c_char,
    mut buf: *mut utimbuf,
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut ret: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, filename, None, CWD_REALPATH) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    ret = utime(new_state.cwd, buf);
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_chmod(
    mut filename: *const ::core::ffi::c_char,
    mut mode: mode_t,
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut ret: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, filename, None, CWD_REALPATH) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    ret = chmod(new_state.cwd, mode as __mode_t);
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_chown(
    mut filename: *const ::core::ffi::c_char,
    mut owner: uid_t,
    mut group: gid_t,
    mut link: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut ret: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(
        &raw mut new_state,
        filename,
        None,
        if link != 0 { CWD_EXPAND } else { CWD_REALPATH },
    ) != 0
    {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    if link != 0 {
        ret = lchown(new_state.cwd, owner as __uid_t, group as __gid_t);
    } else {
        ret = chown(new_state.cwd, owner as __uid_t, group as __gid_t);
    }
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_open(
    mut path: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut f: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, path, None, CWD_FILEPATH) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    if flags & O_CREAT != 0 {
        let mut mode: mode_t = 0;
        let mut arg: VaListImpl;
        arg = VaListImpl::from_va_list(args.clone());
        mode = arg.arg::<::core::ffi::c_int>() as mode_t;
        f = open(new_state.cwd, flags, mode);
    } else {
        f = open(new_state.cwd, flags);
    }
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return f;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_creat(
    mut path: *const ::core::ffi::c_char,
    mut mode: mode_t,
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut f: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, path, None, CWD_FILEPATH) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    f = creat(new_state.cwd, mode);
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return f;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_rename(
    mut oldname: *const ::core::ffi::c_char,
    mut newname: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut old_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut retval: ::core::ffi::c_int = 0;
    old_state.cwd_length = cwd_globals.cwd.cwd_length;
    old_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        old_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut old_state, oldname, None, CWD_EXPAND) != 0 {
        _efree(old_state.cwd as *mut ::core::ffi::c_void);
        old_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    oldname = old_state.cwd;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, newname, None, CWD_EXPAND) != 0 {
        _efree(old_state.cwd as *mut ::core::ffi::c_void);
        old_state.cwd_length = 0 as size_t;
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    newname = new_state.cwd;
    retval = rename(oldname, newname);
    _efree(old_state.cwd as *mut ::core::ffi::c_void);
    old_state.cwd_length = 0 as size_t;
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_stat(
    mut path: *const ::core::ffi::c_char,
    mut buf: *mut zend_stat_t,
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut retval: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, path, None, CWD_REALPATH) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    retval = stat(new_state.cwd, buf as *mut stat);
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_lstat(
    mut path: *const ::core::ffi::c_char,
    mut buf: *mut zend_stat_t,
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut retval: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, path, None, CWD_EXPAND) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    retval = lstat(new_state.cwd, buf as *mut stat);
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_unlink(
    mut path: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut retval: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, path, None, CWD_EXPAND) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    retval = unlink(new_state.cwd);
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_mkdir(
    mut pathname: *const ::core::ffi::c_char,
    mut mode: mode_t,
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut retval: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, pathname, None, CWD_FILEPATH) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    retval = mkdir(new_state.cwd, mode as __mode_t);
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_rmdir(
    mut pathname: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut retval: ::core::ffi::c_int = 0;
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, pathname, None, CWD_EXPAND) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return -(1 as ::core::ffi::c_int);
    }
    retval = rmdir(new_state.cwd);
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_opendir(mut pathname: *const ::core::ffi::c_char) -> *mut DIR {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut retval: *mut DIR = ::core::ptr::null_mut::<DIR>();
    new_state.cwd_length = cwd_globals.cwd.cwd_length;
    new_state.cwd = (if 0 != 0 {
        if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        new_state.cwd as *mut ::core::ffi::c_void,
        cwd_globals.cwd.cwd as *const ::core::ffi::c_void,
        cwd_globals.cwd.cwd_length.wrapping_add(1 as size_t),
    );
    if virtual_file_ex(&raw mut new_state, pathname, None, CWD_REALPATH) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        new_state.cwd_length = 0 as size_t;
        return ::core::ptr::null_mut::<DIR>();
    }
    retval = opendir(new_state.cwd);
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    new_state.cwd_length = 0 as size_t;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn virtual_popen(
    mut command: *const ::core::ffi::c_char,
    mut type_0: *const ::core::ffi::c_char,
) -> *mut FILE {
    let mut command_length: size_t = 0;
    let mut dir_length: ::core::ffi::c_int = 0;
    let mut extra: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut command_line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dir: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut retval: *mut FILE = ::core::ptr::null_mut::<FILE>();
    command_length = strlen(command);
    dir_length = cwd_globals.cwd.cwd_length as ::core::ffi::c_int;
    dir = cwd_globals.cwd.cwd;
    while dir_length > 0 as ::core::ffi::c_int {
        if *dir as ::core::ffi::c_int == '\'' as i32 {
            extra += 3 as ::core::ffi::c_int;
        }
        dir = dir.offset(1);
        dir_length -= 1;
    }
    dir_length = cwd_globals.cwd.cwd_length as ::core::ffi::c_int;
    dir = cwd_globals.cwd.cwd;
    command_line = (if 0 != 0 {
        if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if command_length
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_add(dir_length as size_t)
            .wrapping_add(extra as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_add(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                command_length
                    .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_add(dir_length as size_t)
                    .wrapping_add(extra as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t),
            )
        } else {
            _emalloc_huge(
                command_length
                    .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_add(dir_length as size_t)
                    .wrapping_add(extra as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t),
            )
        }
    } else {
        _emalloc(
            command_length
                .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_add(dir_length as size_t)
                .wrapping_add(extra as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_add(1 as size_t),
        )
    }) as *mut ::core::ffi::c_char;
    ptr = command_line;
    ptr = zend_mempcpy(
        ptr as *mut ::core::ffi::c_void,
        b"cd \0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut ::core::ffi::c_char;
    if cwd_globals.cwd.cwd_length == 0 as size_t {
        let fresh7 = ptr;
        ptr = ptr.offset(1);
        *fresh7 = DEFAULT_SLASH as ::core::ffi::c_char;
    } else {
        let fresh8 = ptr;
        ptr = ptr.offset(1);
        *fresh8 = '\'' as i32 as ::core::ffi::c_char;
        while dir_length > 0 as ::core::ffi::c_int {
            match *dir as ::core::ffi::c_int {
                39 => {
                    let fresh9 = ptr;
                    ptr = ptr.offset(1);
                    *fresh9 = '\'' as i32 as ::core::ffi::c_char;
                    let fresh10 = ptr;
                    ptr = ptr.offset(1);
                    *fresh10 = '\\' as i32 as ::core::ffi::c_char;
                    let fresh11 = ptr;
                    ptr = ptr.offset(1);
                    *fresh11 = '\'' as i32 as ::core::ffi::c_char;
                }
                _ => {}
            }
            let fresh12 = ptr;
            ptr = ptr.offset(1);
            *fresh12 = *dir;
            dir = dir.offset(1);
            dir_length -= 1;
        }
        let fresh13 = ptr;
        ptr = ptr.offset(1);
        *fresh13 = '\'' as i32 as ::core::ffi::c_char;
    }
    let fresh14 = ptr;
    ptr = ptr.offset(1);
    *fresh14 = ' ' as i32 as ::core::ffi::c_char;
    let fresh15 = ptr;
    ptr = ptr.offset(1);
    *fresh15 = ';' as i32 as ::core::ffi::c_char;
    let fresh16 = ptr;
    ptr = ptr.offset(1);
    *fresh16 = ' ' as i32 as ::core::ffi::c_char;
    memcpy(
        ptr as *mut ::core::ffi::c_void,
        command as *const ::core::ffi::c_void,
        command_length.wrapping_add(1 as size_t),
    );
    retval = popen(command_line, type_0);
    _efree(command_line as *mut ::core::ffi::c_void);
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn tsrm_realpath(
    mut path: *const ::core::ffi::c_char,
    mut real_path: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cwd_length: 0,
    };
    let mut cwd: [::core::ffi::c_char; 4096] = [0; 4096];
    if *path == 0 {
        new_state.cwd = (if 0 != 0 {
            if 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if 1 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if 1 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if 1 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if 1 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if 1 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if 1 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if 1 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if 1 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if 1 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if 1 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if 1 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if 1 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if 1 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if 1 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if 1 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if 1 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if 1 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if 1 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if 1 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if 1 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if 1 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if 1 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if 1 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if 1 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if 1 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if 1 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if 1 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if 1 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if 1 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if 1 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(1 as size_t)
            } else {
                _emalloc_huge(1 as size_t)
            }
        } else {
            _emalloc(1 as size_t)
        }) as *mut ::core::ffi::c_char;
        *new_state.cwd.offset(0 as ::core::ffi::c_int as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        new_state.cwd_length = 0 as size_t;
        if !getcwd(&raw mut cwd as *mut ::core::ffi::c_char, 4096 as size_t).is_null() {
            path = &raw mut cwd as *mut ::core::ffi::c_char;
        }
    } else if !(*path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32)
        && !getcwd(&raw mut cwd as *mut ::core::ffi::c_char, 4096 as size_t).is_null()
    {
        new_state.cwd = _estrdup(&raw mut cwd as *mut ::core::ffi::c_char);
        new_state.cwd_length = strlen(&raw mut cwd as *mut ::core::ffi::c_char);
    } else {
        new_state.cwd = (if 0 != 0 {
            if 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if 1 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if 1 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if 1 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if 1 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if 1 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if 1 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if 1 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if 1 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if 1 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if 1 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if 1 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if 1 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if 1 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if 1 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if 1 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if 1 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if 1 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if 1 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if 1 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if 1 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if 1 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if 1 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if 1 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if 1 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if 1 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if 1 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if 1 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if 1 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if 1 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if 1 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(1 as size_t)
            } else {
                _emalloc_huge(1 as size_t)
            }
        } else {
            _emalloc(1 as size_t)
        }) as *mut ::core::ffi::c_char;
        *new_state.cwd.offset(0 as ::core::ffi::c_int as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        new_state.cwd_length = 0 as size_t;
    }
    if virtual_file_ex(&raw mut new_state, path, None, CWD_REALPATH) != 0 {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if !real_path.is_null() {
        let mut copy_len: size_t =
            if new_state.cwd_length > (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t {
                (MAXPATHLEN - 1 as ::core::ffi::c_int) as size_t
            } else {
                new_state.cwd_length
            };
        memcpy(
            real_path as *mut ::core::ffi::c_void,
            new_state.cwd as *const ::core::ffi::c_void,
            copy_len,
        );
        *real_path.offset(copy_len as isize) = '\0' as i32 as ::core::ffi::c_char;
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return real_path;
    } else {
        return new_state.cwd;
    };
}
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const ENAMETOOLONG: ::core::ffi::c_int = 36 as ::core::ffi::c_int;
pub const ENOENT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
