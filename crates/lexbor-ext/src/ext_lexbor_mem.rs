extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_malloc(size: size_t) -> *mut ::core::ffi::c_void;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const LEXBOR_MEM_ALIGN_STEP: usize = ::core::mem::size_of::<
    *mut ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SIZE_MAX: size_t = size_t::MAX;
#[inline]
unsafe extern "C" fn lexbor_mem_current_length(mut mem: *mut lexbor_mem_t) -> size_t {
    return (*(*mem).chunk).length;
}
#[inline]
unsafe extern "C" fn lexbor_mem_current_size(mut mem: *mut lexbor_mem_t) -> size_t {
    return (*(*mem).chunk).size;
}
#[inline]
unsafe extern "C" fn lexbor_mem_chunk_length(mut mem: *mut lexbor_mem_t) -> size_t {
    return (*mem).chunk_length;
}
#[inline]
unsafe extern "C" fn lexbor_mem_align(mut size: size_t) -> size_t {
    return if size.wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as size_t {
        size.wrapping_add(
            LEXBOR_MEM_ALIGN_STEP.wrapping_sub(size.wrapping_rem(LEXBOR_MEM_ALIGN_STEP)),
        )
    } else {
        size
    };
}
#[inline]
unsafe extern "C" fn lexbor_mem_align_floor(mut size: size_t) -> size_t {
    return if size.wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as size_t {
        size.wrapping_sub(size.wrapping_rem(LEXBOR_MEM_ALIGN_STEP))
    } else {
        size
    };
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_create() -> *mut lexbor_mem_t {
    return lexbor_calloc(1 as size_t, ::core::mem::size_of::<lexbor_mem_t>() as size_t)
        as *mut lexbor_mem_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_init(
    mut mem: *mut lexbor_mem_t,
    mut min_chunk_size: size_t,
) -> lxb_status_t {
    if php_zend_type_core::ptr_is_absent(mem.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::value_is_zero(min_chunk_size) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    (*mem).chunk_min_size = lexbor_mem_align(min_chunk_size);
    (*mem).chunk = lexbor_mem_chunk_make(mem, (*mem).chunk_min_size);
    if php_zend_type_core::ptr_is_absent((*mem).chunk.is_null()) {
        return LXB_STATUS_ERROR_MEMORY_ALLOCATION as ::core::ffi::c_int as lxb_status_t;
    }
    (*mem).chunk_length = 1 as size_t;
    (*mem).chunk_first = (*mem).chunk;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_clean(mut mem: *mut lexbor_mem_t) {
    let mut prev: *mut lexbor_mem_chunk_t = ::core::ptr::null_mut::<
        lexbor_mem_chunk_t,
    >();
    let mut chunk: *mut lexbor_mem_chunk_t = ::core::ptr::null_mut::<
        lexbor_mem_chunk_t,
    >();
    if php_zend_type_core::ptr_is_absent(mem.is_null()) {
        return;
    }
    chunk = (*mem).chunk;
    while php_zend_type_core::ptr_is_present((*chunk).prev.is_null()) {
        prev = (*chunk).prev;
        (*chunk).data = lexbor_free((*chunk).data as *mut ::core::ffi::c_void)
            as *mut uint8_t;
        lexbor_free(chunk as *mut ::core::ffi::c_void);
        chunk = prev;
    }
    (*chunk).next = ::core::ptr::null_mut::<lexbor_mem_chunk_t>();
    (*chunk).length = 0 as size_t;
    (*mem).chunk = (*mem).chunk_first;
    (*mem).chunk_length = 1 as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_destroy(
    mut mem: *mut lexbor_mem_t,
    mut destroy_self: bool,
) -> *mut lexbor_mem_t {
    let mut chunk: *mut lexbor_mem_chunk_t = ::core::ptr::null_mut::<
        lexbor_mem_chunk_t,
    >();
    let mut prev: *mut lexbor_mem_chunk_t = ::core::ptr::null_mut::<
        lexbor_mem_chunk_t,
    >();
    if php_zend_type_core::ptr_is_absent(mem.is_null()) {
        return ::core::ptr::null_mut::<lexbor_mem_t>();
    }
    if php_zend_type_core::ptr_is_present((*mem).chunk.is_null()) {
        chunk = (*mem).chunk;
        while php_zend_type_core::ptr_is_present(chunk.is_null()) {
            prev = (*chunk).prev;
            lexbor_mem_chunk_destroy(mem, chunk, true_0 != 0);
            chunk = prev;
        }
        (*mem).chunk = ::core::ptr::null_mut::<lexbor_mem_chunk_t>();
    }
    if destroy_self {
        return lexbor_free(mem as *mut ::core::ffi::c_void) as *mut lexbor_mem_t;
    }
    return mem;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_chunk_init(
    mut mem: *mut lexbor_mem_t,
    mut chunk: *mut lexbor_mem_chunk_t,
    mut length: size_t,
) -> *mut uint8_t {
    length = lexbor_mem_align(length);
    if length > (*mem).chunk_min_size {
        if (*mem).chunk_min_size > SIZE_MAX.wrapping_sub(length) {
            (*chunk).size = length;
        } else {
            (*chunk).size = length.wrapping_add((*mem).chunk_min_size);
        }
    } else {
        (*chunk).size = (*mem).chunk_min_size;
    }
    (*chunk).length = 0 as size_t;
    (*chunk).data = lexbor_malloc(
        (*chunk).size.wrapping_mul(::core::mem::size_of::<uint8_t>() as size_t),
    ) as *mut uint8_t;
    return (*chunk).data;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_chunk_make(
    mut mem: *mut lexbor_mem_t,
    mut length: size_t,
) -> *mut lexbor_mem_chunk_t {
    let mut chunk: *mut lexbor_mem_chunk_t = lexbor_calloc(
        1 as size_t,
        ::core::mem::size_of::<lexbor_mem_chunk_t>() as size_t,
    ) as *mut lexbor_mem_chunk_t;
    if php_zend_type_core::ptr_is_absent(chunk.is_null()) {
        return ::core::ptr::null_mut::<lexbor_mem_chunk_t>();
    }
    if lexbor_mem_chunk_init(mem, chunk, length).is_null() {
        return lexbor_free(chunk as *mut ::core::ffi::c_void) as *mut lexbor_mem_chunk_t;
    }
    return chunk;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_chunk_destroy(
    mut mem: *mut lexbor_mem_t,
    mut chunk: *mut lexbor_mem_chunk_t,
    mut self_destroy: bool,
) -> *mut lexbor_mem_chunk_t {
    if php_zend_type_core::ptr_is_absent(chunk.is_null()) || php_zend_type_core::ptr_is_absent(mem.is_null()) {
        return ::core::ptr::null_mut::<lexbor_mem_chunk_t>();
    }
    if php_zend_type_core::ptr_is_present((*chunk).data.is_null()) {
        (*chunk).data = lexbor_free((*chunk).data as *mut ::core::ffi::c_void)
            as *mut uint8_t;
    }
    if self_destroy {
        return lexbor_free(chunk as *mut ::core::ffi::c_void) as *mut lexbor_mem_chunk_t;
    }
    return chunk;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_alloc(
    mut mem: *mut lexbor_mem_t,
    mut length: size_t,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::value_is_zero(length) {
        return NULL;
    }
    length = lexbor_mem_align(length);
    if (*(*mem).chunk).length.wrapping_add(length) > (*(*mem).chunk).size {
        if SIZE_MAX.wrapping_sub((*mem).chunk_length) == 0 as size_t {
            return NULL;
        }
        (*(*mem).chunk).next = lexbor_mem_chunk_make(mem, length);
        if (*(*mem).chunk).next.is_null() {
            return NULL;
        }
        (*(*(*mem).chunk).next).prev = (*mem).chunk;
        (*mem).chunk = (*(*mem).chunk).next;
        (*mem).chunk_length = (*mem).chunk_length.wrapping_add(1);
    }
    (*(*mem).chunk).length = (*(*mem).chunk).length.wrapping_add(length);
    return (*(*mem).chunk)
        .data
        .offset((*(*mem).chunk).length.wrapping_sub(length) as isize) as *mut uint8_t
        as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_calloc(
    mut mem: *mut lexbor_mem_t,
    mut length: size_t,
) -> *mut ::core::ffi::c_void {
    let mut data: *mut ::core::ffi::c_void = lexbor_mem_alloc(mem, length);
    if php_zend_type_core::ptr_is_present(data.is_null()) {
        memset(data, 0 as ::core::ffi::c_int, length);
    }
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_current_length_noi(
    mut mem: *mut lexbor_mem_t,
) -> size_t {
    return lexbor_mem_current_length(mem);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_current_size_noi(
    mut mem: *mut lexbor_mem_t,
) -> size_t {
    return lexbor_mem_current_size(mem);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_chunk_length_noi(
    mut mem: *mut lexbor_mem_t,
) -> size_t {
    return lexbor_mem_chunk_length(mem);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_align_noi(mut size: size_t) -> size_t {
    return lexbor_mem_align(size);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mem_align_floor_noi(mut size: size_t) -> size_t {
    return lexbor_mem_align_floor(size);
}
