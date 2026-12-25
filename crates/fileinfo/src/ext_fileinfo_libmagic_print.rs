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
    fn strtoull(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulonglong;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcspn(
        __s: *const ::core::ffi::c_char,
        __reject: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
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
    fn vasprintf(
        __ptr: *mut *mut ::core::ffi::c_char,
        __f: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn fputc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn strftime(
        __s: *mut ::core::ffi::c_char,
        __maxsize: size_t,
        __format: *const ::core::ffi::c_char,
        __tp: *const tm,
    ) -> size_t;
    fn gmtime_r(__timer: *const time_t, __tp: *mut tm) -> *mut tm;
    fn localtime_r(__timer: *const time_t, __tp: *mut tm) -> *mut tm;
    fn asctime_r(
        __tp: *const tm,
        __buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn tzset();
    fn file_print_guid(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const uint64_t,
    ) -> ::core::ffi::c_int;
    fn file_varint2uintmax_t(
        _: *const ::core::ffi::c_uchar,
        _: ::core::ffi::c_int,
        _: *mut size_t,
    ) -> uintmax_t;
    fn file_showstr(_: *mut FILE, _: *const ::core::ffi::c_char, _: size_t);
    static mut file_names: [*const ::core::ffi::c_char; 0];
    static file_nnames: size_t;
    fn cdf_timestamp_to_timespec(
        _: *mut timespec,
        _: cdf_timestamp_t,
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
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __mode_t = ::core::ffi::c_uint;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type mode_t = __mode_t;
pub type time_t = __time_t;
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
pub type intmax_t = i64;
pub type uintmax_t = u64;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tm {
    pub tm_sec: ::core::ffi::c_int,
    pub tm_min: ::core::ffi::c_int,
    pub tm_hour: ::core::ffi::c_int,
    pub tm_mday: ::core::ffi::c_int,
    pub tm_mon: ::core::ffi::c_int,
    pub tm_year: ::core::ffi::c_int,
    pub tm_wday: ::core::ffi::c_int,
    pub tm_yday: ::core::ffi::c_int,
    pub tm_isdst: ::core::ffi::c_int,
    pub tm_gmtoff: ::core::ffi::c_long,
    pub tm_zone: *const ::core::ffi::c_char,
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
pub type cdf_timestamp_t = int64_t;
pub const INDIR: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const UNSIGNED: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const FILE_BYTE: ::core::ffi::c_int = 1;
pub const FILE_SHORT: ::core::ffi::c_int = 2;
pub const FILE_DEFAULT: ::core::ffi::c_int = 3;
pub const FILE_LONG: ::core::ffi::c_int = 4;
pub const FILE_STRING: ::core::ffi::c_int = 5;
pub const FILE_DATE: ::core::ffi::c_int = 6;
pub const FILE_BESHORT: ::core::ffi::c_int = 7;
pub const FILE_BELONG: ::core::ffi::c_int = 8;
pub const FILE_BEDATE: ::core::ffi::c_int = 9;
pub const FILE_LESHORT: ::core::ffi::c_int = 10;
pub const FILE_LELONG: ::core::ffi::c_int = 11;
pub const FILE_LEDATE: ::core::ffi::c_int = 12;
pub const FILE_PSTRING: ::core::ffi::c_int = 13;
pub const FILE_LDATE: ::core::ffi::c_int = 14;
pub const FILE_BELDATE: ::core::ffi::c_int = 15;
pub const FILE_LELDATE: ::core::ffi::c_int = 16;
pub const FILE_REGEX: ::core::ffi::c_int = 17;
pub const FILE_BESTRING16: ::core::ffi::c_int = 18;
pub const FILE_LESTRING16: ::core::ffi::c_int = 19;
pub const FILE_SEARCH: ::core::ffi::c_int = 20;
pub const FILE_MEDATE: ::core::ffi::c_int = 21;
pub const FILE_MELDATE: ::core::ffi::c_int = 22;
pub const FILE_MELONG: ::core::ffi::c_int = 23;
pub const FILE_QUAD: ::core::ffi::c_int = 24;
pub const FILE_LEQUAD: ::core::ffi::c_int = 25;
pub const FILE_BEQUAD: ::core::ffi::c_int = 26;
pub const FILE_QDATE: ::core::ffi::c_int = 27;
pub const FILE_LEQDATE: ::core::ffi::c_int = 28;
pub const FILE_BEQDATE: ::core::ffi::c_int = 29;
pub const FILE_QLDATE: ::core::ffi::c_int = 30;
pub const FILE_LEQLDATE: ::core::ffi::c_int = 31;
pub const FILE_BEQLDATE: ::core::ffi::c_int = 32;
pub const FILE_FLOAT: ::core::ffi::c_int = 33;
pub const FILE_BEFLOAT: ::core::ffi::c_int = 34;
pub const FILE_LEFLOAT: ::core::ffi::c_int = 35;
pub const FILE_DOUBLE: ::core::ffi::c_int = 36;
pub const FILE_BEDOUBLE: ::core::ffi::c_int = 37;
pub const FILE_LEDOUBLE: ::core::ffi::c_int = 38;
pub const FILE_INDIRECT: ::core::ffi::c_int = 41;
pub const FILE_QWDATE: ::core::ffi::c_int = 42;
pub const FILE_LEQWDATE: ::core::ffi::c_int = 43;
pub const FILE_BEQWDATE: ::core::ffi::c_int = 44;
pub const FILE_NAME: ::core::ffi::c_int = 45;
pub const FILE_USE: ::core::ffi::c_int = 46;
pub const FILE_DER: ::core::ffi::c_int = 48;
pub const FILE_GUID: ::core::ffi::c_int = 49;
pub const FILE_OFFSET: ::core::ffi::c_int = 50;
pub const FILE_BEVARINT: ::core::ffi::c_int = 51;
pub const FILE_LEVARINT: ::core::ffi::c_int = 52;
pub const FILE_MSDOSDATE: ::core::ffi::c_int = 53;
pub const FILE_LEMSDOSDATE: ::core::ffi::c_int = 54;
pub const FILE_BEMSDOSDATE: ::core::ffi::c_int = 55;
pub const FILE_MSDOSTIME: ::core::ffi::c_int = 56;
pub const FILE_LEMSDOSTIME: ::core::ffi::c_int = 57;
pub const FILE_BEMSDOSTIME: ::core::ffi::c_int = 58;
pub const FILE_OCTAL: ::core::ffi::c_int = 59;
pub const FILE_OPS: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"&|^+-*/%\0")
};
pub const FILE_OPS_MASK: ::core::ffi::c_int = 0x7 as ::core::ffi::c_int;
pub const FILE_OPINVERSE: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
pub const STRING_COMPACT_WHITESPACE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const STRING_COMPACT_OPTIONAL_WHITESPACE: ::core::ffi::c_int = (1
    as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const STRING_IGNORE_LOWERCASE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const STRING_IGNORE_UPPERCASE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const REGEX_OFFSET_START: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const STRING_TEXTTEST: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const STRING_BINTEST: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const PSTRING_1_BE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const PSTRING_2_BE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 8 as ::core::ffi::c_int;
pub const PSTRING_2_LE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
pub const PSTRING_4_BE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 10 as ::core::ffi::c_int;
pub const PSTRING_4_LE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 11 as ::core::ffi::c_int;
pub const PSTRING_LENGTH_INCLUDES_ITSELF: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 12 as ::core::ffi::c_int;
pub const CHAR_COMPACT_WHITESPACE: ::core::ffi::c_int = 'W' as i32;
pub const CHAR_COMPACT_OPTIONAL_WHITESPACE: ::core::ffi::c_int = 'w' as i32;
pub const CHAR_IGNORE_LOWERCASE: ::core::ffi::c_int = 'c' as i32;
pub const CHAR_IGNORE_UPPERCASE: ::core::ffi::c_int = 'C' as i32;
pub const CHAR_REGEX_OFFSET_START: ::core::ffi::c_int = 's' as i32;
pub const CHAR_TEXTTEST: ::core::ffi::c_int = 't' as i32;
pub const CHAR_BINTEST: ::core::ffi::c_int = 'b' as i32;
pub const CHAR_PSTRING_1_BE: ::core::ffi::c_int = 'B' as i32;
pub const CHAR_PSTRING_2_BE: ::core::ffi::c_int = 'H' as i32;
pub const CHAR_PSTRING_2_LE: ::core::ffi::c_int = 'h' as i32;
pub const CHAR_PSTRING_4_BE: ::core::ffi::c_int = 'L' as i32;
pub const CHAR_PSTRING_4_LE: ::core::ffi::c_int = 'l' as i32;
pub const CHAR_PSTRING_LENGTH_INCLUDES_ITSELF: ::core::ffi::c_int = 'J' as i32;
pub const FILE_T_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FILE_T_WINDOWS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[used]
static mut rcsid: [::core::ffi::c_char; 62] = unsafe {
    ::core::mem::transmute::<
        [u8; 62],
        [::core::ffi::c_char; 62],
    >(*b"@(#)$File: print.c,v 1.106 2024/09/01 13:50:01 christos Exp $\0")
};
#[no_mangle]
pub unsafe extern "C" fn file_mdump(mut m: *mut magic) {
    static mut optyp: [::core::ffi::c_char; 9] = FILE_OPS;
    let mut tbuf: [::core::ffi::c_char; 256] = [0; 256];
    fprintf(
        stderr,
        b"%s, %u: %.*s %d\0" as *const u8 as *const ::core::ffi::c_char,
        if (*m).desc[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            == '\0' as i32
        {
            (&raw mut (*m).desc as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char
        } else {
            b"*unknown*\0" as *const u8 as *const ::core::ffi::c_char
        },
        (*m).lineno,
        ((*m).cont_level as ::core::ffi::c_int & 7 as ::core::ffi::c_int)
            + 1 as ::core::ffi::c_int,
        b">>>>>>>>\0" as *const u8 as *const ::core::ffi::c_char,
        (*m).offset,
    );
    if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, INDIR) {
        fprintf(
            stderr,
            b"(%s,\0" as *const u8 as *const ::core::ffi::c_char,
            if ((*m).in_type as size_t) < file_nnames {
                *(&raw mut file_names as *mut *const ::core::ffi::c_char)
                    .offset((*m).in_type as isize)
            } else {
                b"*bad in_type*\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        if php_zend_type_core::flags_any_set((*m).in_op as ::core::ffi::c_int, FILE_OPINVERSE) {
            fputc('~' as i32, stderr);
        }
        fprintf(
            stderr,
            b"%c%d),\0" as *const u8 as *const ::core::ffi::c_char,
            if (((*m).in_op as ::core::ffi::c_int & 0x7 as ::core::ffi::c_int) as size_t)
                < (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            {
                optyp[((*m).in_op as ::core::ffi::c_int & FILE_OPS_MASK) as usize]
                    as ::core::ffi::c_int
            } else {
                '?' as i32
            },
            (*m).in_offset,
        );
    }
    fprintf(
        stderr,
        b" %s%s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::flags_any_set((*m).flag as ::core::ffi::c_int, UNSIGNED) {
            b"u\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if ((*m).type_0 as size_t) < file_nnames {
            *(&raw mut file_names as *mut *const ::core::ffi::c_char)
                .offset((*m).type_0 as isize)
        } else {
            b"*bad type\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    if php_zend_type_core::flags_any_set((*m).mask_op as ::core::ffi::c_int, FILE_OPINVERSE) {
        fputc('~' as i32, stderr);
    }
    if (*m).type_0 as ::core::ffi::c_int == FILE_STRING
        || (*m).type_0 as ::core::ffi::c_int == FILE_PSTRING
        || (*m).type_0 as ::core::ffi::c_int == FILE_BESTRING16
        || (*m).type_0 as ::core::ffi::c_int == FILE_LESTRING16
        || (*m).type_0 as ::core::ffi::c_int == FILE_REGEX
        || (*m).type_0 as ::core::ffi::c_int == FILE_SEARCH
        || (*m).type_0 as ::core::ffi::c_int == FILE_INDIRECT
        || (*m).type_0 as ::core::ffi::c_int == FILE_NAME
        || (*m).type_0 as ::core::ffi::c_int == FILE_USE
        || (*m).type_0 as ::core::ffi::c_int == FILE_OCTAL
    {
        if php_zend_type_core::value_is_nonzero((*m)._u._s._flags) {
            fputc('/' as i32, stderr);
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, STRING_COMPACT_WHITESPACE as uint32_t) {
                fputc(CHAR_COMPACT_WHITESPACE, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, STRING_COMPACT_OPTIONAL_WHITESPACE as uint32_t) {
                fputc(CHAR_COMPACT_OPTIONAL_WHITESPACE, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, STRING_IGNORE_LOWERCASE as uint32_t) {
                fputc(CHAR_IGNORE_LOWERCASE, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, STRING_IGNORE_UPPERCASE as uint32_t) {
                fputc(CHAR_IGNORE_UPPERCASE, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, REGEX_OFFSET_START as uint32_t) {
                fputc(CHAR_REGEX_OFFSET_START, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, STRING_TEXTTEST as uint32_t) {
                fputc(CHAR_TEXTTEST, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, STRING_BINTEST as uint32_t) {
                fputc(CHAR_BINTEST, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, PSTRING_1_BE as uint32_t) {
                fputc(CHAR_PSTRING_1_BE, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, PSTRING_2_BE as uint32_t) {
                fputc(CHAR_PSTRING_2_BE, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, PSTRING_2_LE as uint32_t) {
                fputc(CHAR_PSTRING_2_LE, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, PSTRING_4_BE as uint32_t) {
                fputc(CHAR_PSTRING_4_BE, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, PSTRING_4_LE as uint32_t) {
                fputc(CHAR_PSTRING_4_LE, stderr);
            }
            if php_zend_type_core::flags_any_set((*m)._u._s._flags, PSTRING_LENGTH_INCLUDES_ITSELF as uint32_t) {
                fputc(CHAR_PSTRING_LENGTH_INCLUDES_ITSELF, stderr);
            }
        }
        if php_zend_type_core::value_is_nonzero((*m)._u._s._count) {
            fprintf(
                stderr,
                b"/%u\0" as *const u8 as *const ::core::ffi::c_char,
                (*m)._u._s._count,
            );
        }
    } else {
        if (((*m).mask_op as ::core::ffi::c_int & 0x7 as ::core::ffi::c_int) as size_t)
            < (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
        {
            fputc(
                optyp[((*m).mask_op as ::core::ffi::c_int & FILE_OPS_MASK) as usize]
                    as ::core::ffi::c_int,
                stderr,
            );
        } else {
            fputc('?' as i32, stderr);
        }
        if php_zend_type_core::value_is_nonzero((*m)._u._mask) {
            fprintf(
                stderr,
                b"%.8llx\0" as *const u8 as *const ::core::ffi::c_char,
                (*m)._u._mask as ::core::ffi::c_ulonglong,
            );
        }
    }
    fprintf(
        stderr,
        b",%c\0" as *const u8 as *const ::core::ffi::c_char,
        (*m).reln as ::core::ffi::c_int,
    );
    if (*m).reln as ::core::ffi::c_int != 'x' as i32 {
        match (*m).type_0 as ::core::ffi::c_int {
            FILE_BYTE
            | FILE_SHORT
            | FILE_LONG
            | FILE_LESHORT
            | FILE_LELONG
            | FILE_MELONG
            | FILE_BESHORT
            | FILE_BELONG
            | FILE_INDIRECT => {
                fprintf(
                    stderr,
                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                    (*m).value.l as int32_t,
                );
            }
            FILE_BEQUAD | FILE_LEQUAD | FILE_QUAD | FILE_OFFSET => {
                fprintf(
                    stderr,
                    b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
                    (*m).value.q as ::core::ffi::c_longlong,
                );
            }
            FILE_PSTRING
            | FILE_STRING
            | FILE_REGEX
            | FILE_BESTRING16
            | FILE_LESTRING16
            | FILE_SEARCH => {
                file_showstr(
                    stderr,
                    &raw mut (*m).value.s as *mut ::core::ffi::c_char,
                    (*m).vallen as size_t,
                );
            }
            FILE_DATE | FILE_LEDATE | FILE_BEDATE | FILE_MEDATE => {
                fprintf(
                    stderr,
                    b"%s,\0" as *const u8 as *const ::core::ffi::c_char,
                    file_fmtdatetime(
                        &raw mut tbuf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        (*m).value.l as uint64_t,
                        0 as ::core::ffi::c_int,
                    ),
                );
            }
            FILE_LDATE | FILE_LELDATE | FILE_BELDATE | FILE_MELDATE => {
                fprintf(
                    stderr,
                    b"%s,\0" as *const u8 as *const ::core::ffi::c_char,
                    file_fmtdatetime(
                        &raw mut tbuf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        (*m).value.l as uint64_t,
                        FILE_T_LOCAL,
                    ),
                );
            }
            FILE_QDATE | FILE_LEQDATE | FILE_BEQDATE => {
                fprintf(
                    stderr,
                    b"%s,\0" as *const u8 as *const ::core::ffi::c_char,
                    file_fmtdatetime(
                        &raw mut tbuf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        (*m).value.q,
                        0 as ::core::ffi::c_int,
                    ),
                );
            }
            FILE_QLDATE | FILE_LEQLDATE | FILE_BEQLDATE => {
                fprintf(
                    stderr,
                    b"%s,\0" as *const u8 as *const ::core::ffi::c_char,
                    file_fmtdatetime(
                        &raw mut tbuf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        (*m).value.q,
                        FILE_T_LOCAL,
                    ),
                );
            }
            FILE_QWDATE | FILE_LEQWDATE | FILE_BEQWDATE => {
                fprintf(
                    stderr,
                    b"%s,\0" as *const u8 as *const ::core::ffi::c_char,
                    file_fmtdatetime(
                        &raw mut tbuf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        (*m).value.q,
                        FILE_T_WINDOWS,
                    ),
                );
            }
            FILE_FLOAT | FILE_BEFLOAT | FILE_LEFLOAT => {
                fprintf(
                    stderr,
                    b"%G\0" as *const u8 as *const ::core::ffi::c_char,
                    (*m).value.f as ::core::ffi::c_double,
                );
            }
            FILE_DOUBLE | FILE_BEDOUBLE | FILE_LEDOUBLE => {
                fprintf(
                    stderr,
                    b"%G\0" as *const u8 as *const ::core::ffi::c_char,
                    (*m).value.d,
                );
            }
            FILE_LEVARINT | FILE_BEVARINT => {
                fprintf(
                    stderr,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    file_fmtvarint(
                        &raw mut tbuf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        &raw mut (*m).value.us as *mut ::core::ffi::c_uchar,
                        (*m).type_0 as ::core::ffi::c_int,
                    ),
                );
            }
            FILE_MSDOSDATE | FILE_BEMSDOSDATE | FILE_LEMSDOSDATE => {
                fprintf(
                    stderr,
                    b"%s,\0" as *const u8 as *const ::core::ffi::c_char,
                    file_fmtdate(
                        &raw mut tbuf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        (*m).value.h,
                    ),
                );
            }
            FILE_MSDOSTIME | FILE_BEMSDOSTIME | FILE_LEMSDOSTIME => {
                fprintf(
                    stderr,
                    b"%s,\0" as *const u8 as *const ::core::ffi::c_char,
                    file_fmttime(
                        &raw mut tbuf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        (*m).value.h,
                    ),
                );
            }
            FILE_OCTAL => {
                fprintf(
                    stderr,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    file_fmtnum(
                        &raw mut tbuf as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        &raw mut (*m).value.s as *mut ::core::ffi::c_char,
                        8 as ::core::ffi::c_int,
                    ),
                );
            }
            FILE_DEFAULT => {}
            FILE_USE | FILE_NAME | FILE_DER => {
                fprintf(
                    stderr,
                    b"'%s'\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*m).value.s as *mut ::core::ffi::c_char,
                );
            }
            FILE_GUID => {
                file_print_guid(
                    &raw mut tbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                    &raw mut (*m).value.guid as *mut uint64_t,
                );
                fprintf(
                    stderr,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut tbuf as *mut ::core::ffi::c_char,
                );
            }
            _ => {
                fprintf(
                    stderr,
                    b"*bad type %d*\0" as *const u8 as *const ::core::ffi::c_char,
                    (*m).type_0 as ::core::ffi::c_int,
                );
            }
        }
    }
    fprintf(
        stderr,
        b",\"%s\"]\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*m).desc as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn file_vmagwarn(
    mut f: *const ::core::ffi::c_char,
    mut va: ::core::ffi::VaList,
) {
    let mut expanded_format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut expanded_len: ::core::ffi::c_int = vasprintf(
        &raw mut expanded_format,
        f,
        va,
    );
    if expanded_len >= 0 as ::core::ffi::c_int && php_zend_type_core::ptr_is_present(expanded_format.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            expanded_format,
        );
        free(expanded_format as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn file_magwarn1(
    mut f: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut va: ::core::ffi::VaList<'_>;
    va = args.clone();
    file_vmagwarn(f, va.clone());
}
#[no_mangle]
pub unsafe extern "C" fn file_magwarn(
    mut ms: *mut magic_set,
    mut f: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut va: ::core::ffi::VaList<'_>;
    va = args.clone();
    file_vmagwarn(f, va.clone());
}
#[no_mangle]
pub unsafe extern "C" fn file_fmtvarint(
    mut buf: *mut ::core::ffi::c_char,
    mut blen: size_t,
    mut us: *const ::core::ffi::c_uchar,
    mut t: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    ap_php_snprintf(
        buf,
        blen,
        b"%jd\0" as *const u8 as *const ::core::ffi::c_char,
        file_varint2uintmax_t(us, t, ::core::ptr::null_mut::<size_t>()) as intmax_t,
    );
    return buf;
}
#[no_mangle]
pub unsafe extern "C" fn file_fmtdatetime(
    mut buf: *mut ::core::ffi::c_char,
    mut bsize: size_t,
    mut v: uint64_t,
    mut flags: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    let mut pp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut t: time_t = 0;
    let mut tm: *mut tm = ::core::ptr::null_mut::<tm>();
    let mut tmz: tm = tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    if php_zend_type_core::flags_any_set(flags, FILE_T_WINDOWS) {
        let mut ts: timespec = timespec { tv_sec: 0, tv_nsec: 0 };
        cdf_timestamp_to_timespec(&raw mut ts, v as cdf_timestamp_t);
        t = ts.tv_sec as time_t;
    } else {
        t = v as time_t;
    }
    if !(t
        > (if ::core::mem::size_of::<time_t>() as usize > 4 as usize {
            0x3afff487cf as ::core::ffi::c_ulonglong
        } else {
            0x7fffffff as ::core::ffi::c_ulonglong
        }) as time_t)
    {
        if php_zend_type_core::flags_any_set(flags, FILE_T_LOCAL) {
            tzset();
            tm = localtime_r(&raw mut t, &raw mut tmz);
        } else {
            tm = gmtime_r(&raw mut t, &raw mut tmz);
        }
        if php_zend_type_core::ptr_is_present(tm.is_null()) {
            pp = asctime_r(tm, buf);
            if php_zend_type_core::ptr_is_present(pp.is_null()) {
                *pp
                    .offset(
                        strcspn(pp, b"\n\0" as *const u8 as *const ::core::ffi::c_char)
                            as isize,
                    ) = '\0' as i32 as ::core::ffi::c_char;
                return pp;
            }
        }
    }
    strlcpy(
        buf,
        b"*Invalid datetime*\0" as *const u8 as *const ::core::ffi::c_char,
        bsize,
    );
    return buf;
}
#[no_mangle]
pub unsafe extern "C" fn file_fmtdate(
    mut buf: *mut ::core::ffi::c_char,
    mut bsize: size_t,
    mut v: uint16_t,
) -> *const ::core::ffi::c_char {
    let mut tm: tm = tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    memset(
        &raw mut tm as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<tm>() as size_t,
    );
    tm.tm_mday = v as ::core::ffi::c_int & 0x1f as ::core::ffi::c_int;
    tm.tm_mon = (v as ::core::ffi::c_int >> 5 as ::core::ffi::c_int
        & 0xf as ::core::ffi::c_int) - 1 as ::core::ffi::c_int;
    tm.tm_year = (v as ::core::ffi::c_int >> 9 as ::core::ffi::c_int)
        + 80 as ::core::ffi::c_int;
    if strftime(
        buf,
        bsize,
        b"%a, %b %d %Y\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut tm,
    ) == 0 as size_t
    {
        strlcpy(
            buf,
            b"*Invalid date*\0" as *const u8 as *const ::core::ffi::c_char,
            bsize,
        );
        return buf;
    } else {
        return buf
    };
}
#[no_mangle]
pub unsafe extern "C" fn file_fmttime(
    mut buf: *mut ::core::ffi::c_char,
    mut bsize: size_t,
    mut v: uint16_t,
) -> *const ::core::ffi::c_char {
    let mut tm: tm = tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    memset(
        &raw mut tm as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<tm>() as size_t,
    );
    tm.tm_sec = (v as ::core::ffi::c_int & 0x1f as ::core::ffi::c_int)
        * 2 as ::core::ffi::c_int;
    tm.tm_min = v as ::core::ffi::c_int >> 5 as ::core::ffi::c_int
        & 0x3f as ::core::ffi::c_int;
    tm.tm_hour = v as ::core::ffi::c_int >> 11 as ::core::ffi::c_int;
    if strftime(
        buf,
        bsize,
        b"%T\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut tm,
    ) == 0 as size_t
    {
        strlcpy(
            buf,
            b"*Invalid time*\0" as *const u8 as *const ::core::ffi::c_char,
            bsize,
        );
        return buf;
    } else {
        return buf
    };
}
#[no_mangle]
pub unsafe extern "C" fn file_fmtnum(
    mut buf: *mut ::core::ffi::c_char,
    mut blen: size_t,
    mut us: *const ::core::ffi::c_char,
    mut base: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    let mut endptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut val: ::core::ffi::c_ulonglong = 0;
    *__errno_location() = 0 as ::core::ffi::c_int;
    val = strtoull(us, &raw mut endptr, base);
    if !(*endptr as ::core::ffi::c_int != 0 || *__errno_location() != 0) {
        if !(ap_php_snprintf(
            buf,
            blen,
            b"%llu\0" as *const u8 as *const ::core::ffi::c_char,
            val,
        ) < 0 as ::core::ffi::c_int)
        {
            return buf;
        }
    }
    strlcpy(buf, b"*Invalid number*\0" as *const u8 as *const ::core::ffi::c_char, blen);
    return buf;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
