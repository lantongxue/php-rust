extern "C" {
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn file_separator(_: *mut magic_set) -> ::core::ffi::c_int;
    fn file_printedlen(_: *const magic_set) -> size_t;
    fn file_replace(
        _: *mut magic_set,
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn file_printf(
        _: *mut magic_set,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn file_encoding(
        _: *mut magic_set,
        _: *const buffer,
        _: *mut *mut file_unichar_t,
        _: *mut size_t,
        _: *mut *const ::core::ffi::c_char,
        _: *mut *const ::core::ffi::c_char,
        _: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn file_softmagic(
        _: *mut magic_set,
        _: *const buffer,
        _: *mut uint16_t,
        _: *mut uint16_t,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn file_oomem(_: *mut magic_set, _: size_t);
    fn buffer_init(
        _: *mut buffer,
        _: ::core::ffi::c_int,
        _: *const zend_stat_t,
        _: *const ::core::ffi::c_void,
        _: size_t,
    );
    fn buffer_fini(_: *mut buffer);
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
pub const TEXTTEST: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
#[used]
static mut rcsid: [::core::ffi::c_char; 65] = unsafe {
    ::core::mem::transmute::<
        [u8; 65],
        [::core::ffi::c_char; 65],
    >(*b"@(#)$File: ascmagic.c,v 1.116 2023/05/21 16:08:50 christos Exp $\0")
};
pub const MAXLINELEN: ::core::ffi::c_int = 300 as ::core::ffi::c_int;
unsafe extern "C" fn trim_nuls(
    mut buf: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
) -> size_t {
    while nbytes > 1 as size_t
        && *buf.offset(nbytes.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
            == '\0' as i32
    {
        nbytes = nbytes.wrapping_sub(1);
    }
    return nbytes;
}
#[no_mangle]
pub unsafe extern "C" fn file_ascmagic(
    mut ms: *mut magic_set,
    mut b: *const buffer,
    mut text: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ubuf: *mut file_unichar_t = ::core::ptr::null_mut::<file_unichar_t>();
    let mut ulen: size_t = 0 as size_t;
    let mut rv: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut bb: buffer = buffer {
        fd: 0,
        st: stat {
            st_dev: 0,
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
        },
        fbuf: ::core::ptr::null::<::core::ffi::c_void>(),
        flen: 0,
        eoff: 0,
        ebuf: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        elen: 0,
    };
    let mut code: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut code_mime: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut type_0: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    bb = *b;
    bb.flen = trim_nuls((*b).fbuf as *const ::core::ffi::c_uchar, (*b).flen);
    if bb.flen & 1 as size_t != 0 && (*b).flen & 1 as size_t == 0 {
        bb.flen = bb.flen.wrapping_add(1);
    }
    if file_encoding(
        ms,
        &raw mut bb,
        &raw mut ubuf,
        &raw mut ulen,
        &raw mut code,
        &raw mut code_mime,
        &raw mut type_0,
    ) == 0 as ::core::ffi::c_int
    {
        rv = 0 as ::core::ffi::c_int;
    } else {
        rv = file_ascmagic_with_encoding(
            ms,
            &raw mut bb,
            ubuf,
            ulen,
            code,
            type_0,
            text,
        );
    }
    _efree(ubuf as *mut ::core::ffi::c_void);
    return rv;
}
#[no_mangle]
pub unsafe extern "C" fn file_ascmagic_with_encoding(
    mut ms: *mut magic_set,
    mut b: *const buffer,
    mut ubuf: *mut file_unichar_t,
    mut ulen: size_t,
    mut code: *const ::core::ffi::c_char,
    mut type_0: *const ::core::ffi::c_char,
    mut text: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut bb: buffer = buffer {
        fd: 0,
        st: stat {
            st_dev: 0,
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
        },
        fbuf: ::core::ptr::null::<::core::ffi::c_void>(),
        flen: 0,
        eoff: 0,
        ebuf: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        elen: 0,
    };
    let mut buf: *const ::core::ffi::c_uchar = (*b).fbuf as *const ::core::ffi::c_uchar;
    let mut nbytes: size_t = (*b).flen;
    let mut utf8_buf: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut utf8_end: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut mlen: size_t = 0;
    let mut i: size_t = 0;
    let mut len: size_t = 0;
    let mut rv: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut mime: ::core::ffi::c_int = (*ms).flags & MAGIC_MIME;
    let mut need_separator: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut subtype: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut has_escapes: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut has_backspace: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut seen_cr: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut n_crlf: size_t = 0 as size_t;
    let mut n_lf: size_t = 0 as size_t;
    let mut n_cr: size_t = 0 as size_t;
    let mut n_nel: size_t = 0 as size_t;
    let mut executable: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut last_line_end: size_t = -(1 as ::core::ffi::c_int) as size_t;
    let mut has_long_lines: size_t = 0 as size_t;
    nbytes = trim_nuls(buf, nbytes);
    if nbytes <= 1 as size_t {
        rv = 0 as ::core::ffi::c_int;
    } else {
        if php_zend_type_core::value_is_positive(ulen)
            && php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_NO_CHECK_SOFT)
        {
            mlen = ulen.wrapping_mul(6 as size_t);
            utf8_buf = (if 0 != 0 {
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
            if php_zend_type_core::ptr_is_absent(utf8_buf.is_null()) {
                file_oomem(ms, mlen);
                current_block = 898516265783063357;
            } else {
                utf8_end = encode_utf8(utf8_buf, mlen, ubuf, ulen);
                if php_zend_type_core::ptr_is_absent(utf8_end.is_null()) {
                    rv = 0 as ::core::ffi::c_int;
                    current_block = 898516265783063357;
                } else {
                    buffer_init(
                        &raw mut bb,
                        (*b).fd,
                        &raw const (*b).st,
                        utf8_buf as *const ::core::ffi::c_void,
                        utf8_end.offset_from(utf8_buf) as ::core::ffi::c_long as size_t,
                    );
                    rv = file_softmagic(
                        ms,
                        &raw mut bb,
                        ::core::ptr::null_mut::<uint16_t>(),
                        ::core::ptr::null_mut::<uint16_t>(),
                        TEXTTEST,
                        text,
                    );
                    if rv == 0 as ::core::ffi::c_int {
                        rv = -(1 as ::core::ffi::c_int);
                    } else {
                        need_separator = 1 as ::core::ffi::c_int;
                    }
                    buffer_fini(&raw mut bb);
                    if (*ms).flags & (MAGIC_APPLE | MAGIC_EXTENSION) != 0 {
                        rv = if rv == -(1 as ::core::ffi::c_int) {
                            0 as ::core::ffi::c_int
                        } else {
                            1 as ::core::ffi::c_int
                        };
                        current_block = 898516265783063357;
                    } else {
                        current_block = 15089075282327824602;
                    }
                }
            }
        } else {
            current_block = 15089075282327824602;
        }
        match current_block {
            898516265783063357 => {}
            _ => {
                if (*ms).flags & (MAGIC_APPLE | MAGIC_EXTENSION) != 0 {
                    rv = 0 as ::core::ffi::c_int;
                } else {
                    i = 0 as size_t;
                    while i < ulen {
                        if *ubuf.offset(i as isize) == '\n' as i32 as file_unichar_t {
                            if php_zend_type_core::value_is_nonzero(seen_cr) {
                                n_crlf = n_crlf.wrapping_add(1);
                            } else {
                                n_lf = n_lf.wrapping_add(1);
                            }
                            last_line_end = i;
                        } else if php_zend_type_core::value_is_nonzero(seen_cr) {
                            n_cr = n_cr.wrapping_add(1);
                        }
                        seen_cr = (*ubuf.offset(i as isize)
                            == '\r' as i32 as file_unichar_t) as ::core::ffi::c_int;
                        if php_zend_type_core::value_is_nonzero(seen_cr) {
                            last_line_end = i;
                        }
                        if *ubuf.offset(i as isize) == 0x85 as file_unichar_t {
                            n_nel = n_nel.wrapping_add(1);
                            last_line_end = i;
                        }
                        if i > last_line_end.wrapping_add(MAXLINELEN as size_t) {
                            let mut ll: size_t = i.wrapping_sub(last_line_end);
                            if ll > has_long_lines {
                                has_long_lines = ll;
                            }
                        }
                        if *ubuf.offset(i as isize) == '\u{1b}' as i32 as file_unichar_t
                        {
                            has_escapes = 1 as ::core::ffi::c_int;
                        }
                        if *ubuf.offset(i as isize) == '\u{8}' as i32 as file_unichar_t {
                            has_backspace = 1 as ::core::ffi::c_int;
                        }
                        i = i.wrapping_add(1);
                    }
                    if strcmp(
                        type_0,
                        b"binary\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                    {
                        rv = 0 as ::core::ffi::c_int;
                    } else {
                        len = file_printedlen(ms);
                        if php_zend_type_core::value_is_nonzero(mime) {
                            if php_zend_type_core::flags_any_set(mime, MAGIC_MIME_TYPE) {
                                if php_zend_type_core::value_is_nonzero(len) {
                                    if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_CONTINUE) {
                                        rv = 1 as ::core::ffi::c_int;
                                        current_block = 898516265783063357;
                                    } else if php_zend_type_core::value_is_nonzero(need_separator)
                                        && file_separator(ms) == -(1 as ::core::ffi::c_int)
                                    {
                                        current_block = 898516265783063357;
                                    } else {
                                        current_block = 1724319918354933278;
                                    }
                                } else {
                                    current_block = 1724319918354933278;
                                }
                                match current_block {
                                    898516265783063357 => {}
                                    _ => {
                                        if file_printf(
                                            ms,
                                            b"text/plain\0" as *const u8 as *const ::core::ffi::c_char,
                                        ) == -(1 as ::core::ffi::c_int)
                                        {
                                            current_block = 898516265783063357;
                                        } else {
                                            current_block = 4488496028633655612;
                                        }
                                    }
                                }
                            } else {
                                current_block = 4488496028633655612;
                            }
                        } else {
                            if php_zend_type_core::value_is_nonzero(len) {
                                match file_replace(
                                    ms,
                                    b" text$\0" as *const u8 as *const ::core::ffi::c_char,
                                    b", \0" as *const u8 as *const ::core::ffi::c_char,
                                ) {
                                    0 => {
                                        match file_replace(
                                            ms,
                                            b" text executable$\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b", \0" as *const u8 as *const ::core::ffi::c_char,
                                        ) {
                                            0 => {
                                                current_block = 14101476551954483389;
                                                match current_block {
                                                    7069884861433811509 => {
                                                        executable = 1 as ::core::ffi::c_int;
                                                        current_block = 317151059986244064;
                                                    }
                                                    _ => {
                                                        if file_printf(
                                                            ms,
                                                            b", \0" as *const u8 as *const ::core::ffi::c_char,
                                                        ) == -(1 as ::core::ffi::c_int)
                                                        {
                                                            current_block = 898516265783063357;
                                                        } else {
                                                            current_block = 317151059986244064;
                                                        }
                                                    }
                                                }
                                            }
                                            -1 => {
                                                current_block = 898516265783063357;
                                            }
                                            _ => {
                                                current_block = 7069884861433811509;
                                                match current_block {
                                                    7069884861433811509 => {
                                                        executable = 1 as ::core::ffi::c_int;
                                                        current_block = 317151059986244064;
                                                    }
                                                    _ => {
                                                        if file_printf(
                                                            ms,
                                                            b", \0" as *const u8 as *const ::core::ffi::c_char,
                                                        ) == -(1 as ::core::ffi::c_int)
                                                        {
                                                            current_block = 898516265783063357;
                                                        } else {
                                                            current_block = 317151059986244064;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    -1 => {
                                        current_block = 898516265783063357;
                                    }
                                    _ => {
                                        current_block = 317151059986244064;
                                    }
                                }
                            } else {
                                current_block = 317151059986244064;
                            }
                            match current_block {
                                898516265783063357 => {}
                                _ => {
                                    if file_printf(
                                        ms,
                                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                        code,
                                    ) == -(1 as ::core::ffi::c_int)
                                    {
                                        current_block = 898516265783063357;
                                    } else {
                                        if php_zend_type_core::ptr_is_present(subtype.is_null()) {
                                            if file_printf(
                                                ms,
                                                b" %s\0" as *const u8 as *const ::core::ffi::c_char,
                                                subtype,
                                            ) == -(1 as ::core::ffi::c_int)
                                            {
                                                current_block = 898516265783063357;
                                            } else {
                                                current_block = 4216521074440650966;
                                            }
                                        } else {
                                            current_block = 4216521074440650966;
                                        }
                                        match current_block {
                                            898516265783063357 => {}
                                            _ => {
                                                if file_printf(
                                                    ms,
                                                    b" %s\0" as *const u8 as *const ::core::ffi::c_char,
                                                    type_0,
                                                ) == -(1 as ::core::ffi::c_int)
                                                {
                                                    current_block = 898516265783063357;
                                                } else {
                                                    if php_zend_type_core::value_is_nonzero(executable) {
                                                        if file_printf(
                                                            ms,
                                                            b" executable\0" as *const u8 as *const ::core::ffi::c_char,
                                                        ) == -(1 as ::core::ffi::c_int)
                                                        {
                                                            current_block = 898516265783063357;
                                                        } else {
                                                            current_block = 7178192492338286402;
                                                        }
                                                    } else {
                                                        current_block = 7178192492338286402;
                                                    }
                                                    match current_block {
                                                        898516265783063357 => {}
                                                        _ => {
                                                            if php_zend_type_core::value_is_nonzero(has_long_lines) {
                                                                if file_printf(
                                                                    ms,
                                                                    b", with very long lines (%zu)\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    has_long_lines,
                                                                ) == -(1 as ::core::ffi::c_int)
                                                                {
                                                                    current_block = 898516265783063357;
                                                                } else {
                                                                    current_block = 2723324002591448311;
                                                                }
                                                            } else {
                                                                current_block = 2723324002591448311;
                                                            }
                                                            match current_block {
                                                                898516265783063357 => {}
                                                                _ => {
                                                                    if php_zend_type_core::value_is_zero(n_crlf) && php_zend_type_core::value_is_zero(n_cr)
                                                                        && php_zend_type_core::value_is_zero(n_nel) && php_zend_type_core::value_is_zero(n_lf)
                                                                        || (php_zend_type_core::value_is_nonzero(n_crlf) || php_zend_type_core::value_is_nonzero(n_cr)
                                                                            || php_zend_type_core::value_is_nonzero(n_nel))
                                                                    {
                                                                        if file_printf(
                                                                            ms,
                                                                            b", with\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        ) == -(1 as ::core::ffi::c_int)
                                                                        {
                                                                            current_block = 898516265783063357;
                                                                        } else {
                                                                            if php_zend_type_core::value_is_zero(n_crlf) && php_zend_type_core::value_is_zero(n_cr)
                                                                                && php_zend_type_core::value_is_zero(n_nel) && php_zend_type_core::value_is_zero(n_lf)
                                                                            {
                                                                                if file_printf(
                                                                                    ms,
                                                                                    b" no\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                ) == -(1 as ::core::ffi::c_int)
                                                                                {
                                                                                    current_block = 898516265783063357;
                                                                                } else {
                                                                                    current_block = 2616667235040759262;
                                                                                }
                                                                            } else {
                                                                                if php_zend_type_core::value_is_nonzero(n_crlf) {
                                                                                    if file_printf(
                                                                                        ms,
                                                                                        b" CRLF\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                    ) == -(1 as ::core::ffi::c_int)
                                                                                    {
                                                                                        current_block = 898516265783063357;
                                                                                    } else if php_zend_type_core::value_is_nonzero(n_cr) || php_zend_type_core::value_is_nonzero(n_lf) || php_zend_type_core::value_is_nonzero(n_nel) {
                                                                                        if file_printf(
                                                                                            ms,
                                                                                            b",\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                        ) == -(1 as ::core::ffi::c_int)
                                                                                        {
                                                                                            current_block = 898516265783063357;
                                                                                        } else {
                                                                                            current_block = 576355610076403033;
                                                                                        }
                                                                                    } else {
                                                                                        current_block = 576355610076403033;
                                                                                    }
                                                                                } else {
                                                                                    current_block = 576355610076403033;
                                                                                }
                                                                                match current_block {
                                                                                    898516265783063357 => {}
                                                                                    _ => {
                                                                                        if php_zend_type_core::value_is_nonzero(n_cr) {
                                                                                            if file_printf(
                                                                                                ms,
                                                                                                b" CR\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                            ) == -(1 as ::core::ffi::c_int)
                                                                                            {
                                                                                                current_block = 898516265783063357;
                                                                                            } else if php_zend_type_core::value_is_nonzero(n_lf) || php_zend_type_core::value_is_nonzero(n_nel) {
                                                                                                if file_printf(
                                                                                                    ms,
                                                                                                    b",\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                ) == -(1 as ::core::ffi::c_int)
                                                                                                {
                                                                                                    current_block = 898516265783063357;
                                                                                                } else {
                                                                                                    current_block = 15237655884915618618;
                                                                                                }
                                                                                            } else {
                                                                                                current_block = 15237655884915618618;
                                                                                            }
                                                                                        } else {
                                                                                            current_block = 15237655884915618618;
                                                                                        }
                                                                                        match current_block {
                                                                                            898516265783063357 => {}
                                                                                            _ => {
                                                                                                if php_zend_type_core::value_is_nonzero(n_lf) {
                                                                                                    if file_printf(
                                                                                                        ms,
                                                                                                        b" LF\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    ) == -(1 as ::core::ffi::c_int)
                                                                                                    {
                                                                                                        current_block = 898516265783063357;
                                                                                                    } else if php_zend_type_core::value_is_nonzero(n_nel) {
                                                                                                        if file_printf(
                                                                                                            ms,
                                                                                                            b",\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                        ) == -(1 as ::core::ffi::c_int)
                                                                                                        {
                                                                                                            current_block = 898516265783063357;
                                                                                                        } else {
                                                                                                            current_block = 12070711452894729854;
                                                                                                        }
                                                                                                    } else {
                                                                                                        current_block = 12070711452894729854;
                                                                                                    }
                                                                                                } else {
                                                                                                    current_block = 12070711452894729854;
                                                                                                }
                                                                                                match current_block {
                                                                                                    898516265783063357 => {}
                                                                                                    _ => {
                                                                                                        if php_zend_type_core::value_is_nonzero(n_nel) {
                                                                                                            if file_printf(
                                                                                                                ms,
                                                                                                                b" NEL\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                            ) == -(1 as ::core::ffi::c_int)
                                                                                                            {
                                                                                                                current_block = 898516265783063357;
                                                                                                            } else {
                                                                                                                current_block = 2616667235040759262;
                                                                                                            }
                                                                                                        } else {
                                                                                                            current_block = 2616667235040759262;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            match current_block {
                                                                                898516265783063357 => {}
                                                                                _ => {
                                                                                    if file_printf(
                                                                                        ms,
                                                                                        b" line terminators\0" as *const u8
                                                                                            as *const ::core::ffi::c_char,
                                                                                    ) == -(1 as ::core::ffi::c_int)
                                                                                    {
                                                                                        current_block = 898516265783063357;
                                                                                    } else {
                                                                                        current_block = 10411727741569490626;
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    } else {
                                                                        current_block = 10411727741569490626;
                                                                    }
                                                                    match current_block {
                                                                        898516265783063357 => {}
                                                                        _ => {
                                                                            if php_zend_type_core::value_is_nonzero(has_escapes) {
                                                                                if file_printf(
                                                                                    ms,
                                                                                    b", with escape sequences\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                ) == -(1 as ::core::ffi::c_int)
                                                                                {
                                                                                    current_block = 898516265783063357;
                                                                                } else {
                                                                                    current_block = 7416055328783156979;
                                                                                }
                                                                            } else {
                                                                                current_block = 7416055328783156979;
                                                                            }
                                                                            match current_block {
                                                                                898516265783063357 => {}
                                                                                _ => {
                                                                                    if php_zend_type_core::value_is_nonzero(has_backspace) {
                                                                                        if file_printf(
                                                                                            ms,
                                                                                            b", with overstriking\0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                        ) == -(1 as ::core::ffi::c_int)
                                                                                        {
                                                                                            current_block = 898516265783063357;
                                                                                        } else {
                                                                                            current_block = 4488496028633655612;
                                                                                        }
                                                                                    } else {
                                                                                        current_block = 4488496028633655612;
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        match current_block {
                            898516265783063357 => {}
                            _ => {
                                rv = 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(utf8_buf.is_null()) {
        _efree(utf8_buf as *mut ::core::ffi::c_void);
    }
    return rv;
}
unsafe extern "C" fn encode_utf8(
    mut buf: *mut ::core::ffi::c_uchar,
    mut len: size_t,
    mut ubuf: *mut file_unichar_t,
    mut ulen: size_t,
) -> *mut ::core::ffi::c_uchar {
    let mut i: size_t = 0;
    let mut end: *mut ::core::ffi::c_uchar = buf.offset(len as isize);
    i = 0 as size_t;
    while i < ulen {
        if *ubuf.offset(i as isize) <= 0x7f as file_unichar_t {
            if (end.offset_from(buf) as ::core::ffi::c_long) < 1 as ::core::ffi::c_long {
                return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
            }
            let fresh0 = buf;
            buf = buf.offset(1);
            *fresh0 = *ubuf.offset(i as isize) as ::core::ffi::c_uchar;
        } else {
            if *ubuf.offset(i as isize) <= 0x7ff as file_unichar_t {
                if (end.offset_from(buf) as ::core::ffi::c_long)
                    < 2 as ::core::ffi::c_long
                {
                    return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                }
                let fresh1 = buf;
                buf = buf.offset(1);
                *fresh1 = (*ubuf.offset(i as isize) >> 6 as ::core::ffi::c_int)
                    .wrapping_add(0xc0 as file_unichar_t) as ::core::ffi::c_uchar;
            } else {
                if *ubuf.offset(i as isize) <= 0xffff as file_unichar_t {
                    if (end.offset_from(buf) as ::core::ffi::c_long)
                        < 3 as ::core::ffi::c_long
                    {
                        return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                    }
                    let fresh2 = buf;
                    buf = buf.offset(1);
                    *fresh2 = (*ubuf.offset(i as isize) >> 12 as ::core::ffi::c_int)
                        .wrapping_add(0xe0 as file_unichar_t) as ::core::ffi::c_uchar;
                } else {
                    if *ubuf.offset(i as isize) <= 0x1fffff as file_unichar_t {
                        if (end.offset_from(buf) as ::core::ffi::c_long)
                            < 4 as ::core::ffi::c_long
                        {
                            return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                        }
                        let fresh3 = buf;
                        buf = buf.offset(1);
                        *fresh3 = (*ubuf.offset(i as isize) >> 18 as ::core::ffi::c_int)
                            .wrapping_add(0xf0 as file_unichar_t)
                            as ::core::ffi::c_uchar;
                    } else {
                        if *ubuf.offset(i as isize) <= 0x3ffffff as file_unichar_t {
                            if (end.offset_from(buf) as ::core::ffi::c_long)
                                < 5 as ::core::ffi::c_long
                            {
                                return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                            }
                            let fresh4 = buf;
                            buf = buf.offset(1);
                            *fresh4 = (*ubuf.offset(i as isize)
                                >> 24 as ::core::ffi::c_int)
                                .wrapping_add(0xf8 as file_unichar_t)
                                as ::core::ffi::c_uchar;
                        } else if *ubuf.offset(i as isize)
                            <= 0x7fffffff as file_unichar_t
                        {
                            if (end.offset_from(buf) as ::core::ffi::c_long)
                                < 6 as ::core::ffi::c_long
                            {
                                return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
                            }
                            let fresh5 = buf;
                            buf = buf.offset(1);
                            *fresh5 = (*ubuf.offset(i as isize)
                                >> 30 as ::core::ffi::c_int)
                                .wrapping_add(0xfc as file_unichar_t)
                                as ::core::ffi::c_uchar;
                            let fresh6 = buf;
                            buf = buf.offset(1);
                            *fresh6 = (*ubuf.offset(i as isize)
                                >> 24 as ::core::ffi::c_int & 0x3f as file_unichar_t)
                                .wrapping_add(0x80 as file_unichar_t)
                                as ::core::ffi::c_uchar;
                        } else {
                            return ::core::ptr::null_mut::<::core::ffi::c_uchar>()
                        }
                        let fresh7 = buf;
                        buf = buf.offset(1);
                        *fresh7 = (*ubuf.offset(i as isize) >> 18 as ::core::ffi::c_int
                            & 0x3f as file_unichar_t)
                            .wrapping_add(0x80 as file_unichar_t)
                            as ::core::ffi::c_uchar;
                    }
                    let fresh8 = buf;
                    buf = buf.offset(1);
                    *fresh8 = (*ubuf.offset(i as isize) >> 12 as ::core::ffi::c_int
                        & 0x3f as file_unichar_t)
                        .wrapping_add(0x80 as file_unichar_t) as ::core::ffi::c_uchar;
                }
                let fresh9 = buf;
                buf = buf.offset(1);
                *fresh9 = (*ubuf.offset(i as isize) >> 6 as ::core::ffi::c_int
                    & 0x3f as file_unichar_t)
                    .wrapping_add(0x80 as file_unichar_t) as ::core::ffi::c_uchar;
            }
            let fresh10 = buf;
            buf = buf.offset(1);
            *fresh10 = (*ubuf.offset(i as isize) >> 0 as ::core::ffi::c_int
                & 0x3f as file_unichar_t)
                .wrapping_add(0x80 as file_unichar_t) as ::core::ffi::c_uchar;
        }
        i = i.wrapping_add(1);
    }
    return buf;
}
pub const MAGIC_MIME_TYPE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const MAGIC_CONTINUE: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const MAGIC_MIME_ENCODING: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const MAGIC_MIME: ::core::ffi::c_int = MAGIC_MIME_TYPE | MAGIC_MIME_ENCODING;
pub const MAGIC_APPLE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const MAGIC_EXTENSION: ::core::ffi::c_int = 0x1000000 as ::core::ffi::c_int;
pub const MAGIC_NO_CHECK_SOFT: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
