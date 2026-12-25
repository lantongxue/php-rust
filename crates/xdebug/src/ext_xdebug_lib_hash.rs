extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
    fn xdebug_llist_alloc(dtor: xdebug_llist_dtor) -> *mut xdebug_llist;
    fn xdebug_llist_insert_next(
        l: *mut xdebug_llist,
        e: *mut xdebug_llist_element,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_llist_remove(
        l: *mut xdebug_llist,
        e: *mut xdebug_llist_element,
        user: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_llist_destroy(l: *mut xdebug_llist, user: *mut ::core::ffi::c_void);
}
pub type size_t = usize;
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type xdebug_llist_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist_element {
    pub ptr: *mut ::core::ffi::c_void,
    pub prev: *mut _xdebug_llist_element,
    pub next: *mut _xdebug_llist_element,
}
pub type xdebug_llist_element = _xdebug_llist_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist {
    pub head: *mut xdebug_llist_element,
    pub tail: *mut xdebug_llist_element,
    pub dtor: xdebug_llist_dtor,
    pub size: size_t,
}
pub type xdebug_llist = _xdebug_llist;
pub type xdebug_hash_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type xdebug_hash_apply_sorter_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash {
    pub table: *mut *mut xdebug_llist,
    pub dtor: xdebug_hash_dtor_t,
    pub sorter: xdebug_hash_apply_sorter_t,
    pub slots: ::core::ffi::c_int,
    pub size: size_t,
}
pub type xdebug_hash = _xdebug_hash;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash_key {
    pub value: C2RustUnnamed,
    pub type_0: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub str_0: C2RustUnnamed_0,
    pub num: ::core::ffi::c_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub val: *mut ::core::ffi::c_char,
    pub len: ::core::ffi::c_uint,
}
pub type xdebug_hash_key = _xdebug_hash_key;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash_element {
    pub ptr: *mut ::core::ffi::c_void,
    pub key: xdebug_hash_key,
}
pub type xdebug_hash_element = _xdebug_hash_element;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const XDEBUG_HASH_KEY_IS_STRING: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_HASH_KEY_IS_NUM: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn xdebug_hash_key_to_str(
    mut key: *mut xdebug_hash_key,
    mut new_len: *mut ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    tmp = calloc(
        (*key).value.str_0.len.wrapping_add(1 as ::core::ffi::c_uint) as size_t,
        1 as size_t,
    ) as *mut ::core::ffi::c_char;
    memcpy(
        tmp as *mut ::core::ffi::c_void,
        (*key).value.str_0.val as *const ::core::ffi::c_void,
        (*key).value.str_0.len as size_t,
    );
    *new_len = (*key).value.str_0.len as ::core::ffi::c_int;
    return tmp;
}
unsafe extern "C" fn xdebug_hash_str(
    mut key: *const ::core::ffi::c_char,
    mut key_length: ::core::ffi::c_uint,
) -> ::core::ffi::c_ulong {
    let mut p: *mut ::core::ffi::c_char = key as *mut ::core::ffi::c_char;
    let mut end: *mut ::core::ffi::c_char = (key as *mut ::core::ffi::c_char)
        .offset(key_length as isize);
    let mut h: ::core::ffi::c_ulong = 5381 as ::core::ffi::c_ulong;
    while p < end {
        h = h.wrapping_add(h << 5 as ::core::ffi::c_int);
        let fresh1 = p;
        p = p.offset(1);
        h ^= *fresh1 as ::core::ffi::c_ulong;
    }
    return h;
}
unsafe extern "C" fn xdebug_hash_num(
    mut key: ::core::ffi::c_ulong,
) -> ::core::ffi::c_ulong {
    key = key.wrapping_add(!(key << 15 as ::core::ffi::c_int));
    key ^= key >> 10 as ::core::ffi::c_int;
    key = key.wrapping_add(key << 3 as ::core::ffi::c_int);
    key ^= key >> 6 as ::core::ffi::c_int;
    key = key.wrapping_add(key << 11 as ::core::ffi::c_int);
    key ^= key >> 16 as ::core::ffi::c_int;
    return key;
}
unsafe extern "C" fn hash_element_dtor(
    mut u: *mut ::core::ffi::c_void,
    mut ele: *mut ::core::ffi::c_void,
) {
    let mut e: *mut xdebug_hash_element = ele as *mut xdebug_hash_element;
    let mut h: *mut xdebug_hash = u as *mut xdebug_hash;
    if (*e).key.type_0 == XDEBUG_HASH_KEY_IS_STRING {
        free((*e).key.value.str_0.val as *mut ::core::ffi::c_void);
    }
    if (*h).dtor.is_some() {
        (*h).dtor.expect("non-null function pointer")((*e).ptr);
    }
    free(e as *mut ::core::ffi::c_void);
    e = ::core::ptr::null_mut::<xdebug_hash_element>();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_hash_alloc(
    mut slots: ::core::ffi::c_int,
    mut dtor: xdebug_hash_dtor_t,
) -> *mut xdebug_hash {
    let mut h: *mut xdebug_hash = ::core::ptr::null_mut::<xdebug_hash>();
    let mut i: ::core::ffi::c_int = 0;
    h = malloc(::core::mem::size_of::<xdebug_hash>() as size_t) as *mut xdebug_hash;
    (*h).dtor = dtor;
    (*h).sorter = None;
    (*h).size = 0 as size_t;
    (*h).slots = slots;
    (*h).table = malloc(
        (slots as size_t)
            .wrapping_mul(::core::mem::size_of::<*mut xdebug_llist>() as size_t),
    ) as *mut *mut xdebug_llist;
    i = 0 as ::core::ffi::c_int;
    while i < (*h).slots {
        let ref mut fresh0 = *(*h).table.offset(i as isize);
        *fresh0 = xdebug_llist_alloc(
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                    ) -> (),
                >,
                xdebug_llist_dtor,
            >(
                Some(
                    hash_element_dtor
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            ),
        );
        i += 1;
    }
    return h;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_hash_alloc_with_sort(
    mut slots: ::core::ffi::c_int,
    mut dtor: xdebug_hash_dtor_t,
    mut sorter: xdebug_hash_apply_sorter_t,
) -> *mut xdebug_hash {
    let mut h: *mut xdebug_hash = ::core::ptr::null_mut::<xdebug_hash>();
    h = xdebug_hash_alloc(slots, dtor);
    (*h).sorter = sorter;
    return h;
}
unsafe extern "C" fn xdebug_hash_key_compare(
    mut key1: *mut xdebug_hash_key,
    mut key2: *mut xdebug_hash_key,
) -> ::core::ffi::c_int {
    if (*key1).type_0 == XDEBUG_HASH_KEY_IS_NUM {
        if (*key2).type_0 == XDEBUG_HASH_KEY_IS_STRING {
            return 0 as ::core::ffi::c_int;
        }
        if (*key1).value.num == (*key2).value.num {
            return 1 as ::core::ffi::c_int;
        }
    } else {
        if (*key2).type_0 == XDEBUG_HASH_KEY_IS_NUM {
            return 0 as ::core::ffi::c_int;
        }
        if (*key1).value.str_0.len == (*key2).value.str_0.len
            && *(*key1).value.str_0.val as ::core::ffi::c_int
                == *(*key2).value.str_0.val as ::core::ffi::c_int
            && memcmp(
                (*key1).value.str_0.val as *const ::core::ffi::c_void,
                (*key2).value.str_0.val as *const ::core::ffi::c_void,
                (*key1).value.str_0.len as size_t,
            ) == 0 as ::core::ffi::c_int
        {
            return 1 as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_hash_add_or_update(
    mut h: *mut xdebug_hash,
    mut str_key: *const ::core::ffi::c_char,
    mut str_key_len: ::core::ffi::c_uint,
    mut num_key: ::core::ffi::c_ulong,
    mut p: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut e: *mut xdebug_hash_element = ::core::ptr::null_mut::<xdebug_hash_element>();
    let mut tmp: xdebug_hash_key = _xdebug_hash_key {
        value: C2RustUnnamed {
            str_0: C2RustUnnamed_0 {
                val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                len: 0,
            },
        },
        type_0: 0,
    };
    let mut l: *mut xdebug_llist = ::core::ptr::null_mut::<xdebug_llist>();
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut slot: ::core::ffi::c_int = 0;
    slot = (if php_zend_type_core::ptr_is_present(str_key.is_null()) {
        xdebug_hash_str(str_key, str_key_len)
    } else {
        xdebug_hash_num(num_key)
    })
        .wrapping_rem((*h).slots as ::core::ffi::c_ulong) as ::core::ffi::c_int;
    l = *(*h).table.offset(slot as isize);
    if !(str_key as *mut ::core::ffi::c_char).is_null() {
        tmp.value.str_0.val = str_key as *mut ::core::ffi::c_char;
        tmp.value.str_0.len = str_key_len;
        tmp.type_0 = XDEBUG_HASH_KEY_IS_STRING;
    } else {
        tmp.value.str_0.len = 0 as ::core::ffi::c_uint;
        tmp.value.num = num_key;
        tmp.type_0 = XDEBUG_HASH_KEY_IS_NUM;
    }
    le = (*l).head;
    while php_zend_type_core::ptr_is_present(le.is_null()) {
        if xdebug_hash_key_compare(
            &raw mut tmp,
            &raw mut (*((*le).ptr as *mut xdebug_hash_element)).key,
        ) != 0
        {
            let mut to_update: *mut xdebug_hash_element = (*le).ptr
                as *mut xdebug_hash_element;
            if (*h).dtor.is_some() {
                (*h).dtor.expect("non-null function pointer")((*to_update).ptr);
            }
            (*to_update).ptr = p as *mut ::core::ffi::c_void;
            return 1 as ::core::ffi::c_int;
        }
        le = (*le).next as *mut xdebug_llist_element;
    }
    e = malloc(::core::mem::size_of::<xdebug_hash_element>() as size_t)
        as *mut xdebug_hash_element;
    if !(str_key as *mut ::core::ffi::c_char).is_null() {
        (*e).key.value.str_0.val = malloc(str_key_len as size_t)
            as *mut ::core::ffi::c_char;
        memcpy(
            (*e).key.value.str_0.val as *mut ::core::ffi::c_void,
            str_key as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            str_key_len as size_t,
        );
        (*e).key.value.str_0.len = str_key_len;
        (*e).key.type_0 = XDEBUG_HASH_KEY_IS_STRING;
    } else {
        (*e).key.value.str_0.len = 0 as ::core::ffi::c_uint;
        (*e).key.value.num = num_key;
        (*e).key.type_0 = XDEBUG_HASH_KEY_IS_NUM;
    }
    (*e).ptr = p as *mut ::core::ffi::c_void;
    if xdebug_llist_insert_next(l, (*l).tail, e as *const ::core::ffi::c_void) != 0 {
        (*h).size = (*h).size.wrapping_add(1);
        return 1 as ::core::ffi::c_int;
    } else {
        return 0 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_hash_extended_delete(
    mut h: *mut xdebug_hash,
    mut str_key: *const ::core::ffi::c_char,
    mut str_key_len: ::core::ffi::c_uint,
    mut num_key: ::core::ffi::c_ulong,
) -> ::core::ffi::c_int {
    let mut l: *mut xdebug_llist = ::core::ptr::null_mut::<xdebug_llist>();
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut tmp: xdebug_hash_key = _xdebug_hash_key {
        value: C2RustUnnamed {
            str_0: C2RustUnnamed_0 {
                val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                len: 0,
            },
        },
        type_0: 0,
    };
    let mut slot: ::core::ffi::c_int = 0;
    slot = (if php_zend_type_core::ptr_is_present(str_key.is_null()) {
        xdebug_hash_str(str_key, str_key_len)
    } else {
        xdebug_hash_num(num_key)
    })
        .wrapping_rem((*h).slots as ::core::ffi::c_ulong) as ::core::ffi::c_int;
    l = *(*h).table.offset(slot as isize);
    if !(str_key as *mut ::core::ffi::c_char).is_null() {
        tmp.value.str_0.val = str_key as *mut ::core::ffi::c_char;
        tmp.value.str_0.len = str_key_len;
        tmp.type_0 = XDEBUG_HASH_KEY_IS_STRING;
    } else {
        tmp.value.str_0.len = 0 as ::core::ffi::c_uint;
        tmp.value.num = num_key;
        tmp.type_0 = XDEBUG_HASH_KEY_IS_NUM;
    }
    le = (*l).head;
    while php_zend_type_core::ptr_is_present(le.is_null()) {
        if xdebug_hash_key_compare(
            &raw mut tmp,
            &raw mut (*((*le).ptr as *mut xdebug_hash_element)).key,
        ) != 0
        {
            xdebug_llist_remove(l, le, h as *mut ::core::ffi::c_void);
            (*h).size = (*h).size.wrapping_sub(1);
            return 1 as ::core::ffi::c_int;
        }
        le = (*le).next as *mut xdebug_llist_element;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_hash_extended_find(
    mut h: *mut xdebug_hash,
    mut str_key: *const ::core::ffi::c_char,
    mut str_key_len: ::core::ffi::c_uint,
    mut num_key: ::core::ffi::c_ulong,
    mut p: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut l: *mut xdebug_llist = ::core::ptr::null_mut::<xdebug_llist>();
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut tmp: xdebug_hash_key = _xdebug_hash_key {
        value: C2RustUnnamed {
            str_0: C2RustUnnamed_0 {
                val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                len: 0,
            },
        },
        type_0: 0,
    };
    let mut slot: ::core::ffi::c_int = 0;
    slot = (if php_zend_type_core::ptr_is_present(str_key.is_null()) {
        xdebug_hash_str(str_key, str_key_len)
    } else {
        xdebug_hash_num(num_key)
    })
        .wrapping_rem((*h).slots as ::core::ffi::c_ulong) as ::core::ffi::c_int;
    l = *(*h).table.offset(slot as isize);
    if !(str_key as *mut ::core::ffi::c_char).is_null() {
        tmp.value.str_0.val = str_key as *mut ::core::ffi::c_char;
        tmp.value.str_0.len = str_key_len;
        tmp.type_0 = XDEBUG_HASH_KEY_IS_STRING;
    } else {
        tmp.value.str_0.len = 0 as ::core::ffi::c_uint;
        tmp.value.num = num_key;
        tmp.type_0 = XDEBUG_HASH_KEY_IS_NUM;
    }
    le = (*l).head;
    while php_zend_type_core::ptr_is_present(le.is_null()) {
        if xdebug_hash_key_compare(
            &raw mut tmp,
            &raw mut (*((*le).ptr as *mut xdebug_hash_element)).key,
        ) != 0
        {
            *p = (*((*le).ptr as *mut xdebug_hash_element)).ptr;
            return 1 as ::core::ffi::c_int;
        }
        le = (*le).next as *mut xdebug_llist_element;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_hash_apply(
    mut h: *mut xdebug_hash,
    mut user: *mut ::core::ffi::c_void,
    mut cb: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut xdebug_hash_element) -> (),
    >,
) {
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*h).slots {
        le = (**(*h).table.offset(i as isize)).head;
        while php_zend_type_core::ptr_is_present(le.is_null()) {
            cb
                .expect(
                    "non-null function pointer",
                )(user, (*le).ptr as *mut xdebug_hash_element);
            le = (*le).next as *mut xdebug_llist_element;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_hash_apply_with_argument(
    mut h: *mut xdebug_hash,
    mut user: *mut ::core::ffi::c_void,
    mut cb: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut xdebug_hash_element,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
    mut argument: *mut ::core::ffi::c_void,
) {
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut i: ::core::ffi::c_int = 0;
    let mut num_items: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut pp_he_list: *mut *mut xdebug_hash_element = ::core::ptr::null_mut::<
        *mut xdebug_hash_element,
    >();
    if (*h).sorter.is_some() {
        i = 0 as ::core::ffi::c_int;
        while i < (*h).slots {
            le = (**(*h).table.offset(i as isize)).head;
            while php_zend_type_core::ptr_is_present(le.is_null()) {
                num_items += 1 as ::core::ffi::c_int;
                le = (*le).next as *mut xdebug_llist_element;
            }
            i += 1;
        }
        pp_he_list = malloc(
            (num_items as usize)
                .wrapping_mul(
                    ::core::mem::size_of::<*mut *mut xdebug_hash_element>() as usize,
                ),
        ) as *mut *mut xdebug_hash_element;
        if php_zend_type_core::ptr_is_present(pp_he_list.is_null()) {
            let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_int;
            while i < (*h).slots {
                le = (**(*h).table.offset(i as isize)).head;
                while php_zend_type_core::ptr_is_present(le.is_null()) {
                    let fresh2 = j;
                    j = j + 1;
                    let ref mut fresh3 = *pp_he_list.offset(fresh2 as isize);
                    *fresh3 = (*le).ptr as *mut xdebug_hash_element;
                    le = (*le).next as *mut xdebug_llist_element;
                }
                i += 1;
            }
            qsort(
                pp_he_list as *mut ::core::ffi::c_void,
                num_items as size_t,
                ::core::mem::size_of::<*mut xdebug_llist_element>() as size_t,
                (*h).sorter as __compar_fn_t,
            );
            i = 0 as ::core::ffi::c_int;
            while i < num_items {
                cb
                    .expect(
                        "non-null function pointer",
                    )(user, *pp_he_list.offset(i as isize), argument);
                i += 1;
            }
            free(pp_he_list as *mut ::core::ffi::c_void);
            return;
        }
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*h).slots {
        le = (**(*h).table.offset(i as isize)).head;
        while php_zend_type_core::ptr_is_present(le.is_null()) {
            cb
                .expect(
                    "non-null function pointer",
                )(user, (*le).ptr as *mut xdebug_hash_element, argument);
            le = (*le).next as *mut xdebug_llist_element;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_hash_destroy(mut h: *mut xdebug_hash) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*h).slots {
        xdebug_llist_destroy(
            *(*h).table.offset(i as isize),
            h as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
    free((*h).table as *mut ::core::ffi::c_void);
    free(h as *mut ::core::ffi::c_void);
}
