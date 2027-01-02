use php_zend_helpers::OffsetFromExt as _;
use php_zend_helpers::sys::{memcpy};
unsafe extern "C" {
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
pub type timespec = php_zend_layout::Timespec;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type ptrdiff_t = isize;
pub type zend_off_t = int64_t;
pub type stat = php_zend_layout::Stat;
pub type zend_stat_t = stat;
pub type buffer = php_zend_layout::Buffer<zend_stat_t, zend_off_t>;
pub type VALUETYPE = php_zend_layout::Valuetype;
pub type magic = php_zend_layout::Magic<C2RustUnnamed, VALUETYPE>;
pub type C2RustUnnamed = php_zend_layout::C2rustunnamedV3<C2RustUnnamed_0>;
pub type C2RustUnnamed_0 = php_zend_layout::C2rustunnamed0V4;
pub type mlist = php_zend_layout::Mlist<magic>;
pub type level_info = php_zend_layout::LevelInfo;
pub type cont = php_zend_layout::Cont<level_info>;
pub type magic_set = php_zend_layout::MagicSet<C2RustUnnamed_1, cont, out, mode_t, VALUETYPE, mlist>;
pub type C2RustUnnamed_1 = php_zend_layout::C2rustunnamed1V2;
pub type out = php_zend_layout::Out;
#[derive(Copy, Clone)]
#[repr(C)]
pub union myword {
    pub s: [::core::ffi::c_char; 4],
    pub u: uint32_t,
}
#[used]
static rcsid: [::core::ffi::c_char; 63] = { const __S: &[u8; 63] = b"@(#)$File: is_simh.c,v 1.10 2023/07/27 19:39:55 christos Exp $\0"; let mut __a = [0 as ::core::ffi::c_char; 63]; let mut __i = 0usize; while __i < 63 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a };
pub const SIMH_TAPEMARKS: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
static simh_bo: php_zend_helpers::SyncCell<myword> = php_zend_helpers::SyncCell::new(myword { s: [0; 4] });
fn swap4(mut sv: uint32_t) -> uint32_t {
    unsafe {
    let mut d: myword = myword { s: [0; 4] };
    let mut s: myword = myword { s: [0; 4] };
    s.u = sv;
    d.s[0 as ::core::ffi::c_int as usize] = s.s[3 as ::core::ffi::c_int as usize];
    d.s[1 as ::core::ffi::c_int as usize] = s.s[2 as ::core::ffi::c_int as usize];
    d.s[2 as ::core::ffi::c_int as usize] = s.s[1 as ::core::ffi::c_int as usize];
    d.s[3 as ::core::ffi::c_int as usize] = s.s[0 as ::core::ffi::c_int as usize];
    return d.u;
    }
}
fn getlen(mut uc: *mut *const ::core::ffi::c_uchar) -> uint32_t {
    unsafe {
    let mut n: uint32_t = 0;
    memcpy(
        &raw mut n as *mut ::core::ffi::c_void,
        *uc as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    *uc = (*uc).offset(::core::mem::size_of::<uint32_t>() as usize as isize);
    if (*simh_bo.as_ptr()).u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        n = swap4(n);
    }
    if n == 0xffffffff as uint32_t {
        return n;
    }
    n &= 0xffffff as uint32_t;
    if n & 1 as uint32_t != 0 {
        n = n.wrapping_add(1);
    }
    return n;
    }
}
fn simh_parse(
    mut uc: *const ::core::ffi::c_uchar,
    mut ue: *const ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    unsafe {
    let mut nbytes: uint32_t = 0;
    let mut cbytes: uint32_t = 0;
    let mut orig_uc: *const ::core::ffi::c_uchar = uc;
    let mut nt: size_t = 0 as size_t;
    let mut nr: size_t = 0 as size_t;
    memcpy(
        &raw mut (*simh_bo.as_ptr()).s as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        b"\x01\x02\x03\x04\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        4 as size_t,
    );
    while ue.c_offset_from(uc) as ptrdiff_t
        >= ::core::mem::size_of::<uint32_t>() as ptrdiff_t
    {
        nbytes = getlen(&raw mut uc);
        if (php_zend_type_core::value_is_positive(nt) || php_zend_type_core::value_is_positive(nr)) && nbytes == 0xffffffff as uint32_t {
            break;
        }
        if php_zend_type_core::value_is_zero(nbytes) {
            nt = nt.wrapping_add(1);
            if nt == SIMH_TAPEMARKS as size_t {
                break;
            }
        } else {
            uc = uc.offset(nbytes as isize);
            if (ue.c_offset_from(uc) as ptrdiff_t)
                < ::core::mem::size_of::<uint32_t>() as ptrdiff_t
            {
                break;
            }
            cbytes = getlen(&raw mut uc);
            if nbytes != cbytes {
                return 0 as ::core::ffi::c_int;
            }
            nr = nr.wrapping_add(1);
        }
    }
    if nt.wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t)
        == uc.c_offset_from(orig_uc) as ::core::ffi::c_long as size_t
    {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_zero(nr) {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub extern "C" fn file_is_simh(
    mut ms: *mut magic_set,
    mut b: *const buffer,
) -> ::core::ffi::c_int {
    unsafe {
    let mut uc: *const ::core::ffi::c_uchar = (*b).fbuf as *const ::core::ffi::c_uchar;
    let mut ue: *const ::core::ffi::c_uchar = uc.offset((*b).flen as isize);
    let mut mime: ::core::ffi::c_int = (*ms).flags & MAGIC_MIME;
    if (*ms).flags & (MAGIC_APPLE | MAGIC_EXTENSION) != 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    if simh_parse(uc, ue) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    if mime == MAGIC_MIME_ENCODING {
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(mime) {
        if file_printf(
            ms,
            b"application/SIMH-tape-data\0" as *const u8 as *const ::core::ffi::c_char,
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 1 as ::core::ffi::c_int;
    }
    if file_printf(ms, b"SIMH tape data\0" as *const u8 as *const ::core::ffi::c_char)
        == -(1 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 1 as ::core::ffi::c_int;
    }
}
pub const MAGIC_MIME_TYPE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const MAGIC_MIME_ENCODING: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const MAGIC_MIME: ::core::ffi::c_int = MAGIC_MIME_TYPE | MAGIC_MIME_ENCODING;
pub const MAGIC_APPLE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const MAGIC_EXTENSION: ::core::ffi::c_int = 0x1000000 as ::core::ffi::c_int;
