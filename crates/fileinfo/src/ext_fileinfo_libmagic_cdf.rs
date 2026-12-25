extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lseek(
        __fd: ::core::ffi::c_int,
        __offset: __off_t,
        __whence: ::core::ffi::c_int,
    ) -> __off_t;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type off_t = __off_t;
pub type ssize_t = isize;
pub type int16_t = __int16_t;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_off_t = int64_t;
pub type cdf_secid_t = int32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_header_t {
    pub h_magic: uint64_t,
    pub h_uuid: [uint64_t; 2],
    pub h_revision: uint16_t,
    pub h_version: uint16_t,
    pub h_byte_order: uint16_t,
    pub h_sec_size_p2: uint16_t,
    pub h_short_sec_size_p2: uint16_t,
    pub h_unused0: [uint8_t; 10],
    pub h_num_sectors_in_sat: uint32_t,
    pub h_secid_first_directory: uint32_t,
    pub h_unused1: [uint8_t; 4],
    pub h_min_size_standard_stream: uint32_t,
    pub h_secid_first_sector_in_short_sat: cdf_secid_t,
    pub h_num_sectors_in_short_sat: uint32_t,
    pub h_secid_first_sector_in_master_sat: cdf_secid_t,
    pub h_num_sectors_in_master_sat: uint32_t,
    pub h_master_sat: [cdf_secid_t; 109],
}
pub type cdf_dirid_t = int32_t;
pub type cdf_timestamp_t = int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_directory_t {
    pub d_name: [uint16_t; 32],
    pub d_namelen: uint16_t,
    pub d_type: uint8_t,
    pub d_color: uint8_t,
    pub d_left_child: cdf_dirid_t,
    pub d_right_child: cdf_dirid_t,
    pub d_storage: cdf_dirid_t,
    pub d_storage_uuid: [uint64_t; 2],
    pub d_flags: uint32_t,
    pub d_created: cdf_timestamp_t,
    pub d_modified: cdf_timestamp_t,
    pub d_stream_first_sector: cdf_secid_t,
    pub d_size: uint32_t,
    pub d_unused0: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_sat_t {
    pub sat_tab: *mut cdf_secid_t,
    pub sat_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_dir_t {
    pub dir_tab: *mut cdf_directory_t,
    pub dir_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_stream_t {
    pub sst_tab: *mut ::core::ffi::c_void,
    pub sst_len: size_t,
    pub sst_dirlen: size_t,
    pub sst_ss: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_classid_t {
    pub cl_dword: uint32_t,
    pub cl_word: [uint16_t; 2],
    pub cl_two: [uint8_t; 2],
    pub cl_six: [uint8_t; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_summary_info_header_t {
    pub si_byte_order: uint16_t,
    pub si_zero: uint16_t,
    pub si_os_version: uint16_t,
    pub si_os: uint16_t,
    pub si_class: cdf_classid_t,
    pub si_count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_section_declaration_t {
    pub sd_class: cdf_classid_t,
    pub sd_offset: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_section_header_t {
    pub sh_len: uint32_t,
    pub sh_properties: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_property_info_t {
    pub pi_id: uint32_t,
    pub pi_type: uint32_t,
    pub pi_val: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub _pi_u16: uint16_t,
    pub _pi_s16: int16_t,
    pub _pi_u32: uint32_t,
    pub _pi_s32: int32_t,
    pub _pi_u64: uint64_t,
    pub _pi_s64: int64_t,
    pub _pi_tp: cdf_timestamp_t,
    pub _pi_f: ::core::ffi::c_float,
    pub _pi_d: ::core::ffi::c_double,
    pub _pi_str: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub s_len: uint32_t,
    pub s_buf: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_info_t {
    pub i_fd: ::core::ffi::c_int,
    pub i_buf: *const ::core::ffi::c_uchar,
    pub i_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_catalog_entry_t {
    pub ce_namlen: uint16_t,
    pub ce_num: uint32_t,
    pub ce_timestamp: uint64_t,
    pub ce_name: [uint16_t; 256],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_catalog_t {
    pub cat_num: size_t,
    pub cat_e: [cdf_catalog_entry_t; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
    pub s: [::core::ffi::c_char; 4],
    pub u: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
    pub v: uint32_t,
    pub n: *const ::core::ffi::c_char,
}
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[used]
static mut rcsid: [::core::ffi::c_char; 60] = unsafe {
    ::core::mem::transmute::<
        [u8; 60],
        [::core::ffi::c_char; 60],
    >(*b"@(#)$File: cdf.c,v 1.124 2024/11/25 21:24:59 christos Exp $\0")
};
pub const EFTYPE: ::core::ffi::c_int = EINVAL;
pub const SIZE_T_MAX: size_t = !(0 as ::core::ffi::c_ulonglong) as size_t;
static mut cdf_bo: C2RustUnnamed_1 = C2RustUnnamed_1 { s: [0; 4] };
unsafe extern "C" fn cdf_malloc(
    mut file: *const ::core::ffi::c_char,
    mut line: size_t,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return if 1 as ::core::ffi::c_int != 0 {
        _femalloc(n)
    } else if 0 != 0 {
        if n <= 8 as size_t {
            _emalloc_8()
        } else if n <= 16 as size_t {
            _emalloc_16()
        } else if n <= 24 as size_t {
            _emalloc_24()
        } else if n <= 32 as size_t {
            _emalloc_32()
        } else if n <= 40 as size_t {
            _emalloc_40()
        } else if n <= 48 as size_t {
            _emalloc_48()
        } else if n <= 56 as size_t {
            _emalloc_56()
        } else if n <= 64 as size_t {
            _emalloc_64()
        } else if n <= 80 as size_t {
            _emalloc_80()
        } else if n <= 96 as size_t {
            _emalloc_96()
        } else if n <= 112 as size_t {
            _emalloc_112()
        } else if n <= 128 as size_t {
            _emalloc_128()
        } else if n <= 160 as size_t {
            _emalloc_160()
        } else if n <= 192 as size_t {
            _emalloc_192()
        } else if n <= 224 as size_t {
            _emalloc_224()
        } else if n <= 256 as size_t {
            _emalloc_256()
        } else if n <= 320 as size_t {
            _emalloc_320()
        } else if n <= 384 as size_t {
            _emalloc_384()
        } else if n <= 448 as size_t {
            _emalloc_448()
        } else if n <= 512 as size_t {
            _emalloc_512()
        } else if n <= 640 as size_t {
            _emalloc_640()
        } else if n <= 768 as size_t {
            _emalloc_768()
        } else if n <= 896 as size_t {
            _emalloc_896()
        } else if n <= 1024 as size_t {
            _emalloc_1024()
        } else if n <= 1280 as size_t {
            _emalloc_1280()
        } else if n <= 1536 as size_t {
            _emalloc_1536()
        } else if n <= 1792 as size_t {
            _emalloc_1792()
        } else if n <= 2048 as size_t {
            _emalloc_2048()
        } else if n <= 2560 as size_t {
            _emalloc_2560()
        } else if n <= 3072 as size_t {
            _emalloc_3072()
        } else if n <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(n)
        } else {
            _emalloc_huge(n)
        }
    } else {
        _emalloc(n)
    };
}
unsafe extern "C" fn cdf_realloc(
    mut file: *const ::core::ffi::c_char,
    mut line: size_t,
    mut p: *mut ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return if 1 as ::core::ffi::c_int != 0 {
        _safe_ferealloc(p, 1 as size_t, n, 0 as size_t)
    } else {
        _safe_erealloc(p, 1 as size_t, n, 0 as size_t)
    };
}
unsafe extern "C" fn cdf_calloc(
    mut file: *const ::core::ffi::c_char,
    mut line: size_t,
    mut n: size_t,
    mut u: size_t,
) -> *mut ::core::ffi::c_void {
    let mut data: *mut ::core::ffi::c_void = if 1 as ::core::ffi::c_int != 0 {
        _safe_femalloc(n, u, 0 as size_t)
    } else {
        _safe_emalloc(n, u, 0 as size_t)
    };
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return NULL;
    }
    memset(data, 0 as ::core::ffi::c_int, n.wrapping_mul(u));
    return data;
}
unsafe extern "C" fn _cdf_tole2(mut sv: uint16_t) -> uint16_t {
    let mut rv: uint16_t = 0;
    let mut s: *mut uint8_t = &raw mut sv as uintptr_t as *mut ::core::ffi::c_void
        as uintptr_t as *mut uint8_t;
    let mut d: *mut uint8_t = &raw mut rv as uintptr_t as *mut ::core::ffi::c_void
        as uintptr_t as *mut uint8_t;
    *d.offset(0 as ::core::ffi::c_int as isize) = *s
        .offset(1 as ::core::ffi::c_int as isize);
    *d.offset(1 as ::core::ffi::c_int as isize) = *s
        .offset(0 as ::core::ffi::c_int as isize);
    return rv;
}
unsafe extern "C" fn _cdf_tole4(mut sv: uint32_t) -> uint32_t {
    let mut rv: uint32_t = 0;
    let mut s: *mut uint8_t = &raw mut sv as uintptr_t as *mut ::core::ffi::c_void
        as uintptr_t as *mut uint8_t;
    let mut d: *mut uint8_t = &raw mut rv as uintptr_t as *mut ::core::ffi::c_void
        as uintptr_t as *mut uint8_t;
    *d.offset(0 as ::core::ffi::c_int as isize) = *s
        .offset(3 as ::core::ffi::c_int as isize);
    *d.offset(1 as ::core::ffi::c_int as isize) = *s
        .offset(2 as ::core::ffi::c_int as isize);
    *d.offset(2 as ::core::ffi::c_int as isize) = *s
        .offset(1 as ::core::ffi::c_int as isize);
    *d.offset(3 as ::core::ffi::c_int as isize) = *s
        .offset(0 as ::core::ffi::c_int as isize);
    return rv;
}
unsafe extern "C" fn _cdf_tole8(mut sv: uint64_t) -> uint64_t {
    let mut rv: uint64_t = 0;
    let mut s: *mut uint8_t = &raw mut sv as uintptr_t as *mut ::core::ffi::c_void
        as uintptr_t as *mut uint8_t;
    let mut d: *mut uint8_t = &raw mut rv as uintptr_t as *mut ::core::ffi::c_void
        as uintptr_t as *mut uint8_t;
    *d.offset(0 as ::core::ffi::c_int as isize) = *s
        .offset(7 as ::core::ffi::c_int as isize);
    *d.offset(1 as ::core::ffi::c_int as isize) = *s
        .offset(6 as ::core::ffi::c_int as isize);
    *d.offset(2 as ::core::ffi::c_int as isize) = *s
        .offset(5 as ::core::ffi::c_int as isize);
    *d.offset(3 as ::core::ffi::c_int as isize) = *s
        .offset(4 as ::core::ffi::c_int as isize);
    *d.offset(4 as ::core::ffi::c_int as isize) = *s
        .offset(3 as ::core::ffi::c_int as isize);
    *d.offset(5 as ::core::ffi::c_int as isize) = *s
        .offset(2 as ::core::ffi::c_int as isize);
    *d.offset(6 as ::core::ffi::c_int as isize) = *s
        .offset(1 as ::core::ffi::c_int as isize);
    *d.offset(7 as ::core::ffi::c_int as isize) = *s
        .offset(0 as ::core::ffi::c_int as isize);
    return rv;
}
unsafe extern "C" fn cdf_getuint32(mut p: *const uint8_t, mut offs: size_t) -> uint32_t {
    let mut rv: uint32_t = 0;
    memcpy(
        &raw mut rv as *mut ::core::ffi::c_void,
        p
            .offset(
                offs.wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t) as isize,
            ) as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    return if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole4(rv)
    } else {
        rv
    };
}
#[no_mangle]
pub unsafe extern "C" fn cdf_tole2(mut sv: uint16_t) -> uint16_t {
    return (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole2(sv) as ::core::ffi::c_int
    } else {
        sv as ::core::ffi::c_int
    }) as uint16_t;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_tole4(mut sv: uint32_t) -> uint32_t {
    return if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole4(sv)
    } else {
        sv
    };
}
#[no_mangle]
pub unsafe extern "C" fn cdf_tole8(mut sv: uint64_t) -> uint64_t {
    return if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole8(sv)
    } else {
        sv
    };
}
#[no_mangle]
pub unsafe extern "C" fn cdf_swap_header(mut h: *mut cdf_header_t) {
    let mut i: size_t = 0;
    (*h).h_magic = if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole8((*h).h_magic)
    } else {
        (*h).h_magic
    };
    (*h).h_uuid[0 as ::core::ffi::c_int as usize] = if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole8((*h).h_uuid[0 as ::core::ffi::c_int as usize])
    } else {
        (*h).h_uuid[0 as ::core::ffi::c_int as usize]
    };
    (*h).h_uuid[1 as ::core::ffi::c_int as usize] = if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole8((*h).h_uuid[1 as ::core::ffi::c_int as usize])
    } else {
        (*h).h_uuid[1 as ::core::ffi::c_int as usize]
    };
    (*h).h_revision = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole2((*h).h_revision) as ::core::ffi::c_int
    } else {
        (*h).h_revision as ::core::ffi::c_int
    }) as uint16_t;
    (*h).h_version = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole2((*h).h_version) as ::core::ffi::c_int
    } else {
        (*h).h_version as ::core::ffi::c_int
    }) as uint16_t;
    (*h).h_byte_order = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole2((*h).h_byte_order) as ::core::ffi::c_int
    } else {
        (*h).h_byte_order as ::core::ffi::c_int
    }) as uint16_t;
    (*h).h_sec_size_p2 = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole2((*h).h_sec_size_p2) as ::core::ffi::c_int
    } else {
        (*h).h_sec_size_p2 as ::core::ffi::c_int
    }) as uint16_t;
    (*h).h_short_sec_size_p2 = (if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole2((*h).h_short_sec_size_p2) as ::core::ffi::c_int
    } else {
        (*h).h_short_sec_size_p2 as ::core::ffi::c_int
    }) as uint16_t;
    (*h).h_num_sectors_in_sat = if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole4((*h).h_num_sectors_in_sat)
    } else {
        (*h).h_num_sectors_in_sat
    };
    (*h).h_secid_first_directory = if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole4((*h).h_secid_first_directory)
    } else {
        (*h).h_secid_first_directory
    };
    (*h).h_min_size_standard_stream = if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole4((*h).h_min_size_standard_stream)
    } else {
        (*h).h_min_size_standard_stream
    };
    (*h).h_secid_first_sector_in_short_sat = (if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole4((*h).h_secid_first_sector_in_short_sat as uint32_t)
    } else {
        (*h).h_secid_first_sector_in_short_sat as uint32_t
    }) as cdf_secid_t;
    (*h).h_num_sectors_in_short_sat = if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole4((*h).h_num_sectors_in_short_sat)
    } else {
        (*h).h_num_sectors_in_short_sat
    };
    (*h).h_secid_first_sector_in_master_sat = (if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole4((*h).h_secid_first_sector_in_master_sat as uint32_t)
    } else {
        (*h).h_secid_first_sector_in_master_sat as uint32_t
    }) as cdf_secid_t;
    (*h).h_num_sectors_in_master_sat = if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole4((*h).h_num_sectors_in_master_sat)
    } else {
        (*h).h_num_sectors_in_master_sat
    };
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[cdf_secid_t; 109]>() as usize)
            .wrapping_div(::core::mem::size_of::<cdf_secid_t>() as usize)
    {
        (*h).h_master_sat[i as usize] = (if cdf_bo.u
            == 0x1020304 as ::core::ffi::c_int as uint32_t
        {
            _cdf_tole4((*h).h_master_sat[i as usize] as uint32_t)
        } else {
            (*h).h_master_sat[i as usize] as uint32_t
        }) as cdf_secid_t;
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cdf_unpack_header(
    mut h: *mut cdf_header_t,
    mut buf: *mut ::core::ffi::c_char,
) {
    let mut i: size_t = 0;
    let mut len: size_t = 0 as size_t;
    memcpy(
        &raw mut (*h).h_magic as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint64_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint64_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_uuid as *mut uint64_t as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<[uint64_t; 2]>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_revision as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint16_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint16_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_version as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint16_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint16_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_byte_order as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint16_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint16_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_sec_size_p2 as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint16_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint16_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_short_sec_size_p2 as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint16_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint16_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_unused0 as *mut uint8_t as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 10]>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<[uint8_t; 10]>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_num_sectors_in_sat as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint32_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_secid_first_directory as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint32_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_unused1 as *mut uint8_t as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint8_t; 4]>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<[uint8_t; 4]>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_min_size_standard_stream as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint32_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_secid_first_sector_in_short_sat as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<cdf_secid_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<cdf_secid_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_num_sectors_in_short_sat as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint32_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_secid_first_sector_in_master_sat as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<cdf_secid_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<cdf_secid_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*h).h_num_sectors_in_master_sat as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint32_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[cdf_secid_t; 109]>() as usize)
            .wrapping_div(::core::mem::size_of::<cdf_secid_t>() as usize)
    {
        memcpy(
            (&raw mut (*h).h_master_sat as *mut cdf_secid_t).offset(i as isize)
                as *mut cdf_secid_t as *mut ::core::ffi::c_void,
            buf.offset(len as isize) as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            ::core::mem::size_of::<cdf_secid_t>() as size_t,
        );
        len = (len as ::core::ffi::c_ulong)
            .wrapping_add(
                ::core::mem::size_of::<cdf_secid_t>() as usize as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cdf_swap_dir(mut d: *mut cdf_directory_t) {
    (*d).d_namelen = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole2((*d).d_namelen) as ::core::ffi::c_int
    } else {
        (*d).d_namelen as ::core::ffi::c_int
    }) as uint16_t;
    (*d).d_left_child = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole4((*d).d_left_child as uint32_t)
    } else {
        (*d).d_left_child as uint32_t
    }) as cdf_dirid_t;
    (*d).d_right_child = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole4((*d).d_right_child as uint32_t)
    } else {
        (*d).d_right_child as uint32_t
    }) as cdf_dirid_t;
    (*d).d_storage = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole4((*d).d_storage as uint32_t)
    } else {
        (*d).d_storage as uint32_t
    }) as cdf_dirid_t;
    (*d).d_storage_uuid[0 as ::core::ffi::c_int as usize] = if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole8((*d).d_storage_uuid[0 as ::core::ffi::c_int as usize])
    } else {
        (*d).d_storage_uuid[0 as ::core::ffi::c_int as usize]
    };
    (*d).d_storage_uuid[1 as ::core::ffi::c_int as usize] = if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole8((*d).d_storage_uuid[1 as ::core::ffi::c_int as usize])
    } else {
        (*d).d_storage_uuid[1 as ::core::ffi::c_int as usize]
    };
    (*d).d_flags = if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole4((*d).d_flags)
    } else {
        (*d).d_flags
    };
    (*d).d_created = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole8((*d).d_created as uint64_t)
    } else {
        (*d).d_created as uint64_t
    }) as cdf_timestamp_t;
    (*d).d_modified = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole8((*d).d_modified as uint64_t)
    } else {
        (*d).d_modified as uint64_t
    }) as cdf_timestamp_t;
    (*d).d_stream_first_sector = (if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole4((*d).d_stream_first_sector as uint32_t)
    } else {
        (*d).d_stream_first_sector as uint32_t
    }) as cdf_secid_t;
    (*d).d_size = if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole4((*d).d_size)
    } else {
        (*d).d_size
    };
}
#[no_mangle]
pub unsafe extern "C" fn cdf_swap_class(mut d: *mut cdf_classid_t) {
    (*d).cl_dword = if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole4((*d).cl_dword)
    } else {
        (*d).cl_dword
    };
    (*d).cl_word[0 as ::core::ffi::c_int as usize] = (if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole2((*d).cl_word[0 as ::core::ffi::c_int as usize]) as ::core::ffi::c_int
    } else {
        (*d).cl_word[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
    }) as uint16_t;
    (*d).cl_word[1 as ::core::ffi::c_int as usize] = (if cdf_bo.u
        == 0x1020304 as ::core::ffi::c_int as uint32_t
    {
        _cdf_tole2((*d).cl_word[1 as ::core::ffi::c_int as usize]) as ::core::ffi::c_int
    } else {
        (*d).cl_word[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
    }) as uint16_t;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_unpack_dir(
    mut d: *mut cdf_directory_t,
    mut buf: *mut ::core::ffi::c_char,
) {
    let mut len: size_t = 0 as size_t;
    memcpy(
        &raw mut (*d).d_name as *mut uint16_t as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint16_t; 32]>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<[uint16_t; 32]>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*d).d_namelen as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint16_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint16_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*d).d_type as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint8_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(::core::mem::size_of::<uint8_t>() as usize as ::core::ffi::c_ulong)
        as size_t as size_t;
    memcpy(
        &raw mut (*d).d_color as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint8_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(::core::mem::size_of::<uint8_t>() as usize as ::core::ffi::c_ulong)
        as size_t as size_t;
    memcpy(
        &raw mut (*d).d_left_child as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<cdf_dirid_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<cdf_dirid_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*d).d_right_child as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<cdf_dirid_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<cdf_dirid_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*d).d_storage as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<cdf_dirid_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<cdf_dirid_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*d).d_storage_uuid as *mut uint64_t as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<[uint64_t; 2]>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*d).d_flags as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint32_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*d).d_created as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<cdf_timestamp_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<cdf_timestamp_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*d).d_modified as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<cdf_timestamp_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<cdf_timestamp_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*d).d_stream_first_sector as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<cdf_secid_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<cdf_secid_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*d).d_size as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint32_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    memcpy(
        &raw mut (*d).d_unused0 as *mut ::core::ffi::c_void,
        buf.offset(len as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    len = (len as ::core::ffi::c_ulong)
        .wrapping_add(
            ::core::mem::size_of::<uint32_t>() as usize as ::core::ffi::c_ulong,
        ) as size_t as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_zero_stream(
    mut scn: *mut cdf_stream_t,
) -> ::core::ffi::c_int {
    (*scn).sst_len = 0 as size_t;
    (*scn).sst_dirlen = 0 as size_t;
    (*scn).sst_ss = 0 as size_t;
    _efree((*scn).sst_tab);
    (*scn).sst_tab = NULL;
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn cdf_check_stream(
    mut sst: *const cdf_stream_t,
    mut h: *const cdf_header_t,
) -> size_t {
    return (*sst).sst_ss;
}
unsafe extern "C" fn cdf_check_stream_offset(
    mut sst: *const cdf_stream_t,
    mut h: *const cdf_header_t,
    mut p: *const ::core::ffi::c_void,
    mut tail: size_t,
    mut line: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut b: *const ::core::ffi::c_char = (*sst).sst_tab as uintptr_t
        as *const ::core::ffi::c_char;
    let mut e: *const ::core::ffi::c_char = (p as uintptr_t
        as *const ::core::ffi::c_char)
        .offset(tail as isize);
    let mut ss: size_t = cdf_check_stream(sst, h);
    &raw mut line;
    if e >= b
        && e.offset_from(b) as ::core::ffi::c_long as size_t
            <= ss.wrapping_mul((*sst).sst_len)
    {
        return 0 as ::core::ffi::c_int;
    }
    *__errno_location() = EFTYPE;
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn cdf_read(
    mut info: *const cdf_info_t,
    mut off: zend_off_t,
    mut buf: *mut ::core::ffi::c_void,
    mut len: size_t,
) -> ssize_t {
    let mut siz: size_t = (off as size_t).wrapping_add(len);
    if !((off as size_t).wrapping_add(len) as zend_off_t != siz as zend_off_t) {
        if php_zend_type_core::ptr_is_present((*info).i_buf.is_null()) && (*info).i_len >= siz {
            memcpy(
                buf,
                (*info).i_buf.offset(off as isize) as *const ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                len,
            );
            return len as ssize_t;
        }
        if !((*info).i_fd == -(1 as ::core::ffi::c_int)) {
            if lseek((*info).i_fd, off as __off_t, SEEK_SET) as zend_off_t
                == -(1 as ::core::ffi::c_int) as zend_off_t
            {
                return -(1 as ::core::ffi::c_int) as ssize_t;
            }
            if read((*info).i_fd, buf, len) != len as ssize_t {
                return -(1 as ::core::ffi::c_int) as ssize_t;
            }
            return len as ssize_t;
        }
    }
    *__errno_location() = EINVAL;
    return -(1 as ::core::ffi::c_int) as ssize_t;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_header(
    mut info: *const cdf_info_t,
    mut h: *mut cdf_header_t,
) -> ::core::ffi::c_int {
    let mut buf: [::core::ffi::c_char; 512] = [0; 512];
    memcpy(
        &raw mut cdf_bo.s as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        b"\x01\x02\x03\x04\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        4 as size_t,
    );
    if cdf_read(
        info,
        0 as ::core::ffi::c_int as zend_off_t,
        &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as size_t,
    ) == -(1 as ::core::ffi::c_int) as ssize_t
    {
        return -(1 as ::core::ffi::c_int);
    }
    cdf_unpack_header(h, &raw mut buf as *mut ::core::ffi::c_char);
    cdf_swap_header(h);
    if !((*h).h_magic as ::core::ffi::c_ulonglong != CDF_MAGIC) {
        if !((*h).h_sec_size_p2 as ::core::ffi::c_int > 20 as ::core::ffi::c_int) {
            if !((*h).h_short_sec_size_p2 as ::core::ffi::c_int
                > 20 as ::core::ffi::c_int)
            {
                return 0 as ::core::ffi::c_int;
            }
        }
    }
    *__errno_location() = EFTYPE;
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_sector(
    mut info: *const cdf_info_t,
    mut buf: *mut ::core::ffi::c_void,
    mut offs: size_t,
    mut len: size_t,
    mut h: *const cdf_header_t,
    mut id: cdf_secid_t,
) -> ssize_t {
    let mut ss: size_t = ((1 as ::core::ffi::c_int)
        << (*h).h_sec_size_p2 as ::core::ffi::c_int) as size_t;
    let mut pos: size_t = 0;
    if SIZE_T_MAX.wrapping_div(ss) < id as size_t {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    pos = (((1 as ::core::ffi::c_int) << (*h).h_sec_size_p2 as ::core::ffi::c_int)
        as size_t)
        .wrapping_add(
            (id as size_t)
                .wrapping_mul(
                    ((1 as ::core::ffi::c_int)
                        << (*h).h_sec_size_p2 as ::core::ffi::c_int) as size_t,
                ),
        );
    return cdf_read(
        info,
        pos as zend_off_t,
        (buf as uintptr_t as *mut ::core::ffi::c_char).offset(offs as isize)
            as *mut ::core::ffi::c_void,
        len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_short_sector(
    mut sst: *const cdf_stream_t,
    mut buf: *mut ::core::ffi::c_void,
    mut offs: size_t,
    mut len: size_t,
    mut h: *const cdf_header_t,
    mut id: cdf_secid_t,
) -> ssize_t {
    let mut ss: size_t = ((1 as ::core::ffi::c_int)
        << (*h).h_short_sec_size_p2 as ::core::ffi::c_int) as size_t;
    let mut pos: size_t = 0;
    if SIZE_T_MAX.wrapping_div(ss) < id as size_t {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    pos = (id as size_t)
        .wrapping_mul(
            ((1 as ::core::ffi::c_int) << (*h).h_short_sec_size_p2 as ::core::ffi::c_int)
                as size_t,
        );
    if pos.wrapping_add(len)
        > (((1 as ::core::ffi::c_int) << (*h).h_sec_size_p2 as ::core::ffi::c_int)
            as size_t)
            .wrapping_mul((*sst).sst_len)
    {
        *__errno_location() = EFTYPE;
        return -(1 as ::core::ffi::c_int) as ssize_t;
    } else {
        memcpy(
            (buf as uintptr_t as *mut ::core::ffi::c_char).offset(offs as isize)
                as *mut ::core::ffi::c_void,
            ((*sst).sst_tab as uintptr_t as *const ::core::ffi::c_char)
                .offset(pos as isize) as *const ::core::ffi::c_void,
            len,
        );
        return len as ssize_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_sat(
    mut info: *const cdf_info_t,
    mut h: *mut cdf_header_t,
    mut sat: *mut cdf_sat_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut k: size_t = 0;
    let mut ss: size_t = ((1 as ::core::ffi::c_int)
        << (*h).h_sec_size_p2 as ::core::ffi::c_int) as size_t;
    let mut msa: *mut cdf_secid_t = ::core::ptr::null_mut::<cdf_secid_t>();
    let mut mid: cdf_secid_t = 0;
    let mut sec: cdf_secid_t = 0;
    let mut nsatpersec: size_t = ss
        .wrapping_div(::core::mem::size_of::<cdf_secid_t>() as size_t)
        .wrapping_sub(1 as size_t);
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[cdf_secid_t; 109]>() as usize)
            .wrapping_div(::core::mem::size_of::<cdf_secid_t>() as usize)
    {
        if (*h).h_master_sat[i as usize] == CDF_SECID_FREE as cdf_secid_t {
            break;
        }
        i = i.wrapping_add(1);
    }
    if php_zend_type_core::value_is_positive(nsatpersec)
        && (*h).h_num_sectors_in_master_sat as size_t
            > (UINT32_MAX as size_t)
                .wrapping_div((64 as size_t).wrapping_mul(ss))
                .wrapping_div(nsatpersec)
        || i > (UINT32_MAX as size_t).wrapping_div((64 as size_t).wrapping_mul(ss))
    {
        *__errno_location() = EFTYPE;
        return -(1 as ::core::ffi::c_int);
    }
    (*sat).sat_len = ((*h).h_num_sectors_in_master_sat as size_t)
        .wrapping_mul(nsatpersec)
        .wrapping_add(i);
    (*sat).sat_tab = cdf_calloc(
        b"/home/hatch/workspace/php-src/ext/fileinfo/libmagic/cdf.c\0" as *const u8
            as *const ::core::ffi::c_char,
        503 as size_t,
        (*sat).sat_len,
        ss,
    ) as *mut cdf_secid_t;
    if php_zend_type_core::ptr_is_absent((*sat).sat_tab.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    i = 0 as size_t;
    loop {
        if !(i
            < (::core::mem::size_of::<[cdf_secid_t; 109]>() as usize)
                .wrapping_div(::core::mem::size_of::<cdf_secid_t>() as usize))
        {
            current_block = 1054647088692577877;
            break;
        }
        if (*h).h_master_sat[i as usize] < 0 as cdf_secid_t {
            current_block = 1054647088692577877;
            break;
        }
        if cdf_read_sector(
            info,
            (*sat).sat_tab as *mut ::core::ffi::c_void,
            ss.wrapping_mul(i),
            ss,
            h,
            (*h).h_master_sat[i as usize],
        ) != ss as ssize_t
        {
            current_block = 8451299035079271135;
            break;
        }
        i = i.wrapping_add(1);
    }
    match current_block {
        1054647088692577877 => {
            msa = cdf_calloc(
                b"/home/hatch/workspace/php-src/ext/fileinfo/libmagic/cdf.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                517 as size_t,
                1 as size_t,
                ss,
            ) as *mut cdf_secid_t;
            if php_zend_type_core::ptr_is_present(msa.is_null()) {
                mid = (*h).h_secid_first_sector_in_master_sat;
                j = 0 as size_t;
                's_91: loop {
                    if !(j < (*h).h_num_sectors_in_master_sat as size_t) {
                        current_block = 10129104225783993914;
                        break;
                    }
                    if php_zend_type_core::value_is_negative(mid) {
                        current_block = 10129104225783993914;
                        break;
                    }
                    if j >= CDF_LOOP_LIMIT as size_t {
                        current_block = 15521622693976306336;
                        break;
                    }
                    if cdf_read_sector(
                        info,
                        msa as *mut ::core::ffi::c_void,
                        0 as size_t,
                        ss,
                        h,
                        mid,
                    ) != ss as ssize_t
                    {
                        current_block = 14653795455181684083;
                        break;
                    }
                    k = 0 as size_t;
                    while k < nsatpersec {
                        sec = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t
                        {
                            _cdf_tole4(*msa.offset(k as isize) as uint32_t)
                        } else {
                            *msa.offset(k as isize) as uint32_t
                        }) as cdf_secid_t;
                        if php_zend_type_core::value_is_negative(sec) {
                            current_block = 10129104225783993914;
                            break 's_91;
                        }
                        if i >= (*sat).sat_len {
                            current_block = 15521622693976306336;
                            break 's_91;
                        }
                        if cdf_read_sector(
                            info,
                            (*sat).sat_tab as *mut ::core::ffi::c_void,
                            ss.wrapping_mul(i),
                            ss,
                            h,
                            sec,
                        ) != ss as ssize_t
                        {
                            current_block = 14653795455181684083;
                            break 's_91;
                        }
                        k = k.wrapping_add(1);
                        i = i.wrapping_add(1);
                    }
                    mid = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                        _cdf_tole4(*msa.offset(nsatpersec as isize) as uint32_t)
                    } else {
                        *msa.offset(nsatpersec as isize) as uint32_t
                    }) as cdf_secid_t;
                    j = j.wrapping_add(1);
                }
                match current_block {
                    10129104225783993914 => {
                        (*sat).sat_len = i;
                        _efree(msa as *mut ::core::ffi::c_void);
                        return 0 as ::core::ffi::c_int;
                    }
                    15521622693976306336 => {
                        *__errno_location() = EFTYPE;
                    }
                    _ => {}
                }
                _efree(msa as *mut ::core::ffi::c_void);
            }
        }
        _ => {}
    }
    _efree((*sat).sat_tab as *mut ::core::ffi::c_void);
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn cdf_count_chain(
    mut sat: *const cdf_sat_t,
    mut sid: cdf_secid_t,
    mut size: size_t,
) -> size_t {
    let mut current_block: u64;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut maxsector: cdf_secid_t = (*sat)
        .sat_len
        .wrapping_mul(size)
        .wrapping_div(::core::mem::size_of::<cdf_secid_t>() as size_t) as cdf_secid_t;
    if sid == CDF_SECID_END_OF_CHAIN as cdf_secid_t {
        return 0 as size_t;
    }
    i = 0 as size_t;
    j = i;
    loop {
        if !(php_zend_type_core::value_is_nonnegative(sid)) {
            current_block = 2968425633554183086;
            break;
        }
        if j >= CDF_LOOP_LIMIT as size_t {
            current_block = 3049393911252630476;
            break;
        }
        if sid >= maxsector {
            current_block = 3049393911252630476;
            break;
        }
        sid = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
            _cdf_tole4(*(*sat).sat_tab.offset(sid as isize) as uint32_t)
        } else {
            *(*sat).sat_tab.offset(sid as isize) as uint32_t
        }) as cdf_secid_t;
        i = i.wrapping_add(1);
        j = j.wrapping_add(1);
    }
    match current_block {
        2968425633554183086 => {
            if !(php_zend_type_core::value_is_zero(i)) {
                return i;
            }
        }
        _ => {}
    }
    *__errno_location() = EFTYPE;
    return -(1 as ::core::ffi::c_int) as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_long_sector_chain(
    mut info: *const cdf_info_t,
    mut h: *const cdf_header_t,
    mut sat: *const cdf_sat_t,
    mut sid: cdf_secid_t,
    mut len: size_t,
    mut scn: *mut cdf_stream_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut ss: size_t = ((1 as ::core::ffi::c_int)
        << (*h).h_sec_size_p2 as ::core::ffi::c_int) as size_t;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut nr: ssize_t = 0;
    (*scn).sst_tab = NULL;
    (*scn).sst_len = cdf_count_chain(sat, sid, ss);
    (*scn).sst_dirlen = if (*h).h_min_size_standard_stream as size_t > len {
        (*h).h_min_size_standard_stream as size_t
    } else {
        len
    };
    (*scn).sst_ss = ss;
    if sid == CDF_SECID_END_OF_CHAIN as cdf_secid_t || php_zend_type_core::value_is_zero(len) {
        return cdf_zero_stream(scn);
    }
    if !((*scn).sst_len == -(1 as ::core::ffi::c_int) as size_t) {
        (*scn).sst_tab = cdf_calloc(
            b"/home/hatch/workspace/php-src/ext/fileinfo/libmagic/cdf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            620 as size_t,
            (*scn).sst_len,
            ss,
        );
        if php_zend_type_core::ptr_is_absent((*scn).sst_tab.is_null()) {
            return cdf_zero_stream(scn);
        }
        i = 0 as size_t;
        j = i;
        loop {
            if !(php_zend_type_core::value_is_nonnegative(sid)) {
                current_block = 15904375183555213903;
                break;
            }
            if j >= CDF_LOOP_LIMIT as size_t {
                current_block = 17863683502721058276;
                break;
            }
            if i >= (*scn).sst_len {
                current_block = 17863683502721058276;
                break;
            }
            nr = cdf_read_sector(info, (*scn).sst_tab, i.wrapping_mul(ss), ss, h, sid);
            if nr != ss as ssize_t {
                if i == (*scn).sst_len.wrapping_sub(1 as size_t) && php_zend_type_core::value_is_positive(nr) {
                    return 0 as ::core::ffi::c_int;
                }
                current_block = 17863683502721058276;
                break;
            } else {
                sid = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                    _cdf_tole4(*(*sat).sat_tab.offset(sid as isize) as uint32_t)
                } else {
                    *(*sat).sat_tab.offset(sid as isize) as uint32_t
                }) as cdf_secid_t;
                i = i.wrapping_add(1);
                j = j.wrapping_add(1);
            }
        }
        match current_block {
            17863683502721058276 => {}
            _ => return 0 as ::core::ffi::c_int,
        }
    }
    *__errno_location() = EFTYPE;
    return cdf_zero_stream(scn);
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_short_sector_chain(
    mut h: *const cdf_header_t,
    mut ssat: *const cdf_sat_t,
    mut sst: *const cdf_stream_t,
    mut sid: cdf_secid_t,
    mut len: size_t,
    mut scn: *mut cdf_stream_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut ss: size_t = ((1 as ::core::ffi::c_int)
        << (*h).h_short_sec_size_p2 as ::core::ffi::c_int) as size_t;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    (*scn).sst_tab = NULL;
    (*scn).sst_len = cdf_count_chain(
        ssat,
        sid,
        ((1 as ::core::ffi::c_int) << (*h).h_sec_size_p2 as ::core::ffi::c_int) as size_t,
    );
    (*scn).sst_dirlen = len;
    (*scn).sst_ss = ss;
    if !((*scn).sst_len == -(1 as ::core::ffi::c_int) as size_t) {
        (*scn).sst_tab = cdf_calloc(
            b"/home/hatch/workspace/php-src/ext/fileinfo/libmagic/cdf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            666 as size_t,
            (*scn).sst_len,
            ss,
        );
        if php_zend_type_core::ptr_is_absent((*scn).sst_tab.is_null()) {
            return cdf_zero_stream(scn);
        }
        i = 0 as size_t;
        j = i;
        loop {
            if !(php_zend_type_core::value_is_nonnegative(sid)) {
                current_block = 8236137900636309791;
                break;
            }
            if j >= CDF_LOOP_LIMIT as size_t {
                current_block = 7486123117690541703;
                break;
            }
            if i >= (*scn).sst_len {
                current_block = 7486123117690541703;
                break;
            }
            if cdf_read_short_sector(sst, (*scn).sst_tab, i.wrapping_mul(ss), ss, h, sid)
                != ss as ssize_t
            {
                current_block = 7486123117690541703;
                break;
            }
            sid = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                _cdf_tole4(*(*ssat).sat_tab.offset(sid as isize) as uint32_t)
            } else {
                *(*ssat).sat_tab.offset(sid as isize) as uint32_t
            }) as cdf_secid_t;
            i = i.wrapping_add(1);
            j = j.wrapping_add(1);
        }
        match current_block {
            7486123117690541703 => {}
            _ => return 0 as ::core::ffi::c_int,
        }
    }
    *__errno_location() = EFTYPE;
    return cdf_zero_stream(scn);
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_sector_chain(
    mut info: *const cdf_info_t,
    mut h: *const cdf_header_t,
    mut sat: *const cdf_sat_t,
    mut ssat: *const cdf_sat_t,
    mut sst: *const cdf_stream_t,
    mut sid: cdf_secid_t,
    mut len: size_t,
    mut scn: *mut cdf_stream_t,
) -> ::core::ffi::c_int {
    if len < (*h).h_min_size_standard_stream as size_t && php_zend_type_core::ptr_is_present((*sst).sst_tab.is_null()) {
        return cdf_read_short_sector_chain(h, ssat, sst, sid, len, scn)
    } else {
        return cdf_read_long_sector_chain(info, h, sat, sid, len, scn)
    };
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_dir(
    mut info: *const cdf_info_t,
    mut h: *const cdf_header_t,
    mut sat: *const cdf_sat_t,
    mut dir: *mut cdf_dir_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut ss: size_t = ((1 as ::core::ffi::c_int)
        << (*h).h_sec_size_p2 as ::core::ffi::c_int) as size_t;
    let mut ns: size_t = 0;
    let mut nd: size_t = 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut sid: cdf_secid_t = (*h).h_secid_first_directory as cdf_secid_t;
    ns = cdf_count_chain(sat, sid, ss);
    if ns == -(1 as ::core::ffi::c_int) as size_t {
        return -(1 as ::core::ffi::c_int);
    }
    nd = ss.wrapping_div(CDF_DIRECTORY_SIZE as size_t);
    (*dir).dir_len = ns.wrapping_mul(nd);
    (*dir).dir_tab = cdf_calloc(
        b"/home/hatch/workspace/php-src/ext/fileinfo/libmagic/cdf.c\0" as *const u8
            as *const ::core::ffi::c_char,
        724 as size_t,
        (*dir).dir_len,
        ::core::mem::size_of::<cdf_directory_t>() as size_t,
    ) as *mut cdf_directory_t;
    if php_zend_type_core::ptr_is_absent((*dir).dir_tab.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    buf = cdf_malloc(
        b"/home/hatch/workspace/php-src/ext/fileinfo/libmagic/cdf.c\0" as *const u8
            as *const ::core::ffi::c_char,
        728 as size_t,
        ss,
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buf.is_null()) {
        _efree((*dir).dir_tab as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    i = 0 as size_t;
    j = i;
    loop {
        if !(i < ns) {
            current_block = 13797916685926291137;
            break;
        }
        if j >= CDF_LOOP_LIMIT as size_t {
            current_block = 12640841382873837263;
            break;
        }
        if cdf_read_sector(
            info,
            buf as *mut ::core::ffi::c_void,
            0 as size_t,
            ss,
            h,
            sid,
        ) != ss as ssize_t
        {
            current_block = 12640841382873837263;
            break;
        }
        j = 0 as size_t;
        while j < nd {
            cdf_unpack_dir(
                (*dir).dir_tab.offset(i.wrapping_mul(nd).wrapping_add(j) as isize)
                    as *mut cdf_directory_t,
                buf.offset(j.wrapping_mul(CDF_DIRECTORY_SIZE as size_t) as isize)
                    as *mut ::core::ffi::c_char,
            );
            j = j.wrapping_add(1);
        }
        sid = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
            _cdf_tole4(*(*sat).sat_tab.offset(sid as isize) as uint32_t)
        } else {
            *(*sat).sat_tab.offset(sid as isize) as uint32_t
        }) as cdf_secid_t;
        i = i.wrapping_add(1);
        j = j.wrapping_add(1);
    }
    match current_block {
        12640841382873837263 => {
            _efree((*dir).dir_tab as *mut ::core::ffi::c_void);
            _efree(buf as *mut ::core::ffi::c_void);
            *__errno_location() = EFTYPE;
            return -(1 as ::core::ffi::c_int);
        }
        _ => {
            if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                i = 0 as size_t;
                while i < (*dir).dir_len {
                    cdf_swap_dir(
                        (*dir).dir_tab.offset(i as isize) as *mut cdf_directory_t,
                    );
                    i = i.wrapping_add(1);
                }
            }
            _efree(buf as *mut ::core::ffi::c_void);
            return 0 as ::core::ffi::c_int;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_ssat(
    mut info: *const cdf_info_t,
    mut h: *const cdf_header_t,
    mut sat: *const cdf_sat_t,
    mut ssat: *mut cdf_sat_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut ss: size_t = ((1 as ::core::ffi::c_int)
        << (*h).h_sec_size_p2 as ::core::ffi::c_int) as size_t;
    let mut sid: cdf_secid_t = (*h).h_secid_first_sector_in_short_sat;
    (*ssat).sat_tab = ::core::ptr::null_mut::<cdf_secid_t>();
    (*ssat).sat_len = cdf_count_chain(sat, sid, ss);
    if (*ssat).sat_len == -(1 as ::core::ffi::c_int) as size_t {
        current_block = 2679066356981157276;
    } else {
        (*ssat).sat_tab = cdf_calloc(
            b"/home/hatch/workspace/php-src/ext/fileinfo/libmagic/cdf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            775 as size_t,
            (*ssat).sat_len,
            ss,
        ) as *mut cdf_secid_t;
        if php_zend_type_core::ptr_is_absent((*ssat).sat_tab.is_null()) {
            current_block = 1587765154656886194;
        } else {
            i = 0 as size_t;
            j = i;
            loop {
                if !(php_zend_type_core::value_is_nonnegative(sid)) {
                    current_block = 3512920355445576850;
                    break;
                }
                if j >= CDF_LOOP_LIMIT as size_t {
                    current_block = 2679066356981157276;
                    break;
                }
                if i >= (*ssat).sat_len {
                    current_block = 2679066356981157276;
                    break;
                }
                if cdf_read_sector(
                    info,
                    (*ssat).sat_tab as *mut ::core::ffi::c_void,
                    i.wrapping_mul(ss),
                    ss,
                    h,
                    sid,
                ) != ss as ssize_t
                {
                    current_block = 1587765154656886194;
                    break;
                }
                sid = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                    _cdf_tole4(*(*sat).sat_tab.offset(sid as isize) as uint32_t)
                } else {
                    *(*sat).sat_tab.offset(sid as isize) as uint32_t
                }) as cdf_secid_t;
                i = i.wrapping_add(1);
                j = j.wrapping_add(1);
            }
            match current_block {
                1587765154656886194 => {}
                2679066356981157276 => {}
                _ => return 0 as ::core::ffi::c_int,
            }
        }
    }
    match current_block {
        2679066356981157276 => {
            *__errno_location() = EFTYPE;
        }
        _ => {}
    }
    _efree((*ssat).sat_tab as *mut ::core::ffi::c_void);
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_short_stream(
    mut info: *const cdf_info_t,
    mut h: *const cdf_header_t,
    mut sat: *const cdf_sat_t,
    mut dir: *const cdf_dir_t,
    mut scn: *mut cdf_stream_t,
    mut root: *mut *const cdf_directory_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut d: *const cdf_directory_t = ::core::ptr::null::<cdf_directory_t>();
    *root = ::core::ptr::null::<cdf_directory_t>();
    i = 0 as size_t;
    while i < (*dir).dir_len {
        if (*(*dir).dir_tab.offset(i as isize)).d_type as ::core::ffi::c_int
            == CDF_DIR_TYPE_ROOT_STORAGE
        {
            break;
        }
        i = i.wrapping_add(1);
    }
    if !(i == (*dir).dir_len) {
        d = (*dir).dir_tab.offset(i as isize) as *mut cdf_directory_t;
        *root = d;
        if !(php_zend_type_core::value_is_negative((*d).d_stream_first_sector)) {
            return cdf_read_long_sector_chain(
                info,
                h,
                sat,
                (*d).d_stream_first_sector,
                (*d).d_size as size_t,
                scn,
            );
        }
    }
    (*scn).sst_tab = NULL;
    cdf_zero_stream(scn);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn cdf_namecmp(
    mut d: *const ::core::ffi::c_char,
    mut s: *const uint16_t,
    mut l: size_t,
) -> ::core::ffi::c_int {
    loop {
        let fresh1 = l;
        l = l.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh1)) {
            break;
        }
        if *d as ::core::ffi::c_int
            != (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                _cdf_tole2(*s) as ::core::ffi::c_int
            } else {
                *s as ::core::ffi::c_int
            }) as uint16_t as ::core::ffi::c_int
        {
            return *d as ::core::ffi::c_uchar as ::core::ffi::c_int
                - (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                    _cdf_tole2(*s) as ::core::ffi::c_int
                } else {
                    *s as ::core::ffi::c_int
                }) as uint16_t as ::core::ffi::c_int;
        }
        d = d.offset(1);
        s = s.offset(1);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_doc_summary_info(
    mut info: *const cdf_info_t,
    mut h: *const cdf_header_t,
    mut sat: *const cdf_sat_t,
    mut ssat: *const cdf_sat_t,
    mut sst: *const cdf_stream_t,
    mut dir: *const cdf_dir_t,
    mut scn: *mut cdf_stream_t,
) -> ::core::ffi::c_int {
    return cdf_read_user_stream(
        info,
        h,
        sat,
        ssat,
        sst,
        dir,
        b"\x05DocumentSummaryInformation\0" as *const u8 as *const ::core::ffi::c_char,
        scn,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_summary_info(
    mut info: *const cdf_info_t,
    mut h: *const cdf_header_t,
    mut sat: *const cdf_sat_t,
    mut ssat: *const cdf_sat_t,
    mut sst: *const cdf_stream_t,
    mut dir: *const cdf_dir_t,
    mut scn: *mut cdf_stream_t,
) -> ::core::ffi::c_int {
    return cdf_read_user_stream(
        info,
        h,
        sat,
        ssat,
        sst,
        dir,
        b"\x05SummaryInformation\0" as *const u8 as *const ::core::ffi::c_char,
        scn,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_user_stream(
    mut info: *const cdf_info_t,
    mut h: *const cdf_header_t,
    mut sat: *const cdf_sat_t,
    mut ssat: *const cdf_sat_t,
    mut sst: *const cdf_stream_t,
    mut dir: *const cdf_dir_t,
    mut name: *const ::core::ffi::c_char,
    mut scn: *mut cdf_stream_t,
) -> ::core::ffi::c_int {
    let mut d: *const cdf_directory_t = ::core::ptr::null::<cdf_directory_t>();
    let mut i: ::core::ffi::c_int = cdf_find_stream(dir, name, CDF_DIR_TYPE_USER_STREAM);
    if i <= 0 as ::core::ffi::c_int {
        memset(
            scn as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<cdf_stream_t>() as size_t,
        );
        return -(1 as ::core::ffi::c_int);
    }
    d = (*dir).dir_tab.offset((i - 1 as ::core::ffi::c_int) as isize)
        as *mut cdf_directory_t;
    return cdf_read_sector_chain(
        info,
        h,
        sat,
        ssat,
        sst,
        (*d).d_stream_first_sector,
        (*d).d_size as size_t,
        scn,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cdf_find_stream(
    mut dir: *const cdf_dir_t,
    mut name: *const ::core::ffi::c_char,
    mut type_0: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut name_len: size_t = strlen(name).wrapping_add(1 as size_t);
    i = (*dir).dir_len;
    while php_zend_type_core::value_is_positive(i) {
        if (*(*dir).dir_tab.offset(i.wrapping_sub(1 as size_t) as isize)).d_type
            as ::core::ffi::c_int == type_0
            && cdf_namecmp(
                name,
                &raw mut (*(*dir).dir_tab.offset(i.wrapping_sub(1 as size_t) as isize))
                    .d_name as *mut uint16_t,
                name_len,
            ) == 0 as ::core::ffi::c_int
        {
            break;
        }
        i = i.wrapping_sub(1);
    }
    if php_zend_type_core::value_is_positive(i) {
        return i as ::core::ffi::c_int;
    }
    *__errno_location() = ESRCH;
    return 0 as ::core::ffi::c_int;
}
pub const CDF_SHLEN_LIMIT: ::core::ffi::c_uint = UINT32_MAX
    .wrapping_div(64 as ::core::ffi::c_uint);
pub const CDF_PROP_LIMIT: usize = (UINT32_MAX as usize)
    .wrapping_div(
        (64 as usize)
            .wrapping_mul(::core::mem::size_of::<cdf_property_info_t>() as usize),
    );
unsafe extern "C" fn cdf_offset(
    mut p: *const ::core::ffi::c_void,
    mut l: size_t,
) -> *const ::core::ffi::c_void {
    return (p as *const uint8_t).offset(l as isize) as *const ::core::ffi::c_void;
}
unsafe extern "C" fn cdf_get_property_info_pos(
    mut sst: *const cdf_stream_t,
    mut h: *const cdf_header_t,
    mut p: *const uint8_t,
    mut e: *const uint8_t,
    mut i: size_t,
) -> *const uint8_t {
    let mut tail: size_t = (i << 1 as ::core::ffi::c_int).wrapping_add(1 as size_t);
    let mut ofs: size_t = 0;
    if p >= e {
        return ::core::ptr::null::<uint8_t>();
    }
    if cdf_check_stream_offset(
        sst,
        h,
        p as *const ::core::ffi::c_void,
        tail
            .wrapping_add(1 as size_t)
            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
        925 as ::core::ffi::c_int,
    ) == -(1 as ::core::ffi::c_int)
    {
        return ::core::ptr::null::<uint8_t>();
    }
    ofs = cdf_getuint32(p, tail) as size_t;
    if ofs < (2 as usize).wrapping_mul(::core::mem::size_of::<uint32_t>() as usize) {
        return ::core::ptr::null::<uint8_t>();
    }
    ofs = (ofs as ::core::ffi::c_ulong)
        .wrapping_sub(
            (2 as usize).wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    if ofs > e.offset_from(p) as ::core::ffi::c_long as size_t {
        return ::core::ptr::null::<uint8_t>();
    }
    return cdf_offset(p as *const ::core::ffi::c_void, ofs) as *const uint8_t;
}
unsafe extern "C" fn cdf_grow_info(
    mut info: *mut *mut cdf_property_info_t,
    mut maxcount: *mut size_t,
    mut incr: size_t,
) -> *mut cdf_property_info_t {
    let mut inp: *mut cdf_property_info_t = ::core::ptr::null_mut::<
        cdf_property_info_t,
    >();
    let mut newcount: size_t = (*maxcount).wrapping_add(incr);
    if !(newcount > CDF_PROP_LIMIT) {
        inp = cdf_realloc(
            b"/home/hatch/workspace/php-src/ext/fileinfo/libmagic/cdf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            955 as size_t,
            *info as *mut ::core::ffi::c_void,
            newcount
                .wrapping_mul(::core::mem::size_of::<cdf_property_info_t>() as size_t),
        ) as *mut cdf_property_info_t;
        if php_zend_type_core::ptr_is_present(inp.is_null()) {
            *info = inp;
            *maxcount = newcount;
            return inp;
        }
    }
    _efree(*info as *mut ::core::ffi::c_void);
    *maxcount = 0 as size_t;
    *info = ::core::ptr::null_mut::<cdf_property_info_t>();
    return ::core::ptr::null_mut::<cdf_property_info_t>();
}
unsafe extern "C" fn cdf_copy_info(
    mut inp: *mut cdf_property_info_t,
    mut p: *const ::core::ffi::c_void,
    mut e: *const ::core::ffi::c_void,
    mut len: size_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::flags_any_set((*inp).pi_type, CDF_VECTOR as uint32_t) {
        return 0 as ::core::ffi::c_int;
    }
    if ((e as *const ::core::ffi::c_char).offset_from(p as *const ::core::ffi::c_char)
        as ::core::ffi::c_long as size_t) < len
    {
        return 0 as ::core::ffi::c_int;
    }
    memcpy(&raw mut (*inp).pi_val as *mut ::core::ffi::c_void, p, len);
    match len {
        2 => {
            (*inp).pi_val._pi_u16 = (if cdf_bo.u
                == 0x1020304 as ::core::ffi::c_int as uint32_t
            {
                _cdf_tole2((*inp).pi_val._pi_u16) as ::core::ffi::c_int
            } else {
                (*inp).pi_val._pi_u16 as ::core::ffi::c_int
            }) as uint16_t;
        }
        4 => {
            (*inp).pi_val._pi_u32 = if cdf_bo.u
                == 0x1020304 as ::core::ffi::c_int as uint32_t
            {
                _cdf_tole4((*inp).pi_val._pi_u32)
            } else {
                (*inp).pi_val._pi_u32
            };
        }
        8 => {
            (*inp).pi_val._pi_u64 = if cdf_bo.u
                == 0x1020304 as ::core::ffi::c_int as uint32_t
            {
                _cdf_tole8((*inp).pi_val._pi_u64)
            } else {
                (*inp).pi_val._pi_u64
            };
        }
        _ => {
            zend_error_noreturn(
                E_ERROR,
                b"fatal libmagic error\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_read_property_info(
    mut sst: *const cdf_stream_t,
    mut h: *const cdf_header_t,
    mut offs: uint32_t,
    mut info: *mut *mut cdf_property_info_t,
    mut count: *mut size_t,
    mut maxcount: *mut size_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut shp: *const cdf_section_header_t = ::core::ptr::null::<
        cdf_section_header_t,
    >();
    let mut sh: cdf_section_header_t = cdf_section_header_t {
        sh_len: 0,
        sh_properties: 0,
    };
    let mut p: *const uint8_t = ::core::ptr::null::<uint8_t>();
    let mut q: *const uint8_t = ::core::ptr::null::<uint8_t>();
    let mut e: *const uint8_t = ::core::ptr::null::<uint8_t>();
    let mut i: size_t = 0;
    let mut o4: size_t = 0;
    let mut nelements: size_t = 0;
    let mut j: size_t = 0;
    let mut slen: size_t = 0;
    let mut left: size_t = 0;
    let mut inp: *mut cdf_property_info_t = ::core::ptr::null_mut::<
        cdf_property_info_t,
    >();
    if offs > (UINT32_MAX as uint32_t).wrapping_div(4 as uint32_t) {
        *__errno_location() = EFTYPE;
    } else {
        shp = cdf_offset((*sst).sst_tab, offs as size_t) as *const cdf_section_header_t;
        if !(cdf_check_stream_offset(
            sst,
            h,
            shp as *const ::core::ffi::c_void,
            ::core::mem::size_of::<cdf_section_header_t>() as size_t,
            1013 as ::core::ffi::c_int,
        ) == -(1 as ::core::ffi::c_int))
        {
            sh.sh_len = if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                _cdf_tole4((*shp).sh_len)
            } else {
                (*shp).sh_len
            };
            if sh.sh_len > CDF_SHLEN_LIMIT as uint32_t {
                *__errno_location() = EFTYPE;
            } else if !(cdf_check_stream_offset(
                sst,
                h,
                shp as *const ::core::ffi::c_void,
                sh.sh_len as size_t,
                1021 as ::core::ffi::c_int,
            ) == -(1 as ::core::ffi::c_int))
            {
                sh.sh_properties = if cdf_bo.u
                    == 0x1020304 as ::core::ffi::c_int as uint32_t
                {
                    _cdf_tole4((*shp).sh_properties)
                } else {
                    (*shp).sh_properties
                };
                if !(sh.sh_properties as usize > CDF_PROP_LIMIT) {
                    inp = cdf_grow_info(info, maxcount, sh.sh_properties as size_t);
                    if php_zend_type_core::ptr_is_present(inp.is_null()) {
                        inp = inp.offset(*count as isize);
                        *count = (*count).wrapping_add(sh.sh_properties as size_t);
                        p = cdf_offset(
                            (*sst).sst_tab,
                            (offs as size_t)
                                .wrapping_add(
                                    ::core::mem::size_of::<cdf_section_header_t>() as size_t,
                                ),
                        ) as *const uint8_t;
                        e = cdf_offset(
                            shp as *const ::core::ffi::c_void,
                            sh.sh_len as size_t,
                        ) as *const uint8_t;
                        if !(p >= e
                            || cdf_check_stream_offset(
                                sst,
                                h,
                                e as *const ::core::ffi::c_void,
                                0 as size_t,
                                1036 as ::core::ffi::c_int,
                            ) == -(1 as ::core::ffi::c_int))
                        {
                            i = 0 as size_t;
                            's_84: loop {
                                if !(i < sh.sh_properties as size_t) {
                                    current_block = 13707613154239713890;
                                    break;
                                }
                                q = cdf_get_property_info_pos(sst, h, p, e, i);
                                if php_zend_type_core::ptr_is_absent(q.is_null()) {
                                    current_block = 17048110522133565;
                                    break;
                                }
                                (*inp.offset(i as isize)).pi_id = cdf_getuint32(
                                    p,
                                    i << 1 as ::core::ffi::c_int,
                                );
                                left = e.offset_from(q) as ::core::ffi::c_long as size_t;
                                if left < ::core::mem::size_of::<uint32_t>() as usize {
                                    current_block = 17048110522133565;
                                    break;
                                }
                                (*inp.offset(i as isize)).pi_type = cdf_getuint32(
                                    q,
                                    0 as size_t,
                                );
                                if (*inp.offset(i as isize)).pi_type
                                    & CDF_VECTOR as uint32_t != 0
                                {
                                    if left
                                        < (::core::mem::size_of::<uint32_t>() as usize)
                                            .wrapping_mul(2 as usize)
                                    {
                                        current_block = 17048110522133565;
                                        break;
                                    }
                                    nelements = cdf_getuint32(q, 1 as size_t) as size_t;
                                    if nelements > CDF_ELEMENT_LIMIT as size_t
                                        || php_zend_type_core::value_is_zero(nelements)
                                    {
                                        current_block = 17048110522133565;
                                        break;
                                    }
                                    slen = 2 as size_t;
                                } else {
                                    nelements = 1 as size_t;
                                    slen = 1 as size_t;
                                }
                                o4 = slen
                                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
                                if (*inp.offset(i as isize)).pi_type
                                    & (CDF_ARRAY | CDF_BYREF | CDF_RESERVED) as uint32_t != 0
                                {
                                    current_block = 14773049600953913434;
                                } else {
                                    match (*inp.offset(i as isize)).pi_type
                                        & CDF_TYPEMASK as uint32_t
                                    {
                                        1 | 0 => {
                                            current_block = 15976848397966268834;
                                        }
                                        2 => {
                                            current_block = 15434825724739113921;
                                            match current_block {
                                                4794716766642717001 => {
                                                    if (*inp.offset(i as isize)).pi_type
                                                        & CDF_VECTOR as uint32_t != 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                15434825724739113921 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int16_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                6798438764439344713 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int32_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                13527475858526308767 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int64_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                _ => {
                                                    if nelements > 1 as size_t {
                                                        let mut nelem: size_t = inp.offset_from(*info)
                                                            as ::core::ffi::c_long as size_t;
                                                        inp = cdf_grow_info(info, maxcount, nelements);
                                                        if php_zend_type_core::ptr_is_absent(inp.is_null()) {
                                                            current_block = 17048110522133565;
                                                            break;
                                                        }
                                                        inp = inp.offset(nelem as isize);
                                                    }
                                                    j = 0 as size_t;
                                                    while j < nelements && i < sh.sh_properties as size_t {
                                                        let mut l: uint32_t = 0;
                                                        if o4
                                                            .wrapping_add(::core::mem::size_of::<uint32_t>() as size_t)
                                                            > left
                                                        {
                                                            current_block = 17048110522133565;
                                                            break 's_84;
                                                        }
                                                        l = cdf_getuint32(q, slen);
                                                        o4 = (o4 as ::core::ffi::c_ulong)
                                                            .wrapping_add(
                                                                ::core::mem::size_of::<uint32_t>() as usize
                                                                    as ::core::ffi::c_ulong,
                                                            ) as size_t as size_t;
                                                        if o4.wrapping_add(l as size_t) > left {
                                                            current_block = 17048110522133565;
                                                            break 's_84;
                                                        }
                                                        (*inp.offset(i as isize)).pi_val._pi_str.s_len = l;
                                                        let ref mut fresh0 = (*inp.offset(i as isize))
                                                            .pi_val
                                                            ._pi_str
                                                            .s_buf;
                                                        *fresh0 = q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void as *const ::core::ffi::c_char;
                                                        if l & 1 as uint32_t != 0 {
                                                            l = l.wrapping_add(1);
                                                        }
                                                        slen = slen
                                                            .wrapping_add((l >> 1 as ::core::ffi::c_int) as size_t);
                                                        o4 = slen
                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
                                                        j = j.wrapping_add(1);
                                                        i = i.wrapping_add(1);
                                                    }
                                                    i = i.wrapping_sub(1);
                                                    current_block = 15976848397966268834;
                                                }
                                            }
                                        }
                                        3 | 11 | 19 | 4 => {
                                            current_block = 6798438764439344713;
                                            match current_block {
                                                4794716766642717001 => {
                                                    if (*inp.offset(i as isize)).pi_type
                                                        & CDF_VECTOR as uint32_t != 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                15434825724739113921 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int16_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                6798438764439344713 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int32_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                13527475858526308767 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int64_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                _ => {
                                                    if nelements > 1 as size_t {
                                                        let mut nelem: size_t = inp.offset_from(*info)
                                                            as ::core::ffi::c_long as size_t;
                                                        inp = cdf_grow_info(info, maxcount, nelements);
                                                        if php_zend_type_core::ptr_is_absent(inp.is_null()) {
                                                            current_block = 17048110522133565;
                                                            break;
                                                        }
                                                        inp = inp.offset(nelem as isize);
                                                    }
                                                    j = 0 as size_t;
                                                    while j < nelements && i < sh.sh_properties as size_t {
                                                        let mut l: uint32_t = 0;
                                                        if o4
                                                            .wrapping_add(::core::mem::size_of::<uint32_t>() as size_t)
                                                            > left
                                                        {
                                                            current_block = 17048110522133565;
                                                            break 's_84;
                                                        }
                                                        l = cdf_getuint32(q, slen);
                                                        o4 = (o4 as ::core::ffi::c_ulong)
                                                            .wrapping_add(
                                                                ::core::mem::size_of::<uint32_t>() as usize
                                                                    as ::core::ffi::c_ulong,
                                                            ) as size_t as size_t;
                                                        if o4.wrapping_add(l as size_t) > left {
                                                            current_block = 17048110522133565;
                                                            break 's_84;
                                                        }
                                                        (*inp.offset(i as isize)).pi_val._pi_str.s_len = l;
                                                        let ref mut fresh0 = (*inp.offset(i as isize))
                                                            .pi_val
                                                            ._pi_str
                                                            .s_buf;
                                                        *fresh0 = q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void as *const ::core::ffi::c_char;
                                                        if l & 1 as uint32_t != 0 {
                                                            l = l.wrapping_add(1);
                                                        }
                                                        slen = slen
                                                            .wrapping_add((l >> 1 as ::core::ffi::c_int) as size_t);
                                                        o4 = slen
                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
                                                        j = j.wrapping_add(1);
                                                        i = i.wrapping_add(1);
                                                    }
                                                    i = i.wrapping_sub(1);
                                                    current_block = 15976848397966268834;
                                                }
                                            }
                                        }
                                        20 | 21 | 5 | 64 => {
                                            current_block = 13527475858526308767;
                                            match current_block {
                                                4794716766642717001 => {
                                                    if (*inp.offset(i as isize)).pi_type
                                                        & CDF_VECTOR as uint32_t != 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                15434825724739113921 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int16_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                6798438764439344713 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int32_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                13527475858526308767 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int64_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                _ => {
                                                    if nelements > 1 as size_t {
                                                        let mut nelem: size_t = inp.offset_from(*info)
                                                            as ::core::ffi::c_long as size_t;
                                                        inp = cdf_grow_info(info, maxcount, nelements);
                                                        if php_zend_type_core::ptr_is_absent(inp.is_null()) {
                                                            current_block = 17048110522133565;
                                                            break;
                                                        }
                                                        inp = inp.offset(nelem as isize);
                                                    }
                                                    j = 0 as size_t;
                                                    while j < nelements && i < sh.sh_properties as size_t {
                                                        let mut l: uint32_t = 0;
                                                        if o4
                                                            .wrapping_add(::core::mem::size_of::<uint32_t>() as size_t)
                                                            > left
                                                        {
                                                            current_block = 17048110522133565;
                                                            break 's_84;
                                                        }
                                                        l = cdf_getuint32(q, slen);
                                                        o4 = (o4 as ::core::ffi::c_ulong)
                                                            .wrapping_add(
                                                                ::core::mem::size_of::<uint32_t>() as usize
                                                                    as ::core::ffi::c_ulong,
                                                            ) as size_t as size_t;
                                                        if o4.wrapping_add(l as size_t) > left {
                                                            current_block = 17048110522133565;
                                                            break 's_84;
                                                        }
                                                        (*inp.offset(i as isize)).pi_val._pi_str.s_len = l;
                                                        let ref mut fresh0 = (*inp.offset(i as isize))
                                                            .pi_val
                                                            ._pi_str
                                                            .s_buf;
                                                        *fresh0 = q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void as *const ::core::ffi::c_char;
                                                        if l & 1 as uint32_t != 0 {
                                                            l = l.wrapping_add(1);
                                                        }
                                                        slen = slen
                                                            .wrapping_add((l >> 1 as ::core::ffi::c_int) as size_t);
                                                        o4 = slen
                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
                                                        j = j.wrapping_add(1);
                                                        i = i.wrapping_add(1);
                                                    }
                                                    i = i.wrapping_sub(1);
                                                    current_block = 15976848397966268834;
                                                }
                                            }
                                        }
                                        30 | 31 => {
                                            current_block = 9088435282720400533;
                                            match current_block {
                                                4794716766642717001 => {
                                                    if (*inp.offset(i as isize)).pi_type
                                                        & CDF_VECTOR as uint32_t != 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                15434825724739113921 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int16_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                6798438764439344713 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int32_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                13527475858526308767 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int64_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                _ => {
                                                    if nelements > 1 as size_t {
                                                        let mut nelem: size_t = inp.offset_from(*info)
                                                            as ::core::ffi::c_long as size_t;
                                                        inp = cdf_grow_info(info, maxcount, nelements);
                                                        if php_zend_type_core::ptr_is_absent(inp.is_null()) {
                                                            current_block = 17048110522133565;
                                                            break;
                                                        }
                                                        inp = inp.offset(nelem as isize);
                                                    }
                                                    j = 0 as size_t;
                                                    while j < nelements && i < sh.sh_properties as size_t {
                                                        let mut l: uint32_t = 0;
                                                        if o4
                                                            .wrapping_add(::core::mem::size_of::<uint32_t>() as size_t)
                                                            > left
                                                        {
                                                            current_block = 17048110522133565;
                                                            break 's_84;
                                                        }
                                                        l = cdf_getuint32(q, slen);
                                                        o4 = (o4 as ::core::ffi::c_ulong)
                                                            .wrapping_add(
                                                                ::core::mem::size_of::<uint32_t>() as usize
                                                                    as ::core::ffi::c_ulong,
                                                            ) as size_t as size_t;
                                                        if o4.wrapping_add(l as size_t) > left {
                                                            current_block = 17048110522133565;
                                                            break 's_84;
                                                        }
                                                        (*inp.offset(i as isize)).pi_val._pi_str.s_len = l;
                                                        let ref mut fresh0 = (*inp.offset(i as isize))
                                                            .pi_val
                                                            ._pi_str
                                                            .s_buf;
                                                        *fresh0 = q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void as *const ::core::ffi::c_char;
                                                        if l & 1 as uint32_t != 0 {
                                                            l = l.wrapping_add(1);
                                                        }
                                                        slen = slen
                                                            .wrapping_add((l >> 1 as ::core::ffi::c_int) as size_t);
                                                        o4 = slen
                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
                                                        j = j.wrapping_add(1);
                                                        i = i.wrapping_add(1);
                                                    }
                                                    i = i.wrapping_sub(1);
                                                    current_block = 15976848397966268834;
                                                }
                                            }
                                        }
                                        71 => {
                                            current_block = 4794716766642717001;
                                            match current_block {
                                                4794716766642717001 => {
                                                    if (*inp.offset(i as isize)).pi_type
                                                        & CDF_VECTOR as uint32_t != 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                15434825724739113921 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int16_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                6798438764439344713 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int32_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                13527475858526308767 => {
                                                    if cdf_copy_info(
                                                        inp.offset(i as isize) as *mut cdf_property_info_t,
                                                        q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void,
                                                        e as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<int64_t>() as size_t,
                                                    ) == 0
                                                    {
                                                        current_block = 14773049600953913434;
                                                    } else {
                                                        current_block = 15976848397966268834;
                                                    }
                                                }
                                                _ => {
                                                    if nelements > 1 as size_t {
                                                        let mut nelem: size_t = inp.offset_from(*info)
                                                            as ::core::ffi::c_long as size_t;
                                                        inp = cdf_grow_info(info, maxcount, nelements);
                                                        if php_zend_type_core::ptr_is_absent(inp.is_null()) {
                                                            current_block = 17048110522133565;
                                                            break;
                                                        }
                                                        inp = inp.offset(nelem as isize);
                                                    }
                                                    j = 0 as size_t;
                                                    while j < nelements && i < sh.sh_properties as size_t {
                                                        let mut l: uint32_t = 0;
                                                        if o4
                                                            .wrapping_add(::core::mem::size_of::<uint32_t>() as size_t)
                                                            > left
                                                        {
                                                            current_block = 17048110522133565;
                                                            break 's_84;
                                                        }
                                                        l = cdf_getuint32(q, slen);
                                                        o4 = (o4 as ::core::ffi::c_ulong)
                                                            .wrapping_add(
                                                                ::core::mem::size_of::<uint32_t>() as usize
                                                                    as ::core::ffi::c_ulong,
                                                            ) as size_t as size_t;
                                                        if o4.wrapping_add(l as size_t) > left {
                                                            current_block = 17048110522133565;
                                                            break 's_84;
                                                        }
                                                        (*inp.offset(i as isize)).pi_val._pi_str.s_len = l;
                                                        let ref mut fresh0 = (*inp.offset(i as isize))
                                                            .pi_val
                                                            ._pi_str
                                                            .s_buf;
                                                        *fresh0 = q.offset(o4 as isize) as *const uint8_t
                                                            as *const ::core::ffi::c_void as *const ::core::ffi::c_char;
                                                        if l & 1 as uint32_t != 0 {
                                                            l = l.wrapping_add(1);
                                                        }
                                                        slen = slen
                                                            .wrapping_add((l >> 1 as ::core::ffi::c_int) as size_t);
                                                        o4 = slen
                                                            .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t);
                                                        j = j.wrapping_add(1);
                                                        i = i.wrapping_add(1);
                                                    }
                                                    i = i.wrapping_sub(1);
                                                    current_block = 15976848397966268834;
                                                }
                                            }
                                        }
                                        _ => {
                                            current_block = 14773049600953913434;
                                        }
                                    }
                                }
                                match current_block {
                                    14773049600953913434 => {
                                        memset(
                                            &raw mut (*inp.offset(i as isize)).pi_val
                                                as *mut ::core::ffi::c_void,
                                            0 as ::core::ffi::c_int,
                                            ::core::mem::size_of::<C2RustUnnamed>() as size_t,
                                        );
                                    }
                                    _ => {}
                                }
                                i = i.wrapping_add(1);
                            }
                            match current_block {
                                17048110522133565 => {}
                                _ => return 0 as ::core::ffi::c_int,
                            }
                        }
                    }
                }
            }
        }
    }
    _efree(*info as *mut ::core::ffi::c_void);
    *info = ::core::ptr::null_mut::<cdf_property_info_t>();
    *count = 0 as size_t;
    *maxcount = 0 as size_t;
    *__errno_location() = EFTYPE;
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn cdf_unpack_summary_info(
    mut sst: *const cdf_stream_t,
    mut h: *const cdf_header_t,
    mut ssi: *mut cdf_summary_info_header_t,
    mut info: *mut *mut cdf_property_info_t,
    mut count: *mut size_t,
) -> ::core::ffi::c_int {
    let mut maxcount: size_t = 0;
    let mut si: *const cdf_summary_info_header_t = (*sst).sst_tab
        as *const cdf_summary_info_header_t;
    let mut sd: *const cdf_section_declaration_t = ((*sst).sst_tab as uintptr_t
        as *const ::core::ffi::c_char)
        .offset(0x1c as ::core::ffi::c_int as isize) as uintptr_t
        as *const ::core::ffi::c_void as *const cdf_section_declaration_t;
    if cdf_check_stream_offset(
        sst,
        h,
        si as *const ::core::ffi::c_void,
        ::core::mem::size_of::<cdf_summary_info_header_t>() as size_t,
        1166 as ::core::ffi::c_int,
    ) == -(1 as ::core::ffi::c_int)
        || cdf_check_stream_offset(
            sst,
            h,
            sd as *const ::core::ffi::c_void,
            ::core::mem::size_of::<cdf_section_declaration_t>() as size_t,
            1167 as ::core::ffi::c_int,
        ) == -(1 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    (*ssi).si_byte_order = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole2((*si).si_byte_order) as ::core::ffi::c_int
    } else {
        (*si).si_byte_order as ::core::ffi::c_int
    }) as uint16_t;
    (*ssi).si_os_version = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole2((*si).si_os_version) as ::core::ffi::c_int
    } else {
        (*si).si_os_version as ::core::ffi::c_int
    }) as uint16_t;
    (*ssi).si_os = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole2((*si).si_os) as ::core::ffi::c_int
    } else {
        (*si).si_os as ::core::ffi::c_int
    }) as uint16_t;
    (*ssi).si_class = (*si).si_class;
    cdf_swap_class(&raw mut (*ssi).si_class);
    (*ssi).si_count = if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
        _cdf_tole4((*si).si_count)
    } else {
        (*si).si_count
    };
    *count = 0 as size_t;
    maxcount = 0 as size_t;
    *info = ::core::ptr::null_mut::<cdf_property_info_t>();
    if cdf_read_property_info(
        sst,
        h,
        (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
            _cdf_tole4((*sd).sd_offset)
        } else {
            (*sd).sd_offset
        }),
        info,
        count,
        &raw mut maxcount,
    ) == -(1 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_unpack_catalog(
    mut h: *const cdf_header_t,
    mut sst: *const cdf_stream_t,
    mut cat: *mut *mut cdf_catalog_t,
) -> ::core::ffi::c_int {
    let mut ss: size_t = cdf_check_stream(sst, h);
    let mut b: *const ::core::ffi::c_char = (*sst).sst_tab as *const ::core::ffi::c_char;
    let mut nb: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut eb: *const ::core::ffi::c_char = b
        .offset(ss.wrapping_mul((*sst).sst_len) as isize);
    let mut nr: size_t = 0;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut k: size_t = 0;
    let mut ce: *mut cdf_catalog_entry_t = ::core::ptr::null_mut::<
        cdf_catalog_entry_t,
    >();
    let mut reclen: uint16_t = 0;
    let mut np: *const uint16_t = ::core::ptr::null::<uint16_t>();
    nr = 0 as size_t;
    loop {
        memcpy(
            &raw mut reclen as *mut ::core::ffi::c_void,
            b as *const ::core::ffi::c_void,
            ::core::mem::size_of::<uint16_t>() as size_t,
        );
        reclen = (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
            _cdf_tole2(reclen) as ::core::ffi::c_int
        } else {
            reclen as ::core::ffi::c_int
        }) as uint16_t;
        if reclen as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            break;
        }
        b = b.offset(reclen as ::core::ffi::c_int as isize);
        if b > eb {
            break;
        }
        nr = nr.wrapping_add(1);
    }
    if php_zend_type_core::value_is_zero(nr) {
        return -(1 as ::core::ffi::c_int);
    }
    nr = nr.wrapping_sub(1);
    *cat = cdf_malloc(
        b"/home/hatch/workspace/php-src/ext/fileinfo/libmagic/cdf.c\0" as *const u8
            as *const ::core::ffi::c_char,
        1218 as size_t,
        (::core::mem::size_of::<cdf_catalog_t>() as size_t)
            .wrapping_add(
                nr.wrapping_mul(::core::mem::size_of::<cdf_catalog_entry_t>() as size_t),
            ),
    ) as *mut cdf_catalog_t;
    if php_zend_type_core::ptr_is_absent((*cat).is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    ce = &raw mut (**cat).cat_e as *mut cdf_catalog_entry_t;
    memset(
        ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        nr.wrapping_mul(::core::mem::size_of::<cdf_catalog_entry_t>() as size_t),
    );
    b = (*sst).sst_tab as *const ::core::ffi::c_char;
    i = 0 as size_t;
    j = i;
    while i < nr {
        let mut cep: *mut cdf_catalog_entry_t = ce.offset(j as isize)
            as *mut cdf_catalog_entry_t;
        let mut rlen: uint16_t = 0;
        if b
            .offset(0 as ::core::ffi::c_int as isize)
            .offset(::core::mem::size_of::<uint16_t>() as usize as isize) > eb
        {
            (*cep).ce_namlen = 0 as uint16_t;
            break;
        } else {
            memcpy(
                &raw mut (*cep).ce_namlen as *mut ::core::ffi::c_void,
                b.offset(0 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                ::core::mem::size_of::<uint16_t>() as size_t,
            );
            (*ce.offset(i as isize)).ce_namlen = (if ::core::mem::size_of::<uint16_t>()
                as usize == 2 as usize
            {
                (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                    _cdf_tole2((*cep).ce_namlen) as ::core::ffi::c_int
                } else {
                    (*cep).ce_namlen as ::core::ffi::c_int
                }) as uint16_t as uint64_t
            } else if ::core::mem::size_of::<uint16_t>() as usize == 4 as usize {
                (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                    _cdf_tole4((*cep).ce_namlen as uint32_t)
                } else {
                    (*cep).ce_namlen as uint32_t
                }) as uint64_t
            } else if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                _cdf_tole8((*cep).ce_namlen as uint64_t)
            } else {
                (*cep).ce_namlen as uint64_t
            }) as uint16_t;
            if b
                .offset(4 as ::core::ffi::c_int as isize)
                .offset(::core::mem::size_of::<uint32_t>() as usize as isize) > eb
            {
                (*cep).ce_namlen = 0 as uint16_t;
                break;
            } else {
                memcpy(
                    &raw mut (*cep).ce_num as *mut ::core::ffi::c_void,
                    b.offset(4 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<uint32_t>() as size_t,
                );
                (*ce.offset(i as isize)).ce_num = (if ::core::mem::size_of::<uint32_t>()
                    as usize == 2 as usize
                {
                    (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                        _cdf_tole2((*cep).ce_num as uint16_t) as ::core::ffi::c_int
                    } else {
                        (*cep).ce_num as uint16_t as ::core::ffi::c_int
                    }) as uint16_t as uint64_t
                } else if ::core::mem::size_of::<uint32_t>() as usize == 4 as usize {
                    (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                        _cdf_tole4((*cep).ce_num)
                    } else {
                        (*cep).ce_num
                    }) as uint64_t
                } else if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                    _cdf_tole8((*cep).ce_num as uint64_t)
                } else {
                    (*cep).ce_num as uint64_t
                }) as uint16_t as uint32_t;
                if b
                    .offset(8 as ::core::ffi::c_int as isize)
                    .offset(::core::mem::size_of::<uint64_t>() as usize as isize) > eb
                {
                    (*cep).ce_namlen = 0 as uint16_t;
                    break;
                } else {
                    memcpy(
                        &raw mut (*cep).ce_timestamp as *mut ::core::ffi::c_void,
                        b.offset(8 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<uint64_t>() as size_t,
                    );
                    (*ce.offset(i as isize)).ce_timestamp = if ::core::mem::size_of::<
                        uint64_t,
                    >() as usize == 2 as usize
                    {
                        (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                            _cdf_tole2((*cep).ce_timestamp as uint16_t)
                                as ::core::ffi::c_int
                        } else {
                            (*cep).ce_timestamp as uint16_t as ::core::ffi::c_int
                        }) as uint16_t as uint64_t
                    } else if ::core::mem::size_of::<uint64_t>() as usize == 4 as usize {
                        (if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                            _cdf_tole4((*cep).ce_timestamp as uint32_t)
                        } else {
                            (*cep).ce_timestamp as uint32_t
                        }) as uint64_t
                    } else if cdf_bo.u == 0x1020304 as ::core::ffi::c_int as uint32_t {
                        _cdf_tole8((*cep).ce_timestamp)
                    } else {
                        (*cep).ce_timestamp
                    };
                    reclen = (*cep).ce_namlen;
                    if (reclen as ::core::ffi::c_int) < 14 as ::core::ffi::c_int {
                        (*cep).ce_namlen = 0 as uint16_t;
                    } else {
                        (*cep).ce_namlen = (::core::mem::size_of::<[uint16_t; 256]>()
                            as usize)
                            .wrapping_div(::core::mem::size_of::<uint16_t>() as usize)
                            .wrapping_sub(1 as usize) as uint16_t;
                        rlen = (reclen as ::core::ffi::c_int - 14 as ::core::ffi::c_int)
                            as uint16_t;
                        if (*cep).ce_namlen as ::core::ffi::c_int
                            > rlen as ::core::ffi::c_int
                        {
                            (*cep).ce_namlen = rlen;
                        }
                        np = b.offset(16 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void as *const uint16_t;
                        nb = np.offset((*cep).ce_namlen as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void as *const ::core::ffi::c_char;
                        if nb > eb {
                            (*cep).ce_namlen = 0 as uint16_t;
                            break;
                        } else {
                            k = 0 as size_t;
                            while k < (*cep).ce_namlen as size_t {
                                (*cep).ce_name[k as usize] = *np.offset(k as isize);
                                k = k.wrapping_add(1);
                            }
                            (*cep).ce_name[(*cep).ce_namlen as usize] = 0 as uint16_t;
                            j = i;
                            i = i.wrapping_add(1);
                        }
                    }
                    b = b.offset(reclen as ::core::ffi::c_int as isize);
                }
            }
        }
    }
    (**cat).cat_num = j;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_print_classid(
    mut buf: *mut ::core::ffi::c_char,
    mut buflen: size_t,
    mut id: *const cdf_classid_t,
) -> ::core::ffi::c_int {
    return ap_php_snprintf(
        buf,
        buflen,
        b"%.8x-%.4x-%.4x-%.2x%.2x-%.2x%.2x%.2x%.2x%.2x%.2x\0" as *const u8
            as *const ::core::ffi::c_char,
        (*id).cl_dword,
        (*id).cl_word[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*id).cl_word[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*id).cl_two[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*id).cl_two[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*id).cl_six[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*id).cl_six[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*id).cl_six[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*id).cl_six[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*id).cl_six[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
        (*id).cl_six[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
    );
}
static mut vn: [C2RustUnnamed_2; 20] = [
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_CODE_PAGE as uint32_t,
        n: b"Code page\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_TITLE as uint32_t,
        n: b"Title\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_SUBJECT as uint32_t,
        n: b"Subject\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_AUTHOR as uint32_t,
        n: b"Author\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_KEYWORDS as uint32_t,
        n: b"Keywords\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_COMMENTS as uint32_t,
        n: b"Comments\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_TEMPLATE as uint32_t,
        n: b"Template\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_LAST_SAVED_BY as uint32_t,
        n: b"Last Saved By\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_REVISION_NUMBER as uint32_t,
        n: b"Revision Number\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_TOTAL_EDITING_TIME as uint32_t,
        n: b"Total Editing Time\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_LAST_PRINTED as uint32_t,
        n: b"Last Printed\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_CREATE_TIME as uint32_t,
        n: b"Create Time/Date\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_LAST_SAVED_TIME as uint32_t,
        n: b"Last Saved Time/Date\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_NUMBER_OF_PAGES as uint32_t,
        n: b"Number of Pages\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_NUMBER_OF_WORDS as uint32_t,
        n: b"Number of Words\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_NUMBER_OF_CHARACTERS as uint32_t,
        n: b"Number of Characters\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_THUMBNAIL as uint32_t,
        n: b"Thumbnail\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_NAME_OF_APPLICATION as uint32_t,
        n: b"Name of Creating Application\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_SECURITY as uint32_t,
        n: b"Security\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_2 {
        v: CDF_PROPERTY_LOCALE_ID as uint32_t,
        n: b"Locale ID\0" as *const u8 as *const ::core::ffi::c_char,
    },
];
#[no_mangle]
pub unsafe extern "C" fn cdf_print_property_name(
    mut buf: *mut ::core::ffi::c_char,
    mut bufsiz: size_t,
    mut p: uint32_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[C2RustUnnamed_2; 20]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_2>() as usize)
    {
        if vn[i as usize].v == p {
            return ap_php_snprintf(
                buf,
                bufsiz,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                vn[i as usize].n,
            );
        }
        i = i.wrapping_add(1);
    }
    return ap_php_snprintf(
        buf,
        bufsiz,
        b"%#x\0" as *const u8 as *const ::core::ffi::c_char,
        p,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cdf_print_elapsed_time(
    mut buf: *mut ::core::ffi::c_char,
    mut bufsiz: size_t,
    mut ts: cdf_timestamp_t,
) -> ::core::ffi::c_int {
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut days: ::core::ffi::c_int = 0;
    let mut hours: ::core::ffi::c_int = 0;
    let mut mins: ::core::ffi::c_int = 0;
    let mut secs: ::core::ffi::c_int = 0;
    ts /= CDF_TIME_PREC as cdf_timestamp_t;
    secs = (ts % 60 as cdf_timestamp_t) as ::core::ffi::c_int;
    ts /= 60 as cdf_timestamp_t;
    mins = (ts % 60 as cdf_timestamp_t) as ::core::ffi::c_int;
    ts /= 60 as cdf_timestamp_t;
    hours = (ts % 24 as cdf_timestamp_t) as ::core::ffi::c_int;
    ts /= 24 as cdf_timestamp_t;
    days = ts as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(days) {
        len
            += ap_php_snprintf(
                buf.offset(len as isize),
                bufsiz.wrapping_sub(len as size_t),
                b"%dd+\0" as *const u8 as *const ::core::ffi::c_char,
                days,
            );
        if len as size_t >= bufsiz {
            return len;
        }
    }
    if php_zend_type_core::value_is_nonzero(days) || php_zend_type_core::value_is_nonzero(hours) {
        len
            += ap_php_snprintf(
                buf.offset(len as isize),
                bufsiz.wrapping_sub(len as size_t),
                b"%.2d:\0" as *const u8 as *const ::core::ffi::c_char,
                hours,
            );
        if len as size_t >= bufsiz {
            return len;
        }
    }
    len
        += ap_php_snprintf(
            buf.offset(len as isize),
            bufsiz.wrapping_sub(len as size_t),
            b"%.2d:\0" as *const u8 as *const ::core::ffi::c_char,
            mins,
        );
    if len as size_t >= bufsiz {
        return len;
    }
    len
        += ap_php_snprintf(
            buf.offset(len as isize),
            bufsiz.wrapping_sub(len as size_t),
            b"%.2d\0" as *const u8 as *const ::core::ffi::c_char,
            secs,
        );
    return len;
}
#[no_mangle]
pub unsafe extern "C" fn cdf_u16tos8(
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut p: *const uint16_t,
) -> *mut ::core::ffi::c_char {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < len && *p.offset(i as isize) as ::core::ffi::c_int != 0 {
        *buf.offset(i as isize) = *p.offset(i as isize) as ::core::ffi::c_char;
        i = i.wrapping_add(1);
    }
    *buf.offset(i as isize) = '\0' as i32 as ::core::ffi::c_char;
    return buf;
}
pub const CDF_LOOP_LIMIT: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
pub const CDF_ELEMENT_LIMIT: ::core::ffi::c_int = 100000 as ::core::ffi::c_int;
pub const CDF_SECID_FREE: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const CDF_SECID_END_OF_CHAIN: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const CDF_MAGIC: ::core::ffi::c_ulonglong = 0xe11ab1a1e011cfd0
    as ::core::ffi::c_ulonglong;
pub const CDF_TIME_PREC: ::core::ffi::c_int = 10000000 as ::core::ffi::c_int;
pub const CDF_DIR_TYPE_USER_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const CDF_DIR_TYPE_ROOT_STORAGE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const CDF_DIRECTORY_SIZE: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const CDF_EMPTY: uint32_t = 0 as uint32_t;
pub const CDF_NULL: uint32_t = 1 as uint32_t;
pub const CDF_SIGNED16: uint32_t = 2 as uint32_t;
pub const CDF_SIGNED32: uint32_t = 3 as uint32_t;
pub const CDF_FLOAT: uint32_t = 4 as uint32_t;
pub const CDF_DOUBLE: uint32_t = 5 as uint32_t;
pub const CDF_BOOL: uint32_t = 11 as uint32_t;
pub const CDF_UNSIGNED32: uint32_t = 19 as uint32_t;
pub const CDF_SIGNED64: uint32_t = 20 as uint32_t;
pub const CDF_UNSIGNED64: uint32_t = 21 as uint32_t;
pub const CDF_LENGTH32_STRING: uint32_t = 30 as uint32_t;
pub const CDF_LENGTH32_WSTRING: uint32_t = 31 as uint32_t;
pub const CDF_FILETIME: uint32_t = 64 as uint32_t;
pub const CDF_CLIPBOARD: uint32_t = 71 as uint32_t;
pub const CDF_VECTOR: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const CDF_ARRAY: ::core::ffi::c_int = 0x2000 as ::core::ffi::c_int;
pub const CDF_BYREF: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
pub const CDF_RESERVED: ::core::ffi::c_int = 0x8000 as ::core::ffi::c_int;
pub const CDF_TYPEMASK: ::core::ffi::c_int = 0xfff as ::core::ffi::c_int;
pub const CDF_PROPERTY_CODE_PAGE: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const CDF_PROPERTY_TITLE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const CDF_PROPERTY_SUBJECT: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const CDF_PROPERTY_AUTHOR: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const CDF_PROPERTY_KEYWORDS: ::core::ffi::c_int = 0x5 as ::core::ffi::c_int;
pub const CDF_PROPERTY_COMMENTS: ::core::ffi::c_int = 0x6 as ::core::ffi::c_int;
pub const CDF_PROPERTY_TEMPLATE: ::core::ffi::c_int = 0x7 as ::core::ffi::c_int;
pub const CDF_PROPERTY_LAST_SAVED_BY: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const CDF_PROPERTY_REVISION_NUMBER: ::core::ffi::c_int = 0x9 as ::core::ffi::c_int;
pub const CDF_PROPERTY_TOTAL_EDITING_TIME: ::core::ffi::c_int = 0xa
    as ::core::ffi::c_int;
pub const CDF_PROPERTY_LAST_PRINTED: ::core::ffi::c_int = 0xb as ::core::ffi::c_int;
pub const CDF_PROPERTY_CREATE_TIME: ::core::ffi::c_int = 0xc as ::core::ffi::c_int;
pub const CDF_PROPERTY_LAST_SAVED_TIME: ::core::ffi::c_int = 0xd as ::core::ffi::c_int;
pub const CDF_PROPERTY_NUMBER_OF_PAGES: ::core::ffi::c_int = 0xe as ::core::ffi::c_int;
pub const CDF_PROPERTY_NUMBER_OF_WORDS: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const CDF_PROPERTY_NUMBER_OF_CHARACTERS: ::core::ffi::c_int = 0x10
    as ::core::ffi::c_int;
pub const CDF_PROPERTY_THUMBNAIL: ::core::ffi::c_int = 0x11 as ::core::ffi::c_int;
pub const CDF_PROPERTY_NAME_OF_APPLICATION: ::core::ffi::c_int = 0x12
    as ::core::ffi::c_int;
pub const CDF_PROPERTY_SECURITY: ::core::ffi::c_int = 0x13 as ::core::ffi::c_int;
pub const CDF_PROPERTY_LOCALE_ID: ::core::ffi::c_uint = 0x80000000
    as ::core::ffi::c_uint;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const ESRCH: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
