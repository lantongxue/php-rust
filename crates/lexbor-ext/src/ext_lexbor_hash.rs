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
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_dobject_create() -> *mut lexbor_dobject_t;
    fn lexbor_dobject_init(
        dobject: *mut lexbor_dobject_t,
        chunk_size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_dobject_clean(dobject: *mut lexbor_dobject_t);
    fn lexbor_dobject_destroy(
        dobject: *mut lexbor_dobject_t,
        destroy_self: bool,
    ) -> *mut lexbor_dobject_t;
    fn lexbor_dobject_calloc(dobject: *mut lexbor_dobject_t) -> *mut ::core::ffi::c_void;
    fn lexbor_dobject_free(
        dobject: *mut lexbor_dobject_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_create() -> *mut lexbor_mraw_t;
    fn lexbor_mraw_init(mraw: *mut lexbor_mraw_t, chunk_size: size_t) -> lxb_status_t;
    fn lexbor_mraw_clean(mraw: *mut lexbor_mraw_t);
    fn lexbor_mraw_destroy(
        mraw: *mut lexbor_mraw_t,
        destroy_self: bool,
    ) -> *mut lexbor_mraw_t;
    fn lexbor_mraw_alloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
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
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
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
    pub u: C2RustUnnamed_0,
    pub length: size_t,
    pub next: *mut lexbor_hash_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const LEXBOR_HASH_SHORT_SIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const LEXBOR_HASH_TABLE_MIN_SIZE: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_hash_entry_str(
    mut entry: *const lexbor_hash_entry_t,
) -> *mut lxb_char_t {
    if (*entry).length <= LEXBOR_HASH_SHORT_SIZE as size_t {
        return &raw const (*entry).u.short_str as *const lxb_char_t as *mut lxb_char_t;
    }
    return (*entry).u.long_str;
}
#[no_mangle]
pub static mut lexbor_hash_insert_var: lexbor_hash_insert_t = unsafe {
    lexbor_hash_insert {
        hash: Some(
            lexbor_hash_make_id
                as unsafe extern "C" fn(*const lxb_char_t, size_t) -> uint32_t,
        ),
        cmp: Some(
            lexbor_str_data_ncmp
                as unsafe extern "C" fn(
                    *const lxb_char_t,
                    *const lxb_char_t,
                    size_t,
                ) -> bool,
        ),
        copy: Some(
            lexbor_hash_copy
                as unsafe extern "C" fn(
                    *mut lexbor_hash_t,
                    *mut lexbor_hash_entry_t,
                    *const lxb_char_t,
                    size_t,
                ) -> lxb_status_t,
        ),
    }
};
#[no_mangle]
pub static mut lexbor_hash_insert_lower_var: lexbor_hash_insert_t = unsafe {
    lexbor_hash_insert {
        hash: Some(
            lexbor_hash_make_id_lower
                as unsafe extern "C" fn(*const lxb_char_t, size_t) -> uint32_t,
        ),
        cmp: Some(
            lexbor_str_data_nlocmp_right
                as unsafe extern "C" fn(
                    *const lxb_char_t,
                    *const lxb_char_t,
                    size_t,
                ) -> bool,
        ),
        copy: Some(
            lexbor_hash_copy_lower
                as unsafe extern "C" fn(
                    *mut lexbor_hash_t,
                    *mut lexbor_hash_entry_t,
                    *const lxb_char_t,
                    size_t,
                ) -> lxb_status_t,
        ),
    }
};
#[no_mangle]
pub static mut lexbor_hash_insert_upper_var: lexbor_hash_insert_t = unsafe {
    lexbor_hash_insert {
        hash: Some(
            lexbor_hash_make_id_upper
                as unsafe extern "C" fn(*const lxb_char_t, size_t) -> uint32_t,
        ),
        cmp: Some(
            lexbor_str_data_nupcmp_right
                as unsafe extern "C" fn(
                    *const lxb_char_t,
                    *const lxb_char_t,
                    size_t,
                ) -> bool,
        ),
        copy: Some(
            lexbor_hash_copy_upper
                as unsafe extern "C" fn(
                    *mut lexbor_hash_t,
                    *mut lexbor_hash_entry_t,
                    *const lxb_char_t,
                    size_t,
                ) -> lxb_status_t,
        ),
    }
};
#[no_mangle]
pub static mut lexbor_hash_insert_raw: *const lexbor_hash_insert_t = unsafe {
    &raw const lexbor_hash_insert_var
};
#[no_mangle]
pub static mut lexbor_hash_insert_lower: *const lexbor_hash_insert_t = unsafe {
    &raw const lexbor_hash_insert_lower_var
};
#[no_mangle]
pub static mut lexbor_hash_insert_upper: *const lexbor_hash_insert_t = unsafe {
    &raw const lexbor_hash_insert_upper_var
};
#[no_mangle]
pub static mut lexbor_hash_search_var: lexbor_hash_search_t = unsafe {
    lexbor_hash_search {
        hash: Some(
            lexbor_hash_make_id
                as unsafe extern "C" fn(*const lxb_char_t, size_t) -> uint32_t,
        ),
        cmp: Some(
            lexbor_str_data_ncmp
                as unsafe extern "C" fn(
                    *const lxb_char_t,
                    *const lxb_char_t,
                    size_t,
                ) -> bool,
        ),
    }
};
#[no_mangle]
pub static mut lexbor_hash_search_lower_var: lexbor_hash_search_t = unsafe {
    lexbor_hash_search {
        hash: Some(
            lexbor_hash_make_id_lower
                as unsafe extern "C" fn(*const lxb_char_t, size_t) -> uint32_t,
        ),
        cmp: Some(
            lexbor_str_data_nlocmp_right
                as unsafe extern "C" fn(
                    *const lxb_char_t,
                    *const lxb_char_t,
                    size_t,
                ) -> bool,
        ),
    }
};
#[no_mangle]
pub static mut lexbor_hash_search_upper_var: lexbor_hash_search_t = unsafe {
    lexbor_hash_search {
        hash: Some(
            lexbor_hash_make_id_upper
                as unsafe extern "C" fn(*const lxb_char_t, size_t) -> uint32_t,
        ),
        cmp: Some(
            lexbor_str_data_nupcmp_right
                as unsafe extern "C" fn(
                    *const lxb_char_t,
                    *const lxb_char_t,
                    size_t,
                ) -> bool,
        ),
    }
};
#[no_mangle]
pub static mut lexbor_hash_search_raw: *const lexbor_hash_search_t = unsafe {
    &raw const lexbor_hash_search_var
};
#[no_mangle]
pub static mut lexbor_hash_search_lower: *const lexbor_hash_search_t = unsafe {
    &raw const lexbor_hash_search_lower_var
};
#[no_mangle]
pub static mut lexbor_hash_search_upper: *const lexbor_hash_search_t = unsafe {
    &raw const lexbor_hash_search_upper_var
};
#[inline]
unsafe extern "C" fn lexbor_hash_table_create(
    mut hash: *mut lexbor_hash_t,
) -> *mut *mut lexbor_hash_entry_t {
    return lexbor_calloc(
        (*hash).table_size,
        ::core::mem::size_of::<*mut lexbor_hash_entry_t>() as size_t,
    ) as *mut *mut lexbor_hash_entry_t;
}
#[inline]
unsafe extern "C" fn lexbor_hash_table_clean(mut hash: *mut lexbor_hash_t) {
    memset(
        (*hash).table as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<*mut lexbor_hash_t>() as size_t)
            .wrapping_mul((*hash).table_size),
    );
}
#[inline]
unsafe extern "C" fn lexbor_hash_table_destroy(
    mut hash: *mut lexbor_hash_t,
) -> *mut *mut lexbor_hash_entry_t {
    if php_zend_type_core::ptr_is_present((*hash).table.is_null()) {
        return lexbor_free((*hash).table as *mut ::core::ffi::c_void)
            as *mut *mut lexbor_hash_entry_t;
    }
    return ::core::ptr::null_mut::<*mut lexbor_hash_entry_t>();
}
#[inline]
unsafe extern "C" fn _lexbor_hash_entry_create(
    mut hash: *mut lexbor_hash_t,
    copy_func: lexbor_hash_copy_f,
    mut key: *const lxb_char_t,
    mut length: size_t,
) -> *mut lexbor_hash_entry_t {
    let mut entry: *mut lexbor_hash_entry_t = lexbor_dobject_calloc((*hash).entries)
        as *mut lexbor_hash_entry_t;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return ::core::ptr::null_mut::<lexbor_hash_entry_t>();
    }
    (*entry).length = length;
    if copy_func.expect("non-null function pointer")(hash, entry, key, length)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        lexbor_dobject_free((*hash).entries, entry as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<lexbor_hash_entry_t>();
    }
    return entry;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_create() -> *mut lexbor_hash_t {
    return lexbor_calloc(1 as size_t, ::core::mem::size_of::<lexbor_hash_t>() as size_t)
        as *mut lexbor_hash_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_init(
    mut hash: *mut lexbor_hash_t,
    mut table_size: size_t,
    mut struct_size: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    let mut chunk_size: size_t = 0;
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    if table_size < LEXBOR_HASH_TABLE_MIN_SIZE as size_t {
        table_size = LEXBOR_HASH_TABLE_MIN_SIZE as size_t;
    }
    chunk_size = table_size.wrapping_div(2 as size_t);
    (*hash).table_size = table_size;
    (*hash).entries = lexbor_dobject_create();
    status = lexbor_dobject_init((*hash).entries, chunk_size, struct_size);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*hash).mraw = lexbor_mraw_create();
    status = lexbor_mraw_init((*hash).mraw, chunk_size.wrapping_mul(12 as size_t));
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*hash).table = lexbor_hash_table_create(hash);
    if php_zend_type_core::ptr_is_absent((*hash).table.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*hash).struct_size = struct_size;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_clean(mut hash: *mut lexbor_hash_t) {
    lexbor_dobject_clean((*hash).entries);
    lexbor_mraw_clean((*hash).mraw);
    lexbor_hash_table_clean(hash);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_destroy(
    mut hash: *mut lexbor_hash_t,
    mut destroy_obj: bool,
) -> *mut lexbor_hash_t {
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return ::core::ptr::null_mut::<lexbor_hash_t>();
    }
    (*hash).entries = lexbor_dobject_destroy((*hash).entries, true_0 != 0);
    (*hash).mraw = lexbor_mraw_destroy((*hash).mraw, true_0 != 0);
    (*hash).table = lexbor_hash_table_destroy(hash);
    if destroy_obj {
        return lexbor_free(hash as *mut ::core::ffi::c_void) as *mut lexbor_hash_t;
    }
    return hash;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_insert(
    mut hash: *mut lexbor_hash_t,
    mut insert: *const lexbor_hash_insert_t,
    mut key: *const lxb_char_t,
    mut length: size_t,
) -> *mut ::core::ffi::c_void {
    let mut str: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut hash_id: uint32_t = 0;
    let mut table_idx: uint32_t = 0;
    let mut entry: *mut lexbor_hash_entry_t = ::core::ptr::null_mut::<
        lexbor_hash_entry_t,
    >();
    hash_id = (*insert).hash.expect("non-null function pointer")(key, length);
    table_idx = (hash_id as size_t).wrapping_rem((*hash).table_size) as uint32_t;
    entry = *(*hash).table.offset(table_idx as isize);
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        entry = _lexbor_hash_entry_create(hash, (*insert).copy, key, length);
        let ref mut fresh0 = *(*hash).table.offset(table_idx as isize);
        *fresh0 = entry;
        return entry as *mut ::core::ffi::c_void;
    }
    loop {
        str = lexbor_hash_entry_str(entry);
        if (*entry).length == length
            && (*insert).cmp.expect("non-null function pointer")(str, key, length)
                as ::core::ffi::c_int != 0
        {
            return entry as *mut ::core::ffi::c_void;
        }
        if php_zend_type_core::ptr_is_absent((*entry).next.is_null()) {
            break;
        }
        entry = (*entry).next;
    }
    (*entry).next = _lexbor_hash_entry_create(hash, (*insert).copy, key, length);
    return (*entry).next as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_insert_by_entry(
    mut hash: *mut lexbor_hash_t,
    mut entry: *mut lexbor_hash_entry_t,
    mut search: *const lexbor_hash_search_t,
    mut key: *const lxb_char_t,
    mut length: size_t,
) -> *mut ::core::ffi::c_void {
    let mut str: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut hash_id: uint32_t = 0;
    let mut table_idx: uint32_t = 0;
    let mut item: *mut lexbor_hash_entry_t = ::core::ptr::null_mut::<
        lexbor_hash_entry_t,
    >();
    hash_id = (*search).hash.expect("non-null function pointer")(key, length);
    table_idx = (hash_id as size_t).wrapping_rem((*hash).table_size) as uint32_t;
    item = *(*hash).table.offset(table_idx as isize);
    if php_zend_type_core::ptr_is_absent(item.is_null()) {
        let ref mut fresh1 = *(*hash).table.offset(table_idx as isize);
        *fresh1 = entry;
        return entry as *mut ::core::ffi::c_void;
    }
    loop {
        str = lexbor_hash_entry_str(item);
        if (*item).length == length
            && (*search).cmp.expect("non-null function pointer")(str, key, length)
                as ::core::ffi::c_int != 0
        {
            return item as *mut ::core::ffi::c_void;
        }
        if php_zend_type_core::ptr_is_absent((*item).next.is_null()) {
            break;
        }
        item = (*item).next;
    }
    (*item).next = entry;
    return entry as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_remove(
    mut hash: *mut lexbor_hash_t,
    mut search: *const lexbor_hash_search_t,
    mut key: *const lxb_char_t,
    mut length: size_t,
) {
    lexbor_hash_remove_by_hash_id(
        hash,
        (*search).hash.expect("non-null function pointer")(key, length),
        key,
        length,
        (*search).cmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_search(
    mut hash: *mut lexbor_hash_t,
    mut search: *const lexbor_hash_search_t,
    mut key: *const lxb_char_t,
    mut length: size_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_hash_search_by_hash_id(
        hash,
        (*search).hash.expect("non-null function pointer")(key, length),
        key,
        length,
        (*search).cmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_remove_by_hash_id(
    mut hash: *mut lexbor_hash_t,
    mut hash_id: uint32_t,
    mut key: *const lxb_char_t,
    mut length: size_t,
    cmp_func: lexbor_hash_cmp_f,
) {
    let mut table_idx: uint32_t = 0;
    let mut str: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut entry: *mut lexbor_hash_entry_t = ::core::ptr::null_mut::<
        lexbor_hash_entry_t,
    >();
    let mut prev: *mut lexbor_hash_entry_t = ::core::ptr::null_mut::<
        lexbor_hash_entry_t,
    >();
    table_idx = (hash_id as size_t).wrapping_rem((*hash).table_size) as uint32_t;
    entry = *(*hash).table.offset(table_idx as isize);
    prev = ::core::ptr::null_mut::<lexbor_hash_entry_t>();
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        str = lexbor_hash_entry_str(entry);
        if (*entry).length == length
            && cmp_func.expect("non-null function pointer")(str, key, length)
                as ::core::ffi::c_int != 0
        {
            if php_zend_type_core::ptr_is_absent(prev.is_null()) {
                let ref mut fresh2 = *(*hash).table.offset(table_idx as isize);
                *fresh2 = (*entry).next;
            } else {
                (*prev).next = (*entry).next;
            }
            if length > LEXBOR_HASH_SHORT_SIZE as size_t {
                lexbor_mraw_free(
                    (*hash).mraw,
                    (*entry).u.long_str as *mut ::core::ffi::c_void,
                );
            }
            lexbor_dobject_free((*hash).entries, entry as *mut ::core::ffi::c_void);
            return;
        }
        prev = entry;
        entry = (*entry).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_search_by_hash_id(
    mut hash: *mut lexbor_hash_t,
    mut hash_id: uint32_t,
    mut key: *const lxb_char_t,
    mut length: size_t,
    cmp_func: lexbor_hash_cmp_f,
) -> *mut ::core::ffi::c_void {
    let mut str: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut entry: *mut lexbor_hash_entry_t = ::core::ptr::null_mut::<
        lexbor_hash_entry_t,
    >();
    entry = *(*hash)
        .table
        .offset((hash_id as size_t).wrapping_rem((*hash).table_size) as isize);
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        str = lexbor_hash_entry_str(entry);
        if (*entry).length == length
            && cmp_func.expect("non-null function pointer")(str, key, length)
                as ::core::ffi::c_int != 0
        {
            return entry as *mut ::core::ffi::c_void;
        }
        entry = (*entry).next;
    }
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_make_id(
    mut key: *const lxb_char_t,
    mut length: size_t,
) -> uint32_t {
    let mut i: size_t = 0;
    let mut hash_id: uint32_t = 0;
    hash_id = 0 as uint32_t;
    i = hash_id as size_t;
    while i < length {
        hash_id = hash_id.wrapping_add(*key.offset(i as isize) as uint32_t);
        hash_id = hash_id.wrapping_add(hash_id << 10 as ::core::ffi::c_int);
        hash_id ^= hash_id >> 6 as ::core::ffi::c_int;
        i = i.wrapping_add(1);
    }
    hash_id = hash_id.wrapping_add(hash_id << 3 as ::core::ffi::c_int);
    hash_id ^= hash_id >> 11 as ::core::ffi::c_int;
    hash_id = hash_id.wrapping_add(hash_id << 15 as ::core::ffi::c_int);
    return hash_id;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_make_id_lower(
    mut key: *const lxb_char_t,
    mut length: size_t,
) -> uint32_t {
    let mut i: size_t = 0;
    let mut hash_id: uint32_t = 0;
    hash_id = 0 as uint32_t;
    i = hash_id as size_t;
    while i < length {
        hash_id = hash_id
            .wrapping_add(
                lexbor_str_res_map_lowercase[*key.offset(i as isize) as usize]
                    as uint32_t,
            );
        hash_id = hash_id.wrapping_add(hash_id << 10 as ::core::ffi::c_int);
        hash_id ^= hash_id >> 6 as ::core::ffi::c_int;
        i = i.wrapping_add(1);
    }
    hash_id = hash_id.wrapping_add(hash_id << 3 as ::core::ffi::c_int);
    hash_id ^= hash_id >> 11 as ::core::ffi::c_int;
    hash_id = hash_id.wrapping_add(hash_id << 15 as ::core::ffi::c_int);
    return hash_id;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_make_id_upper(
    mut key: *const lxb_char_t,
    mut length: size_t,
) -> uint32_t {
    let mut i: size_t = 0;
    let mut hash_id: uint32_t = 0;
    hash_id = 0 as uint32_t;
    i = hash_id as size_t;
    while i < length {
        hash_id = hash_id
            .wrapping_add(
                lexbor_str_res_map_uppercase[*key.offset(i as isize) as usize]
                    as uint32_t,
            );
        hash_id = hash_id.wrapping_add(hash_id << 10 as ::core::ffi::c_int);
        hash_id ^= hash_id >> 6 as ::core::ffi::c_int;
        i = i.wrapping_add(1);
    }
    hash_id = hash_id.wrapping_add(hash_id << 3 as ::core::ffi::c_int);
    hash_id ^= hash_id >> 11 as ::core::ffi::c_int;
    hash_id = hash_id.wrapping_add(hash_id << 15 as ::core::ffi::c_int);
    return hash_id;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_copy(
    mut hash: *mut lexbor_hash_t,
    mut entry: *mut lexbor_hash_entry_t,
    mut key: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut to: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    if length <= LEXBOR_HASH_SHORT_SIZE as size_t {
        to = &raw mut (*entry).u.short_str as *mut lxb_char_t;
    } else {
        (*entry).u.long_str = lexbor_mraw_alloc(
            (*hash).mraw,
            length.wrapping_add(1 as size_t),
        ) as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_absent((*entry).u.long_str.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        to = (*entry).u.long_str;
    }
    memcpy(to as *mut ::core::ffi::c_void, key as *const ::core::ffi::c_void, length);
    *to.offset(length as isize) = '\0' as i32 as lxb_char_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_copy_lower(
    mut hash: *mut lexbor_hash_t,
    mut entry: *mut lexbor_hash_entry_t,
    mut key: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut to: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    if length <= LEXBOR_HASH_SHORT_SIZE as size_t {
        to = &raw mut (*entry).u.short_str as *mut lxb_char_t;
    } else {
        (*entry).u.long_str = lexbor_mraw_alloc(
            (*hash).mraw,
            length.wrapping_add(1 as size_t),
        ) as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_absent((*entry).u.long_str.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        to = (*entry).u.long_str;
    }
    let mut i: size_t = 0 as size_t;
    while i < length {
        *to.offset(i as isize) = lexbor_str_res_map_lowercase[*key.offset(i as isize)
            as usize];
        i = i.wrapping_add(1);
    }
    *to.offset(length as isize) = '\0' as i32 as lxb_char_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_hash_copy_upper(
    mut hash: *mut lexbor_hash_t,
    mut entry: *mut lexbor_hash_entry_t,
    mut key: *const lxb_char_t,
    mut length: size_t,
) -> lxb_status_t {
    let mut to: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    if length <= LEXBOR_HASH_SHORT_SIZE as size_t {
        to = &raw mut (*entry).u.short_str as *mut lxb_char_t;
    } else {
        (*entry).u.long_str = lexbor_mraw_alloc(
            (*hash).mraw,
            length.wrapping_add(1 as size_t),
        ) as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_absent((*entry).u.long_str.is_null()) {
            return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int
                as lxb_status_t;
        }
        to = (*entry).u.long_str;
    }
    let mut i: size_t = 0 as size_t;
    while i < length {
        *to.offset(i as isize) = lexbor_str_res_map_uppercase[*key.offset(i as isize)
            as usize];
        i = i.wrapping_add(1);
    }
    *to.offset(length as isize) = '\0' as i32 as lxb_char_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
