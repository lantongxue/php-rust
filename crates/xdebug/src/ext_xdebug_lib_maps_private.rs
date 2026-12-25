extern "C" {
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn xdebug_hash_alloc(
        slots: ::core::ffi::c_int,
        dtor: xdebug_hash_dtor_t,
    ) -> *mut xdebug_hash;
    fn xdebug_hash_extended_find(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_destroy(h: *mut xdebug_hash);
    fn xdebug_str_add_fmt(xs: *mut xdebug_str, fmt: *const ::core::ffi::c_char, ...);
    fn xdebug_str_new() -> *mut xdebug_str;
    fn xdebug_str_copy(orig: *mut xdebug_str) -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_strndup(
        s: *const ::core::ffi::c_char,
        length: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
}
pub type size_t = usize;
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
pub struct xdebug_str {
    pub l: size_t,
    pub a: size_t,
    pub d: *mut ::core::ffi::c_char,
    pub rc: size_t,
    pub is_static: bool,
}
pub type xdebug_vector_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_vector {
    pub capacity: size_t,
    pub count: size_t,
    pub element_size: size_t,
    pub data: *mut ::core::ffi::c_void,
    pub dtor: xdebug_vector_dtor,
}
pub type xdebug_vector = _xdebug_vector;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_path_map_range {
    pub remote_begin: ::core::ffi::c_int,
    pub remote_end: ::core::ffi::c_int,
    pub local_flags: ::core::ffi::c_int,
    pub local_path: *mut xdebug_str,
    pub local_begin: ::core::ffi::c_int,
    pub local_end: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_path_mapping {
    pub type_0: ::core::ffi::c_int,
    pub ref_count: ::core::ffi::c_int,
    pub remote_path: *mut xdebug_str,
    pub m: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub local_path: *mut xdebug_str,
    pub line_ranges: *mut xdebug_vector,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_path_maps {
    pub remote_to_local_map: *mut xdebug_hash,
    pub local_to_remote_map: *mut xdebug_hash,
}
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
#[inline]
unsafe extern "C" fn xdebug_vector_pop(mut v: *mut xdebug_vector) {
    (*v)
        .dtor
        .expect(
            "non-null function pointer",
        )(
        ((*v).data as *mut ::core::ffi::c_char)
            .offset(
                (*v).count.wrapping_sub(1 as size_t).wrapping_mul((*v).element_size)
                    as isize,
            ) as *mut ::core::ffi::c_void,
    );
    (*v).count = (*v).count.wrapping_sub(1);
}
#[inline]
unsafe extern "C" fn xdebug_vector_element_get(
    mut v: *mut xdebug_vector,
    mut index: size_t,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::ptr_is_absent(v.is_null()) || index >= (*v).count {
        return NULL;
    }
    return ((*v).data as *mut ::core::ffi::c_char)
        .offset(index.wrapping_mul((*v).element_size) as isize)
        as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn xdebug_vector_alloc(
    mut element_size: size_t,
    mut dtor: xdebug_vector_dtor,
) -> *mut xdebug_vector {
    let mut tmp: *mut xdebug_vector = ::core::ptr::null_mut::<xdebug_vector>();
    tmp = malloc(::core::mem::size_of::<xdebug_vector>() as size_t)
        as *mut xdebug_vector;
    (*tmp).capacity = 0 as size_t;
    (*tmp).count = 0 as size_t;
    (*tmp).data = NULL;
    (*tmp).dtor = dtor;
    (*tmp).element_size = element_size;
    return tmp;
}
#[inline]
unsafe extern "C" fn xdebug_vector_destroy(mut v: *mut xdebug_vector) {
    while php_zend_type_core::value_is_nonzero((*v).count) {
        xdebug_vector_pop(v);
    }
    free((*v).data);
    free(v as *mut ::core::ffi::c_void);
}
pub const XDEBUG_PATH_MAP_TYPE_UNKNOWN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_TYPE_DIRECTORY: ::core::ffi::c_int = 1;
pub const XDEBUG_PATH_MAP_TYPE_FILE: ::core::ffi::c_int = 2;
pub const XDEBUG_PATH_MAP_TYPE_LINES: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_TYPE_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_FLAGS_SKIP: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
unsafe extern "C" fn do_local_binary_search(
    mut line_ranges: *mut xdebug_vector,
    mut low: ::core::ffi::c_int,
    mut high: ::core::ffi::c_int,
    mut remote_line: size_t,
    mut local_path: *mut *mut xdebug_str,
    mut local_line: *mut size_t,
) -> bool {
    while low <= high {
        let mut mid: ::core::ffi::c_int = low + (high - low) / 2 as ::core::ffi::c_int;
        let mut ptr: *mut xdebug_path_map_range = xdebug_vector_element_get(
            line_ranges,
            mid as size_t,
        ) as *mut xdebug_path_map_range;
        if (*ptr).remote_begin == (*ptr).remote_end
            && (*ptr).local_begin == (*ptr).local_end
            && remote_line == (*ptr).remote_begin as size_t
        {
            *local_path = (*ptr).local_path;
            *local_line = (*ptr).local_begin as size_t;
            return true_0 != 0;
        }
        if (*ptr).local_begin == (*ptr).local_end
            && remote_line >= (*ptr).remote_begin as size_t
            && remote_line <= (*ptr).remote_end as size_t
        {
            *local_path = (*ptr).local_path;
            *local_line = (*ptr).local_begin as size_t;
            return true_0 != 0;
        }
        if remote_line >= (*ptr).remote_begin as size_t
            && remote_line <= (*ptr).remote_end as size_t
        {
            *local_path = (*ptr).local_path;
            *local_line = remote_line
                .wrapping_sub((*ptr).remote_begin as size_t)
                .wrapping_add((*ptr).local_begin as size_t);
            return true_0 != 0;
        }
        if remote_line < (*ptr).remote_begin as size_t {
            high = mid - 1 as ::core::ffi::c_int;
        } else {
            low = mid + 1 as ::core::ffi::c_int;
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn find_local_line_number_from_ranges(
    mut remote_line: size_t,
    mut line_ranges: *mut xdebug_vector,
    mut local_path: *mut *mut xdebug_str,
    mut local_line: *mut size_t,
) -> bool {
    return do_local_binary_search(
        line_ranges,
        0 as ::core::ffi::c_int,
        (*line_ranges).count.wrapping_sub(1 as size_t) as ::core::ffi::c_int,
        remote_line,
        local_path,
        local_line,
    );
}
#[no_mangle]
pub unsafe extern "C" fn remote_to_local(
    mut maps: *mut xdebug_path_maps,
    mut remote_path: *const ::core::ffi::c_char,
    mut remote_line: size_t,
    mut local_path: *mut *mut xdebug_str,
    mut local_line: *mut size_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut result: *mut xdebug_path_mapping = ::core::ptr::null_mut::<
        xdebug_path_mapping,
    >();
    let mut map: *mut xdebug_hash = (*maps).remote_to_local_map;
    if xdebug_hash_extended_find(
        map,
        remote_path,
        strlen(remote_path) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut result as *mut *mut ::core::ffi::c_void,
    ) == 0
    {
        let mut end_slash: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut directory: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        end_slash = strrchr(remote_path as *mut ::core::ffi::c_char, DEFAULT_SLASH);
        if php_zend_type_core::ptr_is_absent(end_slash.is_null()) {
            return XDEBUG_PATH_MAP_TYPE_UNKNOWN;
        }
        directory = xdebug_strndup(
            remote_path,
            (end_slash.offset_from(remote_path) as ::core::ffi::c_long
                + 1 as ::core::ffi::c_long) as ::core::ffi::c_int,
        );
        end_slash = strrchr(directory, DEFAULT_SLASH);
        loop {
            let mut n: size_t = (end_slash.offset_from(directory) as ::core::ffi::c_long
                + 1 as ::core::ffi::c_long) as size_t;
            if xdebug_hash_extended_find(
                map,
                directory,
                n as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
                &raw mut result as *mut *mut ::core::ffi::c_void,
            ) != 0
            {
                if php_zend_type_core::flags_any_set((*result).type_0, XDEBUG_PATH_MAP_FLAGS_SKIP) {
                    free(directory as *mut ::core::ffi::c_void);
                    current_block = 15188762257592019964;
                    break;
                } else if (*result).type_0 == XDEBUG_PATH_MAP_TYPE_DIRECTORY {
                    *local_line = remote_line;
                    *local_path = xdebug_str_new();
                    xdebug_str_add_fmt(
                        *local_path,
                        b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                        (*(*result).m.local_path).d,
                        remote_path.offset(n as isize),
                    );
                    free(directory as *mut ::core::ffi::c_void);
                    return XDEBUG_PATH_MAP_TYPE_DIRECTORY;
                }
            }
            end_slash = strrnchr(directory, DEFAULT_SLASH, n.wrapping_sub(1 as size_t));
            if php_zend_type_core::ptr_is_absent(end_slash.is_null()) {
                current_block = 8831408221741692167;
                break;
            }
        }
        match current_block {
            15188762257592019964 => {}
            _ => {
                free(directory as *mut ::core::ffi::c_void);
                return XDEBUG_PATH_MAP_TYPE_UNKNOWN;
            }
        }
    } else if !(php_zend_type_core::flags_any_set((*result).type_0, XDEBUG_PATH_MAP_FLAGS_SKIP)) {
        match (*result).type_0 {
            XDEBUG_PATH_MAP_TYPE_DIRECTORY | XDEBUG_PATH_MAP_TYPE_FILE => {
                *local_path = xdebug_str_copy((*result).m.local_path);
                *local_line = remote_line;
                return (*result).type_0;
            }
            XDEBUG_PATH_MAP_TYPE_LINES => {
                let mut result_path: *mut xdebug_str = ::core::ptr::null_mut::<
                    xdebug_str,
                >();
                let mut result_line: size_t = 0;
                if php_zend_type_core::ptr_is_absent((*result).m.line_ranges.is_null()) {
                    return XDEBUG_PATH_MAP_TYPE_UNKNOWN;
                }
                if !find_local_line_number_from_ranges(
                    remote_line,
                    (*result).m.line_ranges,
                    &raw mut result_path,
                    &raw mut result_line,
                ) {
                    return XDEBUG_PATH_MAP_TYPE_UNKNOWN;
                }
                if php_zend_type_core::ptr_is_present(result_path.is_null()) {
                    *local_path = xdebug_str_copy(result_path);
                    *local_line = result_line;
                    return (*result).type_0;
                }
            }
            _ => {
                '_c2rust_label: {
                    __assert_fail(
                        b"false\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/hatch/workspace/php-rust/tmp/r607/build/src/lib/maps/maps_private.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        159 as ::core::ffi::c_uint,
                        b"int remote_to_local(xdebug_path_maps *, const char *, size_t, xdebug_str **, size_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                };
            }
        }
    }
    *local_path = ::core::ptr::null_mut::<xdebug_str>();
    *local_line = -(1 as ::core::ffi::c_int) as size_t;
    return XDEBUG_PATH_MAP_FLAGS_SKIP;
}
unsafe extern "C" fn do_remote_binary_search(
    mut line_ranges: *mut xdebug_vector,
    mut low: ::core::ffi::c_int,
    mut high: ::core::ffi::c_int,
    mut local_line: size_t,
    mut remote_path: *mut *mut xdebug_str,
    mut remote_line: *mut size_t,
) -> bool {
    while low <= high {
        let mut mid: ::core::ffi::c_int = low + (high - low) / 2 as ::core::ffi::c_int;
        let mut ptr: *mut xdebug_path_map_range = xdebug_vector_element_get(
            line_ranges,
            mid as size_t,
        ) as *mut xdebug_path_map_range;
        if (*ptr).local_begin == (*ptr).local_end
            && (*ptr).remote_begin == (*ptr).remote_end
            && local_line == (*ptr).local_begin as size_t
        {
            *remote_path = (*ptr).local_path;
            *remote_line = (*ptr).remote_begin as size_t;
            return true_0 != 0;
        }
        if (*ptr).remote_begin == (*ptr).remote_end
            && local_line >= (*ptr).local_begin as size_t
            && local_line <= (*ptr).local_end as size_t
        {
            *remote_path = (*ptr).local_path;
            *remote_line = (*ptr).remote_begin as size_t;
            return true_0 != 0;
        }
        if local_line >= (*ptr).local_begin as size_t
            && local_line <= (*ptr).local_end as size_t
        {
            *remote_path = (*ptr).local_path;
            *remote_line = local_line
                .wrapping_sub((*ptr).local_begin as size_t)
                .wrapping_add((*ptr).remote_begin as size_t);
            return true_0 != 0;
        }
        if local_line < (*ptr).local_begin as size_t {
            high = mid - 1 as ::core::ffi::c_int;
        } else {
            low = mid + 1 as ::core::ffi::c_int;
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn find_remote_line_number_from_ranges(
    mut local_line: size_t,
    mut line_ranges: *mut xdebug_vector,
    mut remote_path: *mut *mut xdebug_str,
    mut remote_line: *mut size_t,
) -> bool {
    return do_remote_binary_search(
        line_ranges,
        0 as ::core::ffi::c_int,
        (*line_ranges).count.wrapping_sub(1 as size_t) as ::core::ffi::c_int,
        local_line,
        remote_path,
        remote_line,
    );
}
#[no_mangle]
pub unsafe extern "C" fn local_to_remote(
    mut maps: *mut xdebug_path_maps,
    mut local_path: *const ::core::ffi::c_char,
    mut local_line: size_t,
    mut remote_path: *mut *mut xdebug_str,
    mut remote_line: *mut size_t,
) -> ::core::ffi::c_int {
    let mut result: *mut xdebug_path_mapping = ::core::ptr::null_mut::<
        xdebug_path_mapping,
    >();
    let mut map: *mut xdebug_hash = (*maps).local_to_remote_map;
    if xdebug_hash_extended_find(
        map,
        local_path,
        strlen(local_path) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut result as *mut *mut ::core::ffi::c_void,
    ) == 0
    {
        let mut end_slash: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut directory: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        end_slash = strrchr(local_path as *mut ::core::ffi::c_char, DEFAULT_SLASH);
        if php_zend_type_core::ptr_is_absent(end_slash.is_null()) {
            return XDEBUG_PATH_MAP_TYPE_UNKNOWN;
        }
        directory = xdebug_strndup(
            local_path,
            (end_slash.offset_from(local_path) as ::core::ffi::c_long
                + 1 as ::core::ffi::c_long) as ::core::ffi::c_int,
        );
        end_slash = strrchr(directory, DEFAULT_SLASH);
        loop {
            let mut n: size_t = (end_slash.offset_from(directory) as ::core::ffi::c_long
                + 1 as ::core::ffi::c_long) as size_t;
            if xdebug_hash_extended_find(
                map,
                directory,
                n as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
                &raw mut result as *mut *mut ::core::ffi::c_void,
            ) != 0
            {
                if (*result).type_0 == XDEBUG_PATH_MAP_TYPE_DIRECTORY {
                    *remote_line = local_line;
                    *remote_path = xdebug_str_new();
                    xdebug_str_add_fmt(
                        *remote_path,
                        b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                        (*(*result).remote_path).d,
                        local_path.offset(n as isize),
                    );
                    free(directory as *mut ::core::ffi::c_void);
                    return XDEBUG_PATH_MAP_TYPE_DIRECTORY;
                }
            }
            end_slash = strrnchr(directory, DEFAULT_SLASH, n.wrapping_sub(1 as size_t));
            if php_zend_type_core::ptr_is_absent(end_slash.is_null()) {
                break;
            }
        }
        free(directory as *mut ::core::ffi::c_void);
        return XDEBUG_PATH_MAP_TYPE_UNKNOWN;
    }
    if php_zend_type_core::flags_any_set((*result).type_0, XDEBUG_PATH_MAP_FLAGS_SKIP) {
        '_c2rust_label: {
            __assert_fail(
                b"false\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r607/build/src/lib/maps/maps_private.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                254 as ::core::ffi::c_uint,
                b"int local_to_remote(xdebug_path_maps *, const char *, size_t, xdebug_str **, size_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        };
    }
    match (*result).type_0 {
        XDEBUG_PATH_MAP_TYPE_DIRECTORY | XDEBUG_PATH_MAP_TYPE_FILE => {
            *remote_path = xdebug_str_copy((*result).remote_path);
            *remote_line = local_line;
        }
        XDEBUG_PATH_MAP_TYPE_LINES => {
            let mut result_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
            let mut result_line: size_t = 0;
            if !find_remote_line_number_from_ranges(
                local_line,
                (*result).m.line_ranges,
                &raw mut result_path,
                &raw mut result_line,
            ) {
                return XDEBUG_PATH_MAP_TYPE_UNKNOWN;
            }
            *remote_path = xdebug_str_copy(result_path);
            *remote_line = result_line;
        }
        _ => {}
    }
    return (*result).type_0;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_maps_ctor() -> *mut xdebug_path_maps {
    let mut tmp: *mut xdebug_path_maps = calloc(
        1 as size_t,
        ::core::mem::size_of::<xdebug_path_maps>() as size_t,
    ) as *mut xdebug_path_maps;
    (*tmp).remote_to_local_map = xdebug_hash_alloc(
        128 as ::core::ffi::c_int,
        Some(
            xdebug_path_mapping_dtor
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
    );
    (*tmp).local_to_remote_map = xdebug_hash_alloc(
        128 as ::core::ffi::c_int,
        Some(
            xdebug_path_mapping_dtor
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
    );
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_maps_dtor(mut maps: *mut xdebug_path_maps) {
    xdebug_hash_destroy((*maps).remote_to_local_map);
    xdebug_hash_destroy((*maps).local_to_remote_map);
    free(maps as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_map_range_set(
    mut range: *mut xdebug_path_map_range,
    mut remote_begin: ::core::ffi::c_int,
    mut remote_end: ::core::ffi::c_int,
    mut local_flags: ::core::ffi::c_int,
    mut local_path: *mut xdebug_str,
    mut local_begin: ::core::ffi::c_int,
    mut local_end: ::core::ffi::c_int,
) {
    (*range).remote_begin = remote_begin;
    (*range).remote_end = remote_end;
    (*range).local_flags = local_flags;
    (*range).local_path = if php_zend_type_core::ptr_is_present(local_path.is_null()) {
        xdebug_str_copy(local_path)
    } else {
        ::core::ptr::null_mut::<xdebug_str>()
    };
    (*range).local_begin = local_begin;
    (*range).local_end = local_end;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_map_range_copy(
    mut from: *mut xdebug_path_map_range,
    mut to: *mut xdebug_path_map_range,
) {
    (*to).remote_begin = (*from).remote_begin;
    (*to).remote_end = (*from).remote_end;
    (*to).local_flags = (*from).local_flags;
    (*to).local_path = if php_zend_type_core::ptr_is_present((*from).local_path.is_null()) {
        xdebug_str_copy((*from).local_path)
    } else {
        ::core::ptr::null_mut::<xdebug_str>()
    };
    (*to).local_begin = (*from).local_begin;
    (*to).local_end = (*from).local_end;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_map_range_dtor(
    mut range: *mut xdebug_path_map_range,
) {
    if php_zend_type_core::ptr_is_present((*range).local_path.is_null()) {
        xdebug_str_free((*range).local_path);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_mapping_ctor(
    mut type_0: ::core::ffi::c_int,
) -> *mut xdebug_path_mapping {
    let mut tmp: *mut xdebug_path_mapping = calloc(
        1 as size_t,
        ::core::mem::size_of::<xdebug_path_mapping>() as size_t,
    ) as *mut xdebug_path_mapping;
    (*tmp).type_0 = type_0;
    (*tmp).ref_count = 1 as ::core::ffi::c_int;
    '_c2rust_label: {
        if type_0 & 0xf0 as ::core::ffi::c_int == 0 {} else {
            __assert_fail(
                b"!(type & XDEBUG_PATH_MAP_FLAGS_MASK)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r607/build/src/lib/maps/maps_private.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                337 as ::core::ffi::c_uint,
                b"xdebug_path_mapping *xdebug_path_mapping_ctor(int)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if type_0 & XDEBUG_PATH_MAP_TYPE_MASK == XDEBUG_PATH_MAP_TYPE_LINES {
        (*tmp).m.line_ranges = xdebug_vector_alloc(
            ::core::mem::size_of::<xdebug_path_map_range>() as size_t,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut xdebug_path_map_range) -> ()>,
                xdebug_vector_dtor,
            >(
                Some(
                    xdebug_path_map_range_dtor
                        as unsafe extern "C" fn(*mut xdebug_path_map_range) -> (),
                ),
            ),
        );
    } else {
        (*tmp).m.local_path = ::core::ptr::null_mut::<xdebug_str>();
    }
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_mapping_dtor(
    mut mapping: *mut ::core::ffi::c_void,
) {
    let mut tmp: *mut xdebug_path_mapping = mapping as *mut xdebug_path_mapping;
    (*tmp).ref_count -= 1;
    if (*tmp).ref_count > 0 as ::core::ffi::c_int {
        return;
    }
    if php_zend_type_core::ptr_is_present((*tmp).remote_path.is_null()) {
        xdebug_str_free((*tmp).remote_path);
    }
    if (*tmp).type_0 == XDEBUG_PATH_MAP_TYPE_LINES {
        if php_zend_type_core::ptr_is_present((*tmp).m.line_ranges.is_null()) {
            xdebug_vector_destroy((*tmp).m.line_ranges);
        }
    } else if php_zend_type_core::ptr_is_present((*tmp).m.local_path.is_null()) {
        xdebug_str_free((*tmp).m.local_path);
    }
    free(tmp as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_mapping_copy(
    mut mapping: *mut xdebug_path_mapping,
) -> *mut xdebug_path_mapping {
    let mut tmp: *mut xdebug_path_mapping = mapping;
    (*tmp).ref_count += 1;
    return tmp;
}
unsafe extern "C" fn strrnchr(
    mut s_: *const ::core::ffi::c_char,
    mut c_: ::core::ffi::c_int,
    mut n: size_t,
) -> *mut ::core::ffi::c_char {
    let mut s: *mut ::core::ffi::c_char = *(&raw mut s_ as *mut ::core::ffi::c_void
        as *mut *mut ::core::ffi::c_char);
    let mut c: ::core::ffi::c_char = c_ as ::core::ffi::c_char;
    let mut end: *mut ::core::ffi::c_char = s.offset(n as isize)
        as *mut ::core::ffi::c_char;
    let mut r: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    while s != end {
        if *s as ::core::ffi::c_int == c as ::core::ffi::c_int {
            r = s;
        }
        if *s == 0 {
            break;
        }
        s = s.offset(1);
    }
    return r;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
