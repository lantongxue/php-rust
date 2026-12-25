extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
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
static mut rcsid: [::core::ffi::c_char; 63] = unsafe {
    ::core::mem::transmute::<
        [u8; 63],
        [::core::ffi::c_char; 63],
    >(*b"@(#)$File: is_json.c,v 1.30 2022/09/27 19:12:40 christos Exp $\0")
};
pub const JSON_ARRAY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const JSON_CONSTANT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const JSON_NUMBER: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const JSON_OBJECT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const JSON_STRING: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const JSON_ARRAYN: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
unsafe extern "C" fn json_isspace(uc: ::core::ffi::c_uchar) -> ::core::ffi::c_int {
    match uc as ::core::ffi::c_int {
        32 | 10 | 13 | 9 => return 1 as ::core::ffi::c_int,
        _ => return 0 as ::core::ffi::c_int,
    };
}
unsafe extern "C" fn json_isdigit(mut uc: ::core::ffi::c_uchar) -> ::core::ffi::c_int {
    match uc as ::core::ffi::c_int {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => return 1 as ::core::ffi::c_int,
        _ => return 0 as ::core::ffi::c_int,
    };
}
unsafe extern "C" fn json_isxdigit(mut uc: ::core::ffi::c_uchar) -> ::core::ffi::c_int {
    if json_isdigit(uc) != 0 {
        return 1 as ::core::ffi::c_int;
    }
    match uc as ::core::ffi::c_int {
        97 | 98 | 99 | 100 | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {
            return 1 as ::core::ffi::c_int;
        }
        _ => return 0 as ::core::ffi::c_int,
    };
}
unsafe extern "C" fn json_skip_space(
    mut uc: *const ::core::ffi::c_uchar,
    mut ue: *const ::core::ffi::c_uchar,
) -> *const ::core::ffi::c_uchar {
    while uc < ue && json_isspace(*uc) != 0 {
        uc = uc.offset(1);
    }
    return uc;
}
unsafe extern "C" fn json_parse_string(
    mut ucp: *mut *const ::core::ffi::c_uchar,
    mut ue: *const ::core::ffi::c_uchar,
    mut lvl: size_t,
) -> ::core::ffi::c_int {
    let mut uc: *const ::core::ffi::c_uchar = *ucp;
    let mut i: size_t = 0;
    's_15: while uc < ue {
        let fresh6 = uc;
        uc = uc.offset(1);
        match *fresh6 as ::core::ffi::c_int {
            0 => {
                break;
            }
            92 => {
                if uc == ue {
                    break;
                }
                let fresh7 = uc;
                uc = uc.offset(1);
                match *fresh7 as ::core::ffi::c_int {
                    34 | 92 | 47 | 98 | 102 | 110 | 114 | 116 => {
                        continue;
                    }
                    117 => {}
                    0 | _ => {
                        break;
                    }
                }
                if (ue.offset_from(uc) as ::core::ffi::c_long) < 4 as ::core::ffi::c_long
                {
                    uc = ue;
                    break;
                } else {
                    i = 0 as size_t;
                    while i < 4 as size_t {
                        let fresh8 = uc;
                        uc = uc.offset(1);
                        if json_isxdigit(*fresh8) == 0 {
                            break 's_15;
                        }
                        i = i.wrapping_add(1);
                    }
                }
            }
            34 => {
                *ucp = uc;
                return 1 as ::core::ffi::c_int;
            }
            _ => {}
        }
    }
    *ucp = uc;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn json_parse_array(
    mut ucp: *mut *const ::core::ffi::c_uchar,
    mut ue: *const ::core::ffi::c_uchar,
    mut st: *mut size_t,
    mut lvl: size_t,
) -> ::core::ffi::c_int {
    let mut uc: *const ::core::ffi::c_uchar = *ucp;
    while uc < ue {
        uc = json_skip_space(uc, ue);
        if uc == ue {
            break;
        }
        if !(*uc as ::core::ffi::c_int == ']' as i32) {
            if json_parse(&raw mut uc, ue, st, lvl.wrapping_add(1 as size_t)) == 0 {
                break;
            }
            if uc == ue {
                break;
            }
            match *uc as ::core::ffi::c_int {
                44 => {
                    uc = uc.offset(1);
                    continue;
                }
                93 => {}
                _ => {
                    break;
                }
            }
        }
        let ref mut fresh9 = *st.offset(JSON_ARRAYN as isize);
        *fresh9 = (*fresh9).wrapping_add(1);
        *ucp = uc.offset(1 as ::core::ffi::c_int as isize);
        return 1 as ::core::ffi::c_int;
    }
    *ucp = uc;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn json_parse_object(
    mut ucp: *mut *const ::core::ffi::c_uchar,
    mut ue: *const ::core::ffi::c_uchar,
    mut st: *mut size_t,
    mut lvl: size_t,
) -> ::core::ffi::c_int {
    let mut uc: *const ::core::ffi::c_uchar = *ucp;
    while uc < ue {
        uc = json_skip_space(uc, ue);
        if uc == ue {
            break;
        }
        if *uc as ::core::ffi::c_int == '}' as i32 {
            uc = uc.offset(1);
        } else {
            let fresh3 = uc;
            uc = uc.offset(1);
            if *fresh3 as ::core::ffi::c_int != '"' as i32 {
                break;
            }
            if json_parse_string(&raw mut uc, ue, lvl) == 0 {
                break;
            }
            uc = json_skip_space(uc, ue);
            if uc == ue {
                break;
            }
            let fresh4 = uc;
            uc = uc.offset(1);
            if *fresh4 as ::core::ffi::c_int != ':' as i32 {
                break;
            }
            if json_parse(&raw mut uc, ue, st, lvl.wrapping_add(1 as size_t)) == 0 {
                break;
            }
            if uc == ue {
                break;
            }
            let fresh5 = uc;
            uc = uc.offset(1);
            match *fresh5 as ::core::ffi::c_int {
                44 => {
                    continue;
                }
                125 => {}
                _ => {
                    *ucp = uc.offset(-(1 as ::core::ffi::c_int as isize));
                    break;
                }
            }
        }
        *ucp = uc;
        return 1 as ::core::ffi::c_int;
    }
    *ucp = uc;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn json_parse_number(
    mut ucp: *mut *const ::core::ffi::c_uchar,
    mut ue: *const ::core::ffi::c_uchar,
    mut lvl: size_t,
) -> ::core::ffi::c_int {
    let mut uc: *const ::core::ffi::c_uchar = *ucp;
    let mut got: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if uc == ue {
        return 0 as ::core::ffi::c_int;
    }
    if *uc as ::core::ffi::c_int == '-' as i32 {
        uc = uc.offset(1);
    }
    while uc < ue {
        if json_isdigit(*uc) == 0 {
            break;
        }
        got = 1 as ::core::ffi::c_int;
        uc = uc.offset(1);
    }
    if !(uc == ue) {
        if *uc as ::core::ffi::c_int == '.' as i32 {
            uc = uc.offset(1);
        }
        while uc < ue {
            if json_isdigit(*uc) == 0 {
                break;
            }
            got = 1 as ::core::ffi::c_int;
            uc = uc.offset(1);
        }
        if !(uc == ue) {
            if php_zend_type_core::value_is_nonzero(got)
                && (*uc as ::core::ffi::c_int == 'e' as i32
                    || *uc as ::core::ffi::c_int == 'E' as i32)
            {
                uc = uc.offset(1);
                got = 0 as ::core::ffi::c_int;
                if !(uc == ue) {
                    if *uc as ::core::ffi::c_int == '+' as i32
                        || *uc as ::core::ffi::c_int == '-' as i32
                    {
                        uc = uc.offset(1);
                    }
                    while uc < ue {
                        if json_isdigit(*uc) == 0 {
                            break;
                        }
                        got = 1 as ::core::ffi::c_int;
                        uc = uc.offset(1);
                    }
                }
            }
        }
    }
    php_zend_type_core::value_is_zero(got);
    *ucp = uc;
    return got;
}
unsafe extern "C" fn json_parse_const(
    mut ucp: *mut *const ::core::ffi::c_uchar,
    mut ue: *const ::core::ffi::c_uchar,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut lvl: size_t,
) -> ::core::ffi::c_int {
    let mut uc: *const ::core::ffi::c_uchar = *ucp;
    len = len.wrapping_sub(1);
    *ucp = (*ucp).offset(len.wrapping_sub(1 as size_t) as isize);
    if *ucp > ue {
        *ucp = ue;
    }
    while uc < ue
        && {
            len = len.wrapping_sub(1);
            php_zend_type_core::value_is_nonzero(len)
        }
    {
        let fresh2 = uc;
        uc = uc.offset(1);
        str = str.offset(1);
        if *fresh2 as ::core::ffi::c_int != *str as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_int;
        }
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn json_parse(
    mut ucp: *mut *const ::core::ffi::c_uchar,
    mut ue: *const ::core::ffi::c_uchar,
    mut st: *mut size_t,
    mut lvl: size_t,
) -> ::core::ffi::c_int {
    let mut uc: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut ouc: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut rv: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut t: ::core::ffi::c_int = 0;
    uc = json_skip_space(*ucp, ue);
    ouc = uc;
    if !(uc == ue) {
        if lvl > 500 as size_t {
            return 0 as ::core::ffi::c_int;
        }
        let fresh0 = uc;
        uc = uc.offset(1);
        match *fresh0 as ::core::ffi::c_int {
            34 => {
                rv = json_parse_string(&raw mut uc, ue, lvl.wrapping_add(1 as size_t));
                t = JSON_STRING;
            }
            91 => {
                rv = json_parse_array(
                    &raw mut uc,
                    ue,
                    st,
                    lvl.wrapping_add(1 as size_t),
                );
                t = JSON_ARRAY;
            }
            123 => {
                rv = json_parse_object(
                    &raw mut uc,
                    ue,
                    st,
                    lvl.wrapping_add(1 as size_t),
                );
                t = JSON_OBJECT;
            }
            116 => {
                rv = json_parse_const(
                    &raw mut uc,
                    ue,
                    b"true\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
                    lvl.wrapping_add(1 as size_t),
                );
                t = JSON_CONSTANT;
            }
            102 => {
                rv = json_parse_const(
                    &raw mut uc,
                    ue,
                    b"false\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
                    lvl.wrapping_add(1 as size_t),
                );
                t = JSON_CONSTANT;
            }
            110 => {
                rv = json_parse_const(
                    &raw mut uc,
                    ue,
                    b"null\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
                    lvl.wrapping_add(1 as size_t),
                );
                t = JSON_CONSTANT;
            }
            _ => {
                uc = uc.offset(-1);
                rv = json_parse_number(&raw mut uc, ue, lvl.wrapping_add(1 as size_t));
                t = JSON_NUMBER;
            }
        }
        if php_zend_type_core::value_is_nonzero(rv) {
            let ref mut fresh1 = *st.offset(t as isize);
            *fresh1 = (*fresh1).wrapping_add(1);
        }
        uc = json_skip_space(uc, ue);
    }
    *ucp = uc;
    if php_zend_type_core::value_is_zero(lvl) {
        if php_zend_type_core::value_is_zero(rv) {
            return 0 as ::core::ffi::c_int;
        }
        if uc == ue {
            return if *st.offset(JSON_ARRAYN as isize) != 0
                || *st.offset(JSON_OBJECT as isize) != 0
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            };
        }
        if *ouc as ::core::ffi::c_int == *uc as ::core::ffi::c_int
            && json_parse(&raw mut uc, ue, st, 1 as size_t) != 0
        {
            return if *st.offset(JSON_ARRAYN as isize) != 0
                || *st.offset(JSON_OBJECT as isize) != 0
            {
                2 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }
        } else {
            return 0 as ::core::ffi::c_int
        }
    }
    return rv;
}
#[no_mangle]
pub unsafe extern "C" fn file_is_json(
    mut ms: *mut magic_set,
    mut b: *const buffer,
) -> ::core::ffi::c_int {
    let mut uc: *const ::core::ffi::c_uchar = (*b).fbuf as *const ::core::ffi::c_uchar;
    let mut ue: *const ::core::ffi::c_uchar = uc.offset((*b).flen as isize);
    let mut st: [size_t; 6] = [0; 6];
    let mut mime: ::core::ffi::c_int = (*ms).flags & MAGIC_MIME;
    let mut jt: ::core::ffi::c_int = 0;
    if (*ms).flags & (MAGIC_APPLE | MAGIC_EXTENSION) != 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    memset(
        &raw mut st as *mut size_t as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[size_t; 6]>() as size_t,
    );
    jt = json_parse(&raw mut uc, ue, &raw mut st as *mut size_t, 0 as size_t);
    if jt == 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    if mime == MAGIC_MIME_ENCODING {
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(mime) {
        if file_printf(
            ms,
            b"application/%s\0" as *const u8 as *const ::core::ffi::c_char,
            (if jt == 1 as ::core::ffi::c_int {
                b"json\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"x-ndjson\0" as *const u8 as *const ::core::ffi::c_char
            }),
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 1 as ::core::ffi::c_int;
    }
    if file_printf(
        ms,
        b"%sJSON text data\0" as *const u8 as *const ::core::ffi::c_char,
        (if jt == 1 as ::core::ffi::c_int {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"New Line Delimited \0" as *const u8 as *const ::core::ffi::c_char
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
