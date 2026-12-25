#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
extern "C" {
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn xdebug_hash_alloc(
        slots: ::core::ffi::c_int,
        dtor: xdebug_hash_dtor_t,
    ) -> *mut xdebug_hash;
    fn xdebug_hash_add_or_update(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_extended_find(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_apply_with_argument(
        h: *mut xdebug_hash,
        user: *mut ::core::ffi::c_void,
        cb: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut xdebug_hash_element,
                *mut ::core::ffi::c_void,
            ) -> (),
        >,
        argument: *mut ::core::ffi::c_void,
    );
    fn xdebug_hash_destroy(h: *mut xdebug_hash);
    fn xdebug_str_add(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_addl(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        le: ::core::ffi::c_int,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_new() -> *mut xdebug_str;
    fn xdebug_str_create_from_char(c: *mut ::core::ffi::c_char) -> *mut xdebug_str;
    fn xdebug_str_copy(orig: *mut xdebug_str) -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_str_is_equal(s1: *mut xdebug_str, s2: *mut xdebug_str) -> bool;
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn xdebug_path_map_range_set(
        from: *mut xdebug_path_map_range,
        remote_begin: ::core::ffi::c_int,
        remote_end: ::core::ffi::c_int,
        local_flags: ::core::ffi::c_int,
        local_path: *mut xdebug_str,
        local_begin: ::core::ffi::c_int,
        local_end: ::core::ffi::c_int,
    );
    fn xdebug_path_mapping_ctor(type_0: ::core::ffi::c_int) -> *mut xdebug_path_mapping;
    fn xdebug_path_mapping_dtor(mapping: *mut ::core::ffi::c_void);
    fn xdebug_path_mapping_copy(
        mapping: *mut xdebug_path_mapping,
    ) -> *mut xdebug_path_mapping;
    fn xdebug_trim(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn xdebug_strndup(
        s: *const ::core::ffi::c_char,
        length: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
}
pub type size_t = usize;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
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
    pub m: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
    pub local_path: *mut xdebug_str,
    pub line_ranges: *mut xdebug_vector,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_path_maps {
    pub remote_to_local_map: *mut xdebug_hash,
    pub local_to_remote_map: *mut xdebug_hash,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct path_maps_parser_state {
    pub error_code: ::core::ffi::c_int,
    pub error_line: ::core::ffi::c_int,
    pub error_message: *mut ::core::ffi::c_char,
    pub copy_error: bool,
    pub current_local_prefix: *mut ::core::ffi::c_char,
    pub current_remote_prefix: *mut ::core::ffi::c_char,
    pub current_working_directory: *mut ::core::ffi::c_char,
    pub current_file: *mut FILE,
    pub current_line_no: size_t,
    pub file_rules: *mut xdebug_hash,
}
pub type map_element = ::core::ffi::c_uint;
pub const LOCAL: map_element = 1;
pub const REMOTE: map_element = 0;
unsafe extern "C" fn __xdebug_grow_vector_if_needed(mut v: *mut xdebug_vector) {
    if (*v).count.wrapping_add(1 as size_t) > (*v).capacity {
        if php_zend_type_core::value_is_zero((*v).capacity) {
            (*v).capacity = 32 as size_t;
        } else {
            (*v).capacity = (*v)
                .capacity
                .wrapping_mul(3 as size_t)
                .wrapping_div(2 as size_t);
        }
        (*v).data = realloc((*v).data, (*v).capacity.wrapping_mul((*v).element_size));
    }
}
#[inline]
unsafe extern "C" fn xdebug_vector_push(
    mut v: *mut xdebug_vector,
) -> *mut ::core::ffi::c_void {
    let mut tmp_top: *mut ::core::ffi::c_void = NULL;
    __xdebug_grow_vector_if_needed(v);
    (*v).count = (*v).count.wrapping_add(1);
    tmp_top = ((*v).data as *mut ::core::ffi::c_char)
        .offset(
            (*v).count.wrapping_sub(1 as size_t).wrapping_mul((*v).element_size) as isize,
        ) as *mut ::core::ffi::c_void;
    memset(tmp_top, '\0' as i32, (*v).element_size);
    return tmp_top;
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
pub const XDEBUG_PATH_MAP_TYPE_UNKNOWN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_TYPE_DIRECTORY: ::core::ffi::c_int = 1;
pub const XDEBUG_PATH_MAP_TYPE_FILE: ::core::ffi::c_int = 2;
pub const XDEBUG_PATH_MAP_TYPE_LINES: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_TYPE_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_FLAGS_SKIP: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_FLAGS_MASK: ::core::ffi::c_int = 0xf0 as ::core::ffi::c_int;
unsafe extern "C" fn path_maps_parser_state_ctor(
    mut state: *mut path_maps_parser_state,
) {
    (*state).error_code = PATH_MAPS_OK;
    (*state).error_message = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*state).copy_error = false_0 != 0;
    (*state).current_file = ::core::ptr::null_mut::<FILE>();
    (*state).current_line_no = 0 as size_t;
    (*state).current_local_prefix = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*state).current_remote_prefix = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*state).current_working_directory = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*state).file_rules = xdebug_hash_alloc(
        256 as ::core::ffi::c_int,
        Some(
            xdebug_path_mapping_dtor
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
    );
}
unsafe extern "C" fn path_maps_parser_state_dtor(
    mut state: *mut path_maps_parser_state,
) {
    (*state).error_code = PATH_MAPS_OK;
    if php_zend_type_core::ptr_is_present((*state).error_message.is_null()) {
        free((*state).error_message as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*state).current_local_prefix.is_null()) {
        free((*state).current_local_prefix as *mut ::core::ffi::c_void);
        (*state).current_local_prefix = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*state).current_remote_prefix.is_null()) {
        free((*state).current_remote_prefix as *mut ::core::ffi::c_void);
        (*state).current_remote_prefix = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*state).current_working_directory.is_null()) {
        free((*state).current_working_directory as *mut ::core::ffi::c_void);
        (*state).current_working_directory = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
    if php_zend_type_core::ptr_is_present((*state).current_file.is_null()) {
        fclose((*state).current_file);
        (*state).current_file = ::core::ptr::null_mut::<FILE>();
    }
    if php_zend_type_core::ptr_is_present((*state).file_rules.is_null()) {
        xdebug_hash_destroy((*state).file_rules);
    }
}
unsafe extern "C" fn state_set_error(
    mut state: *mut path_maps_parser_state,
    mut error_code: ::core::ffi::c_int,
    mut error_message: *const ::core::ffi::c_char,
) {
    (*state).error_code = error_code;
    (*state).error_line = (*state).current_line_no as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present((*state).error_message.is_null()) {
        free((*state).error_message as *mut ::core::ffi::c_void);
    }
    (*state).error_message = strdup(error_message);
}
unsafe extern "C" fn state_get_error_code(
    mut state: *mut path_maps_parser_state,
) -> ::core::ffi::c_int {
    return (*state).error_code;
}
unsafe extern "C" fn state_get_error_line(
    mut state: *mut path_maps_parser_state,
) -> ::core::ffi::c_int {
    return (*state).error_line;
}
unsafe extern "C" fn state_get_error_message(
    mut state: *mut path_maps_parser_state,
) -> *mut ::core::ffi::c_char {
    return strdup((*state).error_message);
}
unsafe extern "C" fn state_open_file(
    mut state: *mut path_maps_parser_state,
    mut filename: *const ::core::ffi::c_char,
) -> bool {
    let mut tmp: *mut FILE = fopen(
        filename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        state_set_error(
            state,
            PATH_MAPS_CANT_OPEN_FILE,
            b"Can't open file\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    (*state).current_file = tmp;
    return true_0 != 0;
}
unsafe extern "C" fn is_valid_prefix(
    mut state: *mut path_maps_parser_state,
    mut prefix: *const ::core::ffi::c_char,
) -> bool {
    if *prefix.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '\0' as i32
    {
        state_set_error(
            state,
            PATH_MAPS_INVALID_PREFIX,
            b"Prefix is empty\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    if *prefix.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '.' as i32
    {
        if *prefix.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '/' as i32
        {
            let mut message: *mut ::core::ffi::c_char = xdebug_sprintf(
                b"Prefix is not a valid relative path: '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                prefix,
            );
            state_set_error(state, PATH_MAPS_INVALID_PREFIX, message);
            free(message as *mut ::core::ffi::c_void);
            return false_0 != 0;
        }
        return true_0 != 0;
    }
    if *prefix.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        != '/' as i32
    {
        let mut message_0: *mut ::core::ffi::c_char = xdebug_sprintf(
            b"Prefix is not an absolute or relative path: '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            prefix,
        );
        state_set_error(state, PATH_MAPS_INVALID_PREFIX, message_0);
        free(message_0 as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn state_set_remote_prefix(
    mut state: *mut path_maps_parser_state,
    mut prefix: *const ::core::ffi::c_char,
) -> bool {
    let mut trimmed_prefix: *mut ::core::ffi::c_char = xdebug_trim(prefix);
    if !is_valid_prefix(state, trimmed_prefix) {
        free(trimmed_prefix as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    (*state).current_remote_prefix = trimmed_prefix;
    return true_0 != 0;
}
unsafe extern "C" fn state_set_local_prefix(
    mut state: *mut path_maps_parser_state,
    mut prefix: *const ::core::ffi::c_char,
) -> bool {
    let mut trimmed_prefix: *mut ::core::ffi::c_char = xdebug_trim(prefix);
    if !is_valid_prefix(state, trimmed_prefix) {
        free(trimmed_prefix as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    (*state).current_local_prefix = trimmed_prefix;
    return true_0 != 0;
}
#[no_mangle]
pub static mut mapping_type_as_string: [*const ::core::ffi::c_char; 5] = [
    b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
    b"directory\0" as *const u8 as *const ::core::ffi::c_char,
    b"file\0" as *const u8 as *const ::core::ffi::c_char,
    b"line-range\0" as *const u8 as *const ::core::ffi::c_char,
    b"skip\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut element_name_as_string: [*const ::core::ffi::c_char; 2] = [
    b"Remote\0" as *const u8 as *const ::core::ffi::c_char,
    b"Local\0" as *const u8 as *const ::core::ffi::c_char,
];
unsafe extern "C" fn has_no_separator(
    mut state: *mut path_maps_parser_state,
    mut prefix: *const ::core::ffi::c_char,
    mut path: *const ::core::ffi::c_char,
    mut element: map_element,
) -> bool {
    let mut prefix_len: size_t = if php_zend_type_core::ptr_is_present(prefix.is_null()) {
        strlen(prefix)
    } else {
        0 as size_t
    };
    if *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '/' as i32
        && php_zend_type_core::ptr_is_present(prefix.is_null()) && php_zend_type_core::value_is_positive(prefix_len)
        && *prefix.offset(prefix_len.wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int != '/' as i32
    {
        let mut message: *mut ::core::ffi::c_char = xdebug_sprintf(
            b"%s prefix ('%s') does not end with a separator, and mapping line does not begin with a separator ('%s')\0"
                as *const u8 as *const ::core::ffi::c_char,
            element_name_as_string[element as usize],
            prefix,
            path,
        );
        state_set_error(state, PATH_MAPS_NO_SEPARATOR, message);
        free(message as *mut ::core::ffi::c_void);
        return true_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn has_double_separator(
    mut state: *mut path_maps_parser_state,
    mut prefix: *const ::core::ffi::c_char,
    mut path: *const ::core::ffi::c_char,
    mut element: map_element,
) -> bool {
    let mut prefix_len: size_t = if php_zend_type_core::ptr_is_present(prefix.is_null()) {
        strlen(prefix)
    } else {
        0 as size_t
    };
    if *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
        && php_zend_type_core::ptr_is_present(prefix.is_null()) && php_zend_type_core::value_is_positive(prefix_len)
        && *prefix.offset(prefix_len.wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int == '/' as i32
    {
        let mut message: *mut ::core::ffi::c_char = xdebug_sprintf(
            b"%s prefix ends with separator ('%s') and mapping line begins with separator ('%s')\0"
                as *const u8 as *const ::core::ffi::c_char,
            element_name_as_string[element as usize],
            prefix,
            path,
        );
        state_set_error(state, PATH_MAPS_DOUBLE_SEPARATOR, message);
        free(message as *mut ::core::ffi::c_void);
        return true_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn extract_line_range(
    mut state: *mut path_maps_parser_state,
    mut element: *const ::core::ffi::c_char,
    mut element_length: *mut ::core::ffi::c_int,
    mut begin: *mut ::core::ffi::c_int,
    mut end: *mut ::core::ffi::c_int,
    mut element_type: map_element,
) -> bool {
    let mut colon: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut minus: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    colon = strrchr(element, ':' as i32);
    if php_zend_type_core::ptr_is_absent(colon.is_null()) {
        return true_0 != 0;
    }
    if colon == element {
        let mut message: *mut ::core::ffi::c_char = xdebug_sprintf(
            b"%s element: Element only contains a range, but no path: '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            element_name_as_string[element_type as usize],
            colon,
        );
        state_set_error(state, PATH_MAPS_WRONG_RANGE, message);
        free(message as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    if colon > element
        && *colon.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
            == '/' as i32
    {
        let mut message_0: *mut ::core::ffi::c_char = xdebug_sprintf(
            b"%s element: Ranges are not supported with directories: '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            element_name_as_string[element_type as usize],
            element,
        );
        state_set_error(state, PATH_MAPS_WRONG_RANGE, message_0);
        free(message_0 as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    minus = strchr(colon, '-' as i32);
    if php_zend_type_core::ptr_is_absent(minus.is_null()) {
        let mut end_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut lineno: ::core::ffi::c_int = 0;
        lineno = strtol(
            colon.offset(1 as ::core::ffi::c_int as isize),
            &raw mut end_ptr,
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
        if *end_ptr as ::core::ffi::c_int != '\0' as i32 {
            let mut message_1: *mut ::core::ffi::c_char = xdebug_sprintf(
                b"%s element: Non-number found as range: '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                element_name_as_string[element_type as usize],
                colon,
            );
            state_set_error(state, PATH_MAPS_WRONG_RANGE, message_1);
            free(message_1 as *mut ::core::ffi::c_void);
            return false_0 != 0;
        }
        if lineno < 1 as ::core::ffi::c_int {
            let mut message_2: *mut ::core::ffi::c_char = xdebug_sprintf(
                b"%s element: Line number much be larger than 0: '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                element_name_as_string[element_type as usize],
                element,
            );
            state_set_error(state, PATH_MAPS_WRONG_RANGE, message_2);
            free(message_2 as *mut ::core::ffi::c_void);
            return false_0 != 0;
        }
        *element_length = colon.offset_from(element) as ::core::ffi::c_long
            as ::core::ffi::c_int;
        *begin = lineno;
        *end = lineno;
        return true_0 != 0;
    }
    if minus == colon.offset(1 as ::core::ffi::c_int as isize) {
        let mut message_3: *mut ::core::ffi::c_char = xdebug_sprintf(
            b"%s element: The starting line number must be provided: '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            element_name_as_string[element_type as usize],
            element,
        );
        state_set_error(state, PATH_MAPS_WRONG_RANGE, message_3);
        free(message_3 as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    let mut end_ptr_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut begin_lineno: ::core::ffi::c_int = 0;
    let mut end_lineno: ::core::ffi::c_int = 0;
    begin_lineno = strtol(
        colon.offset(1 as ::core::ffi::c_int as isize),
        &raw mut end_ptr_0,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
    if *end_ptr_0 as ::core::ffi::c_int != '-' as i32 {
        let mut message_4: *mut ::core::ffi::c_char = xdebug_sprintf(
            b"%s element: Non-number found as begin range: '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            element_name_as_string[element_type as usize],
            colon,
        );
        state_set_error(state, PATH_MAPS_WRONG_RANGE, message_4);
        free(message_4 as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    end_lineno = strtol(
        minus.offset(1 as ::core::ffi::c_int as isize),
        &raw mut end_ptr_0,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
    if *end_ptr_0 as ::core::ffi::c_int != '\0' as i32 {
        let mut message_5: *mut ::core::ffi::c_char = xdebug_sprintf(
            b"%s element: Non-number found as end range: '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            element_name_as_string[element_type as usize],
            colon,
        );
        state_set_error(state, PATH_MAPS_WRONG_RANGE, message_5);
        free(message_5 as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    if end_lineno < begin_lineno {
        let mut message_6: *mut ::core::ffi::c_char = xdebug_sprintf(
            b"%s element: End of range (%d) is before start of range (%d): '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            element_name_as_string[element_type as usize],
            begin_lineno,
            end_lineno,
            colon,
        );
        state_set_error(state, PATH_MAPS_WRONG_RANGE, message_6);
        free(message_6 as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    *element_length = colon.offset_from(element) as ::core::ffi::c_long
        as ::core::ffi::c_int;
    *begin = begin_lineno;
    *end = end_lineno;
    return true_0 != 0;
}
unsafe extern "C" fn prepare_remote_element(
    mut state: *mut path_maps_parser_state,
    mut buffer: *const ::core::ffi::c_char,
    mut equals: *const ::core::ffi::c_char,
    mut type_0: *mut ::core::ffi::c_int,
    mut remote_begin: *mut ::core::ffi::c_int,
    mut remote_end: *mut ::core::ffi::c_int,
) -> *mut xdebug_str {
    let mut remote_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut remote_part: *mut ::core::ffi::c_char = xdebug_strndup(
        buffer,
        equals.offset_from(buffer) as ::core::ffi::c_long as ::core::ffi::c_int,
    );
    let mut trimmed: *mut ::core::ffi::c_char = xdebug_trim(remote_part);
    let mut trimmed_length: ::core::ffi::c_int = strlen(trimmed) as ::core::ffi::c_int;
    let mut begin: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut end: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if trimmed_length < 1 as ::core::ffi::c_int {
        state_set_error(
            state,
            PATH_MAPS_GARBAGE,
            b"Remote part is empty\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else if !has_no_separator(state, (*state).current_remote_prefix, trimmed, REMOTE) {
        if !has_double_separator(
            state,
            (*state).current_remote_prefix,
            trimmed,
            REMOTE,
        ) {
            *type_0 = XDEBUG_PATH_MAP_TYPE_FILE;
            if extract_line_range(
                state,
                trimmed,
                &raw mut trimmed_length,
                &raw mut begin,
                &raw mut end,
                REMOTE,
            ) {
                if begin > 0 as ::core::ffi::c_int {
                    *type_0 = XDEBUG_PATH_MAP_TYPE_LINES;
                    *remote_begin = begin;
                    *remote_end = end;
                }
                if *trimmed.offset((trimmed_length - 1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int == '/' as i32
                {
                    *type_0 = XDEBUG_PATH_MAP_TYPE_DIRECTORY;
                }
                if php_zend_type_core::ptr_is_present((*state).current_remote_prefix.is_null()) {
                    if *(*state)
                        .current_remote_prefix
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '.' as i32
                    {
                        remote_path = xdebug_str_create_from_char(
                            (*state).current_working_directory,
                        );
                        xdebug_str_add(
                            remote_path,
                            (*state)
                                .current_remote_prefix
                                .offset(1 as ::core::ffi::c_int as isize),
                            false_0,
                        );
                    } else {
                        remote_path = xdebug_str_create_from_char(
                            (*state).current_remote_prefix,
                        );
                    }
                } else {
                    remote_path = xdebug_str_new();
                }
                if *trimmed.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == '.' as i32
                    && *trimmed.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '/' as i32
                {
                    xdebug_str_add(
                        remote_path,
                        (*state).current_working_directory,
                        false_0,
                    );
                    xdebug_str_addl(
                        remote_path,
                        trimmed.offset(1 as ::core::ffi::c_int as isize),
                        trimmed_length - 1 as ::core::ffi::c_int,
                        false_0,
                    );
                } else {
                    xdebug_str_addl(remote_path, trimmed, trimmed_length, false_0);
                }
                free(trimmed as *mut ::core::ffi::c_void);
                free(remote_part as *mut ::core::ffi::c_void);
                return remote_path;
            }
        }
    }
    free(trimmed as *mut ::core::ffi::c_void);
    free(remote_part as *mut ::core::ffi::c_void);
    return ::core::ptr::null_mut::<xdebug_str>();
}
unsafe extern "C" fn prepare_local_element(
    mut state: *mut path_maps_parser_state,
    mut equals: *const ::core::ffi::c_char,
    mut type_0: *mut ::core::ffi::c_int,
    mut local_begin: *mut ::core::ffi::c_int,
    mut local_end: *mut ::core::ffi::c_int,
) -> *mut xdebug_str {
    let mut current_block: u64;
    let mut local_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut trimmed: *mut ::core::ffi::c_char = xdebug_trim(
        equals.offset(1 as ::core::ffi::c_int as isize),
    );
    let mut trimmed_length: ::core::ffi::c_int = strlen(trimmed) as ::core::ffi::c_int;
    let mut begin: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut end: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if trimmed_length < 1 as ::core::ffi::c_int {
        state_set_error(
            state,
            PATH_MAPS_GARBAGE,
            b"Local part is empty\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        if strcmp(b"SKIP\0" as *const u8 as *const ::core::ffi::c_char, trimmed)
            == 0 as ::core::ffi::c_int
        {
            *type_0 = XDEBUG_PATH_MAP_FLAGS_SKIP;
            *local_begin = -(1 as ::core::ffi::c_int);
            *local_end = -(1 as ::core::ffi::c_int);
            local_path = ::core::ptr::null_mut::<xdebug_str>();
            current_block = 11460775172859283136;
        } else if has_no_separator(
            state,
            (*state).current_local_prefix,
            trimmed,
            LOCAL,
        ) {
            current_block = 5412539315833957503;
        } else if has_double_separator(
            state,
            (*state).current_local_prefix,
            trimmed,
            LOCAL,
        ) {
            current_block = 5412539315833957503;
        } else {
            *type_0 = XDEBUG_PATH_MAP_TYPE_FILE;
            if !extract_line_range(
                state,
                trimmed,
                &raw mut trimmed_length,
                &raw mut begin,
                &raw mut end,
                LOCAL,
            ) {
                current_block = 5412539315833957503;
            } else {
                if begin > 0 as ::core::ffi::c_int {
                    *type_0 = XDEBUG_PATH_MAP_TYPE_LINES;
                    *local_begin = begin;
                    *local_end = end;
                }
                if *trimmed.offset((trimmed_length - 1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int == '/' as i32
                {
                    *type_0 = XDEBUG_PATH_MAP_TYPE_DIRECTORY;
                }
                if php_zend_type_core::ptr_is_present((*state).current_local_prefix.is_null()) {
                    if *(*state)
                        .current_local_prefix
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '.' as i32
                    {
                        local_path = xdebug_str_create_from_char(
                            (*state).current_working_directory,
                        );
                        xdebug_str_add(
                            local_path,
                            (*state)
                                .current_local_prefix
                                .offset(1 as ::core::ffi::c_int as isize),
                            false_0,
                        );
                    } else {
                        local_path = xdebug_str_create_from_char(
                            (*state).current_local_prefix,
                        );
                    }
                } else {
                    local_path = xdebug_str_new();
                }
                if *trimmed.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == '.' as i32
                    && *trimmed.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '/' as i32
                {
                    xdebug_str_add(
                        local_path,
                        (*state).current_working_directory,
                        false_0,
                    );
                    xdebug_str_addl(
                        local_path,
                        trimmed.offset(1 as ::core::ffi::c_int as isize),
                        trimmed_length - 1 as ::core::ffi::c_int,
                        false_0,
                    );
                } else {
                    xdebug_str_addl(local_path, trimmed, trimmed_length, false_0);
                }
                current_block = 11460775172859283136;
            }
        }
        match current_block {
            5412539315833957503 => {}
            _ => {
                free(trimmed as *mut ::core::ffi::c_void);
                return local_path;
            }
        }
    }
    *type_0 = XDEBUG_PATH_MAP_TYPE_UNKNOWN;
    free(trimmed as *mut ::core::ffi::c_void);
    return ::core::ptr::null_mut::<xdebug_str>();
}
unsafe extern "C" fn state_add_rule(
    mut state: *mut path_maps_parser_state,
    mut buffer: *const ::core::ffi::c_char,
    mut equals: *const ::core::ffi::c_char,
) -> bool {
    let mut current_block: u64;
    let mut existing_path_mapping: *mut xdebug_path_mapping = ::core::ptr::null_mut::<
        xdebug_path_mapping,
    >();
    let mut remote_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut local_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut remote_type: ::core::ffi::c_int = XDEBUG_PATH_MAP_TYPE_UNKNOWN;
    let mut local_type: ::core::ffi::c_int = XDEBUG_PATH_MAP_TYPE_UNKNOWN;
    let mut remote_begin: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut remote_end: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut local_begin: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut local_end: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    remote_path = prepare_remote_element(
        state,
        buffer,
        equals,
        &raw mut remote_type,
        &raw mut remote_begin,
        &raw mut remote_end,
    );
    if php_zend_type_core::ptr_is_present(remote_path.is_null()) {
        local_path = prepare_local_element(
            state,
            equals,
            &raw mut local_type,
            &raw mut local_begin,
            &raw mut local_end,
        );
        if !(local_type == XDEBUG_PATH_MAP_TYPE_UNKNOWN) {
            if php_zend_type_core::flags_are_clear(local_type, XDEBUG_PATH_MAP_FLAGS_SKIP) {
                if remote_type != local_type {
                    let mut message: *mut ::core::ffi::c_char = xdebug_sprintf(
                        b"Remote mapping part ('%s') type (%s) must match local mapping part ('%s') type (%s)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*remote_path).d,
                        mapping_type_as_string[remote_type as usize],
                        (*local_path).d,
                        mapping_type_as_string[local_type as usize],
                    );
                    state_set_error(state, PATH_MAPS_MISMATCHED_TYPES, message);
                    free(message as *mut ::core::ffi::c_void);
                    current_block = 5849545590741549338;
                } else if remote_type == XDEBUG_PATH_MAP_TYPE_LINES
                    && local_begin != local_end
                    && remote_end - remote_begin != local_end - local_begin
                {
                    let mut message_0: *mut ::core::ffi::c_char = xdebug_sprintf(
                        b"The remote range span (%d-%d) needs to have the same difference (%d) as the local range span (%d-%d) difference (%d)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        remote_begin,
                        remote_end,
                        remote_end - remote_begin,
                        local_begin,
                        local_end,
                        local_end - local_begin,
                    );
                    state_set_error(state, PATH_MAPS_WRONG_RANGE, message_0);
                    free(message_0 as *mut ::core::ffi::c_void);
                    current_block = 5849545590741549338;
                } else {
                    current_block = 8236137900636309791;
                }
            } else {
                current_block = 8236137900636309791;
            }
            match current_block {
                5849545590741549338 => {}
                _ => {
                    if xdebug_hash_extended_find(
                        (*state).file_rules,
                        (*remote_path).d,
                        (*remote_path).l as ::core::ffi::c_uint,
                        0 as ::core::ffi::c_ulong,
                        &raw mut existing_path_mapping as *mut *mut ::core::ffi::c_void,
                    ) != 0
                    {
                        let mut tail_range: *mut xdebug_path_map_range = ::core::ptr::null_mut::<
                            xdebug_path_map_range,
                        >();
                        let mut new_range: *mut xdebug_path_map_range = ::core::ptr::null_mut::<
                            xdebug_path_map_range,
                        >();
                        if (*existing_path_mapping).type_0 != XDEBUG_PATH_MAP_TYPE_LINES
                        {
                            let mut message_1: *mut ::core::ffi::c_char = xdebug_sprintf(
                                b"An entry for '%s' is already present, but it is not a line range entry. You can't mix them\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                remote_path,
                            );
                            state_set_error(
                                state,
                                PATH_MAPS_MIXING_PATH_AND_LINES,
                                message_1,
                            );
                            free(message_1 as *mut ::core::ffi::c_void);
                            current_block = 5849545590741549338;
                        } else {
                            tail_range = xdebug_vector_element_get(
                                (*existing_path_mapping).m.line_ranges,
                                (*(*existing_path_mapping).m.line_ranges)
                                    .count
                                    .wrapping_sub(1 as size_t),
                            ) as *mut xdebug_path_map_range;
                            if php_zend_type_core::flags_are_clear(local_type, XDEBUG_PATH_MAP_FLAGS_SKIP)
                                && (*tail_range).local_flags & XDEBUG_PATH_MAP_FLAGS_SKIP
                                    == 0
                                && !xdebug_str_is_equal(
                                    (*tail_range).local_path,
                                    local_path,
                                )
                            {
                                let mut message_2: *mut ::core::ffi::c_char = xdebug_sprintf(
                                    b"The local path (%s) must match earlier local paths (%s) for the same remote path (%s)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*local_path).d,
                                    (*(*tail_range).local_path).d,
                                    (*remote_path).d,
                                );
                                state_set_error(state, PATH_MAPS_WRONG_RANGE, message_2);
                                free(message_2 as *mut ::core::ffi::c_void);
                                current_block = 5849545590741549338;
                            } else if php_zend_type_core::flags_are_clear(local_type, XDEBUG_PATH_MAP_FLAGS_SKIP)
                                && remote_begin <= (*tail_range).remote_end
                            {
                                let mut message_3: *mut ::core::ffi::c_char = xdebug_sprintf(
                                    b"The remote range begin line (%d) must be higher than the previous range end line (%d)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    remote_begin,
                                    (*tail_range).remote_end,
                                );
                                state_set_error(state, PATH_MAPS_WRONG_RANGE, message_3);
                                free(message_3 as *mut ::core::ffi::c_void);
                                current_block = 5849545590741549338;
                            } else if php_zend_type_core::flags_are_clear(local_type, XDEBUG_PATH_MAP_FLAGS_SKIP)
                                && local_begin <= (*tail_range).local_end
                            {
                                let mut message_4: *mut ::core::ffi::c_char = xdebug_sprintf(
                                    b"The local range begin line (%d) must be higher than the previous range end line (%d)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    local_begin,
                                    (*tail_range).local_end,
                                );
                                state_set_error(state, PATH_MAPS_WRONG_RANGE, message_4);
                                free(message_4 as *mut ::core::ffi::c_void);
                                current_block = 5849545590741549338;
                            } else {
                                new_range = xdebug_vector_push(
                                    (*existing_path_mapping).m.line_ranges,
                                ) as *mut xdebug_path_map_range;
                                xdebug_path_map_range_set(
                                    new_range,
                                    remote_begin,
                                    remote_end,
                                    local_type & XDEBUG_PATH_MAP_FLAGS_MASK,
                                    local_path,
                                    local_begin,
                                    local_end,
                                );
                                xdebug_str_free(remote_path);
                                if php_zend_type_core::ptr_is_present(local_path.is_null()) {
                                    xdebug_str_free(local_path);
                                }
                                current_block = 11626999923138678822;
                            }
                        }
                    } else {
                        let mut tmp: *mut xdebug_path_mapping = xdebug_path_mapping_ctor(
                            remote_type,
                        );
                        let mut new_range_0: *mut xdebug_path_map_range = ::core::ptr::null_mut::<
                            xdebug_path_map_range,
                        >();
                        (*tmp).remote_path = remote_path;
                        if remote_type == XDEBUG_PATH_MAP_TYPE_LINES {
                            new_range_0 = xdebug_vector_push((*tmp).m.line_ranges)
                                as *mut xdebug_path_map_range;
                            xdebug_path_map_range_set(
                                new_range_0,
                                remote_begin,
                                remote_end,
                                local_type & XDEBUG_PATH_MAP_FLAGS_MASK,
                                local_path,
                                local_begin,
                                local_end,
                            );
                        } else {
                            (*tmp).type_0 = (*tmp).type_0
                                | local_type & XDEBUG_PATH_MAP_FLAGS_MASK;
                            if php_zend_type_core::ptr_is_present(local_path.is_null()) {
                                (*tmp).m.local_path = xdebug_str_copy(local_path);
                            }
                        }
                        xdebug_hash_add_or_update(
                            (*state).file_rules,
                            (*remote_path).d,
                            (*remote_path).l as ::core::ffi::c_uint,
                            0 as ::core::ffi::c_ulong,
                            tmp as *const ::core::ffi::c_void,
                        );
                        if php_zend_type_core::ptr_is_present(local_path.is_null()) {
                            xdebug_str_free(local_path);
                        }
                        current_block = 11626999923138678822;
                    }
                    match current_block {
                        5849545590741549338 => {}
                        _ => return true_0 != 0,
                    }
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(remote_path.is_null()) {
        xdebug_str_free(remote_path);
    }
    if php_zend_type_core::ptr_is_present(local_path.is_null()) {
        xdebug_str_free(local_path);
    }
    return false_0 != 0;
}
unsafe extern "C" fn state_file_read_lines(
    mut state: *mut path_maps_parser_state,
) -> bool {
    let mut buffer: [::core::ffi::c_char; 2048] = [0; 2048];
    (*state).current_line_no = 0 as size_t;
    while !fgets(
            &raw mut buffer as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 2048]>() as ::core::ffi::c_int,
            (*state).current_file,
        )
        .is_null()
    {
        let mut buffer_len: size_t = 0;
        let mut equals: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        (*state).current_line_no = (*state).current_line_no.wrapping_add(1);
        buffer_len = strlen(&raw mut buffer as *mut ::core::ffi::c_char);
        if php_zend_type_core::value_is_zero(buffer_len) {
            state_set_error(
                state,
                PATH_MAPS_EMPTY_LINE,
                b"Empty line, which shouldn't be possible\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
        if buffer[buffer_len.wrapping_sub(1 as size_t) as usize] as ::core::ffi::c_int
            != '\n' as i32
        {
            state_set_error(
                state,
                PATH_MAPS_NO_NEWLINE,
                b"Line does not end in a new line\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
        if php_zend_type_core::value_is_one(buffer_len) {
            continue;
        }
        if strncmp(
            &raw mut buffer as *mut ::core::ffi::c_char,
            b"remote_prefix:\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"remote_prefix:\0" as *const u8 as *const ::core::ffi::c_char),
        ) == 0 as ::core::ffi::c_int
        {
            if !state_set_remote_prefix(
                state,
                (&raw mut buffer as *mut ::core::ffi::c_char)
                    .offset(
                        strlen(
                            b"remote_prefix:\0" as *const u8
                                as *const ::core::ffi::c_char,
                        ) as isize,
                    ),
            ) {
                return false_0 != 0;
            }
        } else if strncmp(
            &raw mut buffer as *mut ::core::ffi::c_char,
            b"local_prefix:\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"local_prefix:\0" as *const u8 as *const ::core::ffi::c_char),
        ) == 0 as ::core::ffi::c_int
        {
            if !state_set_local_prefix(
                state,
                (&raw mut buffer as *mut ::core::ffi::c_char)
                    .offset(
                        strlen(
                            b"local_prefix:\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as isize,
                    ),
            ) {
                return false_0 != 0;
            }
        } else {
            if buffer[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                == '#' as i32
            {
                continue;
            }
            equals = strchr(&raw mut buffer as *mut ::core::ffi::c_char, '=' as i32);
            if php_zend_type_core::ptr_is_absent(equals.is_null()) {
                state_set_error(
                    state,
                    PATH_MAPS_GARBAGE,
                    b"Line is not empty, and has no stanza, assignment, or starts with '#'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            if equals == &raw mut buffer as *mut ::core::ffi::c_char {
                state_set_error(
                    state,
                    PATH_MAPS_GARBAGE,
                    b"Line starts with a '='\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return false_0 != 0;
            }
            if !state_add_rule(
                state,
                &raw mut buffer as *mut ::core::ffi::c_char,
                equals,
            ) {
                return false_0 != 0;
            }
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn copy_rule(
    mut ret: *mut ::core::ffi::c_void,
    mut e: *mut xdebug_hash_element,
    mut state_v: *mut ::core::ffi::c_void,
) {
    let mut state: *mut path_maps_parser_state = state_v as *mut path_maps_parser_state;
    let mut new_rule: *mut xdebug_path_mapping = (*e).ptr as *mut xdebug_path_mapping;
    let mut existing_path_mapping: *mut xdebug_path_mapping = ::core::ptr::null_mut::<
        xdebug_path_mapping,
    >();
    if (*state).copy_error {
        return;
    }
    if xdebug_hash_extended_find(
        ret as *mut xdebug_hash,
        (*(*new_rule).remote_path).d,
        (*(*new_rule).remote_path).l as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut existing_path_mapping as *mut *mut ::core::ffi::c_void,
    ) != 0
    {
        let mut message: *mut xdebug_str = xdebug_str_create_from_char(
            b"Duplicate rules in multiple files for '\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        xdebug_str_addl(
            message,
            (*(*new_rule).remote_path).d,
            (*(*new_rule).remote_path).l as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_str_addl(
            message,
            b"'\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        state_set_error(
            state as *mut path_maps_parser_state,
            PATH_MAPS_DUPLICATE_RULES,
            (*message).d,
        );
        (*state).copy_error = true_0 != 0;
        xdebug_str_free(message);
    } else {
        let mut tmp: *mut xdebug_path_mapping = xdebug_path_mapping_copy(new_rule);
        xdebug_hash_add_or_update(
            ret as *mut xdebug_hash,
            (*(*new_rule).remote_path).d,
            (*(*new_rule).remote_path).l as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            tmp as *const ::core::ffi::c_void,
        );
    };
}
unsafe extern "C" fn copy_rule_reverse(
    mut ret: *mut ::core::ffi::c_void,
    mut e: *mut xdebug_hash_element,
    mut state_v: *mut ::core::ffi::c_void,
) {
    let mut state: *mut path_maps_parser_state = state_v as *mut path_maps_parser_state;
    let mut new_rule: *mut xdebug_path_mapping = (*e).ptr as *mut xdebug_path_mapping;
    let mut existing_path_mapping: *mut xdebug_path_mapping = ::core::ptr::null_mut::<
        xdebug_path_mapping,
    >();
    if (*state).copy_error {
        return;
    }
    if php_zend_type_core::flags_any_set((*new_rule).type_0, XDEBUG_PATH_MAP_FLAGS_SKIP) {
        return;
    }
    match (*new_rule).type_0 & XDEBUG_PATH_MAP_TYPE_MASK {
        XDEBUG_PATH_MAP_TYPE_FILE | XDEBUG_PATH_MAP_TYPE_DIRECTORY => {
            if xdebug_hash_extended_find(
                ret as *mut xdebug_hash,
                (*(*new_rule).m.local_path).d,
                (*(*new_rule).m.local_path).l as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
                &raw mut existing_path_mapping as *mut *mut ::core::ffi::c_void,
            ) != 0
            {
                let mut message: *mut xdebug_str = xdebug_str_create_from_char(
                    b"Duplicate rules in multiple files for '\0" as *const u8
                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                );
                xdebug_str_addl(
                    message,
                    (*(*new_rule).m.local_path).d,
                    (*(*new_rule).m.local_path).l as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                xdebug_str_addl(
                    message,
                    b"'\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                state_set_error(
                    state as *mut path_maps_parser_state,
                    PATH_MAPS_DUPLICATE_RULES,
                    (*message).d,
                );
                (*state).copy_error = true_0 != 0;
                xdebug_str_free(message);
            } else {
                let mut tmp: *mut xdebug_path_mapping = xdebug_path_mapping_copy(
                    new_rule,
                );
                xdebug_hash_add_or_update(
                    ret as *mut xdebug_hash,
                    (*(*new_rule).m.local_path).d,
                    (*(*new_rule).m.local_path).l as ::core::ffi::c_uint,
                    0 as ::core::ffi::c_ulong,
                    tmp as *const ::core::ffi::c_void,
                );
            }
        }
        XDEBUG_PATH_MAP_TYPE_LINES => {
            let mut i: size_t = 0;
            let mut range_cursor: *mut xdebug_path_map_range = ::core::ptr::null_mut::<
                xdebug_path_map_range,
            >();
            let mut reverse_map: *mut xdebug_path_mapping = ::core::ptr::null_mut::<
                xdebug_path_mapping,
            >();
            let mut last_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
            if php_zend_type_core::ptr_is_absent((*new_rule).m.line_ranges.is_null())
                || (*(*new_rule).m.line_ranges).count == 0 as size_t
            {
                return;
            }
            reverse_map = xdebug_path_mapping_ctor(XDEBUG_PATH_MAP_TYPE_LINES);
            range_cursor = xdebug_vector_element_get(
                (*new_rule).m.line_ranges,
                0 as size_t,
            ) as *mut xdebug_path_map_range;
            i = 0 as size_t;
            while i < (*(*new_rule).m.line_ranges).count {
                let mut reverse_range: *mut xdebug_path_map_range = ::core::ptr::null_mut::<
                    xdebug_path_map_range,
                >();
                if !(php_zend_type_core::flags_any_set((*range_cursor).local_flags, XDEBUG_PATH_MAP_FLAGS_SKIP)) {
                    reverse_range = xdebug_vector_push((*reverse_map).m.line_ranges)
                        as *mut xdebug_path_map_range;
                    xdebug_path_map_range_set(
                        reverse_range,
                        (*range_cursor).remote_begin,
                        (*range_cursor).remote_end,
                        (*range_cursor).local_flags & XDEBUG_PATH_MAP_FLAGS_MASK,
                        (*new_rule).remote_path,
                        (*range_cursor).local_begin,
                        (*range_cursor).local_end,
                    );
                    last_path = (*range_cursor).local_path;
                }
                i = i.wrapping_add(1);
                range_cursor = range_cursor.offset(1);
            }
            if (*(*reverse_map).m.line_ranges).count > 0 as size_t {
                xdebug_hash_add_or_update(
                    ret as *mut xdebug_hash,
                    (*last_path).d,
                    (*last_path).l as ::core::ffi::c_uint,
                    0 as ::core::ffi::c_ulong,
                    reverse_map as *const ::core::ffi::c_void,
                );
            } else {
                xdebug_path_mapping_dtor(reverse_map as *mut ::core::ffi::c_void);
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_path_maps_parse_file(
    mut maps: *mut xdebug_path_maps,
    mut cwd: *const ::core::ffi::c_char,
    mut filename: *const ::core::ffi::c_char,
    mut error_code: *mut ::core::ffi::c_int,
    mut error_line: *mut ::core::ffi::c_int,
    mut error_message: *mut *mut ::core::ffi::c_char,
) -> bool {
    let mut state: path_maps_parser_state = path_maps_parser_state {
        error_code: 0,
        error_line: 0,
        error_message: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        copy_error: false,
        current_local_prefix: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        current_remote_prefix: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        current_working_directory: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        current_file: ::core::ptr::null_mut::<FILE>(),
        current_line_no: 0,
        file_rules: ::core::ptr::null_mut::<xdebug_hash>(),
    };
    path_maps_parser_state_ctor(&raw mut state);
    if php_zend_type_core::ptr_is_present(cwd.is_null()) {
        state.current_working_directory = strdup(cwd);
    } else {
        let mut p: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
            ::core::ffi::c_int,
        >();
        *p = 0 as ::core::ffi::c_int;
    }
    if state_open_file(&raw mut state, filename) {
        if state_file_read_lines(&raw mut state) {
            if php_zend_type_core::value_is_zero((*state.file_rules).size) {
                state_set_error(
                    &raw mut state,
                    PATH_MAPS_NO_RULES,
                    b"The map file did not provide any mappings\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                state.copy_error = false_0 != 0;
                xdebug_hash_apply_with_argument(
                    state.file_rules,
                    (*maps).remote_to_local_map as *mut ::core::ffi::c_void,
                    Some(
                        copy_rule
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *mut xdebug_hash_element,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                    &raw mut state as *mut ::core::ffi::c_void,
                );
                if !state.copy_error {
                    state.copy_error = false_0 != 0;
                    xdebug_hash_apply_with_argument(
                        state.file_rules,
                        (*maps).local_to_remote_map as *mut ::core::ffi::c_void,
                        Some(
                            copy_rule_reverse
                                as unsafe extern "C" fn(
                                    *mut ::core::ffi::c_void,
                                    *mut xdebug_hash_element,
                                    *mut ::core::ffi::c_void,
                                ) -> (),
                        ),
                        &raw mut state as *mut ::core::ffi::c_void,
                    );
                    if !state.copy_error {
                        path_maps_parser_state_dtor(&raw mut state);
                        return true_0 != 0;
                    }
                }
            }
        }
    }
    *error_code = state_get_error_code(&raw mut state);
    *error_line = state_get_error_line(&raw mut state);
    *error_message = state_get_error_message(&raw mut state);
    path_maps_parser_state_dtor(&raw mut state);
    return false_0 != 0;
}
pub const PATH_MAPS_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAPS_CANT_OPEN_FILE: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PATH_MAPS_NO_RULES: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PATH_MAPS_EMPTY_LINE: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const PATH_MAPS_NO_NEWLINE: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PATH_MAPS_GARBAGE: ::core::ffi::c_int = 0x5 as ::core::ffi::c_int;
pub const PATH_MAPS_INVALID_PREFIX: ::core::ffi::c_int = 0x6 as ::core::ffi::c_int;
pub const PATH_MAPS_DOUBLE_SEPARATOR: ::core::ffi::c_int = 0x7 as ::core::ffi::c_int;
pub const PATH_MAPS_NO_SEPARATOR: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PATH_MAPS_MISMATCHED_TYPES: ::core::ffi::c_int = 0x9 as ::core::ffi::c_int;
pub const PATH_MAPS_WRONG_RANGE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const PATH_MAPS_DUPLICATE_RULES: ::core::ffi::c_int = 0x11 as ::core::ffi::c_int;
pub const PATH_MAPS_MIXING_PATH_AND_LINES: ::core::ffi::c_int = 0x13
    as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
