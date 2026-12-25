extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_mem_create() -> *mut lexbor_mem_t;
    fn lexbor_mem_init(mem: *mut lexbor_mem_t, min_chunk_size: size_t) -> lxb_status_t;
    fn lexbor_mem_clean(mem: *mut lexbor_mem_t);
    fn lexbor_mem_destroy(
        mem: *mut lexbor_mem_t,
        destroy_self: bool,
    ) -> *mut lexbor_mem_t;
    fn lexbor_mem_alloc(
        mem: *mut lexbor_mem_t,
        length: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_array_create() -> *mut lexbor_array_t;
    fn lexbor_array_init(array: *mut lexbor_array_t, size: size_t) -> lxb_status_t;
    fn lexbor_array_clean(array: *mut lexbor_array_t);
    fn lexbor_array_destroy(
        array: *mut lexbor_array_t,
        self_destroy: bool,
    ) -> *mut lexbor_array_t;
    fn lexbor_array_push(
        array: *mut lexbor_array_t,
        value: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lexbor_array_pop(array: *mut lexbor_array_t) -> *mut ::core::ffi::c_void;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const LEXBOR_MEM_ALIGN_STEP: ::core::ffi::c_ulong = ::core::mem::size_of::<
    *mut ::core::ffi::c_void,
>() as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_mem_align(mut size: size_t) -> size_t {
    return if size.wrapping_rem(LEXBOR_MEM_ALIGN_STEP as size_t) != 0 as size_t {
        size.wrapping_add(
            (LEXBOR_MEM_ALIGN_STEP as size_t)
                .wrapping_sub(size.wrapping_rem(LEXBOR_MEM_ALIGN_STEP as size_t)),
        )
    } else {
        size
    };
}
#[inline]
unsafe extern "C" fn lexbor_array_length(mut array: *mut lexbor_array_t) -> size_t {
    return (*array).length;
}
#[inline]
unsafe extern "C" fn lexbor_dobject_allocated(
    mut dobject: *mut lexbor_dobject_t,
) -> size_t {
    return (*dobject).allocated;
}
#[inline]
unsafe extern "C" fn lexbor_dobject_cache_length(
    mut dobject: *mut lexbor_dobject_t,
) -> size_t {
    return lexbor_array_length((*dobject).cache);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_dobject_create() -> *mut lexbor_dobject_t {
    return lexbor_calloc(
        1 as size_t,
        ::core::mem::size_of::<lexbor_dobject_t>() as size_t,
    ) as *mut lexbor_dobject_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_dobject_init(
    mut dobject: *mut lexbor_dobject_t,
    mut chunk_size: size_t,
    mut struct_size: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent(dobject.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::value_is_zero(chunk_size) || php_zend_type_core::value_is_zero(struct_size) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    (*dobject).allocated = 0 as ::core::ffi::c_ulong as size_t;
    (*dobject).struct_size = struct_size;
    (*dobject).mem = lexbor_mem_create();
    status = lexbor_mem_init(
        (*dobject).mem,
        lexbor_mem_align(chunk_size.wrapping_mul((*dobject).struct_size)),
    );
    if php_zend_type_core::value_is_nonzero(status) {
        return status;
    }
    (*dobject).cache = lexbor_array_create();
    status = lexbor_array_init((*dobject).cache, chunk_size);
    if php_zend_type_core::value_is_nonzero(status) {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_dobject_clean(mut dobject: *mut lexbor_dobject_t) {
    if php_zend_type_core::ptr_is_present(dobject.is_null()) {
        (*dobject).allocated = 0 as ::core::ffi::c_ulong as size_t;
        lexbor_mem_clean((*dobject).mem);
        lexbor_array_clean((*dobject).cache);
    }
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_dobject_destroy(
    mut dobject: *mut lexbor_dobject_t,
    mut destroy_self: bool,
) -> *mut lexbor_dobject_t {
    if php_zend_type_core::ptr_is_absent(dobject.is_null()) {
        return ::core::ptr::null_mut::<lexbor_dobject_t>();
    }
    (*dobject).mem = lexbor_mem_destroy((*dobject).mem, true_0 != 0);
    (*dobject).cache = lexbor_array_destroy((*dobject).cache, true_0 != 0);
    if destroy_self as ::core::ffi::c_int == true_0 {
        return lexbor_free(dobject as *mut ::core::ffi::c_void) as *mut lexbor_dobject_t;
    }
    return dobject;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_dobject_alloc(
    mut dobject: *mut lexbor_dobject_t,
) -> *mut ::core::ffi::c_void {
    let mut data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if lexbor_array_length((*dobject).cache) != 0 as size_t {
        (*dobject).allocated = (*dobject).allocated.wrapping_add(1);
        return lexbor_array_pop((*dobject).cache);
    }
    data = lexbor_mem_alloc((*dobject).mem, (*dobject).struct_size);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return NULL;
    }
    (*dobject).allocated = (*dobject).allocated.wrapping_add(1);
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_dobject_calloc(
    mut dobject: *mut lexbor_dobject_t,
) -> *mut ::core::ffi::c_void {
    let mut data: *mut ::core::ffi::c_void = lexbor_dobject_alloc(dobject);
    if php_zend_type_core::ptr_is_present(data.is_null()) {
        memset(data, 0 as ::core::ffi::c_int, (*dobject).struct_size);
    }
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_dobject_free(
    mut dobject: *mut lexbor_dobject_t,
    mut data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return NULL;
    }
    if lexbor_array_push((*dobject).cache, data)
        == LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        (*dobject).allocated = (*dobject).allocated.wrapping_sub(1);
        return NULL;
    }
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_dobject_by_absolute_position(
    mut dobject: *mut lexbor_dobject_t,
    mut pos: size_t,
) -> *mut ::core::ffi::c_void {
    let mut chunk_idx: size_t = 0;
    let mut chunk_pos: size_t = 0;
    let mut i: size_t = 0;
    let mut chunk: *mut lexbor_mem_chunk_t = ::core::ptr::null_mut::<
        lexbor_mem_chunk_t,
    >();
    if pos >= (*dobject).allocated {
        return NULL;
    }
    chunk = (*(*dobject).mem).chunk_first;
    chunk_pos = pos.wrapping_mul((*dobject).struct_size);
    chunk_idx = chunk_pos.wrapping_div((*(*dobject).mem).chunk_min_size);
    i = 0 as size_t;
    while i < chunk_idx {
        chunk = (*chunk).next;
        i = i.wrapping_add(1);
    }
    return (*chunk).data.offset(chunk_pos.wrapping_rem((*chunk).size) as isize)
        as *mut uint8_t as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_dobject_allocated_noi(
    mut dobject: *mut lexbor_dobject_t,
) -> size_t {
    return lexbor_dobject_allocated(dobject);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_dobject_cache_length_noi(
    mut dobject: *mut lexbor_dobject_t,
) -> size_t {
    return lexbor_dobject_cache_length(dobject);
}
