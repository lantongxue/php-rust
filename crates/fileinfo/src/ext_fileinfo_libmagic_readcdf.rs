extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_str_tolower_dup(
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn file_printf(
        _: *mut magic_set,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn cdf_timestamp_to_timespec(
        _: *mut timespec,
        _: cdf_timestamp_t,
    ) -> ::core::ffi::c_int;
    fn cdf_read_header(_: *const cdf_info_t, _: *mut cdf_header_t) -> ::core::ffi::c_int;
    fn cdf_read_sat(
        _: *const cdf_info_t,
        _: *mut cdf_header_t,
        _: *mut cdf_sat_t,
    ) -> ::core::ffi::c_int;
    fn cdf_read_dir(
        _: *const cdf_info_t,
        _: *const cdf_header_t,
        _: *const cdf_sat_t,
        _: *mut cdf_dir_t,
    ) -> ::core::ffi::c_int;
    fn cdf_read_ssat(
        _: *const cdf_info_t,
        _: *const cdf_header_t,
        _: *const cdf_sat_t,
        _: *mut cdf_sat_t,
    ) -> ::core::ffi::c_int;
    fn cdf_read_short_stream(
        _: *const cdf_info_t,
        _: *const cdf_header_t,
        _: *const cdf_sat_t,
        _: *const cdf_dir_t,
        _: *mut cdf_stream_t,
        _: *mut *const cdf_directory_t,
    ) -> ::core::ffi::c_int;
    fn cdf_read_user_stream(
        _: *const cdf_info_t,
        _: *const cdf_header_t,
        _: *const cdf_sat_t,
        _: *const cdf_sat_t,
        _: *const cdf_stream_t,
        _: *const cdf_dir_t,
        _: *const ::core::ffi::c_char,
        _: *mut cdf_stream_t,
    ) -> ::core::ffi::c_int;
    fn cdf_find_stream(
        _: *const cdf_dir_t,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn cdf_zero_stream(_: *mut cdf_stream_t) -> ::core::ffi::c_int;
    fn cdf_read_doc_summary_info(
        _: *const cdf_info_t,
        _: *const cdf_header_t,
        _: *const cdf_sat_t,
        _: *const cdf_sat_t,
        _: *const cdf_stream_t,
        _: *const cdf_dir_t,
        _: *mut cdf_stream_t,
    ) -> ::core::ffi::c_int;
    fn cdf_read_summary_info(
        _: *const cdf_info_t,
        _: *const cdf_header_t,
        _: *const cdf_sat_t,
        _: *const cdf_sat_t,
        _: *const cdf_stream_t,
        _: *const cdf_dir_t,
        _: *mut cdf_stream_t,
    ) -> ::core::ffi::c_int;
    fn cdf_unpack_summary_info(
        _: *const cdf_stream_t,
        _: *const cdf_header_t,
        _: *mut cdf_summary_info_header_t,
        _: *mut *mut cdf_property_info_t,
        _: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn cdf_unpack_catalog(
        _: *const cdf_header_t,
        _: *const cdf_stream_t,
        _: *mut *mut cdf_catalog_t,
    ) -> ::core::ffi::c_int;
    fn cdf_print_property_name(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: uint32_t,
    ) -> ::core::ffi::c_int;
    fn cdf_print_elapsed_time(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: cdf_timestamp_t,
    ) -> ::core::ffi::c_int;
    fn cdf_tole2(_: uint16_t) -> uint16_t;
    fn cdf_ctime(
        _: *const time_t,
        _: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn cdf_u16tos8(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const uint16_t,
    ) -> *mut ::core::ffi::c_char;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __int16_t = i16;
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
pub type time_t = __time_t;
pub type int16_t = __int16_t;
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
pub type cdf_secid_t = int32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_sat_t {
    pub sat_tab: *mut cdf_secid_t,
    pub sat_len: size_t,
}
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
pub type cdf_timestamp_t = int64_t;
pub type cdf_dirid_t = int32_t;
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
pub struct sinfo {
    pub name: *const ::core::ffi::c_char,
    pub mime: *const ::core::ffi::c_char,
    pub sections: [*const ::core::ffi::c_char; 5],
    pub types: [::core::ffi::c_int; 5],
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_info_t {
    pub i_fd: ::core::ffi::c_int,
    pub i_buf: *const ::core::ffi::c_uchar,
    pub i_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_catalog_t {
    pub cat_num: size_t,
    pub cat_e: [cdf_catalog_entry_t; 1],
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
pub struct nv {
    pub pattern: *const ::core::ffi::c_char,
    pub mime: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdf_property_info_t {
    pub pi_id: uint32_t,
    pub pi_type: uint32_t,
    pub pi_val: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub _pi_u16: uint16_t,
    pub _pi_s16: int16_t,
    pub _pi_u32: uint32_t,
    pub _pi_s32: int32_t,
    pub _pi_u64: uint64_t,
    pub _pi_s64: int64_t,
    pub _pi_tp: cdf_timestamp_t,
    pub _pi_f: ::core::ffi::c_float,
    pub _pi_d: ::core::ffi::c_double,
    pub _pi_str: C2RustUnnamed_4,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub s_len: uint32_t,
    pub s_buf: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cv {
    pub clsid: [uint64_t; 2],
    pub mime: *const ::core::ffi::c_char,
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
pub struct cdf_classid_t {
    pub cl_dword: uint32_t,
    pub cl_word: [uint16_t; 2],
    pub cl_two: [uint8_t; 2],
    pub cl_six: [uint8_t; 6],
}
#[used]
static mut rcsid: [::core::ffi::c_char; 63] = unsafe {
    ::core::mem::transmute::<
        [u8; 63],
        [::core::ffi::c_char; 63],
    >(*b"@(#)$File: readcdf.c,v 1.80 2023/01/24 20:13:40 christos Exp $\0")
};
static mut name2mime: [nv; 6] = [
    nv {
        pattern: b"Book\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-excel\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"Workbook\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-excel\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"WordDocument\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"msword\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"PowerPoint\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-powerpoint\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"DigitalSignature\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-msi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: ::core::ptr::null::<::core::ffi::c_char>(),
        mime: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];
static mut name2desc: [nv; 6] = [
    nv {
        pattern: b"Book\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"Microsoft Excel\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"Workbook\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"Microsoft Excel\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"WordDocument\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"Microsoft Word\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"PowerPoint\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"Microsoft PowerPoint\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"DigitalSignature\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"Microsoft Installer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: ::core::ptr::null::<::core::ffi::c_char>(),
        mime: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];
static mut app2mime: [nv; 10] = [
    nv {
        pattern: b"Word\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"msword\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"Excel\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-excel\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"Powerpoint\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-powerpoint\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"Crystal Reports\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"x-rpt\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"Advanced Installer\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-msi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"InstallShield\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-msi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"Microsoft Patch Compiler\0" as *const u8
            as *const ::core::ffi::c_char,
        mime: b"vnd.ms-msi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"NAnt\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-msi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: b"Windows Installer\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-msi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    nv {
        pattern: ::core::ptr::null::<::core::ffi::c_char>(),
        mime: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];
static mut clsid2mime: [cv; 2] = [
    cv {
        clsid: [
            0xc1084 as ::core::ffi::c_ulonglong as uint64_t,
            0x46000000000000c0 as ::core::ffi::c_ulonglong as uint64_t,
        ],
        mime: b"x-msi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    cv {
        clsid: [
            0 as ::core::ffi::c_int as uint64_t,
            0 as ::core::ffi::c_int as uint64_t,
        ],
        mime: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];
static mut clsid2desc: [cv; 2] = [
    cv {
        clsid: [
            0xc1084 as ::core::ffi::c_ulonglong as uint64_t,
            0x46000000000000c0 as ::core::ffi::c_ulonglong as uint64_t,
        ],
        mime: b"MSI Installer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    cv {
        clsid: [
            0 as ::core::ffi::c_int as uint64_t,
            0 as ::core::ffi::c_int as uint64_t,
        ],
        mime: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];
unsafe extern "C" fn cdf_clsid_to_mime(
    mut clsid: *const uint64_t,
    mut cv: *const cv,
) -> *const ::core::ffi::c_char {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while !(*cv.offset(i as isize)).mime.is_null() {
        if *clsid.offset(0 as ::core::ffi::c_int as isize)
            == (*cv.offset(i as isize)).clsid[0 as ::core::ffi::c_int as usize]
            && *clsid.offset(1 as ::core::ffi::c_int as isize)
                == (*cv.offset(i as isize)).clsid[1 as ::core::ffi::c_int as usize]
        {
            return (*cv.offset(i as isize)).mime;
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn cdf_app_to_mime(
    mut vbuf: *const ::core::ffi::c_char,
    mut nv: *const nv,
) -> *const ::core::ffi::c_char {
    let mut i: size_t = 0;
    let mut rv: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut vbuf_lower: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    vbuf_lower = zend_str_tolower_dup(vbuf, strlen(vbuf));
    i = 0 as size_t;
    while !(*nv.offset(i as isize)).pattern.is_null() {
        let mut pattern_lower: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut found: ::core::ffi::c_int = 0;
        pattern_lower = zend_str_tolower_dup(
            (*nv.offset(i as isize)).pattern,
            strlen((*nv.offset(i as isize)).pattern),
        );
        found = (strstr(vbuf_lower, pattern_lower) != NULL as *mut ::core::ffi::c_char)
            as ::core::ffi::c_int;
        _efree(pattern_lower as *mut ::core::ffi::c_void);
        if php_zend_type_core::value_is_nonzero(found) {
            rv = (*nv.offset(i as isize)).mime;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    _efree(vbuf_lower as *mut ::core::ffi::c_void);
    return rv;
}
unsafe extern "C" fn cdf_file_property_info(
    mut ms: *mut magic_set,
    mut info: *const cdf_property_info_t,
    mut count: size_t,
    mut root_storage: *const cdf_directory_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut tp: cdf_timestamp_t = 0;
    let mut ts: timespec = timespec { tv_sec: 0, tv_nsec: 0 };
    let mut buf: [::core::ffi::c_char; 64] = [0; 64];
    let mut str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut e: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut len: ::core::ffi::c_int = 0;
    memset(
        &raw mut ts as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<timespec>() as size_t,
    );
    if !(php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME)) && php_zend_type_core::ptr_is_present(root_storage.is_null())
    {
        str = cdf_clsid_to_mime(
            &raw const (*root_storage).d_storage_uuid as *const uint64_t,
            &raw const clsid2mime as *const cv,
        );
    }
    i = 0 as size_t;
    while i < count {
        cdf_print_property_name(
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t,
            (*info.offset(i as isize)).pi_id,
        );
        match (*info.offset(i as isize)).pi_type {
            2 => {
                if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME)
                    && file_printf(
                        ms,
                        b", %s: %hd\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        (*info.offset(i as isize)).pi_val._pi_s16 as ::core::ffi::c_int,
                    ) == -(1 as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            3 => {
                if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME)
                    && file_printf(
                        ms,
                        b", %s: %d\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        (*info.offset(i as isize)).pi_val._pi_s32,
                    ) == -(1 as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            19 => {
                if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME)
                    && file_printf(
                        ms,
                        b", %s: %u\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        (*info.offset(i as isize)).pi_val._pi_u32,
                    ) == -(1 as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            4 => {
                if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME)
                    && file_printf(
                        ms,
                        b", %s: %g\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        (*info.offset(i as isize)).pi_val._pi_f as ::core::ffi::c_double,
                    ) == -(1 as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            5 => {
                if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME)
                    && file_printf(
                        ms,
                        b", %s: %g\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        (*info.offset(i as isize)).pi_val._pi_d,
                    ) == -(1 as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            30 | 31 => {
                len = (*info.offset(i as isize)).pi_val._pi_str.s_len
                    as ::core::ffi::c_int;
                if len > 1 as ::core::ffi::c_int {
                    let mut vbuf: [::core::ffi::c_char; 1024] = [0; 1024];
                    let mut j: size_t = 0;
                    let mut k: size_t = 1 as size_t;
                    if (*info.offset(i as isize)).pi_type
                        == CDF_LENGTH32_WSTRING as uint32_t
                    {
                        k = k.wrapping_add(1);
                    }
                    s = (*info.offset(i as isize)).pi_val._pi_str.s_buf;
                    e = (*info.offset(i as isize))
                        .pi_val
                        ._pi_str
                        .s_buf
                        .offset(len as isize);
                    j = 0 as size_t;
                    while s < e
                        && j
                            < ::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                                as usize
                        && {
                            let fresh0 = len;
                            len = len - 1;
                            php_zend_type_core::value_is_nonzero(fresh0)
                        }
                    {
                        if *s as ::core::ffi::c_int == '\0' as i32 {
                            break;
                        }
                        if *(*__ctype_b_loc())
                            .offset(
                                *s as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                            ) as ::core::ffi::c_int
                            & _ISprint as ::core::ffi::c_int as ::core::ffi::c_ushort
                                as ::core::ffi::c_int != 0
                        {
                            let fresh1 = j;
                            j = j.wrapping_add(1);
                            vbuf[fresh1 as usize] = *s;
                        }
                        s = s.offset(k as isize);
                    }
                    if j
                        == ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize
                    {
                        j = j.wrapping_sub(1);
                    }
                    vbuf[j as usize] = '\0' as i32 as ::core::ffi::c_char;
                    if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME) {
                        if vbuf[0 as ::core::ffi::c_int as usize] != 0 {
                            if file_printf(
                                ms,
                                b", %s: %s\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut buf as *mut ::core::ffi::c_char,
                                &raw mut vbuf as *mut ::core::ffi::c_char,
                            ) == -(1 as ::core::ffi::c_int)
                            {
                                return -(1 as ::core::ffi::c_int);
                            }
                        }
                    } else if php_zend_type_core::ptr_is_absent(str.is_null())
                        && (*info.offset(i as isize)).pi_id
                            == CDF_PROPERTY_NAME_OF_APPLICATION as uint32_t
                    {
                        str = cdf_app_to_mime(
                            &raw mut vbuf as *mut ::core::ffi::c_char,
                            &raw const app2mime as *const nv,
                        );
                    }
                }
            }
            64 => {
                tp = (*info.offset(i as isize)).pi_val._pi_tp;
                if php_zend_type_core::value_is_nonzero(tp) {
                    let mut tbuf: [::core::ffi::c_char; 64] = [0; 64];
                    if (tp as ::core::ffi::c_longlong)
                        < 1000000000000000 as ::core::ffi::c_longlong
                    {
                        cdf_print_elapsed_time(
                            &raw mut tbuf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 64]>()
                                as size_t,
                            tp,
                        );
                        if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME)
                            && file_printf(
                                ms,
                                b", %s: %s\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut buf as *mut ::core::ffi::c_char,
                                &raw mut tbuf as *mut ::core::ffi::c_char,
                            ) == -(1 as ::core::ffi::c_int)
                        {
                            return -(1 as ::core::ffi::c_int);
                        }
                    } else {
                        let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                        let mut ec: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                        cdf_timestamp_to_timespec(&raw mut ts, tp);
                        c = cdf_ctime(
                            &raw mut ts.tv_sec,
                            &raw mut tbuf as *mut ::core::ffi::c_char,
                        );
                        if php_zend_type_core::ptr_is_present(c.is_null())
                            && {
                                ec = strchr(c, '\n' as i32);
                                php_zend_type_core::ptr_is_present(ec.is_null())
                            }
                        {
                            *ec = '\0' as i32 as ::core::ffi::c_char;
                        }
                        if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME)
                            && file_printf(
                                ms,
                                b", %s: %s\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut buf as *mut ::core::ffi::c_char,
                                c,
                            ) == -(1 as ::core::ffi::c_int)
                        {
                            return -(1 as ::core::ffi::c_int);
                        }
                    }
                }
            }
            1 | 71 => {}
            _ => return -(1 as ::core::ffi::c_int),
        }
        i = i.wrapping_add(1);
    }
    if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_MIME_TYPE) {
        if php_zend_type_core::ptr_is_absent(str.is_null()) {
            return 0 as ::core::ffi::c_int;
        }
        if file_printf(
            ms,
            b"application/%s\0" as *const u8 as *const ::core::ffi::c_char,
            str,
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn cdf_file_catalog(
    mut ms: *mut magic_set,
    mut h: *const cdf_header_t,
    mut sst: *const cdf_stream_t,
) -> ::core::ffi::c_int {
    let mut cat: *mut cdf_catalog_t = ::core::ptr::null_mut::<cdf_catalog_t>();
    let mut i: size_t = 0;
    let mut buf: [::core::ffi::c_char; 256] = [0; 256];
    let mut ce: *mut cdf_catalog_entry_t = ::core::ptr::null_mut::<
        cdf_catalog_entry_t,
    >();
    if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME) {
        if file_printf(
            ms,
            b"Microsoft Thumbs.db [\0" as *const u8 as *const ::core::ffi::c_char,
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        if cdf_unpack_catalog(h, sst, &raw mut cat) == -(1 as ::core::ffi::c_int) {
            return -(1 as ::core::ffi::c_int);
        }
        ce = &raw mut (*cat).cat_e as *mut cdf_catalog_entry_t;
        i = 1 as size_t;
        while i < (*cat).cat_num {
            if file_printf(
                ms,
                b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                cdf_u16tos8(
                    &raw mut buf as *mut ::core::ffi::c_char,
                    (*ce.offset(i as isize)).ce_namlen as size_t,
                    &raw mut (*ce.offset(i as isize)).ce_name as *mut uint16_t,
                ),
                (if i == (*cat).cat_num.wrapping_sub(1 as size_t) {
                    b"]\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b", \0" as *const u8 as *const ::core::ffi::c_char
                }),
            ) == -(1 as ::core::ffi::c_int)
            {
                _efree(cat as *mut ::core::ffi::c_void);
                return -(1 as ::core::ffi::c_int);
            }
            i = i.wrapping_add(1);
        }
        _efree(cat as *mut ::core::ffi::c_void);
    } else if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_MIME_TYPE) {
        if file_printf(
            ms,
            b"application/CDFV2\0" as *const u8 as *const ::core::ffi::c_char,
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn cdf_file_summary_info(
    mut ms: *mut magic_set,
    mut h: *const cdf_header_t,
    mut sst: *const cdf_stream_t,
    mut root_storage: *const cdf_directory_t,
) -> ::core::ffi::c_int {
    let mut si: cdf_summary_info_header_t = cdf_summary_info_header_t {
        si_byte_order: 0,
        si_zero: 0,
        si_os_version: 0,
        si_os: 0,
        si_class: cdf_classid_t {
            cl_dword: 0,
            cl_word: [0; 2],
            cl_two: [0; 2],
            cl_six: [0; 6],
        },
        si_count: 0,
    };
    let mut info: *mut cdf_property_info_t = ::core::ptr::null_mut::<
        cdf_property_info_t,
    >();
    let mut count: size_t = 0;
    let mut m: ::core::ffi::c_int = 0;
    if cdf_unpack_summary_info(sst, h, &raw mut si, &raw mut info, &raw mut count)
        == -(1 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME) {
        let mut str: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        if file_printf(
            ms,
            b"Composite Document File V2 Document\0" as *const u8
                as *const ::core::ffi::c_char,
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        if file_printf(
            ms,
            b", %s Endian\0" as *const u8 as *const ::core::ffi::c_char,
            (if si.si_byte_order as ::core::ffi::c_int == 0xfffe as ::core::ffi::c_int {
                b"Little\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"Big\0" as *const u8 as *const ::core::ffi::c_char
            }),
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(2 as ::core::ffi::c_int);
        }
        match si.si_os as ::core::ffi::c_int {
            2 => {
                if file_printf(
                    ms,
                    b", Os: Windows, Version %d.%d\0" as *const u8
                        as *const ::core::ffi::c_char,
                    si.si_os_version as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
                    si.si_os_version as uint32_t >> 8 as ::core::ffi::c_int,
                ) == -(1 as ::core::ffi::c_int)
                {
                    return -(2 as ::core::ffi::c_int);
                }
            }
            1 => {
                if file_printf(
                    ms,
                    b", Os: MacOS, Version %d.%d\0" as *const u8
                        as *const ::core::ffi::c_char,
                    si.si_os_version as uint32_t >> 8 as ::core::ffi::c_int,
                    si.si_os_version as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
                ) == -(1 as ::core::ffi::c_int)
                {
                    return -(2 as ::core::ffi::c_int);
                }
            }
            _ => {
                if file_printf(
                    ms,
                    b", Os %d, Version: %d.%d\0" as *const u8
                        as *const ::core::ffi::c_char,
                    si.si_os as ::core::ffi::c_int,
                    si.si_os_version as ::core::ffi::c_int & 0xff as ::core::ffi::c_int,
                    si.si_os_version as uint32_t >> 8 as ::core::ffi::c_int,
                ) == -(1 as ::core::ffi::c_int)
                {
                    return -(2 as ::core::ffi::c_int);
                }
            }
        }
        if php_zend_type_core::ptr_is_present(root_storage.is_null()) {
            str = cdf_clsid_to_mime(
                &raw const (*root_storage).d_storage_uuid as *const uint64_t,
                &raw const clsid2desc as *const cv,
            );
            if php_zend_type_core::ptr_is_present(str.is_null()) {
                if file_printf(
                    ms,
                    b", %s\0" as *const u8 as *const ::core::ffi::c_char,
                    str,
                ) == -(1 as ::core::ffi::c_int)
                {
                    return -(2 as ::core::ffi::c_int);
                }
            }
        }
    }
    m = cdf_file_property_info(ms, info, count, root_storage);
    _efree(info as *mut ::core::ffi::c_void);
    return if m == -(1 as ::core::ffi::c_int) { -(2 as ::core::ffi::c_int) } else { m };
}
unsafe extern "C" fn cdf_file_catalog_info(
    mut ms: *mut magic_set,
    mut info: *const cdf_info_t,
    mut h: *const cdf_header_t,
    mut sat: *const cdf_sat_t,
    mut ssat: *const cdf_sat_t,
    mut sst: *const cdf_stream_t,
    mut dir: *const cdf_dir_t,
    mut scn: *mut cdf_stream_t,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = cdf_read_user_stream(
        info,
        h,
        sat,
        ssat,
        sst,
        dir,
        b"Catalog\0" as *const u8 as *const ::core::ffi::c_char,
        scn,
    );
    if i == -(1 as ::core::ffi::c_int) {
        return i;
    }
    i = cdf_file_catalog(ms, h, scn);
    if i == -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    return i;
}
unsafe extern "C" fn cdf_check_summary_info(
    mut ms: *mut magic_set,
    mut info: *const cdf_info_t,
    mut h: *const cdf_header_t,
    mut sat: *const cdf_sat_t,
    mut ssat: *const cdf_sat_t,
    mut sst: *const cdf_stream_t,
    mut dir: *const cdf_dir_t,
    mut scn: *mut cdf_stream_t,
    mut root_storage: *const cdf_directory_t,
    mut expn: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut d: *mut cdf_directory_t = ::core::ptr::null_mut::<cdf_directory_t>();
    let mut name: [::core::ffi::c_char; 32] = [0; 32];
    let mut j: size_t = 0;
    let mut k: size_t = 0;
    i = cdf_file_summary_info(ms, h, scn, root_storage);
    if i < 0 as ::core::ffi::c_int {
        *expn = b"Can't expand summary_info\0" as *const u8
            as *const ::core::ffi::c_char;
        return i;
    }
    if i == 1 as ::core::ffi::c_int {
        return i;
    }
    j = 0 as size_t;
    while php_zend_type_core::ptr_is_absent(str.is_null()) && j < (*dir).dir_len {
        d = (*dir).dir_tab.offset(j as isize) as *mut cdf_directory_t;
        k = 0 as size_t;
        while k < ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize {
            name[k as usize] = cdf_tole2((*d).d_name[k as usize]) as ::core::ffi::c_char;
            k = k.wrapping_add(1);
        }
        str = cdf_app_to_mime(
            &raw mut name as *mut ::core::ffi::c_char,
            if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME) {
                &raw const name2desc as *const nv
            } else {
                &raw const name2mime as *const nv
            },
        );
        j = j.wrapping_add(1);
    }
    if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME) {
        if php_zend_type_core::ptr_is_present(str.is_null()) {
            if file_printf(ms, b"%s\0" as *const u8 as *const ::core::ffi::c_char, str)
                == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
            i = 1 as ::core::ffi::c_int;
        }
    } else if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_MIME_TYPE) {
        if php_zend_type_core::ptr_is_absent(str.is_null()) {
            str = b"vnd.ms-office\0" as *const u8 as *const ::core::ffi::c_char;
        }
        if file_printf(
            ms,
            b"application/%s\0" as *const u8 as *const ::core::ffi::c_char,
            str,
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        i = 1 as ::core::ffi::c_int;
    }
    if i <= 0 as ::core::ffi::c_int {
        i = cdf_file_catalog_info(ms, info, h, sat, ssat, sst, dir, scn);
    }
    return i;
}
static mut sectioninfo: [sinfo; 6] = [
    sinfo {
        name: b"Encrypted\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"encrypted\0" as *const u8 as *const ::core::ffi::c_char,
        sections: [
            b"EncryptedPackage\0" as *const u8 as *const ::core::ffi::c_char,
            b"EncryptedSummary\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
        ],
        types: [
            CDF_DIR_TYPE_USER_STREAM,
            CDF_DIR_TYPE_USER_STREAM,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        ],
    },
    sinfo {
        name: b"QuickBooks\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"quickbooks\0" as *const u8 as *const ::core::ffi::c_char,
        sections: [
            b"mfbu_header\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
        ],
        types: [
            CDF_DIR_TYPE_USER_STREAM,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        ],
    },
    sinfo {
        name: b"Microsoft Excel\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-excel\0" as *const u8 as *const ::core::ffi::c_char,
        sections: [
            b"Book\0" as *const u8 as *const ::core::ffi::c_char,
            b"Workbook\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
        ],
        types: [
            CDF_DIR_TYPE_USER_STREAM,
            CDF_DIR_TYPE_USER_STREAM,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        ],
    },
    sinfo {
        name: b"Microsoft Word\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"msword\0" as *const u8 as *const ::core::ffi::c_char,
        sections: [
            b"WordDocument\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
        ],
        types: [
            CDF_DIR_TYPE_USER_STREAM,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        ],
    },
    sinfo {
        name: b"Microsoft PowerPoint\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-powerpoint\0" as *const u8 as *const ::core::ffi::c_char,
        sections: [
            b"PowerPoint\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
        ],
        types: [
            CDF_DIR_TYPE_USER_STREAM,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        ],
    },
    sinfo {
        name: b"Microsoft Outlook Message\0" as *const u8 as *const ::core::ffi::c_char,
        mime: b"vnd.ms-outlook\0" as *const u8 as *const ::core::ffi::c_char,
        sections: [
            b"__properties_version1.0\0" as *const u8 as *const ::core::ffi::c_char,
            b"__recip_version1.0_#00000000\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
        ],
        types: [
            CDF_DIR_TYPE_USER_STREAM,
            CDF_DIR_TYPE_USER_STORAGE,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        ],
    },
];
unsafe extern "C" fn cdf_file_dir_info(
    mut ms: *mut magic_set,
    mut dir: *const cdf_dir_t,
) -> ::core::ffi::c_int {
    let mut sd: size_t = 0;
    let mut j: size_t = 0;
    sd = 0 as size_t;
    while sd
        < (::core::mem::size_of::<[sinfo; 6]>() as usize)
            .wrapping_div(::core::mem::size_of::<sinfo>() as usize)
    {
        let mut si: *const sinfo = (&raw mut sectioninfo as *mut sinfo)
            .offset(sd as isize) as *mut sinfo;
        j = 0 as size_t;
        while !(*si).sections[j as usize].is_null() {
            if cdf_find_stream(dir, (*si).sections[j as usize], (*si).types[j as usize])
                > 0 as ::core::ffi::c_int
            {
                break;
            }
            j = j.wrapping_add(1);
        }
        if (*si).sections[j as usize].is_null() {
            sd = sd.wrapping_add(1);
        } else {
            if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME) {
                if file_printf(
                    ms,
                    b"CDFV2 %s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*si).name,
                ) == -(1 as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
            } else if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_MIME_TYPE) {
                if file_printf(
                    ms,
                    b"application/%s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*si).mime,
                ) == -(1 as ::core::ffi::c_int)
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            return 1 as ::core::ffi::c_int;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn file_trycdf(
    mut ms: *mut magic_set,
    mut b: *const buffer,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut fd: ::core::ffi::c_int = (*b).fd;
    let mut buf: *const ::core::ffi::c_uchar = (*b).fbuf as *const ::core::ffi::c_uchar;
    let mut nbytes: size_t = (*b).flen;
    let mut info: cdf_info_t = cdf_info_t {
        i_fd: 0,
        i_buf: ::core::ptr::null::<::core::ffi::c_uchar>(),
        i_len: 0,
    };
    let mut h: cdf_header_t = cdf_header_t {
        h_magic: 0,
        h_uuid: [0; 2],
        h_revision: 0,
        h_version: 0,
        h_byte_order: 0,
        h_sec_size_p2: 0,
        h_short_sec_size_p2: 0,
        h_unused0: [0; 10],
        h_num_sectors_in_sat: 0,
        h_secid_first_directory: 0,
        h_unused1: [0; 4],
        h_min_size_standard_stream: 0,
        h_secid_first_sector_in_short_sat: 0,
        h_num_sectors_in_short_sat: 0,
        h_secid_first_sector_in_master_sat: 0,
        h_num_sectors_in_master_sat: 0,
        h_master_sat: [0; 109],
    };
    let mut sat: cdf_sat_t = cdf_sat_t {
        sat_tab: ::core::ptr::null_mut::<cdf_secid_t>(),
        sat_len: 0,
    };
    let mut ssat: cdf_sat_t = cdf_sat_t {
        sat_tab: ::core::ptr::null_mut::<cdf_secid_t>(),
        sat_len: 0,
    };
    let mut sst: cdf_stream_t = cdf_stream_t {
        sst_tab: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        sst_len: 0,
        sst_dirlen: 0,
        sst_ss: 0,
    };
    let mut scn: cdf_stream_t = cdf_stream_t {
        sst_tab: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        sst_len: 0,
        sst_dirlen: 0,
        sst_ss: 0,
    };
    let mut dir: cdf_dir_t = cdf_dir_t {
        dir_tab: ::core::ptr::null_mut::<cdf_directory_t>(),
        dir_len: 0,
    };
    let mut i: ::core::ffi::c_int = 0;
    let mut expn: *const ::core::ffi::c_char = b"\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut root_storage: *const cdf_directory_t = ::core::ptr::null::<
        cdf_directory_t,
    >();
    scn.sst_tab = NULL;
    info.i_fd = fd;
    info.i_buf = buf;
    info.i_len = nbytes;
    if (*ms).flags & (MAGIC_APPLE | MAGIC_EXTENSION) != 0 {
        return 0 as ::core::ffi::c_int;
    }
    if cdf_read_header(&raw mut info, &raw mut h) == -(1 as ::core::ffi::c_int) {
        return 0 as ::core::ffi::c_int;
    }
    i = cdf_read_sat(&raw mut info, &raw mut h, &raw mut sat);
    if i == -(1 as ::core::ffi::c_int) {
        expn = b"Can't read SAT\0" as *const u8 as *const ::core::ffi::c_char;
    } else {
        i = cdf_read_ssat(&raw mut info, &raw mut h, &raw mut sat, &raw mut ssat);
        if i == -(1 as ::core::ffi::c_int) {
            expn = b"Can't read SSAT\0" as *const u8 as *const ::core::ffi::c_char;
        } else {
            i = cdf_read_dir(&raw mut info, &raw mut h, &raw mut sat, &raw mut dir);
            if i == -(1 as ::core::ffi::c_int) {
                expn = b"Can't read directory\0" as *const u8
                    as *const ::core::ffi::c_char;
            } else {
                i = cdf_read_short_stream(
                    &raw mut info,
                    &raw mut h,
                    &raw mut sat,
                    &raw mut dir,
                    &raw mut sst,
                    &raw mut root_storage,
                );
                if i == -(1 as ::core::ffi::c_int) {
                    expn = b"Cannot read short stream\0" as *const u8
                        as *const ::core::ffi::c_char;
                } else {
                    if cdf_read_user_stream(
                        &raw mut info,
                        &raw mut h,
                        &raw mut sat,
                        &raw mut ssat,
                        &raw mut sst,
                        &raw mut dir,
                        b"FileHeader\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut scn,
                    ) != -(1 as ::core::ffi::c_int)
                    {
                        if scn.sst_len.wrapping_mul(scn.sst_ss)
                            >= (::core::mem::size_of::<[::core::ffi::c_char; 18]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                            && memcmp(
                                scn.sst_tab,
                                HWP5_SIGNATURE.as_ptr() as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<[::core::ffi::c_char; 18]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                            ) == 0 as ::core::ffi::c_int
                        {
                            if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME) {
                                if file_printf(
                                    ms,
                                    b"Hancom HWP (Hangul Word Processor) file, version 5.0\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                ) == -(1 as ::core::ffi::c_int)
                                {
                                    return -(1 as ::core::ffi::c_int);
                                }
                            } else if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_MIME_TYPE) {
                                if file_printf(
                                    ms,
                                    b"application/x-hwp\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                ) == -(1 as ::core::ffi::c_int)
                                {
                                    return -(1 as ::core::ffi::c_int);
                                }
                            }
                            i = 1 as ::core::ffi::c_int;
                            current_block = 10693947459255399969;
                        } else {
                            cdf_zero_stream(&raw mut scn);
                            current_block = 16924917904204750491;
                        }
                    } else {
                        current_block = 16924917904204750491;
                    }
                    match current_block {
                        16924917904204750491 => {
                            i = cdf_read_summary_info(
                                &raw mut info,
                                &raw mut h,
                                &raw mut sat,
                                &raw mut ssat,
                                &raw mut sst,
                                &raw mut dir,
                                &raw mut scn,
                            );
                            if i == -(1 as ::core::ffi::c_int) {
                                if *__errno_location() != ESRCH {
                                    expn = b"Cannot read summary info\0" as *const u8
                                        as *const ::core::ffi::c_char;
                                }
                            } else {
                                i = cdf_check_summary_info(
                                    ms,
                                    &raw mut info,
                                    &raw mut h,
                                    &raw mut sat,
                                    &raw mut ssat,
                                    &raw mut sst,
                                    &raw mut dir,
                                    &raw mut scn,
                                    root_storage,
                                    &raw mut expn,
                                );
                                cdf_zero_stream(&raw mut scn);
                            }
                            if i <= 0 as ::core::ffi::c_int {
                                i = cdf_read_doc_summary_info(
                                    &raw mut info,
                                    &raw mut h,
                                    &raw mut sat,
                                    &raw mut ssat,
                                    &raw mut sst,
                                    &raw mut dir,
                                    &raw mut scn,
                                );
                                if i == -(1 as ::core::ffi::c_int) {
                                    if *__errno_location() != ESRCH {
                                        expn = b"Cannot read summary info\0" as *const u8
                                            as *const ::core::ffi::c_char;
                                    }
                                } else {
                                    i = cdf_check_summary_info(
                                        ms,
                                        &raw mut info,
                                        &raw mut h,
                                        &raw mut sat,
                                        &raw mut ssat,
                                        &raw mut sst,
                                        &raw mut dir,
                                        &raw mut scn,
                                        root_storage,
                                        &raw mut expn,
                                    );
                                }
                            }
                            if i <= 0 as ::core::ffi::c_int {
                                i = cdf_file_dir_info(ms, &raw mut dir);
                                if i < 0 as ::core::ffi::c_int {
                                    expn = b"Cannot read section info\0" as *const u8
                                        as *const ::core::ffi::c_char;
                                }
                            }
                        }
                        _ => {}
                    }
                    cdf_zero_stream(&raw mut scn);
                    cdf_zero_stream(&raw mut sst);
                }
                _efree(dir.dir_tab as *mut ::core::ffi::c_void);
            }
            _efree(ssat.sat_tab as *mut ::core::ffi::c_void);
        }
        _efree(sat.sat_tab as *mut ::core::ffi::c_void);
    }
    if i != -(1 as ::core::ffi::c_int) {
        return i;
    }
    if php_zend_type_core::flags_are_clear((*ms).flags, MAGIC_MIME) {
        if file_printf(
            ms,
            b"Composite Document File V2 Document\0" as *const u8
                as *const ::core::ffi::c_char,
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
        if *expn != 0 {
            if file_printf(
                ms,
                b", %s\0" as *const u8 as *const ::core::ffi::c_char,
                expn,
            ) == -(1 as ::core::ffi::c_int)
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
    } else if php_zend_type_core::flags_any_set((*ms).flags, MAGIC_MIME_TYPE) {
        if file_printf(
            ms,
            b"application/x-ole-storage\0" as *const u8 as *const ::core::ffi::c_char,
        ) == -(1 as ::core::ffi::c_int)
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return 1 as ::core::ffi::c_int;
}
pub const HWP5_SIGNATURE: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<
        [u8; 18],
        [::core::ffi::c_char; 18],
    >(*b"HWP Document File\0")
};
pub const CDF_DIR_TYPE_USER_STORAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const CDF_DIR_TYPE_USER_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const CDF_NULL: uint32_t = 1 as uint32_t;
pub const CDF_SIGNED16: uint32_t = 2 as uint32_t;
pub const CDF_SIGNED32: uint32_t = 3 as uint32_t;
pub const CDF_FLOAT: uint32_t = 4 as uint32_t;
pub const CDF_DOUBLE: uint32_t = 5 as uint32_t;
pub const CDF_UNSIGNED32: uint32_t = 19 as uint32_t;
pub const CDF_LENGTH32_STRING: uint32_t = 30 as uint32_t;
pub const CDF_LENGTH32_WSTRING: ::core::ffi::c_int = 0x1f as ::core::ffi::c_int;
pub const CDF_FILETIME: uint32_t = 64 as uint32_t;
pub const CDF_CLIPBOARD: uint32_t = 71 as uint32_t;
pub const CDF_PROPERTY_NAME_OF_APPLICATION: ::core::ffi::c_int = 0x12
    as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const MAGIC_MIME_TYPE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const MAGIC_MIME_ENCODING: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const MAGIC_MIME: ::core::ffi::c_int = MAGIC_MIME_TYPE | MAGIC_MIME_ENCODING;
pub const MAGIC_APPLE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const MAGIC_EXTENSION: ::core::ffi::c_int = 0x1000000 as ::core::ffi::c_int;
pub const ESRCH: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
