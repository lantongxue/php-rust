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
    fn lexbor_realloc(
        dst: *mut ::core::ffi::c_void,
        size: size_t,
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
    fn lexbor_mem_chunk_init(
        mem: *mut lexbor_mem_t,
        chunk: *mut lexbor_mem_chunk_t,
        length: size_t,
    ) -> *mut uint8_t;
    fn lexbor_mem_chunk_make(
        mem: *mut lexbor_mem_t,
        length: size_t,
    ) -> *mut lexbor_mem_chunk_t;
    fn lexbor_mem_chunk_destroy(
        mem: *mut lexbor_mem_t,
        chunk: *mut lexbor_mem_chunk_t,
        self_destroy: bool,
    ) -> *mut lexbor_mem_chunk_t;
    fn lexbor_bst_create() -> *mut lexbor_bst_t;
    fn lexbor_bst_init(bst: *mut lexbor_bst_t, size: size_t) -> lxb_status_t;
    fn lexbor_bst_clean(bst: *mut lexbor_bst_t);
    fn lexbor_bst_destroy(
        bst: *mut lexbor_bst_t,
        self_destroy: bool,
    ) -> *mut lexbor_bst_t;
    fn lexbor_bst_insert(
        bst: *mut lexbor_bst_t,
        scope: *mut *mut lexbor_bst_entry_t,
        size: size_t,
        value: *mut ::core::ffi::c_void,
    ) -> *mut lexbor_bst_entry_t;
    fn lexbor_bst_remove_close(
        bst: *mut lexbor_bst_t,
        root: *mut *mut lexbor_bst_entry_t,
        size: size_t,
        found_size: *mut size_t,
    ) -> *mut ::core::ffi::c_void;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const LEXBOR_MEM_ALIGN_STEP: usize = ::core::mem::size_of::<
    *mut ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SIZE_MAX: size_t = size_t::MAX;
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
#[inline]
unsafe extern "C" fn lexbor_mraw_data_size(
    mut data: *mut ::core::ffi::c_void,
) -> size_t {
    return *((data as *mut uint8_t)
        .offset(
            -((if (::core::mem::size_of::<size_t>() as usize)
                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
            {
                (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_add(
                        LEXBOR_MEM_ALIGN_STEP
                            .wrapping_sub(
                                (::core::mem::size_of::<size_t>() as usize)
                                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                            ),
                    )
            } else {
                ::core::mem::size_of::<size_t>() as usize
            }) as isize),
        ) as *mut size_t);
}
#[inline]
unsafe extern "C" fn lexbor_mraw_data_size_set(
    mut data: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    data = (data as *mut uint8_t)
        .offset(
            -((if (::core::mem::size_of::<size_t>() as usize)
                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
            {
                (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_add(
                        LEXBOR_MEM_ALIGN_STEP
                            .wrapping_sub(
                                (::core::mem::size_of::<size_t>() as usize)
                                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                            ),
                    )
            } else {
                ::core::mem::size_of::<size_t>() as usize
            }) as isize),
        ) as *mut ::core::ffi::c_void;
    memcpy(
        data,
        &raw mut size as *const ::core::ffi::c_void,
        ::core::mem::size_of::<size_t>() as size_t,
    );
}
#[inline]
unsafe extern "C" fn lexbor_mraw_dup(
    mut mraw: *mut lexbor_mraw_t,
    mut src: *const ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut data: *mut ::core::ffi::c_void = lexbor_mraw_alloc(mraw, size);
    if php_zend_type_core::ptr_is_present(data.is_null()) {
        memcpy(data, src, size);
    }
    return data;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mraw_create() -> *mut lexbor_mraw_t {
    return lexbor_calloc(1 as size_t, ::core::mem::size_of::<lexbor_mraw_t>() as size_t)
        as *mut lexbor_mraw_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mraw_init(
    mut mraw: *mut lexbor_mraw_t,
    mut chunk_size: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent(mraw.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    if php_zend_type_core::value_is_zero(chunk_size) {
        return LXB_STATUS_ERROR_WRONG_ARGS as ::core::ffi::c_int as lxb_status_t;
    }
    (*mraw).mem = lexbor_mem_create();
    status = lexbor_mem_init(
        (*mraw).mem,
        chunk_size
            .wrapping_add(
                (if (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
                {
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(
                            LEXBOR_MEM_ALIGN_STEP
                                .wrapping_sub(
                                    (::core::mem::size_of::<size_t>() as size_t)
                                        .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                                ),
                        )
                } else {
                    ::core::mem::size_of::<size_t>() as size_t
                }),
            ),
    );
    if php_zend_type_core::value_is_nonzero(status) {
        return status;
    }
    (*mraw).cache = lexbor_bst_create();
    status = lexbor_bst_init((*mraw).cache, 512 as size_t);
    if php_zend_type_core::value_is_nonzero(status) {
        return status;
    }
    (*mraw).ref_count = 0 as size_t;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mraw_clean(mut mraw: *mut lexbor_mraw_t) {
    if php_zend_type_core::ptr_is_present(mraw.is_null()) {
        lexbor_mem_clean((*mraw).mem);
        lexbor_bst_clean((*mraw).cache);
        (*mraw).ref_count = 0 as size_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mraw_destroy(
    mut mraw: *mut lexbor_mraw_t,
    mut destroy_self: bool,
) -> *mut lexbor_mraw_t {
    if php_zend_type_core::ptr_is_absent(mraw.is_null()) {
        return ::core::ptr::null_mut::<lexbor_mraw_t>();
    }
    (*mraw).mem = lexbor_mem_destroy((*mraw).mem, true_0 != 0);
    (*mraw).cache = lexbor_bst_destroy((*mraw).cache, true_0 != 0);
    if destroy_self {
        return lexbor_free(mraw as *mut ::core::ffi::c_void) as *mut lexbor_mraw_t;
    }
    return mraw;
}
#[inline]
unsafe extern "C" fn lexbor_mraw_mem_alloc(
    mut mraw: *mut lexbor_mraw_t,
    mut length: size_t,
) -> *mut ::core::ffi::c_void {
    let mut data: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut mem: *mut lexbor_mem_t = (*mraw).mem;
    if php_zend_type_core::value_is_zero(length) {
        return NULL;
    }
    if (*(*mem).chunk).length.wrapping_add(length) > (*(*mem).chunk).size {
        let mut chunk: *mut lexbor_mem_chunk_t = (*mem).chunk;
        if SIZE_MAX.wrapping_sub((*mem).chunk_length) == 0 as size_t {
            return NULL;
        }
        if php_zend_type_core::value_is_zero((*chunk).length) {
            lexbor_mem_chunk_destroy(mem, chunk, false_0 != 0);
            lexbor_mem_chunk_init(mem, chunk, length);
            (*chunk).length = length;
            return (*chunk).data as *mut ::core::ffi::c_void;
        }
        let mut diff: size_t = lexbor_mem_align_floor(
            (*chunk).size.wrapping_sub((*chunk).length),
        );
        if diff
            > (if (::core::mem::size_of::<size_t>() as usize)
                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
            {
                (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_add(
                        LEXBOR_MEM_ALIGN_STEP
                            .wrapping_sub(
                                (::core::mem::size_of::<size_t>() as usize)
                                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                            ),
                    )
            } else {
                ::core::mem::size_of::<size_t>() as usize
            })
        {
            diff = (diff as ::core::ffi::c_ulong)
                .wrapping_sub(
                    (if (::core::mem::size_of::<size_t>() as usize)
                        .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
                    {
                        (::core::mem::size_of::<size_t>() as usize)
                            .wrapping_add(
                                LEXBOR_MEM_ALIGN_STEP
                                    .wrapping_sub(
                                        (::core::mem::size_of::<size_t>() as usize)
                                            .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                                    ),
                            )
                    } else {
                        ::core::mem::size_of::<size_t>() as usize
                    }) as ::core::ffi::c_ulong,
                ) as size_t as size_t;
            memcpy(
                (*chunk).data.offset((*chunk).length as isize) as *mut uint8_t
                    as *mut ::core::ffi::c_void,
                &raw mut diff as *const ::core::ffi::c_void,
                ::core::mem::size_of::<size_t>() as size_t,
            );
            lexbor_bst_insert(
                (*mraw).cache,
                &raw mut (*(*mraw).cache).root,
                diff,
                ((*chunk).data.offset((*chunk).length as isize) as *mut uint8_t)
                    .offset(
                        (if (::core::mem::size_of::<size_t>() as usize)
                            .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
                        {
                            (::core::mem::size_of::<size_t>() as usize)
                                .wrapping_add(
                                    LEXBOR_MEM_ALIGN_STEP
                                        .wrapping_sub(
                                            (::core::mem::size_of::<size_t>() as usize)
                                                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                                        ),
                                )
                        } else {
                            ::core::mem::size_of::<size_t>() as usize
                        }) as isize,
                    ) as *mut uint8_t as *mut ::core::ffi::c_void,
            );
            (*chunk).length = (*chunk).size;
        }
        (*chunk).next = lexbor_mem_chunk_make(mem, length);
        if php_zend_type_core::ptr_is_absent((*chunk).next.is_null()) {
            return NULL;
        }
        (*(*chunk).next).prev = chunk;
        (*mem).chunk = (*chunk).next;
        (*mem).chunk_length = (*mem).chunk_length.wrapping_add(1);
    }
    data = (*(*mem).chunk).data.offset((*(*mem).chunk).length as isize) as *mut uint8_t;
    (*(*mem).chunk).length = (*(*mem).chunk).length.wrapping_add(length);
    return data as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mraw_alloc(
    mut mraw: *mut lexbor_mraw_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    size = lexbor_mem_align(size);
    if (*(*mraw).cache).tree_length != 0 as size_t {
        data = lexbor_bst_remove_close(
            (*mraw).cache,
            &raw mut (*(*mraw).cache).root,
            size,
            ::core::ptr::null_mut::<size_t>(),
        );
        if php_zend_type_core::ptr_is_present(data.is_null()) {
            (*mraw).ref_count = (*mraw).ref_count.wrapping_add(1);
            return data;
        }
    }
    data = lexbor_mraw_mem_alloc(
        mraw,
        size
            .wrapping_add(
                (if (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
                {
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(
                            LEXBOR_MEM_ALIGN_STEP
                                .wrapping_sub(
                                    (::core::mem::size_of::<size_t>() as size_t)
                                        .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                                ),
                        )
                } else {
                    ::core::mem::size_of::<size_t>() as size_t
                }),
            ),
    );
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return NULL;
    }
    (*mraw).ref_count = (*mraw).ref_count.wrapping_add(1);
    memcpy(
        data,
        &raw mut size as *const ::core::ffi::c_void,
        ::core::mem::size_of::<size_t>() as size_t,
    );
    return (data as *mut uint8_t)
        .offset(
            (if (::core::mem::size_of::<size_t>() as usize)
                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
            {
                (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_add(
                        LEXBOR_MEM_ALIGN_STEP
                            .wrapping_sub(
                                (::core::mem::size_of::<size_t>() as usize)
                                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                            ),
                    )
            } else {
                ::core::mem::size_of::<size_t>() as usize
            }) as isize,
        ) as *mut uint8_t as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mraw_calloc(
    mut mraw: *mut lexbor_mraw_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut data: *mut ::core::ffi::c_void = lexbor_mraw_alloc(mraw, size);
    if php_zend_type_core::ptr_is_present(data.is_null()) {
        memset(data, 0 as ::core::ffi::c_int, lexbor_mraw_data_size(data));
    }
    return data;
}
#[inline]
unsafe extern "C" fn lexbor_mraw_realloc_tail(
    mut mraw: *mut lexbor_mraw_t,
    mut data: *mut ::core::ffi::c_void,
    mut begin: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut begin_len: size_t,
    mut new_size: size_t,
    mut is_valid: *mut bool,
) -> *mut ::core::ffi::c_void {
    let mut length: size_t = 0;
    let mut tmp: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut chunk: *mut lexbor_mem_chunk_t = (*(*mraw).mem).chunk;
    if (*chunk).size > begin_len.wrapping_add(new_size) {
        *is_valid = true_0 != 0;
        if php_zend_type_core::value_is_zero(new_size) {
            (*chunk).length = begin_len
                .wrapping_sub(
                    (if (::core::mem::size_of::<size_t>() as usize)
                        .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
                    {
                        (::core::mem::size_of::<size_t>() as size_t)
                            .wrapping_add(
                                LEXBOR_MEM_ALIGN_STEP
                                    .wrapping_sub(
                                        (::core::mem::size_of::<size_t>() as size_t)
                                            .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                                    ),
                            )
                    } else {
                        ::core::mem::size_of::<size_t>() as size_t
                    }),
                );
            return NULL;
        }
        (*chunk).length = begin_len.wrapping_add(new_size);
        memcpy(
            begin,
            &raw mut new_size as *const ::core::ffi::c_void,
            ::core::mem::size_of::<size_t>() as size_t,
        );
        return data;
    }
    if begin_len
        == (if (::core::mem::size_of::<size_t>() as usize)
            .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
        {
            (::core::mem::size_of::<size_t>() as usize)
                .wrapping_add(
                    LEXBOR_MEM_ALIGN_STEP
                        .wrapping_sub(
                            (::core::mem::size_of::<size_t>() as usize)
                                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                        ),
                )
        } else {
            ::core::mem::size_of::<size_t>() as usize
        })
    {
        *is_valid = true_0 != 0;
        length = lexbor_mem_align(
            new_size
                .wrapping_add(
                    (if (::core::mem::size_of::<size_t>() as usize)
                        .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
                    {
                        (::core::mem::size_of::<size_t>() as size_t)
                            .wrapping_add(
                                LEXBOR_MEM_ALIGN_STEP
                                    .wrapping_sub(
                                        (::core::mem::size_of::<size_t>() as size_t)
                                            .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                                    ),
                            )
                    } else {
                        ::core::mem::size_of::<size_t>() as size_t
                    }),
                )
                .wrapping_add((*(*mraw).mem).chunk_min_size),
        );
        tmp = lexbor_realloc((*chunk).data as *mut ::core::ffi::c_void, length)
            as *mut uint8_t;
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return NULL;
        }
        (*chunk).data = tmp;
        (*chunk).size = length;
        (*chunk).length = new_size
            .wrapping_add(
                (if (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
                {
                    (::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_add(
                            LEXBOR_MEM_ALIGN_STEP
                                .wrapping_sub(
                                    (::core::mem::size_of::<size_t>() as size_t)
                                        .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                                ),
                        )
                } else {
                    ::core::mem::size_of::<size_t>() as size_t
                }),
            );
        memcpy(
            tmp as *mut ::core::ffi::c_void,
            &raw mut new_size as *const ::core::ffi::c_void,
            ::core::mem::size_of::<size_t>() as size_t,
        );
        return tmp
            .offset(
                (if (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
                {
                    (::core::mem::size_of::<size_t>() as usize)
                        .wrapping_add(
                            LEXBOR_MEM_ALIGN_STEP
                                .wrapping_sub(
                                    (::core::mem::size_of::<size_t>() as usize)
                                        .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                                ),
                        )
                } else {
                    ::core::mem::size_of::<size_t>() as usize
                }) as isize,
            ) as *mut uint8_t as *mut ::core::ffi::c_void;
    }
    *is_valid = false_0 != 0;
    size = lexbor_mem_align_floor(
        size.wrapping_add((*chunk).size.wrapping_sub((*chunk).length)),
    );
    memcpy(
        begin,
        &raw mut size as *const ::core::ffi::c_void,
        ::core::mem::size_of::<size_t>() as size_t,
    );
    (*chunk).length = (*chunk).size;
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mraw_realloc(
    mut mraw: *mut lexbor_mraw_t,
    mut data: *mut ::core::ffi::c_void,
    mut new_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut begin: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut size: size_t = 0;
    let mut begin_len: size_t = 0;
    let mut chunk: *mut lexbor_mem_chunk_t = (*(*mraw).mem).chunk;
    begin = (data as *mut uint8_t)
        .offset(
            -((if (::core::mem::size_of::<size_t>() as usize)
                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
            {
                (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_add(
                        LEXBOR_MEM_ALIGN_STEP
                            .wrapping_sub(
                                (::core::mem::size_of::<size_t>() as usize)
                                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                            ),
                    )
            } else {
                ::core::mem::size_of::<size_t>() as usize
            }) as isize),
        ) as *mut ::core::ffi::c_void;
    memcpy(
        &raw mut size as *mut ::core::ffi::c_void,
        begin,
        ::core::mem::size_of::<size_t>() as size_t,
    );
    new_size = lexbor_mem_align(new_size);
    if (*chunk).length >= size {
        begin_len = (*chunk).length.wrapping_sub(size);
        if (*chunk).data.offset(begin_len as isize) as *mut uint8_t
            == data as *mut uint8_t
        {
            let mut is_valid: bool = false;
            let mut ptr: *mut ::core::ffi::c_void = lexbor_mraw_realloc_tail(
                mraw,
                data,
                begin,
                size,
                begin_len,
                new_size,
                &raw mut is_valid,
            );
            if is_valid as ::core::ffi::c_int == true_0 {
                return ptr;
            }
        }
    }
    if new_size < size {
        if php_zend_type_core::value_is_zero(new_size) {
            (*mraw).ref_count = (*mraw).ref_count.wrapping_sub(1);
            lexbor_bst_insert((*mraw).cache, &raw mut (*(*mraw).cache).root, size, data);
            return NULL;
        }
        let mut diff: size_t = lexbor_mem_align_floor(size.wrapping_sub(new_size));
        if diff
            > (if (::core::mem::size_of::<size_t>() as usize)
                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
            {
                (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_add(
                        LEXBOR_MEM_ALIGN_STEP
                            .wrapping_sub(
                                (::core::mem::size_of::<size_t>() as usize)
                                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                            ),
                    )
            } else {
                ::core::mem::size_of::<size_t>() as usize
            })
        {
            memcpy(
                begin,
                &raw mut new_size as *const ::core::ffi::c_void,
                ::core::mem::size_of::<size_t>() as size_t,
            );
            new_size = diff
                .wrapping_sub(
                    (if (::core::mem::size_of::<size_t>() as usize)
                        .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
                    {
                        (::core::mem::size_of::<size_t>() as size_t)
                            .wrapping_add(
                                LEXBOR_MEM_ALIGN_STEP
                                    .wrapping_sub(
                                        (::core::mem::size_of::<size_t>() as size_t)
                                            .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                                    ),
                            )
                    } else {
                        ::core::mem::size_of::<size_t>() as size_t
                    }),
                );
            begin = (data as *mut uint8_t).offset(diff as isize) as *mut uint8_t
                as *mut ::core::ffi::c_void;
            memcpy(
                begin,
                &raw mut new_size as *const ::core::ffi::c_void,
                ::core::mem::size_of::<size_t>() as size_t,
            );
            lexbor_bst_insert(
                (*mraw).cache,
                &raw mut (*(*mraw).cache).root,
                new_size,
                (begin as *mut uint8_t)
                    .offset(
                        (if (::core::mem::size_of::<size_t>() as usize)
                            .wrapping_rem(LEXBOR_MEM_ALIGN_STEP) != 0 as usize
                        {
                            (::core::mem::size_of::<size_t>() as usize)
                                .wrapping_add(
                                    LEXBOR_MEM_ALIGN_STEP
                                        .wrapping_sub(
                                            (::core::mem::size_of::<size_t>() as usize)
                                                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP),
                                        ),
                                )
                        } else {
                            ::core::mem::size_of::<size_t>() as usize
                        }) as isize,
                    ) as *mut uint8_t as *mut ::core::ffi::c_void,
            );
        }
        return data;
    }
    begin = lexbor_mraw_alloc(mraw, new_size);
    if php_zend_type_core::ptr_is_absent(begin.is_null()) {
        return NULL;
    }
    if php_zend_type_core::value_is_nonzero(size) {
        memcpy(
            begin,
            data,
            (::core::mem::size_of::<uint8_t>() as size_t).wrapping_mul(size),
        );
    }
    lexbor_mraw_free(mraw, data);
    return begin;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mraw_free(
    mut mraw: *mut lexbor_mraw_t,
    mut data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut size: size_t = lexbor_mraw_data_size(data);
    lexbor_bst_insert((*mraw).cache, &raw mut (*(*mraw).cache).root, size, data);
    (*mraw).ref_count = (*mraw).ref_count.wrapping_sub(1);
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mraw_data_size_noi(
    mut data: *mut ::core::ffi::c_void,
) -> size_t {
    return lexbor_mraw_data_size(data);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mraw_data_size_set_noi(
    mut data: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    lexbor_mraw_data_size_set(data, size);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_mraw_dup_noi(
    mut mraw: *mut lexbor_mraw_t,
    mut src: *const ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return lexbor_mraw_dup(mraw, src, size);
}
