extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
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
    fn lexbor_conv_int64_to_data(
        num: int64_t,
        buf: *mut lxb_char_t,
        len: size_t,
    ) -> size_t;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __int64_t = i64;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type lexbor_callback_f = Option<
    unsafe extern "C" fn(
        *const lxb_char_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_create() -> *mut lexbor_bst_t {
    return lexbor_calloc(1 as size_t, ::core::mem::size_of::<lexbor_bst_t>() as size_t)
        as *mut lexbor_bst_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_init(
    mut bst: *mut lexbor_bst_t,
    mut size: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent(bst.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::value_is_zero(size) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    (*bst).dobject = lexbor_dobject_create();
    status = lexbor_dobject_init(
        (*bst).dobject,
        size,
        ::core::mem::size_of::<lexbor_bst_entry_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    (*bst).root = ::core::ptr::null_mut::<lexbor_bst_entry_t>();
    (*bst).tree_length = 0 as size_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_clean(mut bst: *mut lexbor_bst_t) {
    if php_zend_type_core::ptr_is_present(bst.is_null()) {
        lexbor_dobject_clean((*bst).dobject);
        (*bst).root = ::core::ptr::null_mut::<lexbor_bst_entry_t>();
        (*bst).tree_length = 0 as size_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_destroy(
    mut bst: *mut lexbor_bst_t,
    mut self_destroy: bool,
) -> *mut lexbor_bst_t {
    if php_zend_type_core::ptr_is_absent(bst.is_null()) {
        return ::core::ptr::null_mut::<lexbor_bst_t>();
    }
    (*bst).dobject = lexbor_dobject_destroy((*bst).dobject, true_0 != 0);
    if self_destroy {
        return lexbor_free(bst as *mut ::core::ffi::c_void) as *mut lexbor_bst_t;
    }
    return bst;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_entry_make(
    mut bst: *mut lexbor_bst_t,
    mut size: size_t,
) -> *mut lexbor_bst_entry_t {
    let mut new_entry: *mut lexbor_bst_entry_t = lexbor_dobject_calloc((*bst).dobject)
        as *mut lexbor_bst_entry_t;
    if php_zend_type_core::ptr_is_absent(new_entry.is_null()) {
        return ::core::ptr::null_mut::<lexbor_bst_entry_t>();
    }
    (*new_entry).size = size;
    (*bst).tree_length = (*bst).tree_length.wrapping_add(1);
    return new_entry;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_insert(
    mut bst: *mut lexbor_bst_t,
    mut scope: *mut *mut lexbor_bst_entry_t,
    mut size: size_t,
    mut value: *mut ::core::ffi::c_void,
) -> *mut lexbor_bst_entry_t {
    let mut new_entry: *mut lexbor_bst_entry_t = ::core::ptr::null_mut::<
        lexbor_bst_entry_t,
    >();
    let mut entry: *mut lexbor_bst_entry_t = ::core::ptr::null_mut::<
        lexbor_bst_entry_t,
    >();
    new_entry = lexbor_dobject_calloc((*bst).dobject) as *mut lexbor_bst_entry_t;
    if php_zend_type_core::ptr_is_absent(new_entry.is_null()) {
        return ::core::ptr::null_mut::<lexbor_bst_entry_t>();
    }
    (*new_entry).size = size;
    (*new_entry).value = value;
    (*bst).tree_length = (*bst).tree_length.wrapping_add(1);
    if php_zend_type_core::ptr_is_absent((*scope).is_null()) {
        *scope = new_entry;
        return new_entry;
    }
    entry = *scope;
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        if size == (*entry).size {
            if php_zend_type_core::ptr_is_present((*entry).next.is_null()) {
                (*new_entry).next = (*entry).next;
            }
            (*entry).next = new_entry;
            (*new_entry).parent = (*entry).parent;
            return new_entry;
        } else if size > (*entry).size {
            if php_zend_type_core::ptr_is_absent((*entry).right.is_null()) {
                (*entry).right = new_entry;
                (*new_entry).parent = entry;
                return new_entry;
            }
            entry = (*entry).right;
        } else {
            if php_zend_type_core::ptr_is_absent((*entry).left.is_null()) {
                (*entry).left = new_entry;
                (*new_entry).parent = entry;
                return new_entry;
            }
            entry = (*entry).left;
        }
    }
    return ::core::ptr::null_mut::<lexbor_bst_entry_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_insert_not_exists(
    mut bst: *mut lexbor_bst_t,
    mut scope: *mut *mut lexbor_bst_entry_t,
    mut size: size_t,
) -> *mut lexbor_bst_entry_t {
    let mut entry: *mut lexbor_bst_entry_t = ::core::ptr::null_mut::<
        lexbor_bst_entry_t,
    >();
    if php_zend_type_core::ptr_is_absent((*scope).is_null()) {
        *scope = lexbor_bst_entry_make(bst, size);
        return *scope;
    }
    entry = *scope;
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        if size == (*entry).size {
            return entry
        } else if size > (*entry).size {
            if php_zend_type_core::ptr_is_absent((*entry).right.is_null()) {
                (*entry).right = lexbor_bst_entry_make(bst, size);
                (*(*entry).right).parent = entry;
                return (*entry).right;
            }
            entry = (*entry).right;
        } else {
            if php_zend_type_core::ptr_is_absent((*entry).left.is_null()) {
                (*entry).left = lexbor_bst_entry_make(bst, size);
                (*(*entry).left).parent = entry;
                return (*entry).left;
            }
            entry = (*entry).left;
        }
    }
    return ::core::ptr::null_mut::<lexbor_bst_entry_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_search(
    mut bst: *mut lexbor_bst_t,
    mut scope: *mut lexbor_bst_entry_t,
    mut size: size_t,
) -> *mut lexbor_bst_entry_t {
    while php_zend_type_core::ptr_is_present(scope.is_null()) {
        if (*scope).size == size {
            return scope
        } else if size > (*scope).size {
            scope = (*scope).right;
        } else {
            scope = (*scope).left;
        }
    }
    return ::core::ptr::null_mut::<lexbor_bst_entry_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_search_close(
    mut bst: *mut lexbor_bst_t,
    mut scope: *mut lexbor_bst_entry_t,
    mut size: size_t,
) -> *mut lexbor_bst_entry_t {
    let mut max: *mut lexbor_bst_entry_t = ::core::ptr::null_mut::<lexbor_bst_entry_t>();
    while php_zend_type_core::ptr_is_present(scope.is_null()) {
        if (*scope).size == size {
            return scope
        } else if size > (*scope).size {
            scope = (*scope).right;
        } else {
            max = scope;
            scope = (*scope).left;
        }
    }
    return max;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_remove(
    mut bst: *mut lexbor_bst_t,
    mut scope: *mut *mut lexbor_bst_entry_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut entry: *mut lexbor_bst_entry_t = *scope;
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        if (*entry).size == size {
            return lexbor_bst_remove_by_pointer(bst, entry, scope)
        } else if size > (*entry).size {
            entry = (*entry).right;
        } else {
            entry = (*entry).left;
        }
    }
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_remove_close(
    mut bst: *mut lexbor_bst_t,
    mut scope: *mut *mut lexbor_bst_entry_t,
    mut size: size_t,
    mut found_size: *mut size_t,
) -> *mut ::core::ffi::c_void {
    let mut entry: *mut lexbor_bst_entry_t = *scope;
    let mut max: *mut lexbor_bst_entry_t = ::core::ptr::null_mut::<lexbor_bst_entry_t>();
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        if (*entry).size == size {
            if php_zend_type_core::ptr_is_present(found_size.is_null()) {
                *found_size = (*entry).size;
            }
            return lexbor_bst_remove_by_pointer(bst, entry, scope);
        } else if size > (*entry).size {
            entry = (*entry).right;
        } else {
            max = entry;
            entry = (*entry).left;
        }
    }
    if php_zend_type_core::ptr_is_present(max.is_null()) {
        if php_zend_type_core::ptr_is_present(found_size.is_null()) {
            *found_size = (*max).size;
        }
        return lexbor_bst_remove_by_pointer(bst, max, scope);
    }
    if php_zend_type_core::ptr_is_present(found_size.is_null()) {
        *found_size = 0 as size_t;
    }
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_remove_by_pointer(
    mut bst: *mut lexbor_bst_t,
    mut entry: *mut lexbor_bst_entry_t,
    mut root: *mut *mut lexbor_bst_entry_t,
) -> *mut ::core::ffi::c_void {
    let mut value: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut next: *mut lexbor_bst_entry_t = ::core::ptr::null_mut::<
        lexbor_bst_entry_t,
    >();
    let mut right: *mut lexbor_bst_entry_t = ::core::ptr::null_mut::<
        lexbor_bst_entry_t,
    >();
    let mut left: *mut lexbor_bst_entry_t = ::core::ptr::null_mut::<
        lexbor_bst_entry_t,
    >();
    (*bst).tree_length = (*bst).tree_length.wrapping_sub(1);
    if php_zend_type_core::ptr_is_present((*entry).next.is_null()) {
        next = (*entry).next;
        (*entry).next = (*(*entry).next).next;
        value = (*next).value;
        lexbor_dobject_free((*bst).dobject, next as *mut ::core::ffi::c_void);
        return value;
    }
    value = (*entry).value;
    if php_zend_type_core::ptr_is_absent((*entry).left.is_null()) && php_zend_type_core::ptr_is_absent((*entry).right.is_null()) {
        if php_zend_type_core::ptr_is_present((*entry).parent.is_null()) {
            if (*(*entry).parent).left == entry {
                (*(*entry).parent).left = ::core::ptr::null_mut::<lexbor_bst_entry_t>();
            }
            if (*(*entry).parent).right == entry {
                (*(*entry).parent).right = ::core::ptr::null_mut::<lexbor_bst_entry_t>();
            }
        } else {
            *root = ::core::ptr::null_mut::<lexbor_bst_entry_t>();
        }
        lexbor_dobject_free((*bst).dobject, entry as *mut ::core::ffi::c_void);
    } else if php_zend_type_core::ptr_is_absent((*entry).left.is_null()) {
        if php_zend_type_core::ptr_is_absent((*entry).parent.is_null()) {
            (*(*entry).right).parent = ::core::ptr::null_mut::<lexbor_bst_entry_t>();
            *root = (*entry).right;
            lexbor_dobject_free((*bst).dobject, entry as *mut ::core::ffi::c_void);
            entry = *root;
        } else {
            right = (*entry).right;
            (*right).parent = (*entry).parent;
            memcpy(
                entry as *mut ::core::ffi::c_void,
                right as *const ::core::ffi::c_void,
                ::core::mem::size_of::<lexbor_bst_entry_t>() as size_t,
            );
            lexbor_dobject_free((*bst).dobject, right as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present((*entry).right.is_null()) {
            (*(*entry).right).parent = entry;
        }
        if php_zend_type_core::ptr_is_present((*entry).left.is_null()) {
            (*(*entry).left).parent = entry;
        }
    } else if php_zend_type_core::ptr_is_absent((*entry).right.is_null()) {
        if php_zend_type_core::ptr_is_absent((*entry).parent.is_null()) {
            (*(*entry).left).parent = ::core::ptr::null_mut::<lexbor_bst_entry_t>();
            *root = (*entry).left;
            lexbor_dobject_free((*bst).dobject, entry as *mut ::core::ffi::c_void);
            entry = *root;
        } else {
            left = (*entry).left;
            (*left).parent = (*entry).parent;
            memcpy(
                entry as *mut ::core::ffi::c_void,
                left as *const ::core::ffi::c_void,
                ::core::mem::size_of::<lexbor_bst_entry_t>() as size_t,
            );
            lexbor_dobject_free((*bst).dobject, left as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present((*entry).right.is_null()) {
            (*(*entry).right).parent = entry;
        }
        if php_zend_type_core::ptr_is_present((*entry).left.is_null()) {
            (*(*entry).left).parent = entry;
        }
    } else {
        left = (*entry).right;
        while php_zend_type_core::ptr_is_present((*left).left.is_null()) {
            left = (*left).left;
        }
        (*entry).size = (*left).size;
        (*entry).next = (*left).next;
        (*entry).value = (*left).value;
        if (*entry).right == left {
            (*entry).right = (*left).right;
            if php_zend_type_core::ptr_is_present((*entry).right.is_null()) {
                (*(*left).right).parent = entry;
            }
        } else {
            (*(*left).parent).left = (*left).right;
            if php_zend_type_core::ptr_is_present((*left).right.is_null()) {
                (*(*left).right).parent = (*left).parent;
            }
        }
        lexbor_dobject_free((*bst).dobject, left as *mut ::core::ffi::c_void);
    }
    return value;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_serialize(
    mut bst: *mut lexbor_bst_t,
    mut callback: lexbor_callback_f,
    mut ctx: *mut ::core::ffi::c_void,
) {
    lexbor_bst_serialize_entry((*bst).root, callback, ctx, 0 as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_bst_serialize_entry(
    mut entry: *mut lexbor_bst_entry_t,
    mut callback: lexbor_callback_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut tabs: size_t,
) {
    let mut len: size_t = 0;
    let mut buff: [lxb_char_t; 1024] = [0; 1024];
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return;
    }
    let mut i: size_t = 0 as size_t;
    while i < tabs {
        callback
            .expect(
                "non-null function pointer",
            )(
            b"\t\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            1 as size_t,
            ctx,
        );
        i = i.wrapping_add(1);
    }
    callback
        .expect(
            "non-null function pointer",
        )(
        b"<left \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        6 as size_t,
        ctx,
    );
    if php_zend_type_core::ptr_is_present((*entry).left.is_null()) {
        len = lexbor_conv_int64_to_data(
            (*(*entry).left).size as int64_t,
            &raw mut buff as *mut lxb_char_t,
            ::core::mem::size_of::<[lxb_char_t; 1024]>() as size_t,
        );
        callback
            .expect(
                "non-null function pointer",
            )(&raw mut buff as *mut lxb_char_t, len, ctx);
        callback
            .expect(
                "non-null function pointer",
            )(
            b">\n\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            2 as size_t,
            ctx,
        );
        lexbor_bst_serialize_entry(
            (*entry).left,
            callback,
            ctx,
            tabs.wrapping_add(1 as size_t),
        );
        let mut i_0: size_t = 0 as size_t;
        while i_0 < tabs {
            callback
                .expect(
                    "non-null function pointer",
                )(
                b"\t\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
            i_0 = i_0.wrapping_add(1);
        }
    } else {
        callback
            .expect(
                "non-null function pointer",
            )(
            b"NULL>\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            5 as size_t,
            ctx,
        );
    }
    callback
        .expect(
            "non-null function pointer",
        )(
        b"</left>\n\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        8 as size_t,
        ctx,
    );
    let mut i_1: size_t = 0 as size_t;
    while i_1 < tabs {
        callback
            .expect(
                "non-null function pointer",
            )(
            b"\t\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            1 as size_t,
            ctx,
        );
        i_1 = i_1.wrapping_add(1);
    }
    callback
        .expect(
            "non-null function pointer",
        )(
        b"<right \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        7 as size_t,
        ctx,
    );
    if php_zend_type_core::ptr_is_present((*entry).right.is_null()) {
        len = lexbor_conv_int64_to_data(
            (*(*entry).right).size as int64_t,
            &raw mut buff as *mut lxb_char_t,
            ::core::mem::size_of::<[lxb_char_t; 1024]>() as size_t,
        );
        callback
            .expect(
                "non-null function pointer",
            )(&raw mut buff as *mut lxb_char_t, len, ctx);
        callback
            .expect(
                "non-null function pointer",
            )(
            b">\n\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            2 as size_t,
            ctx,
        );
        lexbor_bst_serialize_entry(
            (*entry).right,
            callback,
            ctx,
            tabs.wrapping_add(1 as size_t),
        );
        let mut i_2: size_t = 0 as size_t;
        while i_2 < tabs {
            callback
                .expect(
                    "non-null function pointer",
                )(
                b"\t\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
                1 as size_t,
                ctx,
            );
            i_2 = i_2.wrapping_add(1);
        }
    } else {
        callback
            .expect(
                "non-null function pointer",
            )(
            b"NULL>\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            5 as size_t,
            ctx,
        );
    }
    callback
        .expect(
            "non-null function pointer",
        )(
        b"</right>\n\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        9 as size_t,
        ctx,
    );
}
