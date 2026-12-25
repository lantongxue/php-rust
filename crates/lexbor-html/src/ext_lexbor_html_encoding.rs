#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_array_obj_init(
        array: *mut lexbor_array_obj_t,
        size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_array_obj_clean(array: *mut lexbor_array_obj_t);
    fn lexbor_array_obj_destroy(
        array: *mut lexbor_array_obj_t,
        self_destroy: bool,
    ) -> *mut lexbor_array_obj_t;
    fn lexbor_array_obj_push(array: *mut lexbor_array_obj_t) -> *mut ::core::ffi::c_void;
    fn lexbor_array_obj_pop(array: *mut lexbor_array_obj_t) -> *mut ::core::ffi::c_void;
    fn lexbor_str_data_ncasecmp(
        first: *const lxb_char_t,
        sec: *const lxb_char_t,
        size: size_t,
    ) -> bool;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const LXB_STATUS_WARNING: C2RustUnnamed = 20;
pub const LXB_STATUS_STOP: C2RustUnnamed = 19;
pub const LXB_STATUS_NEXT: C2RustUnnamed = 18;
pub const LXB_STATUS_STOPPED: C2RustUnnamed = 17;
pub const LXB_STATUS_ABORTED: C2RustUnnamed = 16;
pub const LXB_STATUS_SMALL_BUFFER: C2RustUnnamed = 15;
pub const LXB_STATUS_CONTINUE: C2RustUnnamed = 14;
pub const LXB_STATUS_ERROR_OVERFLOW: C2RustUnnamed = 13;
pub const LXB_STATUS_ERROR_UNEXPECTED_DATA: C2RustUnnamed = 12;
pub const LXB_STATUS_ERROR_UNEXPECTED_RESULT: C2RustUnnamed = 11;
pub const LXB_STATUS_ERROR_WRONG_STAGE: C2RustUnnamed = 10;
pub const LXB_STATUS_ERROR_WRONG_ARGS: C2RustUnnamed = 9;
pub const LXB_STATUS_ERROR_NOT_EXISTS: C2RustUnnamed = 8;
pub const LXB_STATUS_ERROR_TOO_SMALL_SIZE: C2RustUnnamed = 7;
pub const LXB_STATUS_ERROR_NO_FREE_SLOT: C2RustUnnamed = 6;
pub const LXB_STATUS_ERROR_INCOMPLETE_OBJECT: C2RustUnnamed = 5;
pub const LXB_STATUS_ERROR_SMALL_BUFFER: C2RustUnnamed = 4;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: C2RustUnnamed = 3;
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: C2RustUnnamed = 2;
pub const LXB_STATUS_ERROR: C2RustUnnamed = 1;
pub const LXB_STATUS_OK: C2RustUnnamed = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_encoding_entry_t {
    pub name: *const lxb_char_t,
    pub end: *const lxb_char_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_encoding_t {
    pub cache: lexbor_array_obj_t,
    pub result: lexbor_array_obj_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_html_encoding_name_t {
    pub alias: lexbor_str_t,
    pub name: lexbor_str_t,
}
static mut lxb_html_encoding_utf_16le: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
static mut lxb_html_encoding_utf_16be: lexbor_str_t = lexbor_str_t {
    data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
    length: 0,
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_array_obj_get(
    mut array: *const lexbor_array_obj_t,
    mut idx: size_t,
) -> *mut ::core::ffi::c_void {
    if idx >= (*array).length {
        return NULL;
    }
    return (*array).list.offset(idx.wrapping_mul((*array).struct_size) as isize)
        as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn lexbor_array_obj_length(
    mut array: *mut lexbor_array_obj_t,
) -> size_t {
    return (*array).length;
}
#[inline]
unsafe extern "C" fn lxb_html_encoding_create() -> *mut lxb_html_encoding_t {
    return lexbor_calloc(
        1 as size_t,
        ::core::mem::size_of::<lxb_html_encoding_t>() as size_t,
    ) as *mut lxb_html_encoding_t;
}
#[inline]
unsafe extern "C" fn lxb_html_encoding_clean(mut em: *mut lxb_html_encoding_t) {
    lexbor_array_obj_clean(&raw mut (*em).cache);
    lexbor_array_obj_clean(&raw mut (*em).result);
}
#[inline]
unsafe extern "C" fn lxb_html_encoding_meta_entry(
    mut em: *mut lxb_html_encoding_t,
    mut idx: size_t,
) -> *mut lxb_html_encoding_entry_t {
    return lexbor_array_obj_get(&raw mut (*em).result, idx)
        as *mut lxb_html_encoding_entry_t;
}
#[inline]
unsafe extern "C" fn lxb_html_encoding_meta_length(
    mut em: *mut lxb_html_encoding_t,
) -> size_t {
    return lexbor_array_obj_length(&raw mut (*em).result);
}
#[inline]
unsafe extern "C" fn lxb_html_encoding_meta_result(
    mut em: *mut lxb_html_encoding_t,
) -> *mut lexbor_array_obj_t {
    return &raw mut (*em).result;
}
static mut lxb_html_encoding_names: [lxb_html_encoding_name_t; 10] = [lxb_html_encoding_name_t {
    alias: lexbor_str_t {
        data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
        length: 0,
    },
    name: lexbor_str_t {
        data: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
        length: 0,
    },
}; 10];
#[inline]
unsafe extern "C" fn lxb_html_encoding_skip_spaces(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    while data < end {
        match *data as ::core::ffi::c_int {
            9 | 10 | 12 | 13 | 32 => {}
            _ => return data,
        }
        data = data.offset(1);
    }
    return end;
}
#[inline]
unsafe extern "C" fn lxb_html_encoding_skip_name(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    while data < end {
        match *data as ::core::ffi::c_int {
            9 | 10 | 12 | 13 | 32 | 62 => return data,
            _ => {}
        }
        data = data.offset(1);
    }
    return end;
}
#[inline]
unsafe extern "C" fn lxb_html_encoding_tag_end(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    data = memchr(
        data as *const ::core::ffi::c_void,
        '>' as i32,
        end.offset_from(data) as ::core::ffi::c_long as size_t,
    ) as *const lxb_char_t;
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return end;
    }
    return data.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_encoding_init(
    mut em: *mut lxb_html_encoding_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent(em.is_null()) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    status = lexbor_array_obj_init(
        &raw mut (*em).cache,
        12 as size_t,
        ::core::mem::size_of::<lxb_html_encoding_entry_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return lexbor_array_obj_init(
        &raw mut (*em).result,
        12 as size_t,
        ::core::mem::size_of::<lxb_html_encoding_entry_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_encoding_destroy(
    mut em: *mut lxb_html_encoding_t,
    mut self_destroy: bool,
) -> *mut lxb_html_encoding_t {
    if php_zend_type_core::ptr_is_absent(em.is_null()) {
        return ::core::ptr::null_mut::<lxb_html_encoding_t>();
    }
    lexbor_array_obj_destroy(&raw mut (*em).cache, false_0 != 0);
    lexbor_array_obj_destroy(&raw mut (*em).result, false_0 != 0);
    if self_destroy {
        return lexbor_free(em as *mut ::core::ffi::c_void) as *mut lxb_html_encoding_t;
    }
    return em;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_encoding_prescan(
    mut em: *mut lxb_html_encoding_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut out_length: *mut size_t,
) -> *const lxb_char_t {
    let mut len: size_t = 0;
    let mut length: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut entry: *mut lxb_html_encoding_entry_t = ::core::ptr::null_mut::<
        lxb_html_encoding_entry_t,
    >();
    let mut name: *const lxb_html_encoding_name_t = ::core::ptr::null::<
        lxb_html_encoding_name_t,
    >();
    len = end.offset_from(data) as ::core::ffi::c_long as size_t;
    if len >= 6 as size_t {
        if *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0x3c as ::core::ffi::c_int
            && *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
            && *data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x3f as ::core::ffi::c_int
            && *data.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
            && *data.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x78 as ::core::ffi::c_int
            && *data.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
        {
            *out_length = lxb_html_encoding_utf_16le.length;
            return lxb_html_encoding_utf_16le.data;
        }
        if *data.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
            && *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x3c as ::core::ffi::c_int
            && *data.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
            && *data.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x3f as ::core::ffi::c_int
            && *data.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
            && *data.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0x78 as ::core::ffi::c_int
        {
            *out_length = lxb_html_encoding_utf_16be.length;
            return lxb_html_encoding_utf_16be.data;
        }
    }
    status = lxb_html_encoding_determine(em, data, end);
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        if !(lxb_html_encoding_meta_length(em) == 0 as size_t) {
            entry = lxb_html_encoding_meta_entry(em, 0 as size_t);
            len = (*entry).end.offset_from((*entry).name) as ::core::ffi::c_long
                as size_t;
            length = (::core::mem::size_of::<[lxb_html_encoding_name_t; 10]>() as usize)
                .wrapping_div(
                    ::core::mem::size_of::<lxb_html_encoding_name_t>() as usize,
                ) as size_t;
            let mut i: size_t = 0 as size_t;
            while i < length {
                name = (&raw const lxb_html_encoding_names
                    as *const lxb_html_encoding_name_t)
                    .offset(i as isize) as *const lxb_html_encoding_name_t;
                if len == (*name).alias.length
                    && lexbor_str_data_ncasecmp(
                        (*entry).name,
                        (*name).alias.data,
                        (*name).alias.length,
                    ) as ::core::ffi::c_int != 0
                {
                    *out_length = lxb_html_encoding_names[i as usize].name.length;
                    return lxb_html_encoding_names[i as usize].name.data;
                }
                i = i.wrapping_add(1);
            }
            *out_length = (*entry).end.offset_from((*entry).name) as ::core::ffi::c_long
                as size_t;
            return (*entry).name;
        }
    }
    *out_length = 0 as size_t;
    return ::core::ptr::null::<lxb_char_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_encoding_determine(
    mut em: *mut lxb_html_encoding_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut name: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut name_end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut value: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut value_end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    while data < end {
        data = memchr(
            data as *const ::core::ffi::c_void,
            '<' as i32,
            end.offset_from(data) as ::core::ffi::c_long as size_t,
        ) as *const lxb_char_t;
        if php_zend_type_core::ptr_is_absent(data.is_null()) {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        data = data.offset(1);
        if data == end {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        match *data as ::core::ffi::c_int {
            33 => {
                if data.offset(5 as ::core::ffi::c_int as isize) > end {
                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                }
                if *data.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    != '-' as i32
                    || *data.offset(2 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int != '-' as i32
                {
                    data = lxb_html_encoding_tag_end(data, end);
                    continue;
                } else {
                    while data < end {
                        data = lxb_html_encoding_tag_end(data, end);
                        if *data.offset(-(3 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_int == '-' as i32
                            && *data.offset(-(2 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_int == '-' as i32
                        {
                            break;
                        }
                    }
                    continue;
                }
            }
            63 => {
                data = lxb_html_encoding_tag_end(data, end);
                continue;
            }
            47 => {
                data = data.offset(1);
                if data.offset(3 as ::core::ffi::c_int as isize) > end {
                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                }
                if !((*data as ::core::ffi::c_int - 0x41 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    <= (0x5a as ::core::ffi::c_int - 0x41 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                    || (*data as ::core::ffi::c_int - 0x61 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                        <= (0x7a as ::core::ffi::c_int - 0x61 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint)
                {
                    data = lxb_html_encoding_tag_end(data, end);
                    continue;
                }
            }
            _ => {
                if (*data as ::core::ffi::c_int - 0x41 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0x5a as ::core::ffi::c_int - 0x41 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                    && (*data as ::core::ffi::c_int - 0x61 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                        > (0x7a as ::core::ffi::c_int - 0x61 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                {
                    continue;
                }
                if data.offset(6 as ::core::ffi::c_int as isize) > end {
                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                }
                if lexbor_str_data_ncasecmp(
                    data,
                    b"meta\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut lxb_char_t,
                    4 as size_t,
                ) {
                    data = data.offset(4 as ::core::ffi::c_int as isize);
                    let fresh0 = data;
                    data = data.offset(1);
                    match *fresh0 as ::core::ffi::c_int {
                        9 | 10 | 12 | 13 | 32 | 47 => {
                            data = lxb_html_encoding_meta(em, data, end);
                            if php_zend_type_core::ptr_is_absent(data.is_null()) {
                                return LXB_STATUS_ERROR_MEMORY_ALLOCATION
                                    as ::core::ffi::c_int as lxb_status_t;
                            }
                            continue;
                        }
                        _ => {}
                    }
                }
            }
        }
        data = lxb_html_encoding_skip_name(data, end);
        if data >= end {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        if *data as ::core::ffi::c_int == '>' as i32 {
            data = data.offset(1);
        } else {
            while data < end {
                data = lxb_html_get_attribute(
                    data,
                    end,
                    &raw mut name,
                    &raw mut name_end,
                    &raw mut value,
                    &raw mut value_end,
                );
                if php_zend_type_core::ptr_is_absent(name.is_null()) {
                    break;
                }
            }
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn lxb_html_encoding_meta(
    mut em: *mut lxb_html_encoding_t,
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> *const lxb_char_t {
    let mut i: size_t = 0;
    let mut len: size_t = 0;
    let mut cur: size_t = 0;
    let mut got_pragma: bool = false;
    let mut have_content: bool = false;
    let mut need_pragma: uint8_t = 0;
    let mut name: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut name_end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut value: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut value_end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut attr: *mut lxb_html_encoding_entry_t = ::core::ptr::null_mut::<
        lxb_html_encoding_entry_t,
    >();
    got_pragma = false_0 != 0;
    have_content = false_0 != 0;
    need_pragma = 0 as uint8_t;
    cur = lexbor_array_obj_length(&raw mut (*em).result);
    lexbor_array_obj_clean(&raw mut (*em).cache);
    's_28: while data < end {
        '_find_attr: loop {
            data = lxb_html_get_attribute(
                data,
                end,
                &raw mut name,
                &raw mut name_end,
                &raw mut value,
                &raw mut value_end,
            );
            if php_zend_type_core::ptr_is_absent(name.is_null()) {
                break 's_28;
            }
            len = name_end.offset_from(name) as ::core::ffi::c_long as size_t;
            if len < 7 as size_t {
                continue 's_28;
            }
            i = 0 as size_t;
            loop {
                if !(i < lexbor_array_obj_length(&raw mut (*em).cache)) {
                    break '_find_attr;
                }
                attr = lexbor_array_obj_get(&raw mut (*em).cache, i)
                    as *mut lxb_html_encoding_entry_t;
                if (*attr).end.offset_from((*attr).name) as ::core::ffi::c_long as size_t
                    == len
                    && lexbor_str_data_ncasecmp((*attr).name, name, len)
                        as ::core::ffi::c_int != 0
                {
                    break;
                }
                i = i.wrapping_add(1);
            }
        }
        attr = lexbor_array_obj_push(&raw mut (*em).cache)
            as *mut lxb_html_encoding_entry_t;
        if php_zend_type_core::ptr_is_absent(attr.is_null()) {
            return ::core::ptr::null::<lxb_char_t>();
        }
        (*attr).name = name;
        (*attr).end = name_end;
        if php_zend_type_core::ptr_is_absent(value.is_null()) {
            continue;
        }
        if len
            == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize)
        {
            if !lexbor_str_data_ncasecmp(
                b"http-equiv\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                name,
                len,
            ) {
                continue;
            }
            if value_end.offset_from(value) as ::core::ffi::c_long as usize
                == (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                    .wrapping_sub(1 as usize)
                && lexbor_str_data_ncasecmp(
                    b"content-type\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut lxb_char_t,
                    value,
                    (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as ::core::ffi::c_int != 0
            {
                got_pragma = true_0 != 0;
            }
        } else if lexbor_str_data_ncasecmp(
            b"content\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            name,
            7 as size_t,
        ) {
            if !(have_content as ::core::ffi::c_int == false_0) {
                continue;
            }
            name = lxb_html_encoding_content(value, value_end, &raw mut name_end);
            if php_zend_type_core::ptr_is_absent(name.is_null()) {
                continue;
            }
            attr = lexbor_array_obj_push(&raw mut (*em).result)
                as *mut lxb_html_encoding_entry_t;
            if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                return ::core::ptr::null::<lxb_char_t>();
            }
            (*attr).name = name;
            (*attr).end = name_end;
            need_pragma = 0x2 as uint8_t;
            have_content = true_0 != 0;
        } else if lexbor_str_data_ncasecmp(
            b"charset\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            name,
            7 as size_t,
        ) {
            attr = lexbor_array_obj_push(&raw mut (*em).result)
                as *mut lxb_html_encoding_entry_t;
            if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                return ::core::ptr::null::<lxb_char_t>();
            }
            (*attr).name = value;
            (*attr).end = value_end;
            need_pragma = 0x1 as uint8_t;
        }
    }
    if need_pragma as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        || need_pragma as ::core::ffi::c_int == 0x2 as ::core::ffi::c_int
            && got_pragma as ::core::ffi::c_int == false_0
    {
        if cur != lexbor_array_obj_length(&raw mut (*em).result) {
            lexbor_array_obj_pop(&raw mut (*em).result);
        }
    }
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_encoding_content(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut name_end: *mut *const lxb_char_t,
) -> *const lxb_char_t {
    let mut current_block: u64;
    let mut name: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    loop {
        if data.offset(7 as ::core::ffi::c_int as isize) < end {
            if lexbor_str_data_ncasecmp(
                b"charset\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                data,
                7 as size_t,
            ) {
                data = lxb_html_encoding_skip_spaces(
                    data.offset(7 as ::core::ffi::c_int as isize),
                    end,
                );
                if data >= end {
                    return ::core::ptr::null::<lxb_char_t>();
                }
                if *data as ::core::ffi::c_int != '=' as i32 {
                    continue;
                }
                data = lxb_html_encoding_skip_spaces(
                    data.offset(1 as ::core::ffi::c_int as isize),
                    end,
                );
                if data >= end {
                    return ::core::ptr::null::<lxb_char_t>();
                }
                break;
            } else {
                data = data.offset(1);
            }
        } else {
            return ::core::ptr::null::<lxb_char_t>()
        }
    }
    if *data as ::core::ffi::c_int == '\'' as i32
        || *data as ::core::ffi::c_int == '"' as i32
    {
        let fresh4 = data;
        data = data.offset(1);
        *name_end = fresh4;
        name = data;
        loop {
            if !(data < end) {
                current_block = 6057473163062296781;
                break;
            }
            if *data as ::core::ffi::c_int == **name_end as ::core::ffi::c_int {
                *name_end = data;
                current_block = 11124115995172347737;
                break;
            } else {
                data = data.offset(1);
            }
        }
        match current_block {
            11124115995172347737 => {}
            _ => return ::core::ptr::null::<lxb_char_t>(),
        }
    } else {
        name = data;
        *name_end = data;
        loop {
            if !(data < end) {
                current_block = 15125582407903384992;
                break;
            }
            match *data as ::core::ffi::c_int {
                59 | 9 | 10 | 12 | 13 | 32 => {
                    current_block = 11124115995172347737;
                    break;
                }
                34 | 39 => return ::core::ptr::null::<lxb_char_t>(),
                _ => {
                    data = data.offset(1);
                }
            }
        }
        match current_block {
            11124115995172347737 => {}
            _ => {
                if data == name {
                    return ::core::ptr::null::<lxb_char_t>();
                }
            }
        }
    }
    *name_end = data;
    return name;
}
unsafe extern "C" fn lxb_html_get_attribute(
    mut data: *const lxb_char_t,
    mut end: *const lxb_char_t,
    mut name: *mut *const lxb_char_t,
    mut name_end: *mut *const lxb_char_t,
    mut value: *mut *const lxb_char_t,
    mut value_end: *mut *const lxb_char_t,
) -> *const lxb_char_t {
    let mut current_block: u64;
    let mut ch: lxb_char_t = 0;
    *name = ::core::ptr::null::<lxb_char_t>();
    *value = ::core::ptr::null::<lxb_char_t>();
    loop {
        if !(data < end) {
            current_block = 7351195479953500246;
            break;
        }
        match *data as ::core::ffi::c_int {
            9 | 10 | 12 | 13 | 32 | 47 => {
                data = data.offset(1);
            }
            62 => return data.offset(1 as ::core::ffi::c_int as isize),
            _ => {
                current_block = 17275380885039113913;
                break;
            }
        }
    }
    match current_block {
        7351195479953500246 => {
            if data == end {
                return data;
            }
        }
        _ => {}
    }
    *name = data;
    loop {
        if !(data < end) {
            current_block = 2668756484064249700;
            break;
        }
        match *data as ::core::ffi::c_int {
            9 | 10 | 12 | 13 | 32 => {
                *name_end = data;
                data = data.offset(1);
                current_block = 10731533368152922004;
                break;
            }
            47 | 62 => {
                *name_end = data;
                return data;
            }
            61 => {
                if php_zend_type_core::ptr_is_present((*name).is_null()) {
                    let fresh1 = data;
                    data = data.offset(1);
                    *name_end = fresh1;
                    current_block = 16713481354925205346;
                    break;
                }
            }
            _ => {}
        }
        data = data.offset(1);
    }
    match current_block {
        2668756484064249700 => {
            *name_end = data;
            current_block = 10731533368152922004;
        }
        _ => {}
    }
    match current_block {
        10731533368152922004 => {
            data = lxb_html_encoding_skip_spaces(data, end);
            if data == end {
                return data;
            }
            if *data as ::core::ffi::c_int != '=' as i32 {
                return data;
            }
            data = data.offset(1 as ::core::ffi::c_int as isize);
        }
        _ => {}
    }
    data = lxb_html_encoding_skip_spaces(data, end);
    if data == end {
        return data;
    }
    match *data as ::core::ffi::c_int {
        34 | 39 => {
            let fresh2 = data;
            data = data.offset(1);
            ch = *fresh2;
            if data == end {
                return data;
            }
            *value = data;
            loop {
                if *data as ::core::ffi::c_int == ch as ::core::ffi::c_int {
                    *value_end = data;
                    return data.offset(1 as ::core::ffi::c_int as isize);
                }
                data = data.offset(1);
                if !(data < end) {
                    break;
                }
            }
            *value = ::core::ptr::null::<lxb_char_t>();
            return data;
        }
        62 => return data,
        _ => {
            let fresh3 = data;
            data = data.offset(1);
            *value = fresh3;
        }
    }
    while data < end {
        match *data as ::core::ffi::c_int {
            9 | 10 | 12 | 13 | 32 | 62 => {
                *value_end = data;
                return data;
            }
            _ => {}
        }
        data = data.offset(1);
    }
    *value = ::core::ptr::null::<lxb_char_t>();
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_encoding_create_noi() -> *mut lxb_html_encoding_t {
    return lxb_html_encoding_create();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_encoding_clean_noi(mut em: *mut lxb_html_encoding_t) {
    lxb_html_encoding_clean(em);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_encoding_meta_entry_noi(
    mut em: *mut lxb_html_encoding_t,
    mut idx: size_t,
) -> *mut lxb_html_encoding_entry_t {
    return lxb_html_encoding_meta_entry(em, idx);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_encoding_meta_length_noi(
    mut em: *mut lxb_html_encoding_t,
) -> size_t {
    return lxb_html_encoding_meta_length(em);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_html_encoding_meta_result_noi(
    mut em: *mut lxb_html_encoding_t,
) -> *mut lexbor_array_obj_t {
    return lxb_html_encoding_meta_result(em);
}
unsafe extern "C" fn run_static_initializers() {
    lxb_html_encoding_utf_16le = lexbor_str_t {
        data: b"UTF-16LE\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    lxb_html_encoding_utf_16be = lexbor_str_t {
        data: b"UTF-16BE\0" as *const u8 as *const ::core::ffi::c_char
            as *mut lxb_char_t,
        length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    };
    lxb_html_encoding_names = [
        lxb_html_encoding_name_t {
            alias: lexbor_str_t {
                data: b"unicodefffe\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            name: lexbor_str_t {
                data: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
        },
        lxb_html_encoding_name_t {
            alias: lexbor_str_t {
                data: b"utf-16be\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            name: lexbor_str_t {
                data: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
        },
        lxb_html_encoding_name_t {
            alias: lexbor_str_t {
                data: b"csunicode\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            name: lexbor_str_t {
                data: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
        },
        lxb_html_encoding_name_t {
            alias: lexbor_str_t {
                data: b"iso-10646-ucs-2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            name: lexbor_str_t {
                data: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
        },
        lxb_html_encoding_name_t {
            alias: lexbor_str_t {
                data: b"ucs-2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            name: lexbor_str_t {
                data: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
        },
        lxb_html_encoding_name_t {
            alias: lexbor_str_t {
                data: b"unicode\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            name: lexbor_str_t {
                data: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
        },
        lxb_html_encoding_name_t {
            alias: lexbor_str_t {
                data: b"unicodefeff\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            name: lexbor_str_t {
                data: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
        },
        lxb_html_encoding_name_t {
            alias: lexbor_str_t {
                data: b"utf-16\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            name: lexbor_str_t {
                data: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
        },
        lxb_html_encoding_name_t {
            alias: lexbor_str_t {
                data: b"utf-16le\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            name: lexbor_str_t {
                data: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
        },
        lxb_html_encoding_name_t {
            alias: lexbor_str_t {
                data: b"x-user-defined\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
            name: lexbor_str_t {
                data: b"windows-1252\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut lxb_char_t,
                length: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                    .wrapping_sub(1 as size_t),
            },
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
