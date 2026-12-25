extern "C" {
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn file_printf(
        _: *mut magic_set,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn file_error(
        _: *mut magic_set,
        _: ::core::ffi::c_int,
        _: *const ::core::ffi::c_char,
        ...
    );
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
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
pub type mode_t = __mode_t;
pub type int32_t = __int32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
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
pub union VALUETYPE {
    pub b: uint8_t,
    pub h: uint16_t,
    pub l: uint32_t,
    pub q: uint64_t,
    pub hs: [uint8_t; 2],
    pub hl: [uint8_t; 4],
    pub hq: [uint8_t; 8],
    pub s: [::core::ffi::c_char; 128],
    pub us: [::core::ffi::c_uchar; 128],
    pub guid: [uint64_t; 2],
    pub f: ::core::ffi::c_float,
    pub d: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct magic {
    pub cont_level: uint16_t,
    pub flag: uint8_t,
    pub factor: uint8_t,
    pub reln: uint8_t,
    pub vallen: uint8_t,
    pub type_0: uint8_t,
    pub in_type: uint8_t,
    pub in_op: uint8_t,
    pub mask_op: uint8_t,
    pub cond: uint8_t,
    pub factor_op: uint8_t,
    pub offset: int32_t,
    pub in_offset: int32_t,
    pub lineno: uint32_t,
    pub _u: C2RustUnnamed,
    pub value: VALUETYPE,
    pub desc: [::core::ffi::c_char; 64],
    pub mimetype: [::core::ffi::c_char; 80],
    pub apple: [::core::ffi::c_char; 8],
    pub ext: [::core::ffi::c_char; 120],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub _mask: uint64_t,
    pub _s: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub _count: uint32_t,
    pub _flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mlist {
    pub magic: *mut magic,
    pub nmagic: size_t,
    pub map: *mut ::core::ffi::c_void,
    pub next: *mut mlist,
    pub prev: *mut mlist,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct level_info {
    pub off: int32_t,
    pub got_match: ::core::ffi::c_int,
    pub last_match: ::core::ffi::c_int,
    pub last_cond: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cont {
    pub len: size_t,
    pub li: *mut level_info,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct magic_set {
    pub mlist: [*mut mlist; 2],
    pub c: cont,
    pub o: out,
    pub offset: uint32_t,
    pub eoffset: uint32_t,
    pub error: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
    pub event_flags: ::core::ffi::c_int,
    pub file: *const ::core::ffi::c_char,
    pub line: size_t,
    pub mode: mode_t,
    pub magwarn: uint16_t,
    pub search: C2RustUnnamed_1,
    pub ms_value: VALUETYPE,
    pub indir_max: uint16_t,
    pub name_max: uint16_t,
    pub elf_shnum_max: uint16_t,
    pub elf_phnum_max: uint16_t,
    pub elf_notes_max: uint16_t,
    pub regex_max: uint16_t,
    pub magwarn_max: uint16_t,
    pub bytes_max: size_t,
    pub encoding_max: size_t,
    pub elf_shsize_max: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub s: *const ::core::ffi::c_char,
    pub s_len: size_t,
    pub offset: size_t,
    pub rm_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct out {
    pub buf: *mut ::core::ffi::c_char,
    pub blen: size_t,
    pub pbuf: *mut ::core::ffi::c_char,
}
pub const S_IFMT: ::core::ffi::c_int = __S_IFMT;
pub const S_IFCHR: __mode_t = __S_IFCHR;
pub const S_IFREG: __mode_t = __S_IFREG;
pub const S_IFIFO: __mode_t = __S_IFIFO;
pub const S_IFLNK: __mode_t = __S_IFLNK;
pub const S_IFSOCK: __mode_t = __S_IFSOCK;
pub const S_ISUID: ::core::ffi::c_int = __S_ISUID;
pub const S_ISGID: ::core::ffi::c_int = __S_ISGID;
pub const S_ISVTX: ::core::ffi::c_int = __S_ISVTX;
#[used]
static mut rcsid: [::core::ffi::c_char; 63] = unsafe {
    ::core::mem::transmute::<
        [u8; 63],
        [::core::ffi::c_char; 63],
    >(*b"@(#)$File: fsmagic.c,v 1.85 2022/12/26 17:31:14 christos Exp $\0")
};
unsafe extern "C" fn handle_mime(
    mut ms: *mut magic_set,
    mut mime: ::core::ffi::c_int,
    mut str: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::flags_any_set(mime, MAGIC_MIME_TYPE) {
        if file_printf(ms, b"inode/%s\0" as *const u8 as *const ::core::ffi::c_char, str)
            == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        if php_zend_type_core::flags_any_set(mime, MAGIC_MIME_ENCODING)
            && file_printf(
                ms,
                b"; charset=\0" as *const u8 as *const ::core::ffi::c_char,
            ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    if php_zend_type_core::flags_any_set(mime, MAGIC_MIME_ENCODING)
        && file_printf(ms, b"binary\0" as *const u8 as *const ::core::ffi::c_char)
            == -(1 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn file_fsmagic(
    mut ms: *mut magic_set,
    mut fn_0: *const ::core::ffi::c_char,
    mut sb: *mut zend_stat_t,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut did: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut mime: ::core::ffi::c_int = (*ms).flags & MAGIC_MIME;
    let mut silent: ::core::ffi::c_int = (*ms).flags & (MAGIC_APPLE | MAGIC_EXTENSION);
    if php_zend_type_core::ptr_is_absent(fn_0.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    ret = stat(fn_0, sb as *mut stat);
    if php_zend_type_core::value_is_nonzero(ret) {
        if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_ERROR) {
            file_error(
                ms,
                *__errno_location(),
                b"cannot stat `%s'\0" as *const u8 as *const ::core::ffi::c_char,
                fn_0,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if file_printf(
            ms,
            b"cannot open `%s' (%s)\0" as *const u8 as *const ::core::ffi::c_char,
            fn_0,
            strerror(*__errno_location()),
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 0 as ::core::ffi::c_int;
    }
    ret = 1 as ::core::ffi::c_int;
    if php_zend_type_core::value_is_zero(mime) && php_zend_type_core::value_is_zero(silent) {
        if php_zend_type_core::flags_any_set((*sb).st_mode, S_ISUID as __mode_t) {
            let fresh0 = did;
            did = did + 1;
            if file_printf(
                ms,
                b"%ssetuid\0" as *const u8 as *const ::core::ffi::c_char,
                (if php_zend_type_core::value_is_nonzero(fresh0) {
                    b", \0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                }),
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        if php_zend_type_core::flags_any_set((*sb).st_mode, S_ISGID as __mode_t) {
            let fresh1 = did;
            did = did + 1;
            if file_printf(
                ms,
                b"%ssetgid\0" as *const u8 as *const ::core::ffi::c_char,
                (if php_zend_type_core::value_is_nonzero(fresh1) {
                    b", \0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                }),
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        if php_zend_type_core::flags_any_set((*sb).st_mode, S_ISVTX as __mode_t) {
            let fresh2 = did;
            did = did + 1;
            if file_printf(
                ms,
                b"%ssticky\0" as *const u8 as *const ::core::ffi::c_char,
                (if php_zend_type_core::value_is_nonzero(fresh2) {
                    b", \0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                }),
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
    }
    match (*sb).st_mode & S_IFMT as __mode_t {
        8192 => {
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEVICES) {
                ret = 0 as ::core::ffi::c_int;
            } else {
                if php_zend_type_core::value_is_nonzero(mime) {
                    if handle_mime(
                        ms,
                        mime,
                        b"chardevice\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                } else {
                    let fresh3 = did;
                    did = did + 1;
                    if file_printf(
                        ms,
                        b"%scharacter special\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (if php_zend_type_core::value_is_nonzero(fresh3) {
                            b", \0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        }),
                    ) == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
        4096 => {
            if !(php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEVICES)) {
                if php_zend_type_core::value_is_nonzero(mime) {
                    if handle_mime(
                        ms,
                        mime,
                        b"fifo\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                } else if !(php_zend_type_core::value_is_nonzero(silent)) {
                    let fresh4 = did;
                    did = did + 1;
                    if file_printf(
                        ms,
                        b"%sfifo (named pipe)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (if php_zend_type_core::value_is_nonzero(fresh4) {
                            b", \0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        }),
                    ) == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
            }
        }
        40960 => {
            if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_ERROR) {
                file_error(
                    ms,
                    *__errno_location(),
                    b"unreadable symlink `%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    fn_0,
                );
                return -(1 as ::core::ffi::c_int);
            }
            return 1 as ::core::ffi::c_int;
        }
        49152 => {
            if php_zend_type_core::value_is_nonzero(mime) {
                if handle_mime(
                    ms,
                    mime,
                    b"socket\0" as *const u8 as *const ::core::ffi::c_char,
                ) == -(1 as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
            } else if !(php_zend_type_core::value_is_nonzero(silent)) {
                let fresh5 = did;
                did = did + 1;
                if file_printf(
                    ms,
                    b"%ssocket\0" as *const u8 as *const ::core::ffi::c_char,
                    (if php_zend_type_core::value_is_nonzero(fresh5) {
                        b", \0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    }),
                ) == -(1 as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
        32768 => {
            if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_DEVICES)
                && php_zend_type_core::value_is_zero((*sb).st_size)
            {
                if php_zend_type_core::value_is_nonzero(mime) {
                    if handle_mime(
                        ms,
                        mime,
                        b"x-empty\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                } else if !(php_zend_type_core::value_is_nonzero(silent)) {
                    let fresh6 = did;
                    did = did + 1;
                    if file_printf(
                        ms,
                        b"%sempty\0" as *const u8 as *const ::core::ffi::c_char,
                        (if php_zend_type_core::value_is_nonzero(fresh6) {
                            b", \0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        }),
                    ) == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
            } else {
                ret = 0 as ::core::ffi::c_int;
            }
        }
        _ => {
            file_error(
                ms,
                0 as ::core::ffi::c_int,
                b"invalid mode 0%o\0" as *const u8 as *const ::core::ffi::c_char,
                (*sb).st_mode,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    if php_zend_type_core::value_is_zero(silent) && php_zend_type_core::value_is_zero(mime) && php_zend_type_core::value_is_nonzero(did) && ret == 0 as ::core::ffi::c_int {
        if file_printf(ms, b" \0" as *const u8 as *const ::core::ffi::c_char)
            == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    if ret == 1 as ::core::ffi::c_int && php_zend_type_core::value_is_nonzero(silent) {
        return 0 as ::core::ffi::c_int;
    }
    return ret;
}
pub const MAGIC_DEVICES: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const MAGIC_MIME_TYPE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const MAGIC_ERROR: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const MAGIC_MIME_ENCODING: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const MAGIC_MIME: ::core::ffi::c_int = MAGIC_MIME_TYPE | MAGIC_MIME_ENCODING;
pub const MAGIC_APPLE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const MAGIC_EXTENSION: ::core::ffi::c_int = 0x1000000 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const __S_IFCHR: __mode_t = 8192 as __mode_t;
pub const __S_IFREG: __mode_t = 32768 as __mode_t;
pub const __S_IFIFO: __mode_t = 4096 as __mode_t;
pub const __S_IFLNK: __mode_t = 40960 as __mode_t;
pub const __S_IFSOCK: __mode_t = 49152 as __mode_t;
pub const __S_ISUID: ::core::ffi::c_int = 0o4000 as ::core::ffi::c_int;
pub const __S_ISGID: ::core::ffi::c_int = 0o2000 as ::core::ffi::c_int;
pub const __S_ISVTX: ::core::ffi::c_int = 0o1000 as ::core::ffi::c_int;
