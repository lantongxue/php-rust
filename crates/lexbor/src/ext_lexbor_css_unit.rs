#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn lexbor_shs_entry_get_lower_static(
        root: *const lexbor_shs_entry_t,
        key: *const lxb_char_t,
        key_len: size_t,
    ) -> *const lexbor_shs_entry_t;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type uint32_t = __uint32_t;
pub type uintptr_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_css_type_t = uint32_t;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT_ANGLE__LAST_ENTRY: C2RustUnnamed = 26;
pub const LXB_CSS_UNIT_TURN: C2RustUnnamed = 25;
pub const LXB_CSS_UNIT_RAD: C2RustUnnamed = 24;
pub const LXB_CSS_UNIT_GRAD: C2RustUnnamed = 23;
pub const LXB_CSS_UNIT_DEG: C2RustUnnamed = 22;
pub const LXB_CSS_UNIT_ANGLE__BEGIN: C2RustUnnamed = 22;
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT__LAST_ENTRY: C2RustUnnamed_0 = 34;
pub const LXB_CSS_UNIT__UNDEF: C2RustUnnamed_0 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_data_t {
    pub name: *mut lxb_char_t,
    pub length: size_t,
    pub unique: uintptr_t,
}
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT_ABSOLUTE__LAST_ENTRY: C2RustUnnamed_1 = 8;
pub const LXB_CSS_UNIT_PX: C2RustUnnamed_1 = 7;
pub const LXB_CSS_UNIT_PT: C2RustUnnamed_1 = 6;
pub const LXB_CSS_UNIT_PC: C2RustUnnamed_1 = 5;
pub const LXB_CSS_UNIT_MM: C2RustUnnamed_1 = 4;
pub const LXB_CSS_UNIT_IN: C2RustUnnamed_1 = 3;
pub const LXB_CSS_UNIT_CM: C2RustUnnamed_1 = 2;
pub const LXB_CSS_UNIT_Q: C2RustUnnamed_1 = 1;
pub const LXB_CSS_UNIT_ABSOLUTE__BEGIN: C2RustUnnamed_1 = 1;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT_RELATIVE__LAST_ENTRY: C2RustUnnamed_2 = 22;
pub const LXB_CSS_UNIT_VW: C2RustUnnamed_2 = 21;
pub const LXB_CSS_UNIT_VMIN: C2RustUnnamed_2 = 20;
pub const LXB_CSS_UNIT_VMAX: C2RustUnnamed_2 = 19;
pub const LXB_CSS_UNIT_VI: C2RustUnnamed_2 = 18;
pub const LXB_CSS_UNIT_VH: C2RustUnnamed_2 = 17;
pub const LXB_CSS_UNIT_VB: C2RustUnnamed_2 = 16;
pub const LXB_CSS_UNIT_RLH: C2RustUnnamed_2 = 15;
pub const LXB_CSS_UNIT_REM: C2RustUnnamed_2 = 14;
pub const LXB_CSS_UNIT_LH: C2RustUnnamed_2 = 13;
pub const LXB_CSS_UNIT_IC: C2RustUnnamed_2 = 12;
pub const LXB_CSS_UNIT_EX: C2RustUnnamed_2 = 11;
pub const LXB_CSS_UNIT_EM: C2RustUnnamed_2 = 10;
pub const LXB_CSS_UNIT_CH: C2RustUnnamed_2 = 9;
pub const LXB_CSS_UNIT_CAP: C2RustUnnamed_2 = 8;
pub const LXB_CSS_UNIT_RELATIVE__BEGIN: C2RustUnnamed_2 = 8;
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT_FREQUENCY__LAST_ENTRY: C2RustUnnamed_3 = 28;
pub const LXB_CSS_UNIT_KHZ: C2RustUnnamed_3 = 27;
pub const LXB_CSS_UNIT_HZ: C2RustUnnamed_3 = 26;
pub const LXB_CSS_UNIT_FREQUENCY__BEGIN: C2RustUnnamed_3 = 26;
pub type C2RustUnnamed_4 = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT_RESOLUTION__LAST_ENTRY: C2RustUnnamed_4 = 32;
pub const LXB_CSS_UNIT_X: C2RustUnnamed_4 = 31;
pub const LXB_CSS_UNIT_DPPX: C2RustUnnamed_4 = 30;
pub const LXB_CSS_UNIT_DPI: C2RustUnnamed_4 = 29;
pub const LXB_CSS_UNIT_DPCM: C2RustUnnamed_4 = 28;
pub const LXB_CSS_UNIT_RESOLUTION__BEGIN: C2RustUnnamed_4 = 28;
pub type C2RustUnnamed_5 = ::core::ffi::c_uint;
pub const LXB_CSS_UNIT_DURATION__LAST_ENTRY: C2RustUnnamed_5 = 34;
pub const LXB_CSS_UNIT_S: C2RustUnnamed_5 = 33;
pub const LXB_CSS_UNIT_MS: C2RustUnnamed_5 = 32;
pub const LXB_CSS_UNIT_DURATION__BEGIN: C2RustUnnamed_5 = 32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_shs_entry_t {
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_void,
    pub key_len: size_t,
    pub next: size_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
static mut lxb_css_unit_data: [lxb_css_data_t; 34] = [
    lxb_css_data_t {
        name: b"#undef\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 6 as size_t,
        unique: LXB_CSS_UNIT__UNDEF as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"Q\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 1 as size_t,
        unique: LXB_CSS_UNIT_Q as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"cm\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_CM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"in\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_IN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"mm\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_MM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"pc\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_PC as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"pt\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_PT as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"px\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_PX as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"cap\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_UNIT_CAP as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ch\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_CH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"em\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_EM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ex\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_EX as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ic\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_IC as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"lh\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_LH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"rem\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_UNIT_REM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"rlh\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_UNIT_RLH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"vb\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_VB as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"vh\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_VH as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"vi\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_VI as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"vmax\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_UNIT_VMAX as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"vmin\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_UNIT_VMIN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"vw\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_VW as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"deg\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_UNIT_DEG as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"grad\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_UNIT_GRAD as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"rad\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_UNIT_RAD as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"turn\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_UNIT_TURN as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"Hz\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_HZ as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"kHz\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_UNIT_KHZ as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"dpcm\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_UNIT_DPCM as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"dpi\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 3 as size_t,
        unique: LXB_CSS_UNIT_DPI as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"dppx\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 4 as size_t,
        unique: LXB_CSS_UNIT_DPPX as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"x\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 1 as size_t,
        unique: LXB_CSS_UNIT_X as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"ms\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 2 as size_t,
        unique: LXB_CSS_UNIT_MS as ::core::ffi::c_int as uintptr_t,
    },
    lxb_css_data_t {
        name: b"s\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        length: 1 as size_t,
        unique: LXB_CSS_UNIT_S as ::core::ffi::c_int as uintptr_t,
    },
];
static mut lxb_css_unit_absolute_relative_shs: [lexbor_shs_entry_t; 84] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 84];
static mut lxb_css_unit_absolute_shs: [lexbor_shs_entry_t; 30] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 30];
static mut lxb_css_unit_relative_shs: [lexbor_shs_entry_t; 64] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 64];
static mut lxb_css_unit_angle_shs: [lexbor_shs_entry_t; 7] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 7];
static mut lxb_css_unit_frequency_shs: [lexbor_shs_entry_t; 6] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 6];
static mut lxb_css_unit_resolution_shs: [lexbor_shs_entry_t; 7] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 7];
static mut lxb_css_unit_duration_shs: [lexbor_shs_entry_t; 6] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 6];
#[no_mangle]
pub unsafe extern "C" fn lxb_css_unit_absolute_relative_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_unit_absolute_relative_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_data_t>();
    }
    return (*entry).value as *const lxb_css_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_unit_absolute_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_unit_absolute_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_data_t>();
    }
    return (*entry).value as *const lxb_css_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_unit_relative_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_unit_relative_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_data_t>();
    }
    return (*entry).value as *const lxb_css_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_unit_angle_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_unit_angle_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_data_t>();
    }
    return (*entry).value as *const lxb_css_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_unit_frequency_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_unit_frequency_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_data_t>();
    }
    return (*entry).value as *const lxb_css_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_unit_resolution_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_unit_resolution_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_data_t>();
    }
    return (*entry).value as *const lxb_css_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_unit_duration_by_name(
    mut name: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_css_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_css_unit_duration_shs as *const lexbor_shs_entry_t,
        name,
        length,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null::<lxb_css_data_t>();
    }
    return (*entry).value as *const lxb_css_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_unit_by_id(
    mut id: lxb_css_type_t,
) -> *const lxb_css_data_t {
    return (&raw const lxb_css_unit_data as *const lxb_css_data_t).offset(id as isize)
        as *const lxb_css_data_t;
}
unsafe extern "C" fn run_static_initializers() {
    lxb_css_unit_absolute_relative_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 83 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rem\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_REM as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vmax\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VMAX as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"pc\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_PC as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_LH as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rlh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_RLH as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cm\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_CM as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"q\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_Q as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 1 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_IC as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vw\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VW as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"pt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_PT as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vb\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VB as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ex\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_EX as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"in\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_IN as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_CAP as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"em\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_EM as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vmin\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VMIN as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vi\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VI as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mm\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_MM as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_CH as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"px\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_PX as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VH as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
    ];
    lxb_css_unit_absolute_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 29 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"in\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_IN as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"pt\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_PT as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"q\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_Q as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 1 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mm\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_MM as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"px\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_PX as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cm\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_CM as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"pc\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_PC as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
    ];
    lxb_css_unit_relative_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 63 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_IC as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cap\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_CAP as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rem\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_REM as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"em\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_EM as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_CH as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ex\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_EX as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vb\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VB as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VH as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vi\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VI as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rlh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_RLH as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vmin\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VMIN as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"lh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_LH as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vw\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VW as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"vmax\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_VMAX as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
    ];
    lxb_css_unit_angle_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"turn\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_TURN as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"deg\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_DEG as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"grad\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_GRAD as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"rad\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_RAD as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
    ];
    lxb_css_unit_frequency_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"khz\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_KHZ as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hz\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_HZ as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
    ];
    lxb_css_unit_resolution_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_X as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 1 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dpcm\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_DPCM as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dpi\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_DPI as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dppx\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_DPPX as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
    ];
    lxb_css_unit_duration_shs = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_S as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 1 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ms\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_css_unit_data as *const lxb_css_data_t)
                .offset(LXB_CSS_UNIT_MS as ::core::ffi::c_int as isize)
                as *const lxb_css_data_t as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
