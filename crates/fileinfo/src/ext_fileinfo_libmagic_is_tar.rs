extern "C" {
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct header {
    pub name: [::core::ffi::c_char; 100],
    pub mode: [::core::ffi::c_char; 8],
    pub uid: [::core::ffi::c_char; 8],
    pub gid: [::core::ffi::c_char; 8],
    pub size: [::core::ffi::c_char; 12],
    pub mtime: [::core::ffi::c_char; 12],
    pub chksum: [::core::ffi::c_char; 8],
    pub linkflag: ::core::ffi::c_char,
    pub linkname: [::core::ffi::c_char; 100],
    pub magic: [::core::ffi::c_char; 8],
    pub uname: [::core::ffi::c_char; 32],
    pub gname: [::core::ffi::c_char; 32],
    pub devmajor: [::core::ffi::c_char; 8],
    pub devminor: [::core::ffi::c_char; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union record {
    pub charptr: [::core::ffi::c_uchar; 512],
    pub header: header,
}
#[used]
static mut rcsid: [::core::ffi::c_char; 62] = unsafe {
    ::core::mem::transmute::<
        [u8; 62],
        [::core::ffi::c_char; 62],
    >(*b"@(#)$File: is_tar.c,v 1.50 2022/12/26 17:31:14 christos Exp $\0")
};
static mut tartype: [[::core::ffi::c_char; 32]; 3] = unsafe {
    [
        ::core::mem::transmute::<
            [u8; 32],
            [::core::ffi::c_char; 32],
        >(*b"tar archive\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<
            [u8; 32],
            [::core::ffi::c_char; 32],
        >(*b"POSIX tar archive\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
        ::core::mem::transmute::<
            [u8; 32],
            [::core::ffi::c_char; 32],
        >(*b"POSIX tar archive (GNU)\0\0\0\0\0\0\0\0\0"),
    ]
};
#[no_mangle]
pub unsafe extern "C" fn file_is_tar(
    mut ms: *mut magic_set,
    mut b: *const buffer,
) -> ::core::ffi::c_int {
    let mut buf: *const ::core::ffi::c_uchar = (*b).fbuf as *const ::core::ffi::c_uchar;
    let mut nbytes: size_t = (*b).flen;
    let mut tar: ::core::ffi::c_int = 0;
    let mut mime: ::core::ffi::c_int = (*ms).flags & MAGIC_MIME;
    if (*ms).flags & (MAGIC_APPLE | MAGIC_EXTENSION) != 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    tar = is_tar(buf, nbytes);
    if tar < 1 as ::core::ffi::c_int || tar > 3 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    if mime == MAGIC_MIME_ENCODING {
        return 1 as ::core::ffi::c_int;
    }
    if file_printf(
        ms,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        (if php_zend_type_core::value_is_nonzero(mime) {
            b"application/x-tar\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            &raw const *(&raw const tartype as *const [::core::ffi::c_char; 32])
                .offset((tar - 1 as ::core::ffi::c_int) as isize)
                as *const ::core::ffi::c_char
        }),
    ) == -(1 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn is_tar(
    mut buf: *const ::core::ffi::c_uchar,
    mut nbytes: size_t,
) -> ::core::ffi::c_int {
    static mut gpkg_match: [::core::ffi::c_char; 8] = unsafe {
        ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"/gpkg-1\0")
    };
    let mut header: *const record = buf as uintptr_t as *const ::core::ffi::c_void
        as uintptr_t as *const record;
    let mut i: size_t = 0;
    let mut sum: ::core::ffi::c_int = 0;
    let mut recsum: ::core::ffi::c_int = 0;
    let mut p: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut ep: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut nulp: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if nbytes < ::core::mem::size_of::<record>() as usize {
        return 0 as ::core::ffi::c_int;
    }
    nulp = memchr(
        &raw const (*header).header.name as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 100]>() as size_t,
    ) as *const ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(nulp.is_null())
        && nulp
            >= (&raw const (*header).header.name as *const ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize as isize,
                )
        && memcmp(
            nulp
                .offset(
                    -(::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize
                        as isize),
                )
                .offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            &raw const gpkg_match as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
        ) == 0 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    recsum = from_oct(
        &raw const (*header).header.chksum as *const ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
    );
    sum = 0 as ::core::ffi::c_int;
    p = &raw const (*header).charptr as *const ::core::ffi::c_uchar;
    ep = (&raw const (*header).charptr as *const ::core::ffi::c_uchar)
        .offset(::core::mem::size_of::<record>() as usize as isize);
    while p < ep {
        let fresh0 = p;
        p = p.offset(1);
        sum += *fresh0 as ::core::ffi::c_int;
    }
    i = 0 as size_t;
    while i < ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize {
        sum -= (*header).header.chksum[i as usize] as ::core::ffi::c_int;
        i = i.wrapping_add(1);
    }
    sum = (sum as ::core::ffi::c_ulong)
        .wrapping_add(
            (' ' as i32 as usize)
                .wrapping_mul(
                    ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize,
                ) as ::core::ffi::c_ulong,
        ) as ::core::ffi::c_int as ::core::ffi::c_int;
    if sum != recsum {
        return 0 as ::core::ffi::c_int;
    }
    if strncmp(
        &raw const (*header).header.magic as *const ::core::ffi::c_char,
        GNUTMAGIC.as_ptr(),
        ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        return 3 as ::core::ffi::c_int;
    }
    if strncmp(
        &raw const (*header).header.magic as *const ::core::ffi::c_char,
        TMAGIC.as_ptr(),
        ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
    ) == 0 as ::core::ffi::c_int
    {
        return 2 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn from_oct(
    mut where_0: *const ::core::ffi::c_char,
    mut digs: size_t,
) -> ::core::ffi::c_int {
    let mut value: ::core::ffi::c_int = 0;
    if php_zend_type_core::value_is_zero(digs) {
        return -(1 as ::core::ffi::c_int);
    }
    while *(*__ctype_b_loc())
        .offset(*where_0 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        where_0 = where_0.offset(1);
        let fresh1 = digs;
        digs = digs.wrapping_sub(1);
        if php_zend_type_core::value_is_zero(fresh1) {
            return -(1 as ::core::ffi::c_int);
        }
    }
    value = 0 as ::core::ffi::c_int;
    while php_zend_type_core::value_is_positive(digs)
        && (*where_0 as ::core::ffi::c_int >= '0' as i32
            && *where_0 as ::core::ffi::c_int <= '7' as i32)
    {
        let fresh2 = where_0;
        where_0 = where_0.offset(1);
        value = value << 3 as ::core::ffi::c_int
            | *fresh2 as ::core::ffi::c_int - '0' as i32;
        digs = digs.wrapping_sub(1);
    }
    if php_zend_type_core::value_is_positive(digs) && php_zend_type_core::value_is_nonzero(*where_0 as ::core::ffi::c_int)
        && *(*__ctype_b_loc())
            .offset(*where_0 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int == 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    return value;
}
pub const MAGIC_MIME_TYPE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const MAGIC_MIME_ENCODING: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const MAGIC_MIME: ::core::ffi::c_int = MAGIC_MIME_TYPE | MAGIC_MIME_ENCODING;
pub const MAGIC_APPLE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const MAGIC_EXTENSION: ::core::ffi::c_int = 0x1000000 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const TMAGIC: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"ustar\0")
};
pub const GNUTMAGIC: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"ustar  \0")
};
