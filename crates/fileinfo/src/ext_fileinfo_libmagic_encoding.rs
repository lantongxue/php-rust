extern "C" {
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn file_oomem(_: *mut magic_set, _: size_t);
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
pub type file_unichar_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct accept_range {
    pub lo: uint8_t,
    pub hi: uint8_t,
}
#[used]
static mut rcsid: [::core::ffi::c_char; 64] = unsafe {
    ::core::mem::transmute::<
        [u8; 64],
        [::core::ffi::c_char; 64],
    >(*b"@(#)$File: encoding.c,v 1.43 2024/10/29 20:56:48 christos Exp $\0")
};
#[no_mangle]
pub unsafe extern "C" fn file_encoding(
    mut ms: *mut magic_set,
    mut b: *const buffer,
    mut ubuf: *mut *mut file_unichar_t,
    mut ulen: *mut size_t,
    mut code: *mut *const ::core::ffi::c_char,
    mut code_mime: *mut *const ::core::ffi::c_char,
    mut type_0: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut buf: *const ::core::ffi::c_uchar = (*b).fbuf as *const ::core::ffi::c_uchar;
    let mut nbytes: size_t = (*b).flen;
    let mut mlen: size_t = 0;
    let mut rv: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ucs_type: ::core::ffi::c_int = 0;
    let mut udefbuf: *mut file_unichar_t = ::core::ptr::null_mut::<file_unichar_t>();
    let mut udeflen: size_t = 0;
    if php_zend_type_core::ptr_is_absent(ubuf.is_null()) {
        ubuf = &raw mut udefbuf;
    }
    if php_zend_type_core::ptr_is_absent(ulen.is_null()) {
        ulen = &raw mut udeflen;
    }
    *type_0 = b"text\0" as *const u8 as *const ::core::ffi::c_char;
    *ulen = 0 as size_t;
    *code = b"unknown\0" as *const u8 as *const ::core::ffi::c_char;
    *code_mime = b"binary\0" as *const u8 as *const ::core::ffi::c_char;
    if nbytes > (*ms).encoding_max {
        nbytes = (*ms).encoding_max;
    }
    mlen = nbytes
        .wrapping_add(1 as size_t)
        .wrapping_mul(::core::mem::size_of::<file_unichar_t>() as size_t);
    *ubuf = _ecalloc(1 as ::core::ffi::c_int as size_t, mlen) as *mut file_unichar_t;
    if php_zend_type_core::ptr_is_absent((*ubuf).is_null()) {
        file_oomem(ms, mlen);
    } else if looks_ascii(buf, nbytes, *ubuf, ulen) != 0 {
        if looks_utf7(buf, nbytes, *ubuf, ulen) > 0 as ::core::ffi::c_int {
            *code = b"Unicode text, UTF-7\0" as *const u8 as *const ::core::ffi::c_char;
            *code_mime = b"utf-7\0" as *const u8 as *const ::core::ffi::c_char;
        } else {
            *code = b"ASCII\0" as *const u8 as *const ::core::ffi::c_char;
            *code_mime = b"us-ascii\0" as *const u8 as *const ::core::ffi::c_char;
        }
    } else if looks_utf8_with_BOM(buf, nbytes, *ubuf, ulen) > 0 as ::core::ffi::c_int {
        *code = b"Unicode text, UTF-8 (with BOM)\0" as *const u8
            as *const ::core::ffi::c_char;
        *code_mime = b"utf-8\0" as *const u8 as *const ::core::ffi::c_char;
    } else if file_looks_utf8(buf, nbytes, *ubuf, ulen) > 1 as ::core::ffi::c_int {
        *code = b"Unicode text, UTF-8\0" as *const u8 as *const ::core::ffi::c_char;
        *code_mime = b"utf-8\0" as *const u8 as *const ::core::ffi::c_char;
    } else {
        ucs_type = looks_ucs32(buf, nbytes, *ubuf, ulen);
        if ucs_type != 0 as ::core::ffi::c_int {
            if ucs_type == 1 as ::core::ffi::c_int {
                *code = b"Unicode text, UTF-32, little-endian\0" as *const u8
                    as *const ::core::ffi::c_char;
                *code_mime = b"utf-32le\0" as *const u8 as *const ::core::ffi::c_char;
            } else {
                *code = b"Unicode text, UTF-32, big-endian\0" as *const u8
                    as *const ::core::ffi::c_char;
                *code_mime = b"utf-32be\0" as *const u8 as *const ::core::ffi::c_char;
            }
        } else {
            ucs_type = looks_ucs16(buf, nbytes, *ubuf, ulen);
            if ucs_type != 0 as ::core::ffi::c_int {
                if ucs_type == 1 as ::core::ffi::c_int {
                    *code = b"Unicode text, UTF-16, little-endian\0" as *const u8
                        as *const ::core::ffi::c_char;
                    *code_mime = b"utf-16le\0" as *const u8
                        as *const ::core::ffi::c_char;
                } else {
                    *code = b"Unicode text, UTF-16, big-endian\0" as *const u8
                        as *const ::core::ffi::c_char;
                    *code_mime = b"utf-16be\0" as *const u8
                        as *const ::core::ffi::c_char;
                }
            } else if looks_latin1(buf, nbytes, *ubuf, ulen) != 0 {
                *code = b"ISO-8859\0" as *const u8 as *const ::core::ffi::c_char;
                *code_mime = b"iso-8859-1\0" as *const u8 as *const ::core::ffi::c_char;
            } else if looks_extended(buf, nbytes, *ubuf, ulen) != 0 {
                *code = b"Non-ISO extended-ASCII\0" as *const u8
                    as *const ::core::ffi::c_char;
                *code_mime = b"unknown-8bit\0" as *const u8
                    as *const ::core::ffi::c_char;
            } else {
                let mut nbuf: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
                    ::core::ffi::c_uchar,
                >();
                mlen = nbytes
                    .wrapping_add(1 as size_t)
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
                    );
                nbuf = (if 0 != 0 {
                    if mlen <= 8 as size_t {
                        _emalloc_8()
                    } else if mlen <= 16 as size_t {
                        _emalloc_16()
                    } else if mlen <= 24 as size_t {
                        _emalloc_24()
                    } else if mlen <= 32 as size_t {
                        _emalloc_32()
                    } else if mlen <= 40 as size_t {
                        _emalloc_40()
                    } else if mlen <= 48 as size_t {
                        _emalloc_48()
                    } else if mlen <= 56 as size_t {
                        _emalloc_56()
                    } else if mlen <= 64 as size_t {
                        _emalloc_64()
                    } else if mlen <= 80 as size_t {
                        _emalloc_80()
                    } else if mlen <= 96 as size_t {
                        _emalloc_96()
                    } else if mlen <= 112 as size_t {
                        _emalloc_112()
                    } else if mlen <= 128 as size_t {
                        _emalloc_128()
                    } else if mlen <= 160 as size_t {
                        _emalloc_160()
                    } else if mlen <= 192 as size_t {
                        _emalloc_192()
                    } else if mlen <= 224 as size_t {
                        _emalloc_224()
                    } else if mlen <= 256 as size_t {
                        _emalloc_256()
                    } else if mlen <= 320 as size_t {
                        _emalloc_320()
                    } else if mlen <= 384 as size_t {
                        _emalloc_384()
                    } else if mlen <= 448 as size_t {
                        _emalloc_448()
                    } else if mlen <= 512 as size_t {
                        _emalloc_512()
                    } else if mlen <= 640 as size_t {
                        _emalloc_640()
                    } else if mlen <= 768 as size_t {
                        _emalloc_768()
                    } else if mlen <= 896 as size_t {
                        _emalloc_896()
                    } else if mlen <= 1024 as size_t {
                        _emalloc_1024()
                    } else if mlen <= 1280 as size_t {
                        _emalloc_1280()
                    } else if mlen <= 1536 as size_t {
                        _emalloc_1536()
                    } else if mlen <= 1792 as size_t {
                        _emalloc_1792()
                    } else if mlen <= 2048 as size_t {
                        _emalloc_2048()
                    } else if mlen <= 2560 as size_t {
                        _emalloc_2560()
                    } else if mlen <= 3072 as size_t {
                        _emalloc_3072()
                    } else if mlen
                        <= ((2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                            * 1024 as ::core::ffi::c_int) as size_t)
                            .wrapping_sub(
                                (4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                    * 1 as ::core::ffi::c_int) as size_t,
                            )
                    {
                        _emalloc_large(mlen)
                    } else {
                        _emalloc_huge(mlen)
                    }
                } else {
                    _emalloc(mlen)
                }) as *mut ::core::ffi::c_uchar;
                if php_zend_type_core::ptr_is_absent(nbuf.is_null()) {
                    file_oomem(ms, mlen);
                } else {
                    from_ebcdic(buf, nbytes, nbuf);
                    if looks_ascii(nbuf, nbytes, *ubuf, ulen) != 0 {
                        *code = b"EBCDIC\0" as *const u8 as *const ::core::ffi::c_char;
                        *code_mime = b"ebcdic\0" as *const u8
                            as *const ::core::ffi::c_char;
                    } else if looks_latin1(nbuf, nbytes, *ubuf, ulen) != 0 {
                        *code = b"International EBCDIC\0" as *const u8
                            as *const ::core::ffi::c_char;
                        *code_mime = b"ebcdic\0" as *const u8
                            as *const ::core::ffi::c_char;
                    } else {
                        rv = 0 as ::core::ffi::c_int;
                        *type_0 = b"binary\0" as *const u8 as *const ::core::ffi::c_char;
                    }
                    _efree(nbuf as *mut ::core::ffi::c_void);
                }
            }
        }
    }
    if ubuf == &raw mut udefbuf {
        _efree(udefbuf as *mut ::core::ffi::c_void);
    }
    return rv;
}
pub const F: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const T: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const I: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const X: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
static mut text_chars: [::core::ffi::c_char; 256] = [
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    F as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    T as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    X as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
    I as ::core::ffi::c_char,
];
unsafe extern "C" fn looks_ascii(
    mut buf: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
    mut ubuf: *mut file_unichar_t,
    mut ulen: *mut size_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    *ulen = 0 as size_t;
    i = 0 as size_t;
    while i < nbytes {
        let mut t: ::core::ffi::c_int = text_chars[*buf.offset(i as isize) as usize]
            as ::core::ffi::c_int;
        if t != 1 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_int;
        }
        let fresh1 = *ulen;
        *ulen = (*ulen).wrapping_add(1);
        *ubuf.offset(fresh1 as isize) = *buf.offset(i as isize) as file_unichar_t;
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn looks_latin1(
    mut buf: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
    mut ubuf: *mut file_unichar_t,
    mut ulen: *mut size_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    *ulen = 0 as size_t;
    i = 0 as size_t;
    while i < nbytes {
        let mut t: ::core::ffi::c_int = text_chars[*buf.offset(i as isize) as usize]
            as ::core::ffi::c_int;
        if t != 1 as ::core::ffi::c_int && t != 2 as ::core::ffi::c_int {
            return 0 as ::core::ffi::c_int;
        }
        let fresh0 = *ulen;
        *ulen = (*ulen).wrapping_add(1);
        *ubuf.offset(fresh0 as isize) = *buf.offset(i as isize) as file_unichar_t;
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn looks_extended(
    mut buf: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
    mut ubuf: *mut file_unichar_t,
    mut ulen: *mut size_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    *ulen = 0 as size_t;
    i = 0 as size_t;
    while i < nbytes {
        let mut t: ::core::ffi::c_int = text_chars[*buf.offset(i as isize) as usize]
            as ::core::ffi::c_int;
        if t != 1 as ::core::ffi::c_int && t != 2 as ::core::ffi::c_int
            && t != 3 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        let fresh2 = *ulen;
        *ulen = (*ulen).wrapping_add(1);
        *ubuf.offset(fresh2 as isize) = *buf.offset(i as isize) as file_unichar_t;
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int;
}
pub const XX: ::core::ffi::c_int = 0xf1 as ::core::ffi::c_int;
pub const AS: ::core::ffi::c_int = 0xf0 as ::core::ffi::c_int;
pub const S1: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const S2: ::core::ffi::c_int = 0x13 as ::core::ffi::c_int;
pub const S3: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const S4: ::core::ffi::c_int = 0x23 as ::core::ffi::c_int;
pub const S5: ::core::ffi::c_int = 0x34 as ::core::ffi::c_int;
pub const S6: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const S7: ::core::ffi::c_int = 0x44 as ::core::ffi::c_int;
pub const LOCB: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const HICB: ::core::ffi::c_int = 0xbf as ::core::ffi::c_int;
static mut first: [uint8_t; 256] = [
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    AS as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S1 as uint8_t,
    S2 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S4 as uint8_t,
    S3 as uint8_t,
    S3 as uint8_t,
    S5 as uint8_t,
    S6 as uint8_t,
    S6 as uint8_t,
    S6 as uint8_t,
    S7 as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
    XX as uint8_t,
];
static mut accept_ranges: [accept_range; 16] = [
    accept_range {
        lo: LOCB as uint8_t,
        hi: HICB as uint8_t,
    },
    accept_range {
        lo: 0xa0 as uint8_t,
        hi: HICB as uint8_t,
    },
    accept_range {
        lo: LOCB as uint8_t,
        hi: 0x9f as uint8_t,
    },
    accept_range {
        lo: 0x90 as uint8_t,
        hi: HICB as uint8_t,
    },
    accept_range {
        lo: LOCB as uint8_t,
        hi: 0x8f as uint8_t,
    },
    accept_range { lo: 0, hi: 0 },
    accept_range { lo: 0, hi: 0 },
    accept_range { lo: 0, hi: 0 },
    accept_range { lo: 0, hi: 0 },
    accept_range { lo: 0, hi: 0 },
    accept_range { lo: 0, hi: 0 },
    accept_range { lo: 0, hi: 0 },
    accept_range { lo: 0, hi: 0 },
    accept_range { lo: 0, hi: 0 },
    accept_range { lo: 0, hi: 0 },
    accept_range { lo: 0, hi: 0 },
];
#[no_mangle]
pub unsafe extern "C" fn file_looks_utf8(
    mut buf: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
    mut ubuf: *mut file_unichar_t,
    mut ulen: *mut size_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut c: file_unichar_t = 0;
    let mut gotone: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ctrl: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(ubuf.is_null()) {
        *ulen = 0 as size_t;
    }
    i = 0 as size_t;
    's_18: while i < nbytes {
        if *buf.offset(i as isize) as ::core::ffi::c_int & 0x80 as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
        {
            if text_chars[*buf.offset(i as isize) as usize] as ::core::ffi::c_int != T {
                ctrl = 1 as ::core::ffi::c_int;
            }
            if php_zend_type_core::ptr_is_present(ubuf.is_null()) {
                let fresh6 = *ulen;
                *ulen = (*ulen).wrapping_add(1);
                *ubuf.offset(fresh6 as isize) = *buf.offset(i as isize)
                    as file_unichar_t;
            }
        } else if *buf.offset(i as isize) as ::core::ffi::c_int
            & 0x40 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int)
        } else {
            let mut following: ::core::ffi::c_int = 0;
            let mut x: uint8_t = first[*buf.offset(i as isize) as usize];
            let mut ar: *const accept_range = (&raw mut accept_ranges
                as *mut accept_range)
                .offset((x as ::core::ffi::c_uint >> 4 as ::core::ffi::c_int) as isize)
                as *mut accept_range;
            if x as ::core::ffi::c_int == XX {
                return -(1 as ::core::ffi::c_int);
            }
            if *buf.offset(i as isize) as ::core::ffi::c_int & 0x20 as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
            {
                c = (*buf.offset(i as isize) as ::core::ffi::c_int
                    & 0x1f as ::core::ffi::c_int) as file_unichar_t;
                following = 1 as ::core::ffi::c_int;
            } else if *buf.offset(i as isize) as ::core::ffi::c_int
                & 0x10 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            {
                c = (*buf.offset(i as isize) as ::core::ffi::c_int
                    & 0xf as ::core::ffi::c_int) as file_unichar_t;
                following = 2 as ::core::ffi::c_int;
            } else if *buf.offset(i as isize) as ::core::ffi::c_int
                & 0x8 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            {
                c = (*buf.offset(i as isize) as ::core::ffi::c_int
                    & 0x7 as ::core::ffi::c_int) as file_unichar_t;
                following = 3 as ::core::ffi::c_int;
            } else if *buf.offset(i as isize) as ::core::ffi::c_int
                & 0x4 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            {
                c = (*buf.offset(i as isize) as ::core::ffi::c_int
                    & 0x3 as ::core::ffi::c_int) as file_unichar_t;
                following = 4 as ::core::ffi::c_int;
            } else if *buf.offset(i as isize) as ::core::ffi::c_int
                & 0x2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            {
                c = (*buf.offset(i as isize) as ::core::ffi::c_int
                    & 0x1 as ::core::ffi::c_int) as file_unichar_t;
                following = 5 as ::core::ffi::c_int;
            } else {
                return -(1 as ::core::ffi::c_int)
            }
            n = 0 as ::core::ffi::c_int;
            while n < following {
                i = i.wrapping_add(1);
                if i >= nbytes {
                    break 's_18;
                }
                if n == 0 as ::core::ffi::c_int
                    && ((*buf.offset(i as isize) as ::core::ffi::c_int)
                        < (*ar).lo as ::core::ffi::c_int
                        || *buf.offset(i as isize) as ::core::ffi::c_int
                            > (*ar).hi as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if *buf.offset(i as isize) as ::core::ffi::c_int
                    & 0x80 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                    || *buf.offset(i as isize) as ::core::ffi::c_int
                        & 0x40 as ::core::ffi::c_int != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
                c = (c << 6 as ::core::ffi::c_int)
                    .wrapping_add(
                        (*buf.offset(i as isize) as ::core::ffi::c_int
                            & 0x3f as ::core::ffi::c_int) as file_unichar_t,
                    );
                n += 1;
            }
            if php_zend_type_core::ptr_is_present(ubuf.is_null()) {
                let fresh7 = *ulen;
                *ulen = (*ulen).wrapping_add(1);
                *ubuf.offset(fresh7 as isize) = c;
            }
            gotone = 1 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    return if php_zend_type_core::value_is_nonzero(ctrl) {
        0 as ::core::ffi::c_int
    } else if php_zend_type_core::value_is_nonzero(gotone) {
        2 as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn looks_utf8_with_BOM(
    mut buf: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
    mut ubuf: *mut file_unichar_t,
    mut ulen: *mut size_t,
) -> ::core::ffi::c_int {
    if nbytes > 3 as size_t
        && *buf.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xef as ::core::ffi::c_int
        && *buf.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xbb as ::core::ffi::c_int
        && *buf.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xbf as ::core::ffi::c_int
    {
        return file_looks_utf8(
            buf.offset(3 as ::core::ffi::c_int as isize),
            nbytes.wrapping_sub(3 as size_t),
            ubuf,
            ulen,
        )
    } else {
        return -(1 as ::core::ffi::c_int)
    };
}
unsafe extern "C" fn looks_utf7(
    mut buf: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
    mut ubuf: *mut file_unichar_t,
    mut ulen: *mut size_t,
) -> ::core::ffi::c_int {
    if nbytes > 4 as size_t
        && *buf.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '+' as i32
        && *buf.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
        && *buf.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 'v' as i32
    {
        match *buf.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
            56 | 57 | 43 | 47 => {
                if php_zend_type_core::ptr_is_present(ubuf.is_null()) {
                    *ulen = 0 as size_t;
                }
                return 1 as ::core::ffi::c_int;
            }
            _ => return -(1 as ::core::ffi::c_int),
        }
    } else {
        return -(1 as ::core::ffi::c_int)
    };
}
unsafe extern "C" fn looks_ucs16(
    mut bf: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
    mut ubf: *mut file_unichar_t,
    mut ulen: *mut size_t,
) -> ::core::ffi::c_int {
    let mut bigend: ::core::ffi::c_int = 0;
    let mut hi: uint32_t = 0;
    let mut i: size_t = 0;
    if nbytes < 2 as size_t {
        return 0 as ::core::ffi::c_int;
    }
    if *bf.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == 0xff as ::core::ffi::c_int
        && *bf.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xfe as ::core::ffi::c_int
    {
        bigend = 0 as ::core::ffi::c_int;
    } else if *bf.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == 0xfe as ::core::ffi::c_int
        && *bf.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xff as ::core::ffi::c_int
    {
        bigend = 1 as ::core::ffi::c_int;
    } else {
        return 0 as ::core::ffi::c_int
    }
    *ulen = 0 as size_t;
    hi = 0 as uint32_t;
    i = 2 as size_t;
    while i.wrapping_add(1 as size_t) < nbytes {
        let mut uc: uint32_t = 0;
        if php_zend_type_core::value_is_nonzero(bigend) {
            uc = (*bf.offset(i.wrapping_add(1 as size_t) as isize) as file_unichar_t
                | (*bf.offset(i as isize) as file_unichar_t) << 8 as ::core::ffi::c_int)
                as uint32_t;
        } else {
            uc = (*bf.offset(i as isize) as file_unichar_t
                | (*bf.offset(i.wrapping_add(1 as size_t) as isize) as file_unichar_t)
                    << 8 as ::core::ffi::c_int) as uint32_t;
        }
        uc &= 0xffff as uint32_t;
        match uc {
            65534 | 65535 => return 0 as ::core::ffi::c_int,
            _ => {
                if uc >= 0xfdd0 as uint32_t && uc <= 0xfdef as uint32_t {
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
        if php_zend_type_core::value_is_nonzero(hi) {
            if !(uc >= 0xdc00 as uint32_t && uc <= 0xdfff as uint32_t) {
                return 0 as ::core::ffi::c_int;
            }
            uc = (0x10000 as uint32_t)
                .wrapping_add(
                    (0x400 as uint32_t).wrapping_mul(hi.wrapping_sub(1 as uint32_t)),
                )
                .wrapping_add(uc.wrapping_sub(0xdc00 as uint32_t));
            hi = 0 as uint32_t;
        }
        if uc < 128 as uint32_t
            && text_chars[uc as size_t as usize] as ::core::ffi::c_int != T
        {
            return 0 as ::core::ffi::c_int;
        }
        let fresh3 = *ulen;
        *ulen = (*ulen).wrapping_add(1);
        *ubf.offset(fresh3 as isize) = uc as file_unichar_t;
        if uc >= 0xd800 as uint32_t && uc <= 0xdbff as uint32_t {
            hi = uc.wrapping_sub(0xd800 as uint32_t).wrapping_add(1 as uint32_t);
        }
        if uc >= 0xdc00 as uint32_t && uc <= 0xdfff as uint32_t {
            return 0 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(2 as size_t);
    }
    return 1 as ::core::ffi::c_int + bigend;
}
unsafe extern "C" fn looks_ucs32(
    mut bf: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
    mut ubf: *mut file_unichar_t,
    mut ulen: *mut size_t,
) -> ::core::ffi::c_int {
    let mut bigend: ::core::ffi::c_int = 0;
    let mut i: size_t = 0;
    if nbytes < 4 as size_t {
        return 0 as ::core::ffi::c_int;
    }
    if *bf.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == 0xff as ::core::ffi::c_int
        && *bf.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xfe as ::core::ffi::c_int
        && *bf.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
        && *bf.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
    {
        bigend = 0 as ::core::ffi::c_int;
    } else if *bf.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
        && *bf.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
        && *bf.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xfe as ::core::ffi::c_int
        && *bf.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0xff as ::core::ffi::c_int
    {
        bigend = 1 as ::core::ffi::c_int;
    } else {
        return 0 as ::core::ffi::c_int
    }
    *ulen = 0 as size_t;
    i = 4 as size_t;
    while i.wrapping_add(3 as size_t) < nbytes {
        if php_zend_type_core::value_is_nonzero(bigend) {
            let fresh4 = *ulen;
            *ulen = (*ulen).wrapping_add(1);
            *ubf.offset(fresh4 as isize) = *bf
                .offset(i.wrapping_add(3 as size_t) as isize) as file_unichar_t
                | (*bf.offset(i.wrapping_add(2 as size_t) as isize) as file_unichar_t)
                    << 8 as ::core::ffi::c_int
                | (*bf.offset(i.wrapping_add(1 as size_t) as isize) as file_unichar_t)
                    << 16 as ::core::ffi::c_int
                | (*bf.offset(i as isize) as file_unichar_t) << 24 as ::core::ffi::c_int;
        } else {
            let fresh5 = *ulen;
            *ulen = (*ulen).wrapping_add(1);
            *ubf.offset(fresh5 as isize) = *bf
                .offset(i.wrapping_add(0 as size_t) as isize) as file_unichar_t
                | (*bf.offset(i.wrapping_add(1 as size_t) as isize) as file_unichar_t)
                    << 8 as ::core::ffi::c_int
                | (*bf.offset(i.wrapping_add(2 as size_t) as isize) as file_unichar_t)
                    << 16 as ::core::ffi::c_int
                | (*bf.offset(i.wrapping_add(3 as size_t) as isize) as file_unichar_t)
                    << 24 as ::core::ffi::c_int;
        }
        if *ubf.offset((*ulen).wrapping_sub(1 as size_t) as isize)
            == 0xfffe as file_unichar_t
        {
            return 0 as ::core::ffi::c_int;
        }
        if *ubf.offset((*ulen).wrapping_sub(1 as size_t) as isize)
            < 128 as file_unichar_t
            && text_chars[*ubf.offset((*ulen).wrapping_sub(1 as size_t) as isize)
                as size_t as usize] as ::core::ffi::c_int != T
        {
            return 0 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(4 as size_t);
    }
    return 1 as ::core::ffi::c_int + bigend;
}
static mut ebcdic_to_ascii: [::core::ffi::c_uchar; 256] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    156 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    134 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    151 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    141 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    142 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    157 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    133 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    135 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    146 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    143 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    129 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    130 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    131 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    132 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    136 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    137 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    138 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    139 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    140 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    144 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    145 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    147 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    148 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    149 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    150 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    152 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    153 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    154 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    155 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    158 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ' ' as i32 as ::core::ffi::c_uchar,
    160 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    161 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    162 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    163 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    164 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    165 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    166 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    167 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    168 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    213 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    '.' as i32 as ::core::ffi::c_uchar,
    '<' as i32 as ::core::ffi::c_uchar,
    '(' as i32 as ::core::ffi::c_uchar,
    '+' as i32 as ::core::ffi::c_uchar,
    '|' as i32 as ::core::ffi::c_uchar,
    '&' as i32 as ::core::ffi::c_uchar,
    169 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    170 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    171 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    172 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    173 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    174 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    175 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    176 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    177 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    '!' as i32 as ::core::ffi::c_uchar,
    '$' as i32 as ::core::ffi::c_uchar,
    '*' as i32 as ::core::ffi::c_uchar,
    ')' as i32 as ::core::ffi::c_uchar,
    ';' as i32 as ::core::ffi::c_uchar,
    '~' as i32 as ::core::ffi::c_uchar,
    '-' as i32 as ::core::ffi::c_uchar,
    '/' as i32 as ::core::ffi::c_uchar,
    178 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    179 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    180 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    181 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    182 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    183 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    184 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    185 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    203 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ',' as i32 as ::core::ffi::c_uchar,
    '%' as i32 as ::core::ffi::c_uchar,
    '_' as i32 as ::core::ffi::c_uchar,
    '>' as i32 as ::core::ffi::c_uchar,
    '?' as i32 as ::core::ffi::c_uchar,
    186 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    187 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    188 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    189 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    191 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    192 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    193 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    194 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    '`' as i32 as ::core::ffi::c_uchar,
    ':' as i32 as ::core::ffi::c_uchar,
    '#' as i32 as ::core::ffi::c_uchar,
    '@' as i32 as ::core::ffi::c_uchar,
    '\'' as i32 as ::core::ffi::c_uchar,
    '=' as i32 as ::core::ffi::c_uchar,
    '"' as i32 as ::core::ffi::c_uchar,
    195 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    'a' as i32 as ::core::ffi::c_uchar,
    'b' as i32 as ::core::ffi::c_uchar,
    'c' as i32 as ::core::ffi::c_uchar,
    'd' as i32 as ::core::ffi::c_uchar,
    'e' as i32 as ::core::ffi::c_uchar,
    'f' as i32 as ::core::ffi::c_uchar,
    'g' as i32 as ::core::ffi::c_uchar,
    'h' as i32 as ::core::ffi::c_uchar,
    'i' as i32 as ::core::ffi::c_uchar,
    196 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    197 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    198 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    199 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    200 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    201 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    202 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    'j' as i32 as ::core::ffi::c_uchar,
    'k' as i32 as ::core::ffi::c_uchar,
    'l' as i32 as ::core::ffi::c_uchar,
    'm' as i32 as ::core::ffi::c_uchar,
    'n' as i32 as ::core::ffi::c_uchar,
    'o' as i32 as ::core::ffi::c_uchar,
    'p' as i32 as ::core::ffi::c_uchar,
    'q' as i32 as ::core::ffi::c_uchar,
    'r' as i32 as ::core::ffi::c_uchar,
    '^' as i32 as ::core::ffi::c_uchar,
    204 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    205 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    206 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    207 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    208 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    209 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    229 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    's' as i32 as ::core::ffi::c_uchar,
    't' as i32 as ::core::ffi::c_uchar,
    'u' as i32 as ::core::ffi::c_uchar,
    'v' as i32 as ::core::ffi::c_uchar,
    'w' as i32 as ::core::ffi::c_uchar,
    'x' as i32 as ::core::ffi::c_uchar,
    'y' as i32 as ::core::ffi::c_uchar,
    'z' as i32 as ::core::ffi::c_uchar,
    210 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    211 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    212 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    '[' as i32 as ::core::ffi::c_uchar,
    214 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    215 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    216 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    217 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    218 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    219 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    220 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    221 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    222 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    223 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    224 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    225 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    226 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    227 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    228 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ']' as i32 as ::core::ffi::c_uchar,
    230 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    231 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    '{' as i32 as ::core::ffi::c_uchar,
    'A' as i32 as ::core::ffi::c_uchar,
    'B' as i32 as ::core::ffi::c_uchar,
    'C' as i32 as ::core::ffi::c_uchar,
    'D' as i32 as ::core::ffi::c_uchar,
    'E' as i32 as ::core::ffi::c_uchar,
    'F' as i32 as ::core::ffi::c_uchar,
    'G' as i32 as ::core::ffi::c_uchar,
    'H' as i32 as ::core::ffi::c_uchar,
    'I' as i32 as ::core::ffi::c_uchar,
    232 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    233 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    234 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    235 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    236 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    237 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    '}' as i32 as ::core::ffi::c_uchar,
    'J' as i32 as ::core::ffi::c_uchar,
    'K' as i32 as ::core::ffi::c_uchar,
    'L' as i32 as ::core::ffi::c_uchar,
    'M' as i32 as ::core::ffi::c_uchar,
    'N' as i32 as ::core::ffi::c_uchar,
    'O' as i32 as ::core::ffi::c_uchar,
    'P' as i32 as ::core::ffi::c_uchar,
    'Q' as i32 as ::core::ffi::c_uchar,
    'R' as i32 as ::core::ffi::c_uchar,
    238 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    239 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    240 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    241 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    242 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    243 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    '\\' as i32 as ::core::ffi::c_uchar,
    159 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    'S' as i32 as ::core::ffi::c_uchar,
    'T' as i32 as ::core::ffi::c_uchar,
    'U' as i32 as ::core::ffi::c_uchar,
    'V' as i32 as ::core::ffi::c_uchar,
    'W' as i32 as ::core::ffi::c_uchar,
    'X' as i32 as ::core::ffi::c_uchar,
    'Y' as i32 as ::core::ffi::c_uchar,
    'Z' as i32 as ::core::ffi::c_uchar,
    244 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    245 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    246 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    248 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    249 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    '0' as i32 as ::core::ffi::c_uchar,
    '1' as i32 as ::core::ffi::c_uchar,
    '2' as i32 as ::core::ffi::c_uchar,
    '3' as i32 as ::core::ffi::c_uchar,
    '4' as i32 as ::core::ffi::c_uchar,
    '5' as i32 as ::core::ffi::c_uchar,
    '6' as i32 as ::core::ffi::c_uchar,
    '7' as i32 as ::core::ffi::c_uchar,
    '8' as i32 as ::core::ffi::c_uchar,
    '9' as i32 as ::core::ffi::c_uchar,
    250 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    251 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    252 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    253 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    255 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
unsafe extern "C" fn from_ebcdic(
    mut buf: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
    mut out: *mut ::core::ffi::c_uchar,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < nbytes {
        *out.offset(i as isize) = ebcdic_to_ascii[*buf.offset(i as isize) as usize];
        i = i.wrapping_add(1);
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
