extern "C" {
    fn file_printf(
        _: *mut magic_set,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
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
pub type mode_t = __mode_t;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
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
#[used]
static mut rcsid: [::core::ffi::c_char; 62] = unsafe {
    ::core::mem::transmute::<
        [u8; 62],
        [::core::ffi::c_char; 62],
    >(*b"@(#)$File: is_csv.c,v 1.15 2024/05/18 15:16:13 christos Exp $\0")
};
pub const CSV_LINES: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
unsafe extern "C" fn eatquote(
    mut uc: *const ::core::ffi::c_uchar,
    mut ue: *const ::core::ffi::c_uchar,
) -> *const ::core::ffi::c_uchar {
    let mut quote: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while uc < ue {
        let fresh1 = uc;
        uc = uc.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh1;
        if c as ::core::ffi::c_int != '"' as i32 {
            if php_zend_type_core::value_is_nonzero(quote) {
                uc = uc.offset(-1);
                return uc;
            }
        } else if php_zend_type_core::value_is_nonzero(quote) {
            quote = 0 as ::core::ffi::c_int;
        } else {
            quote = 1 as ::core::ffi::c_int;
        }
    }
    return ue;
}
unsafe extern "C" fn csv_parse(
    mut uc: *const ::core::ffi::c_uchar,
    mut ue: *const ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    let mut nf: size_t = 0 as size_t;
    let mut tf: size_t = 0 as size_t;
    let mut nl: size_t = 0 as size_t;
    while uc < ue {
        let fresh0 = uc;
        uc = uc.offset(1);
        match *fresh0 as ::core::ffi::c_int {
            34 => {
                uc = eatquote(uc, ue);
            }
            44 => {
                nf = nf.wrapping_add(1);
            }
            10 => {
                nl = nl.wrapping_add(1);
                if nl == CSV_LINES as size_t {
                    return (tf > 1 as size_t && tf == nf) as ::core::ffi::c_int;
                }
                if php_zend_type_core::value_is_zero(tf) {
                    if php_zend_type_core::value_is_zero(nf) {
                        return 0 as ::core::ffi::c_int;
                    }
                    tf = nf;
                } else if tf != nf {
                    return 0 as ::core::ffi::c_int
                }
                nf = 0 as size_t;
            }
            _ => {}
        }
    }
    return (tf > 1 as size_t && nl >= 2 as size_t) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn file_is_csv(
    mut ms: *mut magic_set,
    mut b: *const buffer,
    mut looks_text: ::core::ffi::c_int,
    mut code: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut uc: *const ::core::ffi::c_uchar = (*b).fbuf as *const ::core::ffi::c_uchar;
    let mut ue: *const ::core::ffi::c_uchar = uc.offset((*b).flen as isize);
    let mut mime: ::core::ffi::c_int = (*ms).flags & MAGIC_MIME;
    if php_zend_type_core::value_is_zero(looks_text) {
        return 0 as ::core::ffi::c_int;
    }
    if (*ms).flags & (MAGIC_APPLE | MAGIC_EXTENSION) != 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    if csv_parse(uc, ue) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    if mime == MAGIC_MIME_ENCODING {
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(mime) {
        if file_printf(ms, b"text/csv\0" as *const u8 as *const ::core::ffi::c_char)
            == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 1 as ::core::ffi::c_int;
    }
    if file_printf(
        ms,
        b"CSV %s%stext\0" as *const u8 as *const ::core::ffi::c_char,
        (if php_zend_type_core::ptr_is_present(code.is_null()) {
            code
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        }),
        (if php_zend_type_core::ptr_is_present(code.is_null()) {
            b" \0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        }),
    ) == -(1 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 1 as ::core::ffi::c_int;
}
pub const MAGIC_MIME_TYPE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const MAGIC_MIME_ENCODING: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const MAGIC_MIME: ::core::ffi::c_int = MAGIC_MIME_TYPE | MAGIC_MIME_ENCODING;
pub const MAGIC_APPLE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const MAGIC_EXTENSION: ::core::ffi::c_int = 0x1000000 as ::core::ffi::c_int;
