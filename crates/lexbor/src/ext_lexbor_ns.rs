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
    static mut lexbor_hash_insert_lower: *const lexbor_hash_insert_t;
    static mut lexbor_hash_search_lower: *const lexbor_hash_search_t;
    fn lexbor_hash_insert(
        hash: *mut lexbor_hash_t,
        insert: *const lexbor_hash_insert_t,
        key: *const lxb_char_t,
        length: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_hash_search(
        hash: *mut lexbor_hash_t,
        search: *const lexbor_hash_search_t,
        key: *const lxb_char_t,
        length: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type uintptr_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_shs_entry_t {
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_void,
    pub key_len: size_t,
    pub next: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem_chunk {
    pub data: *mut uint8_t,
    pub length: size_t,
    pub size: size_t,
    pub next: *mut lexbor_mem_chunk_t,
    pub prev: *mut lexbor_mem_chunk_t,
}
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem {
    pub chunk: *mut lexbor_mem_chunk_t,
    pub chunk_first: *mut lexbor_mem_chunk_t,
    pub chunk_min_size: size_t,
    pub chunk_length: size_t,
}
pub type lexbor_mem_t = lexbor_mem;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_t {
    pub list: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_dobject_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_array_t,
    pub allocated: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst_entry {
    pub value: *mut ::core::ffi::c_void,
    pub right: *mut lexbor_bst_entry_t,
    pub left: *mut lexbor_bst_entry_t,
    pub next: *mut lexbor_bst_entry_t,
    pub parent: *mut lexbor_bst_entry_t,
    pub size: size_t,
}
pub type lexbor_bst_entry_t = lexbor_bst_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst {
    pub dobject: *mut lexbor_dobject_t,
    pub root: *mut lexbor_bst_entry_t,
    pub tree_length: size_t,
}
pub type lexbor_bst_t = lexbor_bst;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mraw_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_bst_t,
    pub ref_count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash_search {
    pub hash: lexbor_hash_id_f,
    pub cmp: lexbor_hash_cmp_f,
}
pub type lexbor_hash_cmp_f = Option<
    unsafe extern "C" fn(*const lxb_char_t, *const lxb_char_t, size_t) -> bool,
>;
pub type lexbor_hash_id_f = Option<
    unsafe extern "C" fn(*const lxb_char_t, size_t) -> uint32_t,
>;
pub type lexbor_hash_search_t = lexbor_hash_search;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash_insert {
    pub hash: lexbor_hash_id_f,
    pub cmp: lexbor_hash_cmp_f,
    pub copy: lexbor_hash_copy_f,
}
pub type lexbor_hash_copy_f = Option<
    unsafe extern "C" fn(
        *mut lexbor_hash_t,
        *mut lexbor_hash_entry_t,
        *const lxb_char_t,
        size_t,
    ) -> lxb_status_t,
>;
pub type lexbor_hash_entry_t = lexbor_hash_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash_entry {
    pub u: C2RustUnnamed,
    pub length: size_t,
    pub next: *mut lexbor_hash_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub long_str: *mut lxb_char_t,
    pub short_str: [lxb_char_t; 17],
}
pub type lexbor_hash_t = lexbor_hash;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_hash {
    pub entries: *mut lexbor_dobject_t,
    pub mraw: *mut lexbor_mraw_t,
    pub table: *mut *mut lexbor_hash_entry_t,
    pub table_size: size_t,
    pub struct_size: size_t,
}
pub type lexbor_hash_insert_t = lexbor_hash_insert;
pub type lxb_ns_id_t = uintptr_t;
pub type lxb_ns_prefix_id_t = uintptr_t;
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const LXB_NS__LAST_ENTRY: C2RustUnnamed_0 = 8;
pub const LXB_NS_XMLNS: C2RustUnnamed_0 = 7;
pub const LXB_NS_XML: C2RustUnnamed_0 = 6;
pub const LXB_NS_XLINK: C2RustUnnamed_0 = 5;
pub const LXB_NS_SVG: C2RustUnnamed_0 = 4;
pub const LXB_NS_MATH: C2RustUnnamed_0 = 3;
pub const LXB_NS_HTML: C2RustUnnamed_0 = 2;
pub const LXB_NS__ANY: C2RustUnnamed_0 = 1;
pub const LXB_NS__UNDEF: C2RustUnnamed_0 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_ns_data_t {
    pub entry: lexbor_hash_entry_t,
    pub ns_id: lxb_ns_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_ns_prefix_data_t {
    pub entry: lexbor_hash_entry_t,
    pub prefix_id: lxb_ns_prefix_id_t,
    pub ref_count: size_t,
    pub read_only: bool,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const LEXBOR_HASH_SHORT_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_hash_entry_str(
    mut entry: *const lexbor_hash_entry_t,
) -> *mut lxb_char_t {
    if (*entry).length <= LEXBOR_HASH_SHORT_SIZE as size_t {
        return &raw const (*entry).u.short_str as *const lxb_char_t as *mut lxb_char_t;
    }
    return (*entry).u.long_str;
}
static mut lxb_ns_res_data: [lxb_ns_data_t; 8] = unsafe {
    [
        lxb_ns_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 0 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            ns_id: LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 0 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            ns_id: LXB_NS__ANY as ::core::ffi::c_int as lxb_ns_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    long_str: b"http://www.w3.org/1999/xhtml\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t,
                },
                length: 28 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            ns_id: LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    long_str: b"http://www.w3.org/1998/Math/MathML\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t,
                },
                length: 34 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            ns_id: LXB_NS_MATH as ::core::ffi::c_int as lxb_ns_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    long_str: b"http://www.w3.org/2000/svg\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t,
                },
                length: 26 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            ns_id: LXB_NS_SVG as ::core::ffi::c_int as lxb_ns_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    long_str: b"http://www.w3.org/1999/xlink\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t,
                },
                length: 28 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            ns_id: LXB_NS_XLINK as ::core::ffi::c_int as lxb_ns_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    long_str: b"http://www.w3.org/XML/1998/namespace\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t,
                },
                length: 36 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            ns_id: LXB_NS_XML as ::core::ffi::c_int as lxb_ns_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    long_str: b"http://www.w3.org/2000/xmlns/\0" as *const u8
                        as *const ::core::ffi::c_char as *mut lxb_char_t,
                },
                length: 29 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            ns_id: LXB_NS_XMLNS as ::core::ffi::c_int as lxb_ns_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
    ]
};
static mut lxb_ns_prefix_res_data: [lxb_ns_prefix_data_t; 8] = unsafe {
    [
        lxb_ns_prefix_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"#undef\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 6 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            prefix_id: LXB_NS__UNDEF as ::core::ffi::c_int as lxb_ns_prefix_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_prefix_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"#any\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            prefix_id: LXB_NS__ANY as ::core::ffi::c_int as lxb_ns_prefix_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_prefix_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"html\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            prefix_id: LXB_NS_HTML as ::core::ffi::c_int as lxb_ns_prefix_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_prefix_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"math\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 4 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            prefix_id: LXB_NS_MATH as ::core::ffi::c_int as lxb_ns_prefix_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_prefix_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"svg\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            prefix_id: LXB_NS_SVG as ::core::ffi::c_int as lxb_ns_prefix_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_prefix_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"xlink\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            prefix_id: LXB_NS_XLINK as ::core::ffi::c_int as lxb_ns_prefix_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_prefix_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"xml\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 3 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            prefix_id: LXB_NS_XML as ::core::ffi::c_int as lxb_ns_prefix_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
        lxb_ns_prefix_data_t {
            entry: lexbor_hash_entry {
                u: C2RustUnnamed {
                    short_str: ::core::mem::transmute::<
                        [u8; 17],
                        [lxb_char_t; 17],
                    >(*b"xmlns\0\0\0\0\0\0\0\0\0\0\0\0"),
                },
                length: 5 as size_t,
                next: ::core::ptr::null::<lexbor_hash_entry_t>()
                    as *mut lexbor_hash_entry_t,
            },
            prefix_id: LXB_NS_XMLNS as ::core::ffi::c_int as lxb_ns_prefix_id_t,
            ref_count: 1 as size_t,
            read_only: true_0 != 0,
        },
    ]
};
static mut lxb_ns_res_shs_data: [lexbor_shs_entry_t; 29] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 29];
static mut lxb_ns_res_shs_link_data: [lexbor_shs_entry_t; 23] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 23];
#[no_mangle]
pub unsafe extern "C" fn lxb_ns_append(
    mut hash: *mut lexbor_hash_t,
    mut link: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_ns_data_t {
    let mut data: *mut lxb_ns_data_t = ::core::ptr::null_mut::<lxb_ns_data_t>();
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    if php_zend_type_core::ptr_is_absent(link.is_null()) || php_zend_type_core::value_is_zero(length) {
        return ::core::ptr::null::<lxb_ns_data_t>();
    }
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_ns_res_shs_link_data as *const lexbor_shs_entry_t,
        link,
        length,
    );
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        return (*entry).value as *const lxb_ns_data_t;
    }
    data = lexbor_hash_insert(hash, lexbor_hash_insert_lower, link, length)
        as *mut lxb_ns_data_t;
    if data as lxb_ns_id_t <= LXB_NS__LAST_ENTRY as ::core::ffi::c_int as lxb_ns_id_t {
        return ::core::ptr::null::<lxb_ns_data_t>();
    }
    (*data).ns_id = data as lxb_ns_id_t;
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_ns_by_id(
    mut hash: *mut lexbor_hash_t,
    mut ns_id: lxb_ns_id_t,
    mut length: *mut size_t,
) -> *const lxb_char_t {
    let mut data: *const lxb_ns_data_t = ::core::ptr::null::<lxb_ns_data_t>();
    data = lxb_ns_data_by_id(hash, ns_id);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        if php_zend_type_core::ptr_is_present(length.is_null()) {
            *length = 0 as size_t;
        }
        return ::core::ptr::null::<lxb_char_t>();
    }
    if php_zend_type_core::ptr_is_present(length.is_null()) {
        *length = (*data).entry.length;
    }
    return lexbor_hash_entry_str(&raw const (*data).entry);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_ns_data_by_id(
    mut hash: *mut lexbor_hash_t,
    mut ns_id: lxb_ns_id_t,
) -> *const lxb_ns_data_t {
    if ns_id >= LXB_NS__LAST_ENTRY as ::core::ffi::c_int as lxb_ns_id_t {
        if ns_id == LXB_NS__LAST_ENTRY as ::core::ffi::c_int as lxb_ns_id_t {
            return ::core::ptr::null::<lxb_ns_data_t>();
        }
        return ns_id as *const lxb_ns_data_t;
    }
    return (&raw const lxb_ns_res_data as *const lxb_ns_data_t).offset(ns_id as isize)
        as *const lxb_ns_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_ns_data_by_link(
    mut hash: *mut lexbor_hash_t,
    mut link: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_ns_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    if php_zend_type_core::ptr_is_absent(link.is_null()) || php_zend_type_core::value_is_zero(length) {
        return ::core::ptr::null::<lxb_ns_data_t>();
    }
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_ns_res_shs_link_data as *const lexbor_shs_entry_t,
        link,
        length,
    );
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        return (*entry).value as *const lxb_ns_data_t;
    }
    return lexbor_hash_search(hash, lexbor_hash_search_lower, link, length)
        as *const lxb_ns_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_ns_prefix_append(
    mut hash: *mut lexbor_hash_t,
    mut prefix: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_ns_prefix_data_t {
    let mut data: *mut lxb_ns_prefix_data_t = ::core::ptr::null_mut::<
        lxb_ns_prefix_data_t,
    >();
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    if php_zend_type_core::ptr_is_absent(prefix.is_null()) || php_zend_type_core::value_is_zero(length) {
        return ::core::ptr::null::<lxb_ns_prefix_data_t>();
    }
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_ns_res_shs_data as *const lexbor_shs_entry_t,
        prefix,
        length,
    );
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        return (*entry).value as *const lxb_ns_prefix_data_t;
    }
    data = lexbor_hash_insert(hash, lexbor_hash_insert_lower, prefix, length)
        as *mut lxb_ns_prefix_data_t;
    if data as lxb_ns_prefix_id_t
        <= LXB_NS__LAST_ENTRY as ::core::ffi::c_int as lxb_ns_prefix_id_t
    {
        return ::core::ptr::null::<lxb_ns_prefix_data_t>();
    }
    (*data).prefix_id = data as lxb_ns_prefix_id_t;
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_ns_prefix_data_by_id(
    mut hash: *mut lexbor_hash_t,
    mut prefix_id: lxb_ns_prefix_id_t,
) -> *const lxb_ns_prefix_data_t {
    if prefix_id >= LXB_NS__LAST_ENTRY as ::core::ffi::c_int as lxb_ns_prefix_id_t {
        if prefix_id == LXB_NS__LAST_ENTRY as ::core::ffi::c_int as lxb_ns_prefix_id_t {
            return ::core::ptr::null::<lxb_ns_prefix_data_t>();
        }
        return prefix_id as *const lxb_ns_prefix_data_t;
    }
    return (&raw const lxb_ns_prefix_res_data as *const lxb_ns_prefix_data_t)
        .offset(prefix_id as isize) as *const lxb_ns_prefix_data_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_ns_prefix_data_by_name(
    mut hash: *mut lexbor_hash_t,
    mut prefix: *const lxb_char_t,
    mut length: size_t,
) -> *const lxb_ns_prefix_data_t {
    let mut entry: *const lexbor_shs_entry_t = ::core::ptr::null::<lexbor_shs_entry_t>();
    if php_zend_type_core::ptr_is_absent(prefix.is_null()) || php_zend_type_core::value_is_zero(length) {
        return ::core::ptr::null::<lxb_ns_prefix_data_t>();
    }
    entry = lexbor_shs_entry_get_lower_static(
        &raw const lxb_ns_res_shs_data as *const lexbor_shs_entry_t,
        prefix,
        length,
    );
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        return (*entry).value as *const lxb_ns_prefix_data_t;
    }
    return lexbor_hash_search(hash, lexbor_hash_search_lower, prefix, length)
        as *const lxb_ns_prefix_data_t;
}
unsafe extern "C" fn run_static_initializers() {
    lxb_ns_res_shs_link_data = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 22 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"http://www.w3.org/1999/xhtml\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_res_data as *const lxb_ns_data_t)
                .offset(2 as ::core::ffi::c_int as isize) as *const lxb_ns_data_t
                as *mut ::core::ffi::c_void,
            key_len: 28 as size_t,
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
            key: b"http://www.w3.org/2000/xmlns/\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_res_data as *const lxb_ns_data_t)
                .offset(7 as ::core::ffi::c_int as isize) as *const lxb_ns_data_t
                as *mut ::core::ffi::c_void,
            key_len: 29 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"http://www.w3.org/1998/math/mathml\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_res_data as *const lxb_ns_data_t)
                .offset(3 as ::core::ffi::c_int as isize) as *const lxb_ns_data_t
                as *mut ::core::ffi::c_void,
            key_len: 34 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"http://www.w3.org/1999/xlink\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_res_data as *const lxb_ns_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_ns_data_t
                as *mut ::core::ffi::c_void,
            key_len: 28 as size_t,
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
            key: b"#any\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_res_data as *const lxb_ns_data_t)
                .offset(1 as ::core::ffi::c_int as isize) as *const lxb_ns_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"http://www.w3.org/2000/svg\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_res_data as *const lxb_ns_data_t)
                .offset(4 as ::core::ffi::c_int as isize) as *const lxb_ns_data_t
                as *mut ::core::ffi::c_void,
            key_len: 26 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"#undef\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_res_data as *const lxb_ns_data_t)
                .offset(0 as ::core::ffi::c_int as isize) as *const lxb_ns_data_t
                as *mut ::core::ffi::c_void,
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
            key: b"http://www.w3.org/xml/1998/namespace\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_res_data as *const lxb_ns_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_ns_data_t
                as *mut ::core::ffi::c_void,
            key_len: 36 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 0 as size_t,
            next: 0 as size_t,
        },
    ];
    lxb_ns_res_shs_data = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 28 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"html\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_prefix_res_data as *const lxb_ns_prefix_data_t)
                .offset(2 as ::core::ffi::c_int as isize) as *const lxb_ns_prefix_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"xmlns\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_prefix_res_data as *const lxb_ns_prefix_data_t)
                .offset(7 as ::core::ffi::c_int as isize) as *const lxb_ns_prefix_data_t
                as *mut ::core::ffi::c_void,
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
            key: b"svg\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_prefix_res_data as *const lxb_ns_prefix_data_t)
                .offset(4 as ::core::ffi::c_int as isize) as *const lxb_ns_prefix_data_t
                as *mut ::core::ffi::c_void,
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
            key: b"math\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_prefix_res_data as *const lxb_ns_prefix_data_t)
                .offset(3 as ::core::ffi::c_int as isize) as *const lxb_ns_prefix_data_t
                as *mut ::core::ffi::c_void,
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
            key: b"#undef\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_prefix_res_data as *const lxb_ns_prefix_data_t)
                .offset(0 as ::core::ffi::c_int as isize) as *const lxb_ns_prefix_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"xlink\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_prefix_res_data as *const lxb_ns_prefix_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_ns_prefix_data_t
                as *mut ::core::ffi::c_void,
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
            key: b"#any\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_prefix_res_data as *const lxb_ns_prefix_data_t)
                .offset(1 as ::core::ffi::c_int as isize) as *const lxb_ns_prefix_data_t
                as *mut ::core::ffi::c_void,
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
            key: b"xml\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_ns_prefix_res_data as *const lxb_ns_prefix_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_ns_prefix_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
