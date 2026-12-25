extern "C" {
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct apc_stack_t {
    pub data: *mut *mut ::core::ffi::c_void,
    pub capacity: size_t,
    pub size: size_t,
}
#[no_mangle]
pub unsafe extern "C" fn apc_stack_create(mut size_hint: size_t) -> *mut apc_stack_t {
    let mut stack: *mut apc_stack_t = (if 0 != 0 {
        if ::core::mem::size_of::<apc_stack_t>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<apc_stack_t>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<apc_stack_t>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<apc_stack_t>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<apc_stack_t>() as size_t)
    }) as *mut apc_stack_t;
    (*stack).capacity = if php_zend_type_core::value_is_positive(size_hint) { size_hint } else { 10 as size_t };
    (*stack).size = 0 as size_t;
    (*stack).data = (if 0 != 0 {
        if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul((*stack).capacity as usize) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    .wrapping_mul((*stack).capacity),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    .wrapping_mul((*stack).capacity),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                .wrapping_mul((*stack).capacity),
        )
    }) as *mut *mut ::core::ffi::c_void;
    return stack;
}
#[no_mangle]
pub unsafe extern "C" fn apc_stack_destroy(mut stack: *mut apc_stack_t) {
    if php_zend_type_core::ptr_is_present(stack.is_null()) {
        _efree((*stack).data as *mut ::core::ffi::c_void);
        _efree(stack as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn apc_stack_clear(mut stack: *mut apc_stack_t) {
    '_c2rust_label: {
        if php_zend_type_core::ptr_is_present(stack.is_null()) {} else {
            __assert_fail(
                b"stack != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_stack.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                58 as ::core::ffi::c_uint,
                b"void apc_stack_clear(apc_stack_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*stack).size = 0 as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn apc_stack_push(
    mut stack: *mut apc_stack_t,
    mut item: *mut ::core::ffi::c_void,
) {
    '_c2rust_label: {
        if php_zend_type_core::ptr_is_present(stack.is_null()) {} else {
            __assert_fail(
                b"stack != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_stack.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                64 as ::core::ffi::c_uint,
                b"void apc_stack_push(apc_stack_t *, void *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*stack).size == (*stack).capacity {
        (*stack).capacity = (*stack).capacity.wrapping_mul(2 as size_t);
        (*stack).data = _erealloc(
            (*stack).data as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                .wrapping_mul((*stack).capacity),
        ) as *mut *mut ::core::ffi::c_void;
    }
    let fresh0 = (*stack).size;
    (*stack).size = (*stack).size.wrapping_add(1);
    let ref mut fresh1 = *(*stack).data.offset(fresh0 as isize);
    *fresh1 = item;
}
#[no_mangle]
pub unsafe extern "C" fn apc_stack_pop(
    mut stack: *mut apc_stack_t,
) -> *mut ::core::ffi::c_void {
    '_c2rust_label: {
        if php_zend_type_core::ptr_is_present(stack.is_null()) && php_zend_type_core::value_is_positive((*stack).size) {} else {
            __assert_fail(
                b"stack != NULL && stack->size > 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_stack.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                74 as ::core::ffi::c_uint,
                b"void *apc_stack_pop(apc_stack_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*stack).size = (*stack).size.wrapping_sub(1);
    return *(*stack).data.offset((*stack).size as isize);
}
#[no_mangle]
pub unsafe extern "C" fn apc_stack_top(
    mut stack: *mut apc_stack_t,
) -> *mut ::core::ffi::c_void {
    '_c2rust_label: {
        if php_zend_type_core::ptr_is_present(stack.is_null()) && php_zend_type_core::value_is_positive((*stack).size) {} else {
            __assert_fail(
                b"stack != NULL && stack->size > 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_stack.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                80 as ::core::ffi::c_uint,
                b"void *apc_stack_top(apc_stack_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return *(*stack).data.offset((*stack).size.wrapping_sub(1 as size_t) as isize);
}
#[no_mangle]
pub unsafe extern "C" fn apc_stack_get(
    mut stack: *mut apc_stack_t,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    '_c2rust_label: {
        if php_zend_type_core::ptr_is_present(stack.is_null()) && (*stack).size > n {} else {
            __assert_fail(
                b"stack != NULL && stack->size > n\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_stack.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                86 as ::core::ffi::c_uint,
                b"void *apc_stack_get(apc_stack_t *, size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return *(*stack).data.offset(n as isize);
}
#[no_mangle]
pub unsafe extern "C" fn apc_stack_size(
    mut stack: *mut apc_stack_t,
) -> ::core::ffi::c_int {
    '_c2rust_label: {
        if php_zend_type_core::ptr_is_present(stack.is_null()) {} else {
            __assert_fail(
                b"stack != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_stack.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                92 as ::core::ffi::c_uint,
                b"int apc_stack_size(apc_stack_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*stack).size as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
