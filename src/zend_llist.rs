extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn zend_sort(
        base: *mut ::core::ffi::c_void,
        nmemb: size_t,
        siz: size_t,
        cmp: compare_func_t,
        swp: swap_func_t,
    );
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type size_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type llist_compare_func_t = Option<
    unsafe extern "C" fn(
        *mut *const zend_llist_element,
        *mut *const zend_llist_element,
    ) -> ::core::ffi::c_int,
>;
pub type llist_apply_with_args_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, ::core::ffi::c_int, ::core::ffi::VaList) -> (),
>;
pub type llist_apply_with_arg_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>;
pub type llist_apply_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist {
    pub head: *mut zend_llist_element,
    pub tail: *mut zend_llist_element,
    pub count: size_t,
    pub size: size_t,
    pub dtor: llist_dtor_func_t,
    pub persistent: ::core::ffi::c_uchar,
    pub traverse_ptr: *mut zend_llist_element,
}
pub type zend_llist = _zend_llist;
pub type zend_llist_position = *mut zend_llist_element;
#[no_mangle]
pub unsafe extern "C" fn zend_llist_init(
    mut l: *mut zend_llist,
    mut size: size_t,
    mut dtor: llist_dtor_func_t,
    mut persistent: ::core::ffi::c_uchar,
) {
    (*l).head = ::core::ptr::null_mut::<zend_llist_element>();
    (*l).tail = ::core::ptr::null_mut::<zend_llist_element>();
    (*l).count = 0 as size_t;
    (*l).size = size;
    (*l).dtor = dtor;
    (*l).persistent = persistent;
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_add_element(
    mut l: *mut zend_llist,
    mut element: *const ::core::ffi::c_void,
) {
    let mut tmp: *mut zend_llist_element = (if (*l).persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (::core::mem::size_of::<zend_llist_element>() as size_t)
                .wrapping_add((*l).size)
                .wrapping_sub(1 as size_t),
        )
    } else if 0 != 0 {
        if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<zend_llist_element>() as size_t)
                    .wrapping_add((*l).size)
                    .wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<zend_llist_element>() as size_t)
                    .wrapping_add((*l).size)
                    .wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<zend_llist_element>() as size_t)
                .wrapping_add((*l).size)
                .wrapping_sub(1 as size_t),
        )
    }) as *mut zend_llist_element;
    (*tmp).prev = (*l).tail as *mut _zend_llist_element;
    (*tmp).next = ::core::ptr::null_mut::<_zend_llist_element>();
    if !(*l).tail.is_null() {
        (*(*l).tail).next = tmp as *mut _zend_llist_element;
    } else {
        (*l).head = tmp;
    }
    (*l).tail = tmp;
    memcpy(
        &raw mut (*tmp).data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        element,
        (*l).size,
    );
    (*l).count = (*l).count.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_prepend_element(
    mut l: *mut zend_llist,
    mut element: *const ::core::ffi::c_void,
) {
    let mut tmp: *mut zend_llist_element = (if (*l).persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (::core::mem::size_of::<zend_llist_element>() as size_t)
                .wrapping_add((*l).size)
                .wrapping_sub(1 as size_t),
        )
    } else if 0 != 0 {
        if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<zend_llist_element>() as usize)
            .wrapping_add((*l).size as usize)
            .wrapping_sub(1 as usize)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<zend_llist_element>() as size_t)
                    .wrapping_add((*l).size)
                    .wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<zend_llist_element>() as size_t)
                    .wrapping_add((*l).size)
                    .wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<zend_llist_element>() as size_t)
                .wrapping_add((*l).size)
                .wrapping_sub(1 as size_t),
        )
    }) as *mut zend_llist_element;
    (*tmp).next = (*l).head as *mut _zend_llist_element;
    (*tmp).prev = ::core::ptr::null_mut::<_zend_llist_element>();
    if !(*l).head.is_null() {
        (*(*l).head).prev = tmp as *mut _zend_llist_element;
    } else {
        (*l).tail = tmp;
    }
    (*l).head = tmp;
    memcpy(
        &raw mut (*tmp).data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        element,
        (*l).size,
    );
    (*l).count = (*l).count.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_del_element(
    mut l: *mut zend_llist,
    mut element: *mut ::core::ffi::c_void,
    mut compare: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
) {
    let mut current: *mut zend_llist_element = (*l).head;
    while !current.is_null() {
        if compare.expect("non-null function pointer")(
            &raw mut (*current).data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            element,
        ) != 0
        {
            if !(*current).prev.is_null() {
                (*(*current).prev).next = (*current).next;
            } else {
                (*l).head = (*current).next as *mut zend_llist_element;
            }
            if !(*current).next.is_null() {
                (*(*current).next).prev = (*current).prev;
            } else {
                (*l).tail = (*current).prev as *mut zend_llist_element;
            }
            if (*l).dtor.is_some() {
                (*l).dtor.expect("non-null function pointer")(
                    &raw mut (*current).data as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            if (*l).persistent as ::core::ffi::c_int != 0 {
                free(current as *mut ::core::ffi::c_void);
            } else {
                _efree(current as *mut ::core::ffi::c_void);
            };
            (*l).count = (*l).count.wrapping_sub(1);
            break;
        } else {
            current = (*current).next as *mut zend_llist_element;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_destroy(mut l: *mut zend_llist) {
    let mut current: *mut zend_llist_element = (*l).head;
    let mut next: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    while !current.is_null() {
        next = (*current).next as *mut zend_llist_element;
        if (*l).dtor.is_some() {
            (*l).dtor.expect("non-null function pointer")(
                &raw mut (*current).data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            );
        }
        if (*l).persistent as ::core::ffi::c_int != 0 {
            free(current as *mut ::core::ffi::c_void);
        } else {
            _efree(current as *mut ::core::ffi::c_void);
        };
        current = next;
    }
    (*l).head = ::core::ptr::null_mut::<zend_llist_element>();
    (*l).tail = ::core::ptr::null_mut::<zend_llist_element>();
    (*l).count = 0 as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_clean(mut l: *mut zend_llist) {
    zend_llist_destroy(l);
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_remove_tail(mut l: *mut zend_llist) {
    let mut old_tail: *mut zend_llist_element = (*l).tail;
    if old_tail.is_null() {
        return;
    }
    if !(*old_tail).prev.is_null() {
        (*(*old_tail).prev).next = ::core::ptr::null_mut::<_zend_llist_element>();
    } else {
        (*l).head = ::core::ptr::null_mut::<zend_llist_element>();
    }
    (*l).tail = (*old_tail).prev as *mut zend_llist_element;
    (*l).count = (*l).count.wrapping_sub(1);
    if (*l).dtor.is_some() {
        (*l).dtor.expect("non-null function pointer")(
            &raw mut (*old_tail).data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
    }
    if (*l).persistent as ::core::ffi::c_int != 0 {
        free(old_tail as *mut ::core::ffi::c_void);
    } else {
        _efree(old_tail as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_copy(mut dst: *mut zend_llist, mut src: *mut zend_llist) {
    let mut ptr: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    zend_llist_init(dst, (*src).size, (*src).dtor, (*src).persistent);
    ptr = (*src).head;
    while !ptr.is_null() {
        zend_llist_add_element(
            dst,
            &raw mut (*ptr).data as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        );
        ptr = (*ptr).next as *mut zend_llist_element;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_apply_with_del(
    mut l: *mut zend_llist,
    mut func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int>,
) {
    let mut element: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    let mut next: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    element = (*l).head;
    while !element.is_null() {
        next = (*element).next as *mut zend_llist_element;
        if func.expect("non-null function pointer")(
            &raw mut (*element).data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        ) != 0
        {
            if !(*element).prev.is_null() {
                (*(*element).prev).next = (*element).next;
            } else {
                (*l).head = (*element).next as *mut zend_llist_element;
            }
            if !(*element).next.is_null() {
                (*(*element).next).prev = (*element).prev;
            } else {
                (*l).tail = (*element).prev as *mut zend_llist_element;
            }
            if (*l).dtor.is_some() {
                (*l).dtor.expect("non-null function pointer")(
                    &raw mut (*element).data as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            if (*l).persistent as ::core::ffi::c_int != 0 {
                free(element as *mut ::core::ffi::c_void);
            } else {
                _efree(element as *mut ::core::ffi::c_void);
            };
            (*l).count = (*l).count.wrapping_sub(1);
        }
        element = next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_apply(mut l: *mut zend_llist, mut func: llist_apply_func_t) {
    let mut element: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    element = (*l).head;
    while !element.is_null() {
        func.expect("non-null function pointer")(
            &raw mut (*element).data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        element = (*element).next as *mut zend_llist_element;
    }
}
unsafe extern "C" fn zend_llist_swap(
    mut p: *mut *mut zend_llist_element,
    mut q: *mut *mut zend_llist_element,
) {
    let mut t: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    t = *p;
    *p = *q;
    *q = t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_sort(
    mut l: *mut zend_llist,
    mut comp_func: llist_compare_func_t,
) {
    let mut i: size_t = 0;
    let mut elements: *mut *mut zend_llist_element =
        ::core::ptr::null_mut::<*mut zend_llist_element>();
    let mut element: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    let mut ptr: *mut *mut zend_llist_element = ::core::ptr::null_mut::<*mut zend_llist_element>();
    if (*l).count == 0 as size_t {
        return;
    }
    elements = (if 0 != 0 {
        if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (*l)
            .count
            .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (*l).count
                    .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t),
            )
        } else {
            _emalloc_huge(
                (*l).count
                    .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t),
            )
        }
    } else {
        _emalloc(
            (*l).count
                .wrapping_mul(::core::mem::size_of::<*mut zend_llist_element>() as size_t),
        )
    }) as *mut *mut zend_llist_element;
    ptr = elements.offset(0 as ::core::ffi::c_int as isize) as *mut *mut zend_llist_element;
    element = (*l).head;
    while !element.is_null() {
        let fresh0 = ptr;
        ptr = ptr.offset(1);
        *fresh0 = element;
        element = (*element).next as *mut zend_llist_element;
    }
    zend_sort(
        elements as *mut ::core::ffi::c_void,
        (*l).count,
        ::core::mem::size_of::<*mut zend_llist_element>() as size_t,
        ::core::mem::transmute::<llist_compare_func_t, compare_func_t>(comp_func),
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut *mut zend_llist_element,
                    *mut *mut zend_llist_element,
                ) -> (),
            >,
            swap_func_t,
        >(Some(
            zend_llist_swap
                as unsafe extern "C" fn(
                    *mut *mut zend_llist_element,
                    *mut *mut zend_llist_element,
                ) -> (),
        )),
    );
    (*l).head = *elements.offset(0 as ::core::ffi::c_int as isize);
    let ref mut fresh1 = (**elements.offset(0 as ::core::ffi::c_int as isize)).prev;
    *fresh1 = ::core::ptr::null_mut::<_zend_llist_element>();
    i = 1 as size_t;
    while i < (*l).count {
        let ref mut fresh2 = (**elements.offset(i as isize)).prev;
        *fresh2 =
            *elements.offset(i.wrapping_sub(1 as size_t) as isize) as *mut _zend_llist_element;
        let ref mut fresh3 = (**elements.offset(i.wrapping_sub(1 as size_t) as isize)).next;
        *fresh3 = *elements.offset(i as isize) as *mut _zend_llist_element;
        i = i.wrapping_add(1);
    }
    let ref mut fresh4 = (**elements.offset(i.wrapping_sub(1 as size_t) as isize)).next;
    *fresh4 = ::core::ptr::null_mut::<_zend_llist_element>();
    (*l).tail = *elements.offset(i.wrapping_sub(1 as size_t) as isize);
    _efree(elements as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_apply_with_argument(
    mut l: *mut zend_llist,
    mut func: llist_apply_with_arg_func_t,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut element: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    element = (*l).head;
    while !element.is_null() {
        func.expect("non-null function pointer")(
            &raw mut (*element).data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            arg,
        );
        element = (*element).next as *mut zend_llist_element;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_apply_with_arguments(
    mut l: *mut zend_llist,
    mut func: llist_apply_with_args_func_t,
    mut num_args: ::core::ffi::c_int,
    mut args: ...
) {
    let mut element: *mut zend_llist_element = ::core::ptr::null_mut::<zend_llist_element>();
    let mut args_0: VaListImpl;
    element = (*l).head;
    while !element.is_null() {
        args_0 = VaListImpl::from_va_list(args.clone());
        func.expect("non-null function pointer")(
            &raw mut (*element).data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            num_args,
            args_0.as_va_list(),
        );
        element = (*element).next as *mut zend_llist_element;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_count(mut l: *mut zend_llist) -> size_t {
    return (*l).count;
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_get_first_ex(
    mut l: *mut zend_llist,
    mut pos: *mut zend_llist_position,
) -> *mut ::core::ffi::c_void {
    let mut current: *mut zend_llist_position = if !pos.is_null() {
        pos
    } else {
        &raw mut (*l).traverse_ptr
    };
    *current = (*l).head as zend_llist_position;
    if !(*current).is_null() {
        return &raw mut (**current).data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
    } else {
        return NULL;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_get_last_ex(
    mut l: *mut zend_llist,
    mut pos: *mut zend_llist_position,
) -> *mut ::core::ffi::c_void {
    let mut current: *mut zend_llist_position = if !pos.is_null() {
        pos
    } else {
        &raw mut (*l).traverse_ptr
    };
    *current = (*l).tail as zend_llist_position;
    if !(*current).is_null() {
        return &raw mut (**current).data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
    } else {
        return NULL;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_get_next_ex(
    mut l: *mut zend_llist,
    mut pos: *mut zend_llist_position,
) -> *mut ::core::ffi::c_void {
    let mut current: *mut zend_llist_position = if !pos.is_null() {
        pos
    } else {
        &raw mut (*l).traverse_ptr
    };
    if !(*current).is_null() {
        *current = (**current).next as zend_llist_position;
        if !(*current).is_null() {
            return &raw mut (**current).data as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void;
        }
    }
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn zend_llist_get_prev_ex(
    mut l: *mut zend_llist,
    mut pos: *mut zend_llist_position,
) -> *mut ::core::ffi::c_void {
    let mut current: *mut zend_llist_position = if !pos.is_null() {
        pos
    } else {
        &raw mut (*l).traverse_ptr
    };
    if !(*current).is_null() {
        *current = (**current).prev as zend_llist_position;
        if !(*current).is_null() {
            return &raw mut (**current).data as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void;
        }
    }
    return NULL;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);

// ---------------------------------------------------------------------------
// Fixups (hand-written, round 5).
// ---------------------------------------------------------------------------

// SysV AMD64 va_list, by value (24 bytes). Same hand-written struct as
// rounds 4 (zend_API) and 5 (zend_ast, zend_ptr_stack); see
// fixup-zend_API.py for the verification notes. x86_64 SysV-specific.
#[repr(C)]
pub struct VaListImpl {
    gp_offset: u32,
    fp_offset: u32,
    overflow_arg_area: *mut ::core::ffi::c_void,
    reg_save_area: *mut ::core::ffi::c_void,
}

fn va_list_align_up(x: usize, a: usize) -> usize {
    (x + a - 1) & !(a - 1)
}

impl VaListImpl {
    pub unsafe fn from_va_list(ap: ::core::ffi::VaList<'_>) -> VaListImpl {
        ::std::mem::transmute(ap)
    }

    pub unsafe fn as_va_list(&mut self) -> ::core::ffi::VaList<'_> {
        ::std::mem::transmute_copy(self)
    }

    pub unsafe fn arg<T: 'static>(&mut self) -> T {
        let size = ::std::mem::size_of::<T>();
        assert!(
            size <= 8,
            "php-c2rust VaListImpl::arg: type larger than 8 bytes is unsupported"
        );
        let is_fp = ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f64>()
            || ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f32>();
        if is_fp {
            if self.fp_offset + 16 <= 48 + 16 * 16 {
                let ptr =
                    (self.reg_save_area as *mut u8).add(self.fp_offset as usize) as *const T;
                self.fp_offset += 16;
                return ::std::ptr::read_unaligned(ptr);
            }
            let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
            self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
            return ::std::ptr::read_unaligned(ovf as *const T);
        }
        if self.gp_offset < 48 {
            let ptr = (self.reg_save_area as *mut u8).add(self.gp_offset as usize);
            self.gp_offset += 8;
            let mut out = ::std::mem::MaybeUninit::<T>::uninit();
            ::std::ptr::copy_nonoverlapping(ptr, out.as_mut_ptr() as *mut u8, size);
            return out.assume_init();
        }
        let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
        self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
        let mut out = ::std::mem::MaybeUninit::<T>::uninit();
        ::std::ptr::copy_nonoverlapping(ovf as *const u8, out.as_mut_ptr() as *mut u8, size);
        out.assume_init()
    }
}
