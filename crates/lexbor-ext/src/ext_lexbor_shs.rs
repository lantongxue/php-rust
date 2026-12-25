extern "C" {
    fn lexbor_str_data_nlocmp_right(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lexbor_str_data_nupcmp_right(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    fn lexbor_str_data_ncmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
    static lexbor_str_res_map_lowercase: [lxb_char_t; 256];
    static lexbor_str_res_map_uppercase: [lxb_char_t; 256];
}
pub type size_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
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
#[no_mangle]
pub unsafe extern "C" fn lexbor_shs_entry_get_static(
    mut root: *const lexbor_shs_entry_t,
    mut key: *const lxb_char_t,
    mut key_len: size_t,
) -> *const lexbor_shs_entry_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = root
        .offset(
            ((*key.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                * *key.offset(key_len.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_int
                * *key.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                as size_t)
                .wrapping_add(key_len)
                .wrapping_rem((*root).key_len)
                .wrapping_add(0x1 as size_t) as isize,
        );
    while php_zend_type_core::ptr_is_present((*entry).key.is_null()) {
        if (*entry).key_len == key_len {
            if lexbor_str_data_ncmp((*entry).key as *const lxb_char_t, key, key_len) {
                return entry;
            }
            entry = root.offset((*entry).next as isize) as *const lexbor_shs_entry_t;
        } else if (*entry).key_len > key_len {
            return ::core::ptr::null::<lexbor_shs_entry_t>()
        } else {
            entry = root.offset((*entry).next as isize) as *const lexbor_shs_entry_t;
        }
    }
    return ::core::ptr::null::<lexbor_shs_entry_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_shs_entry_get_lower_static(
    mut root: *const lexbor_shs_entry_t,
    mut key: *const lxb_char_t,
    mut key_len: size_t,
) -> *const lexbor_shs_entry_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = root
        .offset(
            ((lexbor_str_res_map_lowercase[*key.offset(0 as ::core::ffi::c_int as isize)
                as usize] as ::core::ffi::c_int
                * lexbor_str_res_map_lowercase[*key
                    .offset(key_len.wrapping_sub(1 as size_t) as isize) as usize]
                    as ::core::ffi::c_int
                * lexbor_str_res_map_lowercase[*key
                    .offset(0 as ::core::ffi::c_int as isize) as usize]
                    as ::core::ffi::c_int) as size_t)
                .wrapping_add(key_len)
                .wrapping_rem((*root).key_len)
                .wrapping_add(0x1 as size_t) as isize,
        );
    while php_zend_type_core::ptr_is_present((*entry).key.is_null()) {
        if (*entry).key_len == key_len {
            if lexbor_str_data_nlocmp_right(
                (*entry).key as *const lxb_char_t,
                key,
                key_len,
            ) {
                return entry;
            }
            entry = root.offset((*entry).next as isize) as *const lexbor_shs_entry_t;
        } else if (*entry).key_len > key_len {
            return ::core::ptr::null::<lexbor_shs_entry_t>()
        } else {
            entry = root.offset((*entry).next as isize) as *const lexbor_shs_entry_t;
        }
    }
    return ::core::ptr::null::<lexbor_shs_entry_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_shs_entry_get_upper_static(
    mut root: *const lexbor_shs_entry_t,
    mut key: *const lxb_char_t,
    mut key_len: size_t,
) -> *const lexbor_shs_entry_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    entry = root
        .offset(
            ((lexbor_str_res_map_uppercase[*key.offset(0 as ::core::ffi::c_int as isize)
                as usize] as ::core::ffi::c_int
                * lexbor_str_res_map_uppercase[*key
                    .offset(key_len.wrapping_sub(1 as size_t) as isize) as usize]
                    as ::core::ffi::c_int
                * lexbor_str_res_map_uppercase[*key
                    .offset(0 as ::core::ffi::c_int as isize) as usize]
                    as ::core::ffi::c_int) as size_t)
                .wrapping_add(key_len)
                .wrapping_rem((*root).key_len)
                .wrapping_add(0x1 as size_t) as isize,
        );
    while php_zend_type_core::ptr_is_present((*entry).key.is_null()) {
        if (*entry).key_len == key_len {
            if lexbor_str_data_nupcmp_right(
                (*entry).key as *const lxb_char_t,
                key,
                key_len,
            ) {
                return entry;
            }
            entry = root.offset((*entry).next as isize) as *const lexbor_shs_entry_t;
        } else if (*entry).key_len > key_len {
            return ::core::ptr::null::<lexbor_shs_entry_t>()
        } else {
            entry = root.offset((*entry).next as isize) as *const lexbor_shs_entry_t;
        }
    }
    return ::core::ptr::null::<lexbor_shs_entry_t>();
}
