// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
extern "C" {
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __mode_t = ::core::ffi::c_uint;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type mode_t = __mode_t;
pub type int32_t = __int32_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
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
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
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
    pub _u: C2RustUnnamed_0,
    pub value: VALUETYPE,
    pub desc: [::core::ffi::c_char; 64],
    pub mimetype: [::core::ffi::c_char; 80],
    pub apple: [::core::ffi::c_char; 8],
    pub ext: [::core::ffi::c_char; 120],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub _mask: uint64_t,
    pub _s: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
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
    pub search: C2RustUnnamed_2,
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
pub struct C2RustUnnamed_2 {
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
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
#[used]
static mut rcsid: [::core::ffi::c_char; 59] = unsafe {
    ::core::mem::transmute::<
        [u8; 59],
        [::core::ffi::c_char; 59],
    >(*b"@(#)$File: der.c,v 1.28 2024/11/25 22:31:53 christos Exp $\0")
};
pub const DER_BAD: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
pub const DER_TAG_UTF8_STRING: uint32_t = 12 as uint32_t;
pub const DER_TAG_PRINTABLE_STRING: uint32_t = 19 as uint32_t;
pub const DER_TAG_IA5_STRING: uint32_t = 22 as uint32_t;
pub const DER_TAG_UTCTIME: uint32_t = 23 as uint32_t;
pub const DER_TAG_LAST: ::core::ffi::c_int = 0x25 as ::core::ffi::c_int;
static mut der__tag: [*const ::core::ffi::c_char; 37] = [
    b"eoc\0" as *const u8 as *const ::core::ffi::c_char,
    b"bool\0" as *const u8 as *const ::core::ffi::c_char,
    b"int\0" as *const u8 as *const ::core::ffi::c_char,
    b"bit_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"octet_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"null\0" as *const u8 as *const ::core::ffi::c_char,
    b"obj_id\0" as *const u8 as *const ::core::ffi::c_char,
    b"obj_desc\0" as *const u8 as *const ::core::ffi::c_char,
    b"ext\0" as *const u8 as *const ::core::ffi::c_char,
    b"real\0" as *const u8 as *const ::core::ffi::c_char,
    b"enum\0" as *const u8 as *const ::core::ffi::c_char,
    b"embed\0" as *const u8 as *const ::core::ffi::c_char,
    b"utf8_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"rel_oid\0" as *const u8 as *const ::core::ffi::c_char,
    b"time\0" as *const u8 as *const ::core::ffi::c_char,
    b"res2\0" as *const u8 as *const ::core::ffi::c_char,
    b"seq\0" as *const u8 as *const ::core::ffi::c_char,
    b"set\0" as *const u8 as *const ::core::ffi::c_char,
    b"num_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"prt_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"t61_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"vid_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"ia5_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"utc_time\0" as *const u8 as *const ::core::ffi::c_char,
    b"gen_time\0" as *const u8 as *const ::core::ffi::c_char,
    b"gr_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"vis_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"gen_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"univ_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"char_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"bmp_str\0" as *const u8 as *const ::core::ffi::c_char,
    b"date\0" as *const u8 as *const ::core::ffi::c_char,
    b"tod\0" as *const u8 as *const ::core::ffi::c_char,
    b"datetime\0" as *const u8 as *const ::core::ffi::c_char,
    b"duration\0" as *const u8 as *const ::core::ffi::c_char,
    b"oid-iri\0" as *const u8 as *const ::core::ffi::c_char,
    b"rel-oid-iri\0" as *const u8 as *const ::core::ffi::c_char,
];
unsafe extern "C" fn gettag(
    mut c: *const uint8_t,
    mut p: *mut size_t,
    mut l: size_t,
) -> uint32_t {
    let mut tag: uint32_t = 0;
    if *p >= l {
        return DER_BAD;
    }
    let fresh2 = *p;
    *p = (*p).wrapping_add(1);
    tag = (*c.offset(fresh2 as isize) as ::core::ffi::c_int & 0x1f as ::core::ffi::c_int)
        as uint32_t;
    if tag != 0x1f as uint32_t {
        return tag;
    }
    if *p >= l {
        return DER_BAD;
    }
    while *c.offset(*p as isize) as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
        let fresh3 = *p;
        *p = (*p).wrapping_add(1);
        tag = tag
            .wrapping_mul(128 as uint32_t)
            .wrapping_add(*c.offset(fresh3 as isize) as uint32_t)
            .wrapping_sub(0x80 as uint32_t);
        if *p >= l {
            return DER_BAD;
        }
    }
    return tag;
}
unsafe extern "C" fn getlength(
    mut c: *const uint8_t,
    mut p: *mut size_t,
    mut l: size_t,
) -> uint32_t {
    let mut digits: uint8_t = 0;
    let mut i: uint8_t = 0;
    let mut len: size_t = 0;
    let mut is_onebyte_result: ::core::ffi::c_int = 0;
    if *p >= l {
        return DER_BAD;
    }
    is_onebyte_result = (*c.offset(*p as isize) as ::core::ffi::c_int
        & 0x80 as ::core::ffi::c_int == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    let fresh0 = *p;
    *p = (*p).wrapping_add(1);
    digits = (*c.offset(fresh0 as isize) as ::core::ffi::c_int
        & 0x7f as ::core::ffi::c_int) as uint8_t;
    if (*p).wrapping_add(digits as size_t) >= l {
        return DER_BAD;
    }
    if php_zend_type_core::value_is_nonzero(is_onebyte_result) {
        return digits as uint32_t;
    }
    len = 0 as size_t;
    i = 0 as uint8_t;
    while (i as ::core::ffi::c_int) < digits as ::core::ffi::c_int {
        let fresh1 = *p;
        *p = (*p).wrapping_add(1);
        len = len << 8 as ::core::ffi::c_int | *c.offset(fresh1 as isize) as size_t;
        i = i.wrapping_add(1);
    }
    if len > (UINT32_MAX as size_t).wrapping_sub(*p) || (*p).wrapping_add(len) > l {
        return DER_BAD;
    }
    return len as uint32_t;
}
unsafe extern "C" fn der_tag(
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut tag: uint32_t,
) -> *const ::core::ffi::c_char {
    if tag < DER_TAG_LAST as uint32_t {
        strlcpy(buf, der__tag[tag as usize], len);
    } else {
        ap_php_snprintf(
            buf,
            len,
            b"%#x\0" as *const u8 as *const ::core::ffi::c_char,
            tag,
        );
    }
    return buf;
}
unsafe extern "C" fn der_data(
    mut buf: *mut ::core::ffi::c_char,
    mut blen: size_t,
    mut tag: uint32_t,
    mut q: *const ::core::ffi::c_void,
    mut len: uint32_t,
) -> ::core::ffi::c_int {
    let mut i: uint32_t = 0;
    let mut d: *const uint8_t = q as *const uint8_t;
    match tag {
        19 | 12 | 22 => {
            return ap_php_snprintf(
                buf,
                blen,
                b"%.*s\0" as *const u8 as *const ::core::ffi::c_char,
                len,
                q as uintptr_t as *const ::core::ffi::c_char,
            );
        }
        23 => {
            if !(len < 12 as uint32_t) {
                return ap_php_snprintf(
                    buf,
                    blen,
                    b"20%c%c-%c%c-%c%c %c%c:%c%c:%c%c GMT\0" as *const u8
                        as *const ::core::ffi::c_char,
                    *d.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *d.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *d.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *d.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *d.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *d.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *d.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *d.offset(7 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *d.offset(8 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *d.offset(9 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *d.offset(10 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                    *d.offset(11 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
                );
            }
        }
        _ => {}
    }
    i = 0 as uint32_t;
    while i < len {
        let mut z: uint32_t = i << 1 as ::core::ffi::c_int;
        if (z as size_t) < blen.wrapping_sub(2 as size_t) {
            ap_php_snprintf(
                buf.offset(z as isize),
                blen.wrapping_sub(z as size_t),
                b"%.2x\0" as *const u8 as *const ::core::ffi::c_char,
                *d.offset(i as isize) as ::core::ffi::c_int,
            );
        }
        i = i.wrapping_add(1);
    }
    return len.wrapping_mul(2 as uint32_t) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn der_offs(
    mut ms: *mut magic_set,
    mut m: *mut magic,
    mut nbytes: size_t,
) -> ::core::ffi::c_int {
    let mut b: *const uint8_t = (*ms).search.s as uintptr_t as *const uint8_t;
    let mut offs: size_t = 0 as size_t;
    let mut len: size_t = if php_zend_type_core::value_is_nonzero((*ms).search.s_len) {
        (*ms).search.s_len
    } else {
        nbytes
    };
    if gettag(b, &raw mut offs, len) == DER_BAD {
        return -(1 as ::core::ffi::c_int);
    }
    let mut tlen: uint32_t = getlength(b, &raw mut offs, len);
    if tlen == DER_BAD {
        return -(1 as ::core::ffi::c_int);
    }
    offs = offs
        .wrapping_add((*ms).offset.wrapping_add((*m).offset as uint32_t) as size_t);
    if php_zend_type_core::value_is_nonzero((*m).cont_level as ::core::ffi::c_int) {
        if offs.wrapping_add(tlen as size_t) > nbytes {
            return -(1 as ::core::ffi::c_int);
        }
        (*(*ms)
            .c
            .li
            .offset(
                ((*m).cont_level as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    as isize,
            ))
            .off = offs.wrapping_add(tlen as size_t) as ::core::ffi::c_int as int32_t;
    }
    return offs as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn der_cmp(
    mut ms: *mut magic_set,
    mut m: *mut magic,
) -> ::core::ffi::c_int {
    let mut b: *const uint8_t = (*ms).search.s as uintptr_t as *const uint8_t;
    let mut s: *const ::core::ffi::c_char = &raw mut (*m).value.s
        as *mut ::core::ffi::c_char;
    let mut offs: size_t = 0 as size_t;
    let mut len: size_t = (*ms).search.s_len;
    let mut tag: uint32_t = 0;
    let mut tlen: uint32_t = 0;
    let mut buf: [::core::ffi::c_char; 128] = [0; 128];
    tag = gettag(b, &raw mut offs, len);
    if tag == DER_BAD {
        return -(1 as ::core::ffi::c_int);
    }
    tlen = getlength(b, &raw mut offs, len);
    if tlen == DER_BAD {
        return -(1 as ::core::ffi::c_int);
    }
    der_tag(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
        tag,
    );
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
        fprintf(
            stderr,
            b"%s: tag %p got=%s exp=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"der_cmp\0" as *const u8 as *const ::core::ffi::c_char,
            b,
            &raw mut buf as *mut ::core::ffi::c_char,
            s,
        );
    }
    let mut slen: size_t = strlen(&raw mut buf as *mut ::core::ffi::c_char);
    if strncmp(&raw mut buf as *mut ::core::ffi::c_char, s, slen)
        != 0 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    s = s.offset(slen as isize);
    loop {
        match *s as ::core::ffi::c_int {
            0 => return 1 as ::core::ffi::c_int,
            61 => {
                s = s.offset(1);
                der_data(
                    &raw mut buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                    tag,
                    b.offset(offs as isize) as *const ::core::ffi::c_void,
                    tlen,
                );
                if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                    fprintf(
                        stderr,
                        b"%s: data %s %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        b"der_cmp\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        s,
                    );
                }
                if strcmp(&raw mut buf as *mut ::core::ffi::c_char, s)
                    != 0 as ::core::ffi::c_int
                    && strcmp(b"x\0" as *const u8 as *const ::core::ffi::c_char, s)
                        != 0 as ::core::ffi::c_int
                {
                    return 0 as ::core::ffi::c_int;
                }
                strlcpy(
                    &raw mut (*ms).ms_value.s as *mut ::core::ffi::c_char,
                    &raw mut buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                );
                return 1 as ::core::ffi::c_int;
            }
            _ => {
                if *(*__ctype_b_loc())
                    .offset(*s as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int == 0
                {
                    return 0 as ::core::ffi::c_int;
                }
                slen = 0 as size_t;
                loop {
                    slen = slen
                        .wrapping_mul(10 as size_t)
                        .wrapping_add(*s as size_t)
                        .wrapping_sub('0' as i32 as size_t);
                    s = s.offset(1);
                    if !(*(*__ctype_b_loc())
                        .offset(
                            *s as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                        ) as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int != 0)
                    {
                        break;
                    }
                }
                if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_DEBUG) {
                    fprintf(
                        stderr,
                        b"%s: len %zu %u\n\0" as *const u8 as *const ::core::ffi::c_char,
                        b"der_cmp\0" as *const u8 as *const ::core::ffi::c_char,
                        slen,
                        tlen,
                    );
                }
                if tlen as size_t != slen {
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
    };
}
pub const MAGIC_DEBUG: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
