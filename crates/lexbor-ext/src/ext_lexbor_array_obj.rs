extern "C" {
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_malloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_realloc(
        dst: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const SIZE_MAX: size_t = size_t::MAX;
#[inline]
unsafe extern "C" fn lexbor_array_obj_erase(mut array: *mut lexbor_array_obj_t) {
    memset(
        array as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lexbor_array_obj_t>() as size_t,
    );
}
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
unsafe extern "C" fn lexbor_array_obj_size(
    mut array: *mut lexbor_array_obj_t,
) -> size_t {
    return (*array).size;
}
#[inline]
unsafe extern "C" fn lexbor_array_obj_struct_size(
    mut array: *mut lexbor_array_obj_t,
) -> size_t {
    return (*array).struct_size;
}
#[inline]
unsafe extern "C" fn lexbor_array_obj_last(
    mut array: *mut lexbor_array_obj_t,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::value_is_zero((*array).length) {
        return NULL;
    }
    return (*array)
        .list
        .offset(
            (*array).length.wrapping_sub(1 as size_t).wrapping_mul((*array).struct_size)
                as isize,
        ) as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_create() -> *mut lexbor_array_obj_t {
    return lexbor_calloc(
        1 as size_t,
        ::core::mem::size_of::<lexbor_array_obj_t>() as size_t,
    ) as *mut lexbor_array_obj_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_init(
    mut array: *mut lexbor_array_obj_t,
    mut size: size_t,
    mut struct_size: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(array.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::value_is_zero(size) || php_zend_type_core::value_is_zero(struct_size) {
        return LXB_STATUS_ERROR_TOO_SMALL_SIZE as ::core::ffi::c_int as lxb_status_t;
    }
    (*array).length = 0 as size_t;
    (*array).size = size;
    (*array).struct_size = struct_size;
    (*array).list = lexbor_malloc(
        (::core::mem::size_of::<*mut uint8_t>() as size_t)
            .wrapping_mul((*array).size.wrapping_mul(struct_size)),
    ) as *mut uint8_t;
    if php_zend_type_core::ptr_is_absent((*array).list.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_clean(mut array: *mut lexbor_array_obj_t) {
    if php_zend_type_core::ptr_is_present(array.is_null()) {
        (*array).length = 0 as size_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_destroy(
    mut array: *mut lexbor_array_obj_t,
    mut self_destroy: bool,
) -> *mut lexbor_array_obj_t {
    if php_zend_type_core::ptr_is_absent(array.is_null()) {
        return ::core::ptr::null_mut::<lexbor_array_obj_t>();
    }
    if php_zend_type_core::ptr_is_present((*array).list.is_null()) {
        (*array).length = 0 as size_t;
        (*array).size = 0 as size_t;
        (*array).list = lexbor_free((*array).list as *mut ::core::ffi::c_void)
            as *mut uint8_t;
    }
    if self_destroy {
        return lexbor_free(array as *mut ::core::ffi::c_void) as *mut lexbor_array_obj_t;
    }
    return array;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_expand(
    mut array: *mut lexbor_array_obj_t,
    mut up_to: size_t,
) -> *mut uint8_t {
    let mut list: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut new_size: size_t = 0;
    if (*array).length > SIZE_MAX.wrapping_sub(up_to) {
        return ::core::ptr::null_mut::<uint8_t>();
    }
    new_size = (*array).length.wrapping_add(up_to);
    list = lexbor_realloc(
        (*array).list as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<*mut uint8_t>() as size_t)
            .wrapping_mul(new_size.wrapping_mul((*array).struct_size)),
    ) as *mut uint8_t;
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return ::core::ptr::null_mut::<uint8_t>();
    }
    (*array).list = list;
    (*array).size = new_size;
    return list;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_push(
    mut array: *mut lexbor_array_obj_t,
) -> *mut ::core::ffi::c_void {
    let mut entry: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*array).length >= (*array).size {
        if lexbor_array_obj_expand(array, 128 as size_t).is_null() {
            return NULL;
        }
    }
    entry = (*array)
        .list
        .offset((*array).length.wrapping_mul((*array).struct_size) as isize)
        as *mut ::core::ffi::c_void;
    (*array).length = (*array).length.wrapping_add(1);
    memset(entry, 0 as ::core::ffi::c_int, (*array).struct_size);
    return entry;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_push_wo_cls(
    mut array: *mut lexbor_array_obj_t,
) -> *mut ::core::ffi::c_void {
    let mut entry: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*array).length >= (*array).size {
        if lexbor_array_obj_expand(array, 128 as size_t).is_null() {
            return NULL;
        }
    }
    entry = (*array)
        .list
        .offset((*array).length.wrapping_mul((*array).struct_size) as isize)
        as *mut ::core::ffi::c_void;
    (*array).length = (*array).length.wrapping_add(1);
    return entry;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_push_n(
    mut array: *mut lexbor_array_obj_t,
    mut count: size_t,
) -> *mut ::core::ffi::c_void {
    let mut entry: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*array).length.wrapping_add(count) > (*array).size {
        if lexbor_array_obj_expand(array, count.wrapping_add(128 as size_t)).is_null() {
            return NULL;
        }
    }
    entry = (*array)
        .list
        .offset((*array).length.wrapping_mul((*array).struct_size) as isize)
        as *mut ::core::ffi::c_void;
    (*array).length = (*array).length.wrapping_add(count);
    return entry;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_pop(
    mut array: *mut lexbor_array_obj_t,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::value_is_zero((*array).length) {
        return NULL;
    }
    (*array).length = (*array).length.wrapping_sub(1);
    return (*array)
        .list
        .offset((*array).length.wrapping_mul((*array).struct_size) as isize)
        as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_delete(
    mut array: *mut lexbor_array_obj_t,
    mut begin: size_t,
    mut length: size_t,
) {
    if begin >= (*array).length || php_zend_type_core::value_is_zero(length) {
        return;
    }
    let mut end_len: size_t = begin.wrapping_add(length);
    if end_len >= (*array).length {
        (*array).length = begin;
        return;
    }
    memmove(
        (*array).list.offset(begin.wrapping_mul((*array).struct_size) as isize)
            as *mut uint8_t as *mut ::core::ffi::c_void,
        (*array).list.offset(end_len.wrapping_mul((*array).struct_size) as isize)
            as *mut uint8_t as *const ::core::ffi::c_void,
        (::core::mem::size_of::<*mut uint8_t>() as size_t)
            .wrapping_mul(
                (*array).length.wrapping_sub(end_len).wrapping_mul((*array).struct_size),
            ),
    );
    (*array).length = (*array).length.wrapping_sub(length);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_erase_noi(mut array: *mut lexbor_array_obj_t) {
    lexbor_array_obj_erase(array);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_get_noi(
    mut array: *mut lexbor_array_obj_t,
    mut idx: size_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_array_obj_get(array, idx);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_length_noi(
    mut array: *mut lexbor_array_obj_t,
) -> size_t {
    return lexbor_array_obj_length(array);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_size_noi(
    mut array: *mut lexbor_array_obj_t,
) -> size_t {
    return lexbor_array_obj_size(array);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_struct_size_noi(
    mut array: *mut lexbor_array_obj_t,
) -> size_t {
    return lexbor_array_obj_struct_size(array);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_array_obj_last_noi(
    mut array: *mut lexbor_array_obj_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_array_obj_last(array);
}
