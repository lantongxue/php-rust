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
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_vspprintf(
        pbuf: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_llist_init(
        l: *mut zend_llist,
        size: size_t,
        dtor: llist_dtor_func_t,
        persistent: ::core::ffi::c_uchar,
    );
    fn zend_llist_add_element(l: *mut zend_llist, element: *const ::core::ffi::c_void);
    fn zend_llist_destroy(l: *mut zend_llist);
    fn zend_llist_remove_tail(l: *mut zend_llist);
    fn zend_llist_get_first_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_get_next_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_real_init_packed(ht: *mut HashTable);
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn fstat(__fd: ::core::ffi::c_int, __buf: *mut stat) -> ::core::ffi::c_int;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn _is_numeric_string_ex(
        str: *const ::core::ffi::c_char,
        length: size_t,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
        allow_errors: bool,
        oflow_info: *mut ::core::ffi::c_int,
        trailing_data: *mut bool,
    ) -> uint8_t;
    fn convert_to_long(op: *mut zval);
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn _try_convert_to_string(op: *mut zval) -> bool;
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_cast(
        stream: *mut php_stream,
        castas: ::core::ffi::c_int,
        ret: *mut *mut ::core::ffi::c_void,
        show_err: ::core::ffi::c_int,
    ) -> zend_result;
    fn _php_stream_fopen_from_fd(
        fd: ::core::ffi::c_int,
        mode: *const ::core::ffi::c_char,
        persistent_id: *const ::core::ffi::c_char,
        zero_position: bool,
    ) -> *mut php_stream;
    static mut socket_ce: *mut zend_class_entry;
    fn socket_import_file_descriptor(
        socket: PHP_SOCKET,
        retsock: *mut php_socket,
    ) -> bool;
    fn php_set_inet6_addr(
        sin6: *mut sockaddr_in6,
        string: *mut zend_string,
        php_sock: *mut php_socket,
    ) -> ::core::ffi::c_int;
    fn php_set_inet_addr(
        sin: *mut sockaddr_in,
        string: *mut zend_string,
        php_sock: *mut php_socket,
    ) -> ::core::ffi::c_int;
    fn get_ancillary_reg_entry(
        cmsg_level: ::core::ffi::c_int,
        msg_type: ::core::ffi::c_int,
    ) -> *mut ancillary_reg_entry;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn inet_ntop(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_void,
        __buf: *mut ::core::ffi::c_char,
        __len: socklen_t,
    ) -> *const ::core::ffi::c_char;
    fn if_nametoindex(__ifname: *const ::core::ffi::c_char) -> ::core::ffi::c_uint;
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
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type __socklen_t = ::core::ffi::c_uint;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_handlers {
    pub offset: ::core::ffi::c_int,
    pub free_obj: zend_object_free_obj_t,
    pub dtor_obj: zend_object_dtor_obj_t,
    pub clone_obj: zend_object_clone_obj_t,
    pub clone_obj_with: zend_object_clone_obj_with_t,
    pub read_property: zend_object_read_property_t,
    pub write_property: zend_object_write_property_t,
    pub read_dimension: zend_object_read_dimension_t,
    pub write_dimension: zend_object_write_dimension_t,
    pub get_property_ptr_ptr: zend_object_get_property_ptr_ptr_t,
    pub has_property: zend_object_has_property_t,
    pub unset_property: zend_object_unset_property_t,
    pub has_dimension: zend_object_has_dimension_t,
    pub unset_dimension: zend_object_unset_dimension_t,
    pub get_properties: zend_object_get_properties_t,
    pub get_method: zend_object_get_method_t,
    pub get_constructor: zend_object_get_constructor_t,
    pub get_class_name: zend_object_get_class_name_t,
    pub cast_object: zend_object_cast_t,
    pub count_elements: zend_object_count_elements_t,
    pub get_debug_info: zend_object_get_debug_info_t,
    pub get_closure: zend_object_get_closure_t,
    pub get_gc: zend_object_get_gc_t,
    pub do_operation: zend_object_do_operation_t,
    pub compare: zend_object_compare_t,
    pub get_properties_for: zend_object_get_properties_for_t,
}
pub type zend_object_get_properties_for_t = Option<
    unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array,
>;
pub type zend_prop_purpose = _zend_prop_purpose;
pub type _zend_prop_purpose = ::core::ffi::c_uint;
pub const _ZEND_PROP_PURPOSE_NON_EXHAUSTIVE_ENUM: _zend_prop_purpose = 6;
pub const ZEND_PROP_PURPOSE_GET_OBJECT_VARS: _zend_prop_purpose = 5;
pub const ZEND_PROP_PURPOSE_JSON: _zend_prop_purpose = 4;
pub const ZEND_PROP_PURPOSE_VAR_EXPORT: _zend_prop_purpose = 3;
pub const ZEND_PROP_PURPOSE_SERIALIZE: _zend_prop_purpose = 2;
pub const ZEND_PROP_PURPOSE_ARRAY_CAST: _zend_prop_purpose = 1;
pub const ZEND_PROP_PURPOSE_DEBUG: _zend_prop_purpose = 0;
pub type zend_object = _zend_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object {
    pub gc: zend_refcounted_h,
    pub handle: uint32_t,
    pub extra_flags: uint32_t,
    pub ce: *mut zend_class_entry,
    pub handlers: *const zend_object_handlers,
    pub properties: *mut HashTable,
    pub properties_table: [zval; 1],
}
pub type zval = _zval_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zval_struct {
    pub value: zend_value,
    pub u1: C2RustUnnamed_0,
    pub u2: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub next: uint32_t,
    pub cache_slot: uint32_t,
    pub opline_num: uint32_t,
    pub lineno: uint32_t,
    pub num_args: uint32_t,
    pub fe_pos: uint32_t,
    pub fe_iter_idx: uint32_t,
    pub guard: uint32_t,
    pub constant_flags: uint32_t,
    pub extra: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub type_info: uint32_t,
    pub v: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub type_0: uint8_t,
    pub type_flags: uint8_t,
    pub u: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub extra: uint16_t,
}
pub type zend_value = _zend_value;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_value {
    pub lval: zend_long,
    pub dval: ::core::ffi::c_double,
    pub counted: *mut zend_refcounted,
    pub str_0: *mut zend_string,
    pub arr: *mut zend_array,
    pub obj: *mut zend_object,
    pub res: *mut zend_resource,
    pub ref_0: *mut zend_reference,
    pub ast: *mut zend_ast_ref,
    pub zv: *mut zval,
    pub ptr: *mut ::core::ffi::c_void,
    pub ce: *mut zend_class_entry,
    pub func: *mut zend_function,
    pub ww: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub w1: uint32_t,
    pub w2: uint32_t,
}
pub type zend_function = _zend_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_function {
    pub type_0: uint8_t,
    pub quick_arg_flags: uint32_t,
    pub common: C2RustUnnamed_14,
    pub op_array: zend_op_array,
    pub internal_function: zend_internal_function,
}
pub type zend_internal_function = _zend_internal_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_function {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_internal_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub handler: zif_handler,
    pub module: *mut _zend_module_entry,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_frameless_function_info {
    pub handler: *mut ::core::ffi::c_void,
    pub num_args: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_entry {
    pub size: ::core::ffi::c_ushort,
    pub zend_api: ::core::ffi::c_uint,
    pub zend_debug: ::core::ffi::c_uchar,
    pub zts: ::core::ffi::c_uchar,
    pub ini_entry: *const _zend_ini_entry,
    pub deps: *const _zend_module_dep,
    pub name: *const ::core::ffi::c_char,
    pub functions: *const _zend_function_entry,
    pub module_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub module_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub info_func: Option<unsafe extern "C" fn(*mut zend_module_entry) -> ()>,
    pub version: *const ::core::ffi::c_char,
    pub globals_size: size_t,
    pub globals_ptr: *mut ::core::ffi::c_void,
    pub globals_ctor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub globals_dtor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub post_deactivate_func: Option<unsafe extern "C" fn() -> zend_result>,
    pub module_started: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_uchar,
    pub handle: *mut ::core::ffi::c_void,
    pub module_number: ::core::ffi::c_int,
    pub build_id: *const ::core::ffi::c_char,
}
pub type zend_module_entry = _zend_module_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_function_entry {
    pub fname: *const ::core::ffi::c_char,
    pub handler: zif_handler,
    pub arg_info: *const _zend_internal_arg_info,
    pub num_args: uint32_t,
    pub flags: uint32_t,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub doc_comment: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_arg_info {
    pub name: *const ::core::ffi::c_char,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type {
    pub ptr: *mut ::core::ffi::c_void,
    pub type_mask: uint32_t,
}
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
pub type zend_execute_data = _zend_execute_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_execute_data {
    pub opline: *const zend_op,
    pub call: *mut zend_execute_data,
    pub return_value: *mut zval,
    pub func: *mut zend_function,
    pub This: zval,
    pub prev_execute_data: *mut zend_execute_data,
    pub symbol_table: *mut zend_array,
    pub run_time_cache: *mut *mut ::core::ffi::c_void,
    pub extra_named_params: *mut zend_array,
}
pub type zend_array = _zend_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_array {
    pub gc: zend_refcounted_h,
    pub u: C2RustUnnamed_6,
    pub nTableMask: uint32_t,
    pub c2rust_unnamed: C2RustUnnamed_4,
    pub nNumUsed: uint32_t,
    pub nNumOfElements: uint32_t,
    pub nTableSize: uint32_t,
    pub nInternalPointer: uint32_t,
    pub nNextFreeElement: zend_long,
    pub pDestructor: dtor_func_t,
}
pub type dtor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub arHash: *mut uint32_t,
    pub arData: *mut Bucket,
    pub arPacked: *mut zval,
}
pub type Bucket = _Bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _Bucket {
    pub val: zval,
    pub h: zend_ulong,
    pub key: *mut zend_string,
}
pub type zend_string = _zend_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string {
    pub gc: zend_refcounted_h,
    pub h: zend_ulong,
    pub len: size_t,
    pub val: [::core::ffi::c_char; 1],
}
pub type zend_refcounted_h = _zend_refcounted_h;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted_h {
    pub refcount: uint32_t,
    pub u: C2RustUnnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub v: C2RustUnnamed_7,
    pub flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub flags: uint8_t,
    pub _unused: uint8_t,
    pub nIteratorsCount: uint8_t,
    pub _unused2: uint8_t,
}
pub type zend_op = _zend_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op {
    pub handler: zend_vm_opcode_handler_t,
    pub op1: znode_op,
    pub op2: znode_op,
    pub result: znode_op,
    pub extended_value: uint32_t,
    pub lineno: uint32_t,
    pub opcode: uint8_t,
    pub op1_type: uint8_t,
    pub op2_type: uint8_t,
    pub result_type: uint8_t,
}
pub type znode_op = _znode_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _znode_op {
    pub constant: uint32_t,
    pub var: uint32_t,
    pub num: uint32_t,
    pub opline_num: uint32_t,
    pub jmp_offset: uint32_t,
}
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_dep {
    pub name: *const ::core::ffi::c_char,
    pub rel: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_uchar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry {
    pub name: *mut zend_string,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *mut zend_string,
    pub orig_value: *mut zend_string,
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
    pub module_number: ::core::ffi::c_int,
    pub modifiable: uint8_t,
    pub orig_modifiable: uint8_t,
    pub modified: uint8_t,
    pub def: *const zend_ini_entry_def,
}
pub type zend_ini_entry_def = _zend_ini_entry_def;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry_def {
    pub name: *const ::core::ffi::c_char,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *const ::core::ffi::c_char,
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
    pub value_length: uint32_t,
    pub name_length: uint16_t,
    pub modifiable: uint8_t,
}
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = _zend_property_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_property_info {
    pub offset: uint32_t,
    pub flags: uint32_t,
    pub name: *mut zend_string,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
    pub prototype: *const zend_property_info,
    pub hooks: *mut *mut zend_function,
}
pub type zend_class_entry = _zend_class_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_entry {
    pub type_0: ::core::ffi::c_char,
    pub name: *mut zend_string,
    pub c2rust_unnamed: C2RustUnnamed_13,
    pub refcount: ::core::ffi::c_int,
    pub ce_flags: uint32_t,
    pub default_properties_count: ::core::ffi::c_int,
    pub default_static_members_count: ::core::ffi::c_int,
    pub default_properties_table: *mut zval,
    pub default_static_members_table: *mut zval,
    pub static_members_table__ptr: *mut zval,
    pub function_table: HashTable,
    pub properties_info: HashTable,
    pub constants_table: HashTable,
    pub mutable_data__ptr: *mut zend_class_mutable_data,
    pub inheritance_cache: *mut zend_inheritance_cache_entry,
    pub properties_info_table: *mut *mut _zend_property_info,
    pub constructor: *mut zend_function,
    pub destructor: *mut zend_function,
    pub clone: *mut zend_function,
    pub __get: *mut zend_function,
    pub __set: *mut zend_function,
    pub __unset: *mut zend_function,
    pub __isset: *mut zend_function,
    pub __call: *mut zend_function,
    pub __callstatic: *mut zend_function,
    pub __tostring: *mut zend_function,
    pub __debugInfo: *mut zend_function,
    pub __serialize: *mut zend_function,
    pub __unserialize: *mut zend_function,
    pub default_object_handlers: *const zend_object_handlers,
    pub iterator_funcs_ptr: *mut zend_class_iterator_funcs,
    pub arrayaccess_funcs_ptr: *mut zend_class_arrayaccess_funcs,
    pub c2rust_unnamed_0: C2RustUnnamed_12,
    pub get_iterator: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zval,
            ::core::ffi::c_int,
        ) -> *mut zend_object_iterator,
    >,
    pub get_static_method: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_string,
        ) -> *mut zend_function,
    >,
    pub serialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut *mut ::core::ffi::c_uchar,
            *mut size_t,
            *mut zend_serialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub unserialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut zend_class_entry,
            *const ::core::ffi::c_uchar,
            size_t,
            *mut zend_unserialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub num_interfaces: uint32_t,
    pub num_traits: uint32_t,
    pub num_hooked_props: uint32_t,
    pub num_hooked_prop_variance_checks: uint32_t,
    pub c2rust_unnamed_1: C2RustUnnamed_11,
    pub trait_names: *mut zend_class_name,
    pub trait_aliases: *mut *mut zend_trait_alias,
    pub trait_precedences: *mut *mut zend_trait_precedence,
    pub attributes: *mut HashTable,
    pub enum_backing_type: uint32_t,
    pub backed_enum_table: *mut HashTable,
    pub doc_comment: *mut zend_string,
    pub info: C2RustUnnamed_8,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_8 {
    pub user: C2RustUnnamed_10,
    pub internal: C2RustUnnamed_9,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub builtin_functions: *const _zend_function_entry,
    pub module: *mut _zend_module_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
}
pub type HashTable = _zend_array;
pub type zend_trait_precedence = _zend_trait_precedence;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_precedence {
    pub trait_method: zend_trait_method_reference,
    pub num_excludes: uint32_t,
    pub exclude_class_names: [*mut zend_string; 1],
}
pub type zend_trait_method_reference = _zend_trait_method_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_method_reference {
    pub method_name: *mut zend_string,
    pub class_name: *mut zend_string,
}
pub type zend_trait_alias = _zend_trait_alias;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_alias {
    pub trait_method: zend_trait_method_reference,
    pub alias: *mut zend_string,
    pub modifiers: uint32_t,
}
pub type zend_class_name = _zend_class_name;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_name {
    pub name: *mut zend_string,
    pub lc_name: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_11 {
    pub interfaces: *mut *mut zend_class_entry,
    pub interface_names: *mut zend_class_name,
}
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = _zend_object_iterator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator {
    pub std: zend_object,
    pub data: zval,
    pub funcs: *const zend_object_iterator_funcs,
    pub index: zend_ulong,
}
pub type zend_object_iterator_funcs = _zend_object_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator_funcs {
    pub dtor: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub valid: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> zend_result>,
    pub get_current_data: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
    >,
    pub get_current_key: Option<
        unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
    >,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> (),
    >,
    pub get_gc: Option<
        unsafe extern "C" fn(
            *mut zend_object_iterator,
            *mut *mut zval,
            *mut ::core::ffi::c_int,
        ) -> *mut HashTable,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_12 {
    pub create_object: Option<
        unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    >,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_class_entry,
        ) -> ::core::ffi::c_int,
    >,
}
pub type zend_class_arrayaccess_funcs = _zend_class_arrayaccess_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_arrayaccess_funcs {
    pub zf_offsetget: *mut zend_function,
    pub zf_offsetexists: *mut zend_function,
    pub zf_offsetset: *mut zend_function,
    pub zf_offsetunset: *mut zend_function,
}
pub type zend_class_iterator_funcs = _zend_class_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_iterator_funcs {
    pub zf_new_iterator: *mut zend_function,
    pub zf_valid: *mut zend_function,
    pub zf_current: *mut zend_function,
    pub zf_key: *mut zend_function,
    pub zf_next: *mut zend_function,
    pub zf_rewind: *mut zend_function,
}
pub type zend_object_handlers = _zend_object_handlers;
pub type zend_inheritance_cache_entry = _zend_inheritance_cache_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_inheritance_cache_entry {
    pub next: *mut zend_inheritance_cache_entry,
    pub ce: *mut zend_class_entry,
    pub parent: *mut zend_class_entry,
    pub dependencies: *mut zend_class_dependency,
    pub dependencies_count: uint32_t,
    pub num_warnings: uint32_t,
    pub warnings: *mut *mut zend_error_info,
    pub traits_and_interfaces: [*mut zend_class_entry; 1],
}
pub type zend_error_info = _zend_error_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_error_info {
    pub type_0: ::core::ffi::c_int,
    pub lineno: uint32_t,
    pub filename: *mut zend_string,
    pub message: *mut zend_string,
}
pub type zend_class_dependency = _zend_class_dependency;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_dependency {
    pub name: *mut zend_string,
    pub ce: *mut zend_class_entry,
}
pub type zend_class_mutable_data = _zend_class_mutable_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_mutable_data {
    pub default_properties_table: *mut zval,
    pub constants_table: *mut HashTable,
    pub ce_flags: uint32_t,
    pub backed_enum_table: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_13 {
    pub parent: *mut zend_class_entry,
    pub parent_name: *mut zend_string,
}
pub type zend_internal_arg_info = _zend_internal_arg_info;
pub type zend_op_array = _zend_op_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op_array {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub cache_size: ::core::ffi::c_int,
    pub last_var: ::core::ffi::c_int,
    pub last: uint32_t,
    pub opcodes: *mut zend_op,
    pub static_variables_ptr__ptr: *mut HashTable,
    pub static_variables: *mut HashTable,
    pub vars: *mut *mut zend_string,
    pub refcount: *mut uint32_t,
    pub last_live_range: ::core::ffi::c_int,
    pub last_try_catch: ::core::ffi::c_int,
    pub live_range: *mut zend_live_range,
    pub try_catch_array: *mut zend_try_catch_element,
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
    pub last_literal: ::core::ffi::c_int,
    pub num_dynamic_func_defs: uint32_t,
    pub literals: *mut zval,
    pub dynamic_func_defs: *mut *mut zend_op_array,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_try_catch_element = _zend_try_catch_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_try_catch_element {
    pub try_op: uint32_t,
    pub catch_op: uint32_t,
    pub finally_op: uint32_t,
    pub finally_end: uint32_t,
}
pub type zend_live_range = _zend_live_range;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_live_range {
    pub var: uint32_t,
    pub start: uint32_t,
    pub end: uint32_t,
}
pub type zend_arg_info = _zend_arg_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arg_info {
    pub name: *mut zend_string,
    pub type_0: zend_type,
    pub default_value: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_14 {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
}
pub type zend_ast_ref = _zend_ast_ref;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_ref {
    pub gc: zend_refcounted_h,
}
pub type zend_reference = _zend_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_reference {
    pub gc: zend_refcounted_h,
    pub val: zval,
    pub sources: zend_property_info_source_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_property_info_source_list {
    pub ptr: *mut _zend_property_info,
    pub list: uintptr_t,
}
pub type zend_resource = _zend_resource;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_resource {
    pub gc: zend_refcounted_h,
    pub handle: zend_long,
    pub type_0: ::core::ffi::c_int,
    pub ptr: *mut ::core::ffi::c_void,
}
pub type zend_refcounted = _zend_refcounted;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted {
    pub gc: zend_refcounted_h,
}
pub type zend_object_compare_t = Option<
    unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
>;
pub type zend_object_do_operation_t = Option<
    unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result,
>;
pub type zend_object_get_gc_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zval,
        *mut ::core::ffi::c_int,
    ) -> *mut HashTable,
>;
pub type zend_object_get_closure_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zend_class_entry,
        *mut *mut zend_function,
        *mut *mut zend_object,
        bool,
    ) -> zend_result,
>;
pub type zend_object_get_debug_info_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable,
>;
pub type zend_object_count_elements_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result,
>;
pub type zend_object_cast_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result,
>;
pub type zend_object_get_class_name_t = Option<
    unsafe extern "C" fn(*const zend_object) -> *mut zend_string,
>;
pub type zend_object_get_constructor_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
>;
pub type zend_object_unset_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type zend_object_has_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_get_property_ptr_ptr_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_write_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_write_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut zval,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_read_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_clone_obj_with_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *const zend_class_entry,
        *const HashTable,
    ) -> *mut zend_object,
>;
pub type zend_object_clone_obj_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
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
pub type socklen_t = __socklen_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream {
    pub ops: *const php_stream_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub readfilters: php_stream_filter_chain,
    pub writefilters: php_stream_filter_chain,
    pub wrapper: *mut php_stream_wrapper,
    pub wrapperthis: *mut ::core::ffi::c_void,
    pub wrapperdata: zval,
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error: [u8; 2],
    pub mode: [::core::ffi::c_char; 16],
    pub flags: uint32_t,
    pub res: *mut zend_resource,
    pub stdiocast: *mut FILE,
    pub orig_path: *mut ::core::ffi::c_char,
    pub ctx: *mut zend_resource,
    pub position: zend_off_t,
    pub readbuf: *mut ::core::ffi::c_uchar,
    pub readbuflen: size_t,
    pub readpos: zend_off_t,
    pub writepos: zend_off_t,
    pub chunk_size: size_t,
    pub enclosing_stream: *mut _php_stream,
}
// Hand-written bitfield accessors (round 490): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3
    }
    pub fn set_in_free(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1
    }
    pub fn set_eof(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1
    }
    pub fn set___exposed(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
}
pub type php_stream_wrapper = _php_stream_wrapper;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper {
    pub wops: *const php_stream_wrapper_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub is_url: ::core::ffi::c_int,
}
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper_ops {
    pub stream_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub stream_closer: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub url_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_statbuf,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub dir_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub label: *const ::core::ffi::c_char,
    pub unlink: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub rename: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_mkdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_rmdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_metadata: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
}
pub type php_stream_context = _php_stream_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_context {
    pub notifier: *mut php_stream_notifier,
    pub options: zval,
    pub res: *mut zend_resource,
}
pub type php_stream_notifier = _php_stream_notifier;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_notifier {
    pub func: php_stream_notification_func,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_notifier) -> ()>,
    pub ptr: *mut ::core::ffi::c_void,
    pub mask: ::core::ffi::c_int,
    pub progress: size_t,
    pub progress_max: size_t,
}
pub type php_stream_notification_func = Option<
    unsafe extern "C" fn(
        *mut php_stream_context,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
        size_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type php_stream = _php_stream;
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
pub type php_stream_filter_chain = _php_stream_filter_chain;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_chain {
    pub head: *mut php_stream_filter,
    pub tail: *mut php_stream_filter,
    pub stream: *mut php_stream,
}
pub type php_stream_filter = _php_stream_filter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter {
    pub fops: *const php_stream_filter_ops,
    pub abstract_0: zval,
    pub next: *mut php_stream_filter,
    pub prev: *mut php_stream_filter,
    pub is_persistent: ::core::ffi::c_int,
    pub chain: *mut php_stream_filter_chain,
    pub buffer: php_stream_bucket_brigade,
    pub res: *mut zend_resource,
}
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket_brigade {
    pub head: *mut php_stream_bucket,
    pub tail: *mut php_stream_bucket,
}
pub type php_stream_bucket = _php_stream_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket {
    pub next: *mut php_stream_bucket,
    pub prev: *mut php_stream_bucket,
    pub brigade: *mut php_stream_bucket_brigade,
    pub buf: *mut ::core::ffi::c_char,
    pub buflen: size_t,
    pub own_buf: bool,
    pub is_persistent: bool,
    pub refcount: ::core::ffi::c_int,
}
pub type php_stream_filter_ops = _php_stream_filter_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_ops {
    pub filter: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_filter,
            *mut php_stream_bucket_brigade,
            *mut php_stream_bucket_brigade,
            *mut size_t,
            ::core::ffi::c_int,
        ) -> php_stream_filter_status_t,
    >,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_filter) -> ()>,
    pub label: *const ::core::ffi::c_char,
}
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_ops {
    pub write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub read: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub flush: Option<unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int>,
    pub label: *const ::core::ffi::c_char,
    pub seek: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            zend_off_t,
            ::core::ffi::c_int,
            *mut zend_off_t,
        ) -> ::core::ffi::c_int,
    >,
    pub cast: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            *mut *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub stat: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub set_option: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct iovec {
    pub iov_base: *mut ::core::ffi::c_void,
    pub iov_len: size_t,
}
pub type sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::core::ffi::c_char; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct msghdr {
    pub msg_name: *mut ::core::ffi::c_void,
    pub msg_namelen: socklen_t,
    pub msg_iov: *mut iovec,
    pub msg_iovlen: size_t,
    pub msg_control: *mut ::core::ffi::c_void,
    pub msg_controllen: size_t,
    pub msg_flags: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cmsghdr {
    pub cmsg_len: size_t,
    pub cmsg_level: ::core::ffi::c_int,
    pub cmsg_type: ::core::ffi::c_int,
    pub __cmsg_data: [::core::ffi::c_uchar; 0],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_un {
    pub sun_family: sa_family_t,
    pub sun_path: [::core::ffi::c_char; 108],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in6 {
    pub sin6_family: sa_family_t,
    pub sin6_port: in_port_t,
    pub sin6_flowinfo: uint32_t,
    pub sin6_addr: in6_addr,
    pub sin6_scope_id: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in6_addr {
    pub __in6_u: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub __u6_addr8: [uint8_t; 16],
    pub __u6_addr16: [uint16_t; 8],
    pub __u6_addr32: [uint32_t; 4],
}
pub type in_port_t = uint16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in {
    pub sin_family: sa_family_t,
    pub sin_port: in_port_t,
    pub sin_addr: in_addr,
    pub sin_zero: [::core::ffi::c_uchar; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in_addr {
    pub s_addr: in_addr_t,
}
pub type in_addr_t = uint32_t;
pub type PHP_SOCKET = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_socket {
    pub bsd_socket: PHP_SOCKET,
    pub type_0: ::core::ffi::c_int,
    pub error: ::core::ffi::c_int,
    pub blocking: ::core::ffi::c_int,
    pub zstream: zval,
    pub std: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct err_s {
    pub has_error: ::core::ffi::c_int,
    pub msg: *mut ::core::ffi::c_char,
    pub level: ::core::ffi::c_int,
    pub should_free: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct key_value {
    pub key: *const ::core::ffi::c_char,
    pub key_size: ::core::ffi::c_uint,
    pub value: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ser_context {
    pub params: HashTable,
    pub err: err_s,
    pub keys: zend_llist,
    pub allocations: zend_llist,
    pub sock: *mut php_socket,
}
pub type ser_context = _ser_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _res_context {
    pub params: HashTable,
    pub err: err_s,
    pub keys: zend_llist,
}
pub type res_context = _res_context;
pub type from_zval_write_field = unsafe extern "C" fn(
    *const zval,
    *mut ::core::ffi::c_char,
    *mut ser_context,
) -> ();
pub type to_zval_read_field = unsafe extern "C" fn(
    *const ::core::ffi::c_char,
    *mut zval,
    *mut res_context,
) -> ();
#[derive(Copy, Clone)]
#[repr(C)]
pub struct field_descriptor {
    pub name: *const ::core::ffi::c_char,
    pub name_size: ::core::ffi::c_uint,
    pub required: bool,
    pub field_offset: size_t,
    pub from_zval: Option<from_zval_write_field>,
    pub to_zval: Option<to_zval_read_field>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ancillary_reg_entry {
    pub size: socklen_t,
    pub var_el_size: socklen_t,
    pub calc_space: Option<calculate_req_space>,
    pub from_array: Option<from_zval_write_field>,
    pub to_array: Option<to_zval_read_field>,
}
pub type calculate_req_space = unsafe extern "C" fn(
    *const zval,
    *mut ser_context,
) -> size_t;
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as __uint16_t;
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(
    mut arg: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_next_index_insert(
            (*arg).value.arr as *mut HashTable,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if 0 != 0 {
        if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_init(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32
            || (*tmp as ::core::ffi::c_int) < '0' as i32
        {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_str_update(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut zval,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(str, len, &raw mut idx) {
        return zend_hash_index_update(ht, idx, pData)
    } else {
        return zend_hash_str_update(ht, str, len, pData)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_add_ptr(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_str_add(ht, str, len, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_update_ptr(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_str_update(ht, str, len, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string_ex(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
    mut oflow_info: *mut ::core::ffi::c_int,
    mut trailing_data: *mut bool,
) -> uint8_t {
    if *str as ::core::ffi::c_int > '9' as i32 {
        return 0 as uint8_t;
    }
    return _is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        oflow_info,
        trailing_data,
    );
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
) -> uint8_t {
    return is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<bool>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return (*op).value.str_0 as *mut zend_string;
    } else {
        *tmp = zval_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if php_zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
#[inline(always)]
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    return _try_convert_to_string(op);
}
pub const PF_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PF_UNIX: ::core::ffi::c_int = PF_LOCAL;
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PF_INET6: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const AF_UNIX: ::core::ffi::c_int = PF_UNIX;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const AF_INET6: ::core::ffi::c_int = PF_INET6;
#[inline]
unsafe extern "C" fn __cmsg_nxthdr(
    mut __mhdr: *mut msghdr,
    mut __cmsg: *mut cmsghdr,
) -> *mut cmsghdr {
    let mut __msg_control_ptr: *mut ::core::ffi::c_uchar = (*__mhdr).msg_control
        as *mut ::core::ffi::c_uchar;
    let mut __cmsg_ptr: *mut ::core::ffi::c_uchar = __cmsg as *mut ::core::ffi::c_uchar;
    let mut __size_needed: size_t = (::core::mem::size_of::<cmsghdr>() as size_t)
        .wrapping_add(
            (::core::mem::size_of::<size_t>() as size_t)
                .wrapping_sub(
                    (*__cmsg).cmsg_len
                        & (::core::mem::size_of::<size_t>() as size_t)
                            .wrapping_sub(1 as size_t),
                )
                & (::core::mem::size_of::<size_t>() as size_t).wrapping_sub(1 as size_t),
        );
    if (*__cmsg).cmsg_len < ::core::mem::size_of::<cmsghdr>() as usize {
        return ::core::ptr::null_mut::<cmsghdr>();
    }
    if (__msg_control_ptr
        .offset((*__mhdr).msg_controllen as isize)
        .offset_from(__cmsg_ptr) as ::core::ffi::c_long as size_t) < __size_needed
        || (__msg_control_ptr
            .offset((*__mhdr).msg_controllen as isize)
            .offset_from(__cmsg_ptr) as ::core::ffi::c_long as size_t)
            .wrapping_sub(__size_needed) < (*__cmsg).cmsg_len
    {
        return ::core::ptr::null_mut::<cmsghdr>();
    }
    __cmsg = (__cmsg as *mut ::core::ffi::c_uchar)
        .offset(
            ((*__cmsg)
                .cmsg_len
                .wrapping_add(::core::mem::size_of::<size_t>() as size_t)
                .wrapping_sub(1 as size_t)
                & !(::core::mem::size_of::<size_t>() as usize).wrapping_sub(1 as usize))
                as isize,
        ) as *mut cmsghdr;
    return __cmsg;
}
pub const INET_ADDRSTRLEN: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const INET6_ADDRSTRLEN: ::core::ffi::c_int = 46 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn socket_from_obj(mut obj: *mut zend_object) -> *mut php_socket {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut php_socket;
}
pub const MAX_USER_BUFF_SIZE: size_t = (100 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const DEFAULT_BUFF_SIZE: ::core::ffi::c_int = 8192 as ::core::ffi::c_int;
pub const KEY_FILL_SOCKADDR: [::core::ffi::c_char; 14] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"fill_sockaddr\0")
};
pub const KEY_RECVMSG_RET: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"recvmsg_ret\0")
};
pub const KEY_CMSG_LEN: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"cmsg_len\0")
};
#[no_mangle]
pub static mut empty_key_value_list: [key_value; 1] = [
    key_value {
        key: ::core::ptr::null::<::core::ffi::c_char>(),
        key_size: 0,
        value: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    },
];
unsafe extern "C" fn param_get_bool(
    mut ctx: *mut ::core::ffi::c_void,
    mut key: *const ::core::ffi::c_char,
    mut def: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut elem: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
    elem = zend_hash_str_find_ptr(ctx as *const HashTable, key, strlen(key))
        as *mut ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(elem.is_null()) { return *elem } else { return def };
}
#[inline]
unsafe extern "C" fn accounted_emalloc(
    mut alloc_size: size_t,
    mut ctx: *mut ser_context,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = if 0 != 0 {
        if alloc_size <= 8 as size_t {
            _emalloc_8()
        } else if alloc_size <= 16 as size_t {
            _emalloc_16()
        } else if alloc_size <= 24 as size_t {
            _emalloc_24()
        } else if alloc_size <= 32 as size_t {
            _emalloc_32()
        } else if alloc_size <= 40 as size_t {
            _emalloc_40()
        } else if alloc_size <= 48 as size_t {
            _emalloc_48()
        } else if alloc_size <= 56 as size_t {
            _emalloc_56()
        } else if alloc_size <= 64 as size_t {
            _emalloc_64()
        } else if alloc_size <= 80 as size_t {
            _emalloc_80()
        } else if alloc_size <= 96 as size_t {
            _emalloc_96()
        } else if alloc_size <= 112 as size_t {
            _emalloc_112()
        } else if alloc_size <= 128 as size_t {
            _emalloc_128()
        } else if alloc_size <= 160 as size_t {
            _emalloc_160()
        } else if alloc_size <= 192 as size_t {
            _emalloc_192()
        } else if alloc_size <= 224 as size_t {
            _emalloc_224()
        } else if alloc_size <= 256 as size_t {
            _emalloc_256()
        } else if alloc_size <= 320 as size_t {
            _emalloc_320()
        } else if alloc_size <= 384 as size_t {
            _emalloc_384()
        } else if alloc_size <= 448 as size_t {
            _emalloc_448()
        } else if alloc_size <= 512 as size_t {
            _emalloc_512()
        } else if alloc_size <= 640 as size_t {
            _emalloc_640()
        } else if alloc_size <= 768 as size_t {
            _emalloc_768()
        } else if alloc_size <= 896 as size_t {
            _emalloc_896()
        } else if alloc_size <= 1024 as size_t {
            _emalloc_1024()
        } else if alloc_size <= 1280 as size_t {
            _emalloc_1280()
        } else if alloc_size <= 1536 as size_t {
            _emalloc_1536()
        } else if alloc_size <= 1792 as size_t {
            _emalloc_1792()
        } else if alloc_size <= 2048 as size_t {
            _emalloc_2048()
        } else if alloc_size <= 2560 as size_t {
            _emalloc_2560()
        } else if alloc_size <= 3072 as size_t {
            _emalloc_3072()
        } else if alloc_size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(alloc_size)
        } else {
            _emalloc_huge(alloc_size)
        }
    } else {
        _emalloc(alloc_size)
    };
    zend_llist_add_element(
        &raw mut (*ctx).allocations,
        &raw mut ret as *const ::core::ffi::c_void,
    );
    return ret;
}
#[inline]
unsafe extern "C" fn accounted_ecalloc(
    mut nmemb: size_t,
    mut alloc_size: size_t,
    mut ctx: *mut ser_context,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = _ecalloc(nmemb, alloc_size);
    zend_llist_add_element(
        &raw mut (*ctx).allocations,
        &raw mut ret as *const ::core::ffi::c_void,
    );
    return ret;
}
#[inline]
unsafe extern "C" fn accounted_safe_ecalloc(
    mut nmemb: size_t,
    mut alloc_size: size_t,
    mut offset: size_t,
    mut ctx: *mut ser_context,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = _safe_emalloc(nmemb, alloc_size, offset);
    memset(ret, '\0' as i32, nmemb.wrapping_mul(alloc_size).wrapping_add(offset));
    zend_llist_add_element(
        &raw mut (*ctx).allocations,
        &raw mut ret as *const ::core::ffi::c_void,
    );
    return ret;
}
unsafe extern "C" fn do_from_to_zval_err(
    mut err: *mut err_s,
    mut keys: *mut zend_llist,
    mut what_conv: *const ::core::ffi::c_char,
    mut fmt: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList<'_>,
) {
    let mut path: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut node: *mut *const ::core::ffi::c_char = ::core::ptr::null_mut::<
        *const ::core::ffi::c_char,
    >();
    let mut user_msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut user_msg_size: ::core::ffi::c_int = 0;
    let mut pos: zend_llist_position = ::core::ptr::null_mut::<zend_llist_element>();
    if php_zend_type_core::value_is_nonzero((*err).has_error) {
        return;
    }
    node = zend_llist_get_first_ex(keys, &raw mut pos)
        as *mut *const ::core::ffi::c_char;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        smart_str_appends(&raw mut path, *node);
        smart_str_appends(
            &raw mut path,
            b" > \0" as *const u8 as *const ::core::ffi::c_char,
        );
        node = zend_llist_get_next_ex(keys, &raw mut pos)
            as *mut *const ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_present(path.s.is_null()) && (*path.s).len > 3 as size_t {
        (*path.s).len = (*path.s).len.wrapping_sub(3 as size_t);
    }
    smart_str_0(&raw mut path);
    user_msg_size = zend_vspprintf(&raw mut user_msg, 0 as size_t, fmt, ap.clone())
        as ::core::ffi::c_int;
    (*err).has_error = 1 as ::core::ffi::c_int;
    (*err).level = E_WARNING;
    zend_spprintf(
        &raw mut (*err).msg,
        0 as size_t,
        b"error converting %s data (path: %s): %.*s\0" as *const u8
            as *const ::core::ffi::c_char,
        what_conv,
        if php_zend_type_core::ptr_is_present(path.s.is_null())
            && *(&raw mut (*path.s).val as *mut ::core::ffi::c_char)
                as ::core::ffi::c_int != '\0' as i32
        {
            &raw mut (*path.s).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_char
        } else {
            b"unavailable\0" as *const u8 as *const ::core::ffi::c_char
        },
        user_msg_size,
        user_msg,
    );
    (*err).should_free = 1 as ::core::ffi::c_int;
    _efree(user_msg as *mut ::core::ffi::c_void);
    smart_str_free(&raw mut path);
}
unsafe extern "C" fn do_from_zval_err(
    mut ctx: *mut ser_context,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut ap: ::core::ffi::VaList<'_>;
    ap = args.clone();
    do_from_to_zval_err(
        &raw mut (*ctx).err,
        &raw mut (*ctx).keys,
        b"user\0" as *const u8 as *const ::core::ffi::c_char,
        fmt,
        ap,
    );
}
unsafe extern "C" fn do_to_zval_err(
    mut ctx: *mut res_context,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut ap: ::core::ffi::VaList<'_>;
    ap = args.clone();
    do_from_to_zval_err(
        &raw mut (*ctx).err,
        &raw mut (*ctx).keys,
        b"native\0" as *const u8 as *const ::core::ffi::c_char,
        fmt,
        ap,
    );
}
#[no_mangle]
pub unsafe extern "C" fn err_msg_dispose(mut err: *mut err_s) {
    if php_zend_type_core::ptr_is_present((*err).msg.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            (*err).level,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*err).msg,
        );
        if php_zend_type_core::value_is_nonzero((*err).should_free) {
            _efree((*err).msg as *mut ::core::ffi::c_void);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn allocations_dispose(mut allocations: *mut *mut zend_llist) {
    zend_llist_destroy(*allocations);
    _efree(*allocations as *mut ::core::ffi::c_void);
    *allocations = ::core::ptr::null_mut::<zend_llist>();
}
unsafe extern "C" fn from_array_iterate(
    mut arr: *const zval,
    mut func: Option<
        unsafe extern "C" fn(
            *mut zval,
            ::core::ffi::c_uint,
            *mut *mut ::core::ffi::c_void,
            *mut ser_context,
        ) -> (),
    >,
    mut args: *mut *mut ::core::ffi::c_void,
    mut ctx: *mut ser_context,
) -> ::core::ffi::c_uint {
    let mut i: ::core::ffi::c_uint = 0;
    let mut elem: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut buf: [::core::ffi::c_char; 20] = [0; 20];
    let mut bufp: *mut ::core::ffi::c_char = &raw mut buf as *mut ::core::ffi::c_char;
    i = 1 as ::core::ffi::c_uint;
    let mut __ht: *const HashTable = (*arr).value.arr;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            elem = _z;
            if ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t,
                b"element #%u\0" as *const u8 as *const ::core::ffi::c_char,
                i,
            ) as size_t >= ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize
            {
                memcpy(
                    &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                    b"element\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
                );
            }
            zend_llist_add_element(
                &raw mut (*ctx).keys,
                &raw mut bufp as *const ::core::ffi::c_void,
            );
            func.expect("non-null function pointer")(elem, i, args, ctx);
            zend_llist_remove_tail(&raw mut (*ctx).keys);
            if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
                break;
            }
            i = i.wrapping_add(1);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return i.wrapping_sub(1 as ::core::ffi::c_uint);
}
unsafe extern "C" fn from_zval_write_aggregation(
    mut container: *const zval,
    mut structure: *mut ::core::ffi::c_char,
    mut descriptors: *const field_descriptor,
    mut ctx: *mut ser_context,
) {
    let mut descr: *const field_descriptor = ::core::ptr::null::<field_descriptor>();
    let mut elem: *mut zval = ::core::ptr::null_mut::<zval>();
    if zval_get_type(container) as ::core::ffi::c_int != IS_ARRAY {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"expected an array here\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    descr = descriptors;
    while php_zend_type_core::ptr_is_present((*descr).name.is_null()) && php_zend_type_core::value_is_zero((*ctx).err.has_error) {
        elem = zend_hash_str_find(
            (*container).value.arr,
            (*descr).name,
            (*descr).name_size.wrapping_sub(1 as ::core::ffi::c_uint) as size_t,
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(elem.is_null()) {
            if (*descr).from_zval.is_none() {
                do_from_zval_err(
                    ctx,
                    b"No information on how to convert value of key '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*descr).name,
                );
                break;
            } else {
                zend_llist_add_element(
                    &raw mut (*ctx).keys,
                    &raw const (*descr).name as *mut ::core::ffi::c_void,
                );
                (*descr)
                    .from_zval
                    .expect(
                        "non-null function pointer",
                    )(elem, structure.offset((*descr).field_offset as isize), ctx);
                zend_llist_remove_tail(&raw mut (*ctx).keys);
            }
        } else if (*descr).required {
            do_from_zval_err(
                ctx,
                b"The key '%s' is required\0" as *const u8 as *const ::core::ffi::c_char,
                (*descr).name,
            );
            break;
        }
        descr = descr.offset(1);
    }
}
unsafe extern "C" fn to_zval_read_aggregation(
    mut structure: *const ::core::ffi::c_char,
    mut zarr: *mut zval,
    mut descriptors: *const field_descriptor,
    mut ctx: *mut res_context,
) {
    let mut descr: *const field_descriptor = ::core::ptr::null::<field_descriptor>();
    descr = descriptors;
    while php_zend_type_core::ptr_is_present((*descr).name.is_null()) && php_zend_type_core::value_is_zero((*ctx).err.has_error) {
        let mut new_zv: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        if (*descr).to_zval.is_none() {
            do_to_zval_err(
                ctx,
                b"No information on how to convert native field into value for key '%s'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*descr).name,
            );
            break;
        } else {
            tmp.u1.type_info = IS_NULL as uint32_t;
            new_zv = zend_symtable_str_update(
                (*zarr).value.arr as *mut HashTable,
                (*descr).name,
                (*descr).name_size.wrapping_sub(1 as ::core::ffi::c_uint) as size_t,
                &raw mut tmp,
            ) as *mut zval;
            zend_llist_add_element(
                &raw mut (*ctx).keys,
                &raw const (*descr).name as *mut ::core::ffi::c_void,
            );
            (*descr)
                .to_zval
                .expect(
                    "non-null function pointer",
                )(structure.offset((*descr).field_offset as isize), new_zv, ctx);
            zend_llist_remove_tail(&raw mut (*ctx).keys);
            descr = descr.offset(1);
        }
    }
}
unsafe extern "C" fn from_zval_integer_common(
    mut arr_value: *const zval,
    mut ctx: *mut ser_context,
) -> zend_long {
    let mut current_block: u64;
    let mut ret: zend_long = 0 as zend_long;
    let mut lzval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    lzval.u1.type_info = IS_NULL as uint32_t;
    if zval_get_type(arr_value) as ::core::ffi::c_int != IS_LONG {
        let mut _z1: *mut zval = &raw mut lzval;
        let mut _z2: *const zval = arr_value as *mut zval;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        arr_value = &raw mut lzval;
    }
    match zval_get_type(arr_value) as ::core::ffi::c_int {
        IS_LONG => {
            current_block = 6416942664702050120;
        }
        IS_DOUBLE => {
            current_block = 8970689953752634546;
        }
        IS_OBJECT | IS_STRING => {
            let mut lval: zend_long = 0;
            let mut dval: ::core::ffi::c_double = 0.;
            if !try_convert_to_string(&raw mut lzval) {
                (*ctx).err.has_error = 1 as ::core::ffi::c_int;
                current_block = 1836292691772056875;
            } else {
                match is_numeric_string(
                    &raw mut (*lzval.value.str_0).val as *mut ::core::ffi::c_char,
                    (*lzval.value.str_0).len,
                    &raw mut lval,
                    &raw mut dval,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int
                {
                    IS_DOUBLE => {
                        zval_ptr_dtor_str(&raw mut lzval);
                        let mut __z: *mut zval = &raw mut lzval;
                        (*__z).value.dval = dval;
                        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
                        current_block = 8970689953752634546;
                    }
                    IS_LONG => {
                        zval_ptr_dtor_str(&raw mut lzval);
                        let mut __z_0: *mut zval = &raw mut lzval;
                        (*__z_0).value.lval = lval;
                        (*__z_0).u1.type_info = IS_LONG as uint32_t;
                        current_block = 6416942664702050120;
                    }
                    _ => {
                        do_from_zval_err(
                            ctx,
                            b"expected an integer, but got a non numeric string (possibly from a converted object): '%s'\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*arr_value).value.str_0).val
                                as *mut ::core::ffi::c_char,
                        );
                        current_block = 1836292691772056875;
                    }
                }
            }
        }
        _ => {
            do_from_zval_err(
                ctx,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                b"expected an integer, either of a PHP integer type or of a convertible type\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            current_block = 1836292691772056875;
        }
    }
    match current_block {
        8970689953752634546 => {
            convert_to_long(&raw mut lzval);
            current_block = 6416942664702050120;
        }
        _ => {}
    }
    match current_block {
        6416942664702050120 => {
            ret = (*arr_value).value.lval;
        }
        _ => {}
    }
    zval_ptr_dtor(&raw mut lzval);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn from_zval_write_int(
    mut arr_value: *const zval,
    mut field: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut lval: zend_long = 0;
    let mut ival: ::core::ffi::c_int = 0;
    lval = from_zval_integer_common(arr_value, ctx);
    if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
        return;
    }
    if lval > INT_MAX as zend_long || lval < INT_MIN as zend_long {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"given PHP integer is out of bounds for a native int\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ival = lval as ::core::ffi::c_int;
    memcpy(
        field as *mut ::core::ffi::c_void,
        &raw mut ival as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
}
unsafe extern "C" fn from_zval_write_uint32(
    mut arr_value: *const zval,
    mut field: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut lval: zend_long = 0;
    let mut ival: uint32_t = 0;
    lval = from_zval_integer_common(arr_value, ctx);
    if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
        return;
    }
    if ::core::mem::size_of::<zend_long>() as usize
        > ::core::mem::size_of::<uint32_t>() as usize
        && (php_zend_type_core::value_is_negative(lval) || lval > 0xffffffff as zend_long)
    {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"given PHP integer is out of bounds for an unsigned 32-bit integer\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    ival = lval as uint32_t;
    memcpy(
        field as *mut ::core::ffi::c_void,
        &raw mut ival as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
}
unsafe extern "C" fn from_zval_write_net_uint16(
    mut arr_value: *const zval,
    mut field: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut lval: zend_long = 0;
    let mut ival: uint16_t = 0;
    lval = from_zval_integer_common(arr_value, ctx);
    if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
        return;
    }
    if php_zend_type_core::value_is_negative(lval) || lval > 0xffff as zend_long {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"given PHP integer is out of bounds for an unsigned 16-bit integer\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    ival = __bswap_16(lval as __uint16_t) as uint16_t;
    memcpy(
        field as *mut ::core::ffi::c_void,
        &raw mut ival as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint16_t>() as size_t,
    );
}
unsafe extern "C" fn from_zval_write_sa_family(
    mut arr_value: *const zval,
    mut field: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut lval: zend_long = 0;
    let mut ival: sa_family_t = 0;
    lval = from_zval_integer_common(arr_value, ctx);
    if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
        return;
    }
    if php_zend_type_core::value_is_negative(lval)
        || lval > -(1 as ::core::ffi::c_int) as sa_family_t as zend_long
    {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"given PHP integer is out of bounds for a sa_family_t value\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ival = lval as sa_family_t;
    memcpy(
        field as *mut ::core::ffi::c_void,
        &raw mut ival as *const ::core::ffi::c_void,
        ::core::mem::size_of::<sa_family_t>() as size_t,
    );
}
unsafe extern "C" fn from_zval_write_pid_t(
    mut arr_value: *const zval,
    mut field: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut lval: zend_long = 0;
    let mut ival: pid_t = 0;
    lval = from_zval_integer_common(arr_value, ctx);
    if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
        return;
    }
    if php_zend_type_core::value_is_negative(lval) || lval as pid_t as zend_long != lval {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"given PHP integer is out of bounds for a pid_t value\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ival = lval as pid_t;
    memcpy(
        field as *mut ::core::ffi::c_void,
        &raw mut ival as *const ::core::ffi::c_void,
        ::core::mem::size_of::<pid_t>() as size_t,
    );
}
unsafe extern "C" fn from_zval_write_uid_t(
    mut arr_value: *const zval,
    mut field: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut lval: zend_long = 0;
    let mut ival: uid_t = 0;
    lval = from_zval_integer_common(arr_value, ctx);
    if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
        return;
    }
    if -(1 as ::core::ffi::c_int) as uid_t > 0 as ::core::ffi::c_int as uid_t {
        if ::core::mem::size_of::<zend_long>() as usize
            > ::core::mem::size_of::<uid_t>() as usize
            && (php_zend_type_core::value_is_negative(lval) || lval as uid_t as zend_long != lval)
        {
            do_from_zval_err(
                ctx,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                b"given PHP integer is out of bounds for a uid_t value\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    } else if ::core::mem::size_of::<zend_long>() as usize
        > ::core::mem::size_of::<uid_t>() as usize && lval as uid_t as zend_long != lval
    {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"given PHP integer is out of bounds for a uid_t value\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ival = lval as uid_t;
    memcpy(
        field as *mut ::core::ffi::c_void,
        &raw mut ival as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uid_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn to_zval_read_int(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut ival: ::core::ffi::c_int = 0;
    memcpy(
        &raw mut ival as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    let mut __z: *mut zval = zv;
    (*__z).value.lval = ival as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn to_zval_read_net_uint16(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut ival: uint16_t = 0;
    memcpy(
        &raw mut ival as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint16_t>() as size_t,
    );
    let mut __z: *mut zval = zv;
    (*__z).value.lval = __bswap_16(ival as __uint16_t) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn to_zval_read_sa_family(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut ival: sa_family_t = 0;
    memcpy(
        &raw mut ival as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        ::core::mem::size_of::<sa_family_t>() as size_t,
    );
    let mut __z: *mut zval = zv;
    (*__z).value.lval = ival as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn to_zval_read_unsigned(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut ival: ::core::ffi::c_uint = 0;
    memcpy(
        &raw mut ival as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    let mut __z: *mut zval = zv;
    (*__z).value.lval = ival as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn to_zval_read_uint32(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut ival: uint32_t = 0;
    memcpy(
        &raw mut ival as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    let mut __z: *mut zval = zv;
    (*__z).value.lval = ival as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn to_zval_read_pid_t(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut ival: pid_t = 0;
    memcpy(
        &raw mut ival as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        ::core::mem::size_of::<pid_t>() as size_t,
    );
    let mut __z: *mut zval = zv;
    (*__z).value.lval = ival as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn to_zval_read_uid_t(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut ival: uid_t = 0;
    memcpy(
        &raw mut ival as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uid_t>() as size_t,
    );
    let mut __z: *mut zval = zv;
    (*__z).value.lval = ival as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn from_zval_write_sin_addr(
    mut zaddr_str: *const zval,
    mut inaddr: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut res: ::core::ffi::c_int = 0;
    let mut saddr: sockaddr_in = sockaddr_in {
        sin_family: 0 as sa_family_t,
        sin_port: 0,
        sin_addr: in_addr { s_addr: 0 },
        sin_zero: [0; 8],
    };
    let mut addr_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_addr_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    addr_str = zval_get_tmp_string(zaddr_str as *mut zval, &raw mut tmp_addr_str);
    if zend_str_has_nul_byte(addr_str) {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"must not contain any null bytes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zend_tmp_string_release(tmp_addr_str);
        return;
    }
    res = php_set_inet_addr(&raw mut saddr, addr_str, (*ctx).sock);
    if php_zend_type_core::value_is_nonzero(res) {
        memcpy(
            inaddr as *mut ::core::ffi::c_void,
            &raw mut saddr.sin_addr as *const ::core::ffi::c_void,
            ::core::mem::size_of::<in_addr>() as size_t,
        );
    } else {
        do_from_zval_err(
            ctx,
            b"could not resolve address '%s' to get an AF_INET address\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*addr_str).val as *mut ::core::ffi::c_char,
        );
    }
    zend_tmp_string_release(tmp_addr_str);
}
unsafe extern "C" fn to_zval_read_sin_addr(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut addr: *const in_addr = data as *const in_addr;
    let mut size: socklen_t = INET_ADDRSTRLEN as socklen_t;
    let mut str: *mut zend_string = zend_string_alloc(
        size.wrapping_sub(1 as socklen_t) as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    memset(
        &raw mut (*str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        '\0' as i32,
        size as size_t,
    );
    let mut __z: *mut zval = zv;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if inet_ntop(
            AF_INET,
            addr as *const ::core::ffi::c_void,
            &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
            size,
        )
        .is_null()
    {
        do_to_zval_err(
            ctx,
            b"could not convert IPv4 address to string (errno %d)\0" as *const u8
                as *const ::core::ffi::c_char,
            *__errno_location(),
        );
        return;
    }
    (*(*zv).value.str_0).len = strlen(
        &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
    );
}
static mut descriptors_sockaddr_in: [field_descriptor; 4] = unsafe {
    [
        field_descriptor {
            name: b"family\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 7]>()
                as ::core::ffi::c_uint,
            required: false_0 != 0,
            field_offset: 0 as size_t,
            from_zval: Some(
                from_zval_write_sa_family
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_sa_family
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: b"addr\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                as ::core::ffi::c_uint,
            required: false_0 != 0,
            field_offset: 4 as size_t,
            from_zval: Some(
                from_zval_write_sin_addr
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_sin_addr
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: b"port\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                as ::core::ffi::c_uint,
            required: false_0 != 0,
            field_offset: 2 as size_t,
            from_zval: Some(
                from_zval_write_net_uint16
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_net_uint16
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_size: 0,
            required: false,
            field_offset: 0,
            from_zval: None,
            to_zval: None,
        },
    ]
};
unsafe extern "C" fn from_zval_write_sockaddr_in(
    mut container: *const zval,
    mut sockaddr: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    from_zval_write_aggregation(
        container,
        sockaddr,
        &raw const descriptors_sockaddr_in as *const field_descriptor,
        ctx,
    );
}
unsafe extern "C" fn to_zval_read_sockaddr_in(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    to_zval_read_aggregation(
        data,
        zv,
        &raw const descriptors_sockaddr_in as *const field_descriptor,
        ctx,
    );
}
unsafe extern "C" fn from_zval_write_sin6_addr(
    mut zaddr_str: *const zval,
    mut addr6: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut res: ::core::ffi::c_int = 0;
    let mut saddr6: sockaddr_in6 = sockaddr_in6 {
        sin6_family: 0 as sa_family_t,
        sin6_port: 0,
        sin6_flowinfo: 0,
        sin6_addr: in6_addr {
            __in6_u: C2RustUnnamed_15 {
                __u6_addr8: [0; 16],
            },
        },
        sin6_scope_id: 0,
    };
    let mut addr_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_addr_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    addr_str = zval_get_tmp_string(zaddr_str as *mut zval, &raw mut tmp_addr_str);
    if zend_str_has_nul_byte(addr_str) {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"must not contain any null bytes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zend_tmp_string_release(tmp_addr_str);
        return;
    }
    res = php_set_inet6_addr(&raw mut saddr6, addr_str, (*ctx).sock);
    if php_zend_type_core::value_is_nonzero(res) {
        memcpy(
            addr6 as *mut ::core::ffi::c_void,
            &raw mut saddr6.sin6_addr as *const ::core::ffi::c_void,
            ::core::mem::size_of::<in6_addr>() as size_t,
        );
    } else {
        do_from_zval_err(
            ctx,
            b"could not resolve address '%s' to get an AF_INET6 address\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*addr_str).val as *mut ::core::ffi::c_char,
        );
    }
    zend_tmp_string_release(tmp_addr_str);
}
unsafe extern "C" fn to_zval_read_sin6_addr(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut addr: *const in6_addr = data as *const in6_addr;
    let mut size: socklen_t = INET6_ADDRSTRLEN as socklen_t;
    let mut str: *mut zend_string = zend_string_alloc(
        size.wrapping_sub(1 as socklen_t) as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    memset(
        &raw mut (*str).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        '\0' as i32,
        size as size_t,
    );
    let mut __z: *mut zval = zv;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    if inet_ntop(
            AF_INET6,
            addr as *const ::core::ffi::c_void,
            &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
            size,
        )
        .is_null()
    {
        do_to_zval_err(
            ctx,
            b"could not convert IPv6 address to string (errno %d)\0" as *const u8
                as *const ::core::ffi::c_char,
            *__errno_location(),
        );
        return;
    }
    (*(*zv).value.str_0).len = strlen(
        &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
    );
}
static mut descriptors_sockaddr_in6: [field_descriptor; 6] = unsafe {
    [
        field_descriptor {
            name: b"family\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 7]>()
                as ::core::ffi::c_uint,
            required: false_0 != 0,
            field_offset: 0 as size_t,
            from_zval: Some(
                from_zval_write_sa_family
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_sa_family
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: b"addr\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                as ::core::ffi::c_uint,
            required: false_0 != 0,
            field_offset: 8 as size_t,
            from_zval: Some(
                from_zval_write_sin6_addr
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_sin6_addr
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: b"port\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                as ::core::ffi::c_uint,
            required: false_0 != 0,
            field_offset: 2 as size_t,
            from_zval: Some(
                from_zval_write_net_uint16
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_net_uint16
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: b"flowinfo\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                as ::core::ffi::c_uint,
            required: false_0 != 0,
            field_offset: 4 as size_t,
            from_zval: Some(
                from_zval_write_uint32
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_uint32
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: b"scope_id\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                as ::core::ffi::c_uint,
            required: false_0 != 0,
            field_offset: 24 as size_t,
            from_zval: Some(
                from_zval_write_uint32
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_uint32
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_size: 0,
            required: false,
            field_offset: 0,
            from_zval: None,
            to_zval: None,
        },
    ]
};
unsafe extern "C" fn from_zval_write_sockaddr_in6(
    mut container: *const zval,
    mut sockaddr6: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    from_zval_write_aggregation(
        container,
        sockaddr6,
        &raw const descriptors_sockaddr_in6 as *const field_descriptor,
        ctx,
    );
}
unsafe extern "C" fn to_zval_read_sockaddr_in6(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    to_zval_read_aggregation(
        data,
        zv,
        &raw const descriptors_sockaddr_in6 as *const field_descriptor,
        ctx,
    );
}
unsafe extern "C" fn from_zval_write_sun_path(
    mut path: *const zval,
    mut sockaddr_un_c: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut path_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_path_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut saddr: *mut sockaddr_un = sockaddr_un_c as *mut sockaddr_un;
    path_str = zval_get_tmp_string(path as *mut zval, &raw mut tmp_path_str);
    if php_zend_type_core::value_is_zero((*path_str).len) {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"the path is must not be empty\0" as *const u8 as *const ::core::ffi::c_char,
        );
        zend_tmp_string_release(tmp_path_str);
        return;
    }
    if (*path_str).len >= ::core::mem::size_of::<[::core::ffi::c_char; 108]>() as usize {
        do_from_zval_err(
            ctx,
            b"the path is too long, the maximum permitted length is %zd\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 108]>() as usize)
                .wrapping_sub(1 as usize),
        );
        zend_tmp_string_release(tmp_path_str);
        return;
    }
    memcpy(
        &raw mut (*saddr).sun_path as *mut ::core::ffi::c_void,
        &raw mut (*path_str).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*path_str).len,
    );
    (*saddr).sun_path[(*path_str).len as usize] = '\0' as i32 as ::core::ffi::c_char;
    zend_tmp_string_release(tmp_path_str);
}
unsafe extern "C" fn to_zval_read_sun_path(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut saddr: *mut sockaddr_un = data as *mut sockaddr_un;
    let mut nul_pos: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    nul_pos = memchr(
        &raw mut (*saddr).sun_path as *const ::core::ffi::c_void,
        '\0' as i32,
        ::core::mem::size_of::<[::core::ffi::c_char; 108]>() as size_t,
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(nul_pos.is_null()) {
        do_to_zval_err(
            ctx,
            b"could not find a NUL in the path\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = zv;
    let mut __s: *mut zend_string = zend_string_init(
        &raw mut (*saddr).sun_path as *mut ::core::ffi::c_char,
        nul_pos.offset_from(&raw mut (*saddr).sun_path as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
static mut descriptors_sockaddr_un: [field_descriptor; 3] = unsafe {
    [
        field_descriptor {
            name: b"family\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 7]>()
                as ::core::ffi::c_uint,
            required: 0 as ::core::ffi::c_int != 0,
            field_offset: 0 as size_t,
            from_zval: Some(
                from_zval_write_sa_family
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_sa_family
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: b"path\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                as ::core::ffi::c_uint,
            required: 0 as ::core::ffi::c_int != 0,
            field_offset: 0 as size_t,
            from_zval: Some(
                from_zval_write_sun_path
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_sun_path
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_size: 0,
            required: false,
            field_offset: 0,
            from_zval: None,
            to_zval: None,
        },
    ]
};
unsafe extern "C" fn from_zval_write_sockaddr_un(
    mut container: *const zval,
    mut sockaddr: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    from_zval_write_aggregation(
        container,
        sockaddr,
        &raw const descriptors_sockaddr_un as *const field_descriptor,
        ctx,
    );
}
unsafe extern "C" fn to_zval_read_sockaddr_un(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    to_zval_read_aggregation(
        data,
        zv,
        &raw const descriptors_sockaddr_un as *const field_descriptor,
        ctx,
    );
}
unsafe extern "C" fn from_zval_write_sockaddr_aux(
    mut container: *const zval,
    mut sockaddr_ptr: *mut *mut sockaddr,
    mut sockaddr_len: *mut socklen_t,
    mut ctx: *mut ser_context,
) {
    let mut family: ::core::ffi::c_int = 0;
    let mut elem: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fill_sockaddr: ::core::ffi::c_int = 0;
    *sockaddr_ptr = ::core::ptr::null_mut::<sockaddr>();
    *sockaddr_len = 0 as socklen_t;
    if zval_get_type(container) as ::core::ffi::c_int != IS_ARRAY {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"expected an array here\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    fill_sockaddr = param_get_bool(
        ctx as *mut ::core::ffi::c_void,
        KEY_FILL_SOCKADDR.as_ptr(),
        1 as ::core::ffi::c_int,
    );
    elem = zend_hash_str_find(
        (*container).value.arr,
        b"family\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(elem.is_null()) && zval_get_type(elem) as ::core::ffi::c_int != IS_NULL {
        let mut node: *const ::core::ffi::c_char = b"family\0" as *const u8
            as *const ::core::ffi::c_char;
        zend_llist_add_element(
            &raw mut (*ctx).keys,
            &raw mut node as *const ::core::ffi::c_void,
        );
        family = 0 as ::core::ffi::c_int;
        from_zval_write_int(elem, &raw mut family as *mut ::core::ffi::c_char, ctx);
        zend_llist_remove_tail(&raw mut (*ctx).keys);
        if (php_zend_type_core::value_is_nonzero((*ctx).err.has_error)) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return;
        }
    } else {
        family = (*(*ctx).sock).type_0;
    }
    match family {
        AF_INET => {
            if (*(*ctx).sock).type_0 != AF_INET && (*(*ctx).sock).type_0 != AF_INET6 {
                do_from_zval_err(
                    ctx,
                    b"the specified family (number %d) is not supported on this socket\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    family,
                );
                return;
            }
            *sockaddr_ptr = accounted_ecalloc(
                1 as size_t,
                ::core::mem::size_of::<sockaddr_in>() as size_t,
                ctx,
            ) as *mut sockaddr;
            *sockaddr_len = ::core::mem::size_of::<sockaddr_in>() as socklen_t;
            if php_zend_type_core::value_is_nonzero(fill_sockaddr) {
                from_zval_write_sockaddr_in(
                    container,
                    *sockaddr_ptr as *mut ::core::ffi::c_char,
                    ctx,
                );
                (**sockaddr_ptr).sa_family = AF_INET as sa_family_t;
            }
        }
        AF_INET6 => {
            if (*(*ctx).sock).type_0 != AF_INET6 {
                do_from_zval_err(
                    ctx,
                    b"the specified family (AF_INET6) is not supported on this socket\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            *sockaddr_ptr = accounted_ecalloc(
                1 as size_t,
                ::core::mem::size_of::<sockaddr_in6>() as size_t,
                ctx,
            ) as *mut sockaddr;
            *sockaddr_len = ::core::mem::size_of::<sockaddr_in6>() as socklen_t;
            if php_zend_type_core::value_is_nonzero(fill_sockaddr) {
                from_zval_write_sockaddr_in6(
                    container,
                    *sockaddr_ptr as *mut ::core::ffi::c_char,
                    ctx,
                );
                (**sockaddr_ptr).sa_family = AF_INET6 as sa_family_t;
            }
        }
        AF_UNIX => {
            if (*(*ctx).sock).type_0 != AF_UNIX {
                do_from_zval_err(
                    ctx,
                    b"the specified family (AF_UNIX) is not supported on this socket\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            *sockaddr_ptr = accounted_ecalloc(
                1 as size_t,
                ::core::mem::size_of::<sockaddr_un>() as size_t,
                ctx,
            ) as *mut sockaddr;
            if php_zend_type_core::value_is_nonzero(fill_sockaddr) {
                let mut sock_un: *mut sockaddr_un = *sockaddr_ptr as *mut sockaddr_un;
                from_zval_write_sockaddr_un(
                    container,
                    *sockaddr_ptr as *mut ::core::ffi::c_char,
                    ctx,
                );
                (**sockaddr_ptr).sa_family = AF_UNIX as sa_family_t;
                *sockaddr_len = (2 as size_t)
                    .wrapping_add(
                        (if (*sock_un).sun_path[0 as ::core::ffi::c_int as usize]
                            as ::core::ffi::c_int == '\0' as i32
                        {
                            (1 as size_t)
                                .wrapping_add(
                                    strlen(
                                        (&raw mut (*sock_un).sun_path as *mut ::core::ffi::c_char)
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_char,
                                    ),
                                )
                        } else {
                            strlen(
                                &raw mut (*sock_un).sun_path as *mut ::core::ffi::c_char,
                            )
                        }),
                    ) as socklen_t;
            } else {
                *sockaddr_len = ::core::mem::size_of::<sockaddr_un>() as socklen_t;
            }
        }
        _ => {
            do_from_zval_err(
                ctx,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                b"the only families currently supported are AF_INET, AF_INET6 and AF_UNIX\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
}
unsafe extern "C" fn to_zval_read_sockaddr_aux(
    mut sockaddr_c: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut saddr: *const sockaddr = sockaddr_c as *mut sockaddr;
    if php_zend_type_core::value_is_zero((*saddr).sa_family as ::core::ffi::c_int) {
        (*zv).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    match (*saddr).sa_family as ::core::ffi::c_int {
        AF_INET => {
            to_zval_read_sockaddr_in(sockaddr_c, zv, ctx);
        }
        AF_INET6 => {
            to_zval_read_sockaddr_in6(sockaddr_c, zv, ctx);
        }
        AF_UNIX => {
            to_zval_read_sockaddr_un(sockaddr_c, zv, ctx);
        }
        _ => {
            do_to_zval_err(
                ctx,
                b"cannot read struct sockaddr with family %d; not supported\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*saddr).sa_family as ::core::ffi::c_int,
            );
        }
    };
}
unsafe extern "C" fn from_zval_write_control(
    mut arr: *const zval,
    mut control_buf: *mut *mut ::core::ffi::c_void,
    mut alloc: *mut zend_llist_element,
    mut control_len: *mut size_t,
    mut offset: *mut size_t,
    mut ctx: *mut ser_context,
) {
    let mut cmsghdr: *mut cmsghdr = ::core::ptr::null_mut::<cmsghdr>();
    let mut level: ::core::ffi::c_int = 0;
    let mut type_0: ::core::ffi::c_int = 0;
    let mut data_len: size_t = 0;
    let mut req_space: size_t = 0;
    let mut space_left: size_t = 0;
    let mut entry: *mut ancillary_reg_entry = ::core::ptr::null_mut::<
        ancillary_reg_entry,
    >();
    static mut descriptor_level: [field_descriptor; 2] = unsafe {
        [
            field_descriptor {
                name: b"level\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 6]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: Some(
                    from_zval_write_int
                        as unsafe extern "C" fn(
                            *const zval,
                            *mut ::core::ffi::c_char,
                            *mut ser_context,
                        ) -> (),
                ),
                to_zval: None,
            },
            field_descriptor {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                name_size: 0,
                required: false,
                field_offset: 0,
                from_zval: None,
                to_zval: None,
            },
        ]
    };
    static mut descriptor_type: [field_descriptor; 2] = unsafe {
        [
            field_descriptor {
                name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: Some(
                    from_zval_write_int
                        as unsafe extern "C" fn(
                            *const zval,
                            *mut ::core::ffi::c_char,
                            *mut ser_context,
                        ) -> (),
                ),
                to_zval: None,
            },
            field_descriptor {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                name_size: 0,
                required: false,
                field_offset: 0,
                from_zval: None,
                to_zval: None,
            },
        ]
    };
    let mut descriptor_data: [field_descriptor; 2] = [
        field_descriptor {
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                as ::core::ffi::c_uint,
            required: 0 as ::core::ffi::c_int != 0,
            field_offset: 0 as size_t,
            from_zval: None,
            to_zval: None,
        },
        field_descriptor {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_size: 0,
            required: false,
            field_offset: 0,
            from_zval: None,
            to_zval: None,
        },
    ];
    from_zval_write_aggregation(
        arr,
        &raw mut level as *mut ::core::ffi::c_char,
        &raw const descriptor_level as *const field_descriptor,
        ctx,
    );
    if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
        return;
    }
    from_zval_write_aggregation(
        arr,
        &raw mut type_0 as *mut ::core::ffi::c_char,
        &raw const descriptor_type as *const field_descriptor,
        ctx,
    );
    if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
        return;
    }
    entry = get_ancillary_reg_entry(level, type_0);
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        do_from_zval_err(
            ctx,
            b"cmsghdr with level %d and type %d not supported\0" as *const u8
                as *const ::core::ffi::c_char,
            level,
            type_0,
        );
        return;
    }
    if (*entry).calc_space.is_some() {
        let mut data_elem: *mut zval = ::core::ptr::null_mut::<zval>();
        data_elem = zend_hash_str_find(
            (*arr).value.arr,
            b"data\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_absent(data_elem.is_null()) {
            do_from_zval_err(
                ctx,
                b"cmsghdr should have a 'data' element here\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        data_len = (*entry)
            .calc_space
            .expect("non-null function pointer")(data_elem, ctx);
        if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
            return;
        }
    } else {
        data_len = (*entry).size as size_t;
    }
    req_space = (data_len
        .wrapping_add(::core::mem::size_of::<size_t>() as size_t)
        .wrapping_sub(1 as size_t)
        & !(::core::mem::size_of::<size_t>() as usize).wrapping_sub(1 as usize))
        .wrapping_add(
            (::core::mem::size_of::<cmsghdr>() as size_t)
                .wrapping_add(::core::mem::size_of::<size_t>() as size_t)
                .wrapping_sub(1 as size_t)
                & !(::core::mem::size_of::<size_t>() as usize).wrapping_sub(1 as usize),
        );
    space_left = (*control_len).wrapping_sub(*offset);
    if space_left < req_space {
        *control_buf = _safe_erealloc(
            *control_buf,
            2 as size_t,
            req_space,
            *control_len,
        );
        *control_len = (*control_len)
            .wrapping_add((2 as size_t).wrapping_mul(req_space));
        memset(
            (*control_buf as *mut ::core::ffi::c_char).offset(*offset as isize)
                as *mut ::core::ffi::c_void,
            '\0' as i32,
            (*control_len).wrapping_sub(*offset),
        );
        memcpy(
            &raw mut (*alloc).data as *mut ::core::ffi::c_void,
            control_buf as *const ::core::ffi::c_void,
            ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
        );
    }
    cmsghdr = (*control_buf as *mut ::core::ffi::c_char).offset(*offset as isize)
        as *mut cmsghdr;
    (*cmsghdr).cmsg_level = level;
    (*cmsghdr).cmsg_type = type_0;
    (*cmsghdr).cmsg_len = ((::core::mem::size_of::<cmsghdr>() as usize)
        .wrapping_add(::core::mem::size_of::<size_t>() as usize)
        .wrapping_sub(1 as usize)
        & !(::core::mem::size_of::<size_t>() as usize).wrapping_sub(1 as usize))
        .wrapping_add(data_len as usize) as size_t;
    descriptor_data[0 as ::core::ffi::c_int as usize].from_zval = (*entry).from_array;
    from_zval_write_aggregation(
        arr,
        &raw mut (*cmsghdr).__cmsg_data as *mut ::core::ffi::c_uchar
            as *mut ::core::ffi::c_char,
        &raw mut descriptor_data as *mut field_descriptor,
        ctx,
    );
    *offset = (*offset).wrapping_add(req_space);
}
unsafe extern "C" fn from_zval_write_control_array(
    mut arr: *const zval,
    mut msghdr_c: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut buf: [::core::ffi::c_char; 20] = [0; 20];
    let mut bufp: *mut ::core::ffi::c_char = &raw mut buf as *mut ::core::ffi::c_char;
    let mut elem: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut i: uint32_t = 0 as uint32_t;
    let mut num_elems: uint32_t = 0;
    let mut control_buf: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut alloc: *mut zend_llist_element = ::core::ptr::null_mut::<
        zend_llist_element,
    >();
    let mut control_len: size_t = 0;
    let mut cur_offset: size_t = 0;
    let mut msg: *mut msghdr = msghdr_c as *mut msghdr;
    if zval_get_type(arr) as ::core::ffi::c_int != IS_ARRAY {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"expected an array here\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    num_elems = zend_hash_num_elements((*arr).value.arr);
    if php_zend_type_core::value_is_zero(num_elems) {
        return;
    }
    control_buf = accounted_safe_ecalloc(
        num_elems as size_t,
        ((20 as size_t)
            .wrapping_add(::core::mem::size_of::<size_t>() as size_t)
            .wrapping_sub(1 as size_t)
            & !(::core::mem::size_of::<size_t>() as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<cmsghdr>() as size_t)
                    .wrapping_add(::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(::core::mem::size_of::<size_t>() as usize)
                        .wrapping_sub(1 as usize),
            ),
        0 as size_t,
        ctx,
    );
    alloc = (*ctx).allocations.tail;
    control_len = (num_elems as size_t)
        .wrapping_mul(
            ((20 as size_t)
                .wrapping_add(::core::mem::size_of::<size_t>() as size_t)
                .wrapping_sub(1 as size_t)
                & !(::core::mem::size_of::<size_t>() as usize).wrapping_sub(1 as usize))
                .wrapping_add(
                    (::core::mem::size_of::<cmsghdr>() as size_t)
                        .wrapping_add(::core::mem::size_of::<size_t>() as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(::core::mem::size_of::<size_t>() as usize)
                            .wrapping_sub(1 as usize),
                ),
        );
    cur_offset = 0 as size_t;
    let mut __ht: *const HashTable = (*arr).value.arr;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            elem = _z;
            if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
                break;
            }
            let fresh0 = i;
            i = i.wrapping_add(1);
            if ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t,
                b"element #%u\0" as *const u8 as *const ::core::ffi::c_char,
                fresh0 as ::core::ffi::c_uint,
            ) as size_t >= ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize
            {
                memcpy(
                    &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                    b"element\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
                );
            }
            zend_llist_add_element(
                &raw mut (*ctx).keys,
                &raw mut bufp as *const ::core::ffi::c_void,
            );
            from_zval_write_control(
                elem,
                &raw mut control_buf,
                alloc,
                &raw mut control_len,
                &raw mut cur_offset,
                ctx,
            );
            zend_llist_remove_tail(&raw mut (*ctx).keys);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    (*msg).msg_control = control_buf;
    (*msg).msg_controllen = cur_offset;
}
unsafe extern "C" fn to_zval_read_cmsg_data(
    mut cmsghdr_c: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut cmsg: *const cmsghdr = cmsghdr_c as *const cmsghdr;
    let mut entry: *mut ancillary_reg_entry = ::core::ptr::null_mut::<
        ancillary_reg_entry,
    >();
    let mut len: size_t = 0;
    let mut len_p: *mut size_t = &raw mut len;
    entry = get_ancillary_reg_entry((*cmsg).cmsg_level, (*cmsg).cmsg_type);
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        do_to_zval_err(
            ctx,
            b"cmsghdr with level %d and type %d not supported\0" as *const u8
                as *const ::core::ffi::c_char,
            (*cmsg).cmsg_level,
            (*cmsg).cmsg_type,
        );
        return;
    }
    if ((::core::mem::size_of::<cmsghdr>() as usize)
        .wrapping_add(::core::mem::size_of::<size_t>() as usize)
        .wrapping_sub(1 as usize)
        & !(::core::mem::size_of::<size_t>() as usize).wrapping_sub(1 as usize))
        .wrapping_add((*entry).size as usize) > (*cmsg).cmsg_len
    {
        do_to_zval_err(
            ctx,
            b"the cmsghdr structure is unexpectedly small; expected a length of at least %ld, but got %ld\0"
                as *const u8 as *const ::core::ffi::c_char,
            ((::core::mem::size_of::<cmsghdr>() as usize)
                .wrapping_add(::core::mem::size_of::<size_t>() as usize)
                .wrapping_sub(1 as usize)
                & !(::core::mem::size_of::<size_t>() as usize).wrapping_sub(1 as usize))
                .wrapping_add((*entry).size as usize) as zend_long,
            (*cmsg).cmsg_len as zend_long,
        );
        return;
    }
    len = (*cmsg).cmsg_len;
    if zend_hash_str_add_ptr(
            &raw mut (*ctx).params,
            KEY_CMSG_LEN.as_ptr(),
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            len_p as *mut ::core::ffi::c_void,
        )
        .is_null()
    {
        do_to_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"could not set parameter cmsg_len\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*entry)
        .to_array
        .expect(
            "non-null function pointer",
        )(
        &raw const (*cmsg).__cmsg_data as *const ::core::ffi::c_uchar
            as *const ::core::ffi::c_char,
        zv,
        ctx,
    );
    zend_hash_str_del(
        &raw mut (*ctx).params,
        KEY_CMSG_LEN.as_ptr(),
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
}
unsafe extern "C" fn to_zval_read_control(
    mut cmsghdr_c: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    static mut descriptors: [field_descriptor; 4] = unsafe {
        [
            field_descriptor {
                name: b"level\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 6]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 8 as size_t,
                from_zval: None,
                to_zval: Some(
                    to_zval_read_int
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_char,
                            *mut zval,
                            *mut res_context,
                        ) -> (),
                ),
            },
            field_descriptor {
                name: b"type\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 12 as size_t,
                from_zval: None,
                to_zval: Some(
                    to_zval_read_int
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_char,
                            *mut zval,
                            *mut res_context,
                        ) -> (),
                ),
            },
            field_descriptor {
                name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: None,
                to_zval: Some(
                    to_zval_read_cmsg_data
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_char,
                            *mut zval,
                            *mut res_context,
                        ) -> (),
                ),
            },
            field_descriptor {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                name_size: 0,
                required: false,
                field_offset: 0,
                from_zval: None,
                to_zval: None,
            },
        ]
    };
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 3 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(3 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(3 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    to_zval_read_aggregation(
        cmsghdr_c,
        zv,
        &raw const descriptors as *const field_descriptor,
        ctx,
    );
}
unsafe extern "C" fn to_zval_read_control_array(
    mut msghdr_c: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut msg: *mut msghdr = msghdr_c as *mut msghdr;
    let mut cmsg: *mut cmsghdr = ::core::ptr::null_mut::<cmsghdr>();
    let mut buf: [::core::ffi::c_char; 20] = [0; 20];
    let mut bufp: *mut ::core::ffi::c_char = &raw mut buf as *mut ::core::ffi::c_char;
    let mut i: uint32_t = 1 as uint32_t;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    zend_hash_real_init_packed((*zv).value.arr as *mut HashTable);
    cmsg = if (*msg).msg_controllen >= ::core::mem::size_of::<cmsghdr>() as usize {
        (*msg).msg_control as *mut cmsghdr
    } else {
        ::core::ptr::null_mut::<cmsghdr>()
    };
    while php_zend_type_core::ptr_is_present(cmsg.is_null()) && php_zend_type_core::value_is_zero((*ctx).err.has_error) {
        let mut elem: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        tmp.u1.type_info = IS_NULL as uint32_t;
        elem = zend_hash_next_index_insert(
            (*zv).value.arr as *mut HashTable,
            &raw mut tmp,
        ) as *mut zval;
        let fresh4 = i;
        i = i.wrapping_add(1);
        if ap_php_snprintf(
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t,
            b"element #%u\0" as *const u8 as *const ::core::ffi::c_char,
            fresh4 as ::core::ffi::c_uint,
        ) as size_t >= ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize
        {
            memcpy(
                &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                b"element\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
            );
        }
        zend_llist_add_element(
            &raw mut (*ctx).keys,
            &raw mut bufp as *const ::core::ffi::c_void,
        );
        to_zval_read_control(cmsg as *const ::core::ffi::c_char, elem, ctx);
        zend_llist_remove_tail(&raw mut (*ctx).keys);
        cmsg = __cmsg_nxthdr(msg, cmsg);
    }
}
unsafe extern "C" fn from_zval_write_name(
    mut zname_arr: *const zval,
    mut msghdr_c: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut sockaddr: *mut sockaddr = ::core::ptr::null_mut::<sockaddr>();
    let mut sockaddr_len: socklen_t = 0;
    let mut msghdr: *mut msghdr = msghdr_c as *mut msghdr;
    from_zval_write_sockaddr_aux(
        zname_arr,
        &raw mut sockaddr,
        &raw mut sockaddr_len,
        ctx,
    );
    (*msghdr).msg_name = sockaddr as *mut ::core::ffi::c_void;
    (*msghdr).msg_namelen = sockaddr_len;
}
unsafe extern "C" fn to_zval_read_name(
    mut sockaddr_p: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut name: *mut ::core::ffi::c_void = *(sockaddr_p
        as *mut *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_absent(name.is_null()) {
        (*zv).u1.type_info = IS_NULL as uint32_t;
    } else {
        to_zval_read_sockaddr_aux(name as *const ::core::ffi::c_char, zv, ctx);
    };
}
unsafe extern "C" fn from_zval_write_msghdr_buffer_size(
    mut elem: *const zval,
    mut msghdr_c: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut lval: zend_long = 0;
    let mut msghdr: *mut msghdr = msghdr_c as *mut msghdr;
    lval = from_zval_integer_common(elem, ctx);
    if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
        return;
    }
    if php_zend_type_core::value_is_negative(lval) || lval as zend_ulong > MAX_USER_BUFF_SIZE as zend_ulong {
        do_from_zval_err(
            ctx,
            b"the buffer size must be between 1 and %ld; given %ld\0" as *const u8
                as *const ::core::ffi::c_char,
            MAX_USER_BUFF_SIZE as zend_long,
            lval,
        );
        return;
    }
    (*msghdr).msg_iovlen = 1 as size_t;
    (*msghdr).msg_iov = accounted_emalloc(
        (::core::mem::size_of::<iovec>() as size_t).wrapping_mul(1 as size_t),
        ctx,
    ) as *mut iovec;
    let ref mut fresh3 = (*(*msghdr).msg_iov.offset(0 as ::core::ffi::c_int as isize))
        .iov_base;
    *fresh3 = accounted_emalloc(lval as size_t, ctx);
    (*(*msghdr).msg_iov.offset(0 as ::core::ffi::c_int as isize)).iov_len = lval
        as size_t;
}
unsafe extern "C" fn from_zval_write_iov_array_aux(
    mut elem: *mut zval,
    mut i: ::core::ffi::c_uint,
    mut args: *mut *mut ::core::ffi::c_void,
    mut ctx: *mut ser_context,
) {
    let mut msg: *mut msghdr = *args.offset(0 as ::core::ffi::c_int as isize)
        as *mut msghdr;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    str = zval_get_tmp_string(elem as *mut zval, &raw mut tmp_str);
    let ref mut fresh1 = (*(*msg)
        .msg_iov
        .offset(i.wrapping_sub(1 as ::core::ffi::c_uint) as isize))
        .iov_base;
    *fresh1 = accounted_emalloc((*str).len, ctx);
    (*(*msg).msg_iov.offset(i.wrapping_sub(1 as ::core::ffi::c_uint) as isize))
        .iov_len = (*str).len;
    memcpy(
        (*(*msg).msg_iov.offset(i.wrapping_sub(1 as ::core::ffi::c_uint) as isize))
            .iov_base,
        &raw mut (*str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*str).len,
    );
    zend_tmp_string_release(tmp_str);
}
unsafe extern "C" fn from_zval_write_iov_array(
    mut arr: *const zval,
    mut msghdr_c: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut num_elem: uint32_t = 0;
    let mut msg: *mut msghdr = msghdr_c as *mut msghdr;
    if zval_get_type(arr) as ::core::ffi::c_int != IS_ARRAY {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"expected an array here\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    num_elem = zend_hash_num_elements((*arr).value.arr);
    if php_zend_type_core::value_is_zero(num_elem) {
        return;
    }
    (*msg).msg_iov = accounted_safe_ecalloc(
        num_elem as size_t,
        ::core::mem::size_of::<iovec>() as size_t,
        0 as size_t,
        ctx,
    ) as *mut iovec;
    (*msg).msg_iovlen = num_elem as size_t;
    from_array_iterate(
        arr,
        Some(
            from_zval_write_iov_array_aux
                as unsafe extern "C" fn(
                    *mut zval,
                    ::core::ffi::c_uint,
                    *mut *mut ::core::ffi::c_void,
                    *mut ser_context,
                ) -> (),
        ),
        &raw mut msg as *mut *mut ::core::ffi::c_void,
        ctx,
    );
}
unsafe extern "C" fn from_zval_write_controllen(
    mut elem: *const zval,
    mut msghdr_c: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut msghdr: *mut msghdr = msghdr_c as *mut msghdr;
    let mut len: uint32_t = 0 as uint32_t;
    from_zval_write_uint32(elem, &raw mut len as *mut ::core::ffi::c_char, ctx);
    if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
        return;
    }
    if php_zend_type_core::value_is_zero(len) {
        do_from_zval_err(
            ctx,
            b"controllen cannot be 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*msghdr).msg_control = accounted_emalloc(len as size_t, ctx);
    (*msghdr).msg_controllen = len as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn from_zval_write_msghdr_send(
    mut container: *const zval,
    mut msghdr_c: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    static mut descriptors: [field_descriptor; 4] = unsafe {
        [
            field_descriptor {
                name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: Some(
                    from_zval_write_name
                        as unsafe extern "C" fn(
                            *const zval,
                            *mut ::core::ffi::c_char,
                            *mut ser_context,
                        ) -> (),
                ),
                to_zval: None,
            },
            field_descriptor {
                name: b"iov\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: Some(
                    from_zval_write_iov_array
                        as unsafe extern "C" fn(
                            *const zval,
                            *mut ::core::ffi::c_char,
                            *mut ser_context,
                        ) -> (),
                ),
                to_zval: None,
            },
            field_descriptor {
                name: b"control\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: Some(
                    from_zval_write_control_array
                        as unsafe extern "C" fn(
                            *const zval,
                            *mut ::core::ffi::c_char,
                            *mut ser_context,
                        ) -> (),
                ),
                to_zval: None,
            },
            field_descriptor {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                name_size: 0,
                required: false,
                field_offset: 0,
                from_zval: None,
                to_zval: None,
            },
        ]
    };
    from_zval_write_aggregation(
        container,
        msghdr_c,
        &raw const descriptors as *const field_descriptor,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn from_zval_write_msghdr_recv(
    mut container: *const zval,
    mut msghdr_c: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    static mut descriptors: [field_descriptor; 4] = unsafe {
        [
            field_descriptor {
                name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: Some(
                    from_zval_write_name
                        as unsafe extern "C" fn(
                            *const zval,
                            *mut ::core::ffi::c_char,
                            *mut ser_context,
                        ) -> (),
                ),
                to_zval: None,
            },
            field_descriptor {
                name: b"buffer_size\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: Some(
                    from_zval_write_msghdr_buffer_size
                        as unsafe extern "C" fn(
                            *const zval,
                            *mut ::core::ffi::c_char,
                            *mut ser_context,
                        ) -> (),
                ),
                to_zval: None,
            },
            field_descriptor {
                name: b"controllen\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 11]>()
                    as ::core::ffi::c_uint,
                required: 1 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: Some(
                    from_zval_write_controllen
                        as unsafe extern "C" fn(
                            *const zval,
                            *mut ::core::ffi::c_char,
                            *mut ser_context,
                        ) -> (),
                ),
                to_zval: None,
            },
            field_descriptor {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                name_size: 0,
                required: false,
                field_offset: 0,
                from_zval: None,
                to_zval: None,
            },
        ]
    };
    let mut msghdr: *mut msghdr = msghdr_c as *mut msghdr;
    let falsev: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut falsevp: *const ::core::ffi::c_int = &raw const falsev;
    if zend_hash_str_add_ptr(
            &raw mut (*ctx).params,
            KEY_FILL_SOCKADDR.as_ptr(),
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
            falsevp as *mut ::core::ffi::c_void,
        )
        .is_null()
    {
        do_from_zval_err(
            ctx,
            b"could not add fill_sockaddr; this is a bug\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    from_zval_write_aggregation(
        container,
        msghdr_c,
        &raw const descriptors as *const field_descriptor,
        ctx,
    );
    zend_hash_str_del(
        &raw mut (*ctx).params,
        KEY_FILL_SOCKADDR.as_ptr(),
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    if php_zend_type_core::value_is_nonzero((*ctx).err.has_error) {
        return;
    }
    if php_zend_type_core::value_is_zero((*msghdr).msg_iovlen) {
        (*msghdr).msg_iovlen = 1 as size_t;
        (*msghdr).msg_iov = accounted_emalloc(
            (::core::mem::size_of::<iovec>() as size_t).wrapping_mul(1 as size_t),
            ctx,
        ) as *mut iovec;
        let ref mut fresh2 = (*(*msghdr)
            .msg_iov
            .offset(0 as ::core::ffi::c_int as isize))
            .iov_base;
        *fresh2 = accounted_emalloc(DEFAULT_BUFF_SIZE as size_t, ctx);
        (*(*msghdr).msg_iov.offset(0 as ::core::ffi::c_int as isize)).iov_len = DEFAULT_BUFF_SIZE
            as size_t;
    }
}
unsafe extern "C" fn to_zval_read_iov(
    mut msghdr_c: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut msghdr: *const msghdr = msghdr_c as *const msghdr;
    let mut iovlen: size_t = (*msghdr).msg_iovlen;
    let mut recvmsg_ret: *mut ssize_t = ::core::ptr::null_mut::<ssize_t>();
    let mut bytes_left: ssize_t = 0;
    let mut i: uint32_t = 0;
    if iovlen > UINT_MAX as size_t {
        do_to_zval_err(
            ctx,
            b"unexpectedly large value for iov_len: %lu\0" as *const u8
                as *const ::core::ffi::c_char,
            iovlen as ::core::ffi::c_ulong,
        );
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if iovlen as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(iovlen as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(iovlen as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    recvmsg_ret = zend_hash_str_find_ptr(
        &raw mut (*ctx).params,
        KEY_RECVMSG_RET.as_ptr(),
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut ssize_t;
    if php_zend_type_core::ptr_is_absent(recvmsg_ret.is_null()) {
        do_to_zval_err(
            ctx,
            b"recvmsg_ret not found in params. This is a bug\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    bytes_left = *recvmsg_ret;
    i = 0 as uint32_t;
    while php_zend_type_core::value_is_positive(bytes_left) && i < iovlen as uint32_t {
        let mut elem: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut len: size_t = if (*(*msghdr).msg_iov.offset(i as isize)).iov_len
            < bytes_left as size_t
        {
            (*(*msghdr).msg_iov.offset(i as isize)).iov_len
        } else {
            bytes_left as size_t
        };
        let mut buf: *mut zend_string = zend_string_alloc(
            len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        memcpy(
            &raw mut (*buf).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            (*(*msghdr).msg_iov.offset(i as isize)).iov_base,
            (*buf).len,
        );
        *(&raw mut (*buf).val as *mut ::core::ffi::c_char).offset((*buf).len as isize) = '\0'
            as i32 as ::core::ffi::c_char;
        let mut __z_0: *mut zval = &raw mut elem;
        let mut __s: *mut zend_string = buf;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        add_next_index_zval(zv, &raw mut elem);
        bytes_left = (bytes_left as size_t).wrapping_sub(len) as ssize_t as ssize_t;
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn to_zval_read_msghdr(
    mut msghdr_c: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    static mut descriptors: [field_descriptor; 5] = unsafe {
        [
            field_descriptor {
                name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: None,
                to_zval: Some(
                    to_zval_read_name
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_char,
                            *mut zval,
                            *mut res_context,
                        ) -> (),
                ),
            },
            field_descriptor {
                name: b"control\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: None,
                to_zval: Some(
                    to_zval_read_control_array
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_char,
                            *mut zval,
                            *mut res_context,
                        ) -> (),
                ),
            },
            field_descriptor {
                name: b"iov\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 0 as size_t,
                from_zval: None,
                to_zval: Some(
                    to_zval_read_iov
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_char,
                            *mut zval,
                            *mut res_context,
                        ) -> (),
                ),
            },
            field_descriptor {
                name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
                name_size: ::core::mem::size_of::<[::core::ffi::c_char; 6]>()
                    as ::core::ffi::c_uint,
                required: 0 as ::core::ffi::c_int != 0,
                field_offset: 48 as size_t,
                from_zval: None,
                to_zval: Some(
                    to_zval_read_int
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_char,
                            *mut zval,
                            *mut res_context,
                        ) -> (),
                ),
            },
            field_descriptor {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                name_size: 0,
                required: false,
                field_offset: 0,
                from_zval: None,
                to_zval: None,
            },
        ]
    };
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 4 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(4 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(4 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    to_zval_read_aggregation(
        msghdr_c,
        zv,
        &raw const descriptors as *const field_descriptor,
        ctx,
    );
}
unsafe extern "C" fn from_zval_write_ifindex(
    mut zv: *const zval,
    mut uinteger: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    let mut ret: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if zval_get_type(zv) as ::core::ffi::c_int == IS_LONG {
        if php_zend_type_core::value_is_negative((*zv).value.lval)
            || (*zv).value.lval as zend_ulong > UINT_MAX as zend_ulong
        {
            do_from_zval_err(
                ctx,
                b"the interface index cannot be negative or larger than %u; given %ld\0"
                    as *const u8 as *const ::core::ffi::c_char,
                UINT_MAX,
                (*zv).value.lval,
            );
        } else {
            ret = (*zv).value.lval as ::core::ffi::c_uint;
        }
    } else {
        let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        str = zval_get_tmp_string(zv as *mut zval, &raw mut tmp_str);
        ret = if_nametoindex(&raw mut (*str).val as *mut ::core::ffi::c_char);
        if ret == 0 as ::core::ffi::c_uint {
            do_from_zval_err(
                ctx,
                b"no interface with name \"%s\" could be found\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*str).val as *mut ::core::ffi::c_char,
            );
        }
        zend_tmp_string_release(tmp_str);
    }
    if php_zend_type_core::value_is_zero((*ctx).err.has_error) {
        memcpy(
            uinteger as *mut ::core::ffi::c_void,
            &raw mut ret as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
        );
    }
}
static mut descriptors_in6_pktinfo: [field_descriptor; 3] = unsafe {
    [
        field_descriptor {
            name: b"addr\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                as ::core::ffi::c_uint,
            required: true_0 != 0,
            field_offset: 0 as size_t,
            from_zval: Some(
                from_zval_write_sin6_addr
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_sin6_addr
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: b"ifindex\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                as ::core::ffi::c_uint,
            required: true_0 != 0,
            field_offset: 16 as size_t,
            from_zval: Some(
                from_zval_write_ifindex
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_unsigned
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_size: 0,
            required: false,
            field_offset: 0,
            from_zval: None,
            to_zval: None,
        },
    ]
};
#[no_mangle]
pub unsafe extern "C" fn from_zval_write_in6_pktinfo(
    mut container: *const zval,
    mut in6_pktinfo_c: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    from_zval_write_aggregation(
        container,
        in6_pktinfo_c,
        &raw const descriptors_in6_pktinfo as *const field_descriptor,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn to_zval_read_in6_pktinfo(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(2 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(2 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    to_zval_read_aggregation(
        data,
        zv,
        &raw const descriptors_in6_pktinfo as *const field_descriptor,
        ctx,
    );
}
static mut descriptors_ucred: [field_descriptor; 4] = unsafe {
    [
        field_descriptor {
            name: b"pid\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                as ::core::ffi::c_uint,
            required: true_0 != 0,
            field_offset: 0 as size_t,
            from_zval: Some(
                from_zval_write_pid_t
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_pid_t
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: b"uid\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                as ::core::ffi::c_uint,
            required: true_0 != 0,
            field_offset: 4 as size_t,
            from_zval: Some(
                from_zval_write_uid_t
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_uid_t
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: b"gid\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                as ::core::ffi::c_uint,
            required: true_0 != 0,
            field_offset: 8 as size_t,
            from_zval: Some(
                from_zval_write_uid_t
                    as unsafe extern "C" fn(
                        *const zval,
                        *mut ::core::ffi::c_char,
                        *mut ser_context,
                    ) -> (),
            ),
            to_zval: Some(
                to_zval_read_uid_t
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
        },
        field_descriptor {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_size: 0,
            required: false,
            field_offset: 0,
            from_zval: None,
            to_zval: None,
        },
    ]
};
#[no_mangle]
pub unsafe extern "C" fn from_zval_write_ucred(
    mut container: *const zval,
    mut ucred_c: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    from_zval_write_aggregation(
        container,
        ucred_c,
        &raw const descriptors_ucred as *const field_descriptor,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn to_zval_read_ucred(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 3 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(3 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(3 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    to_zval_read_aggregation(
        data,
        zv,
        &raw const descriptors_ucred as *const field_descriptor,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn calculate_scm_rights_space(
    mut arr: *const zval,
    mut ctx: *mut ser_context,
) -> size_t {
    let mut num_elems: uint32_t = 0;
    if zval_get_type(arr) as ::core::ffi::c_int != IS_ARRAY {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"expected an array here\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int) as size_t;
    }
    num_elems = zend_hash_num_elements((*arr).value.arr);
    if php_zend_type_core::value_is_zero(num_elems) {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"expected at least one element in this array\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int) as size_t;
    }
    return (num_elems as size_t)
        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t);
}
unsafe extern "C" fn from_zval_write_fd_array_aux(
    mut elem: *mut zval,
    mut i: ::core::ffi::c_uint,
    mut args: *mut *mut ::core::ffi::c_void,
    mut ctx: *mut ser_context,
) {
    let mut iarr: *mut ::core::ffi::c_int = *args
        .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int;
    if zval_get_type(elem) as ::core::ffi::c_int == IS_OBJECT
        && (*(*elem).value.obj).ce == socket_ce
    {
        let mut sock: *mut php_socket = socket_from_obj(
            (*elem).value.obj as *mut zend_object,
        );
        if (*sock).bsd_socket < 0 as ::core::ffi::c_int {
            do_from_zval_err(
                ctx,
                b"socket is already closed\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        *iarr.offset(i.wrapping_sub(1 as ::core::ffi::c_uint) as isize) = (*sock)
            .bsd_socket as ::core::ffi::c_int;
        return;
    }
    if zval_get_type(elem) as ::core::ffi::c_int == IS_RESOURCE {
        let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
        stream = zend_fetch_resource2_ex(
            elem,
            ::core::ptr::null::<::core::ffi::c_char>(),
            php_file_le_stream(),
            php_file_le_pstream(),
        ) as *mut php_stream;
        if php_zend_type_core::ptr_is_absent(stream.is_null()) {
            do_from_zval_err(
                ctx,
                b"resource is not a stream\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        if _php_stream_cast(
            stream,
            1 as ::core::ffi::c_int,
            iarr.offset(i.wrapping_sub(1 as ::core::ffi::c_uint) as isize)
                as *mut ::core::ffi::c_int as *mut *mut ::core::ffi::c_void,
            0x8 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            do_from_zval_err(
                ctx,
                b"cast stream to file descriptor failed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    } else {
        do_from_zval_err(
            ctx,
            b"expected a Socket object or a stream resource\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn from_zval_write_fd_array(
    mut arr: *const zval,
    mut int_arr: *mut ::core::ffi::c_char,
    mut ctx: *mut ser_context,
) {
    if zval_get_type(arr) as ::core::ffi::c_int != IS_ARRAY {
        do_from_zval_err(
            ctx,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"expected an array here\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    from_array_iterate(
        arr,
        Some(
            from_zval_write_fd_array_aux
                as unsafe extern "C" fn(
                    *mut zval,
                    ::core::ffi::c_uint,
                    *mut *mut ::core::ffi::c_void,
                    *mut ser_context,
                ) -> (),
        ),
        &raw mut int_arr as *mut *mut ::core::ffi::c_void,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn to_zval_read_fd_array(
    mut data: *const ::core::ffi::c_char,
    mut zv: *mut zval,
    mut ctx: *mut res_context,
) {
    let mut cmsg_len: *mut size_t = ::core::ptr::null_mut::<size_t>();
    let mut num_elems: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut dummy_cmsg: *mut cmsghdr = ::core::ptr::null_mut::<cmsghdr>();
    let mut data_offset: size_t = 0;
    data_offset = (&raw mut (*dummy_cmsg).__cmsg_data as *mut ::core::ffi::c_uchar)
        .offset_from(dummy_cmsg as *mut ::core::ffi::c_uchar) as ::core::ffi::c_long
        as size_t;
    cmsg_len = zend_hash_str_find_ptr(
        &raw mut (*ctx).params,
        KEY_CMSG_LEN.as_ptr(),
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut size_t;
    if php_zend_type_core::ptr_is_absent(cmsg_len.is_null()) {
        do_to_zval_err(
            ctx,
            b"could not get value of parameter cmsg_len\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if *cmsg_len < data_offset {
        do_to_zval_err(
            ctx,
            b"length of cmsg is smaller than its data member offset (%ld vs %ld)\0"
                as *const u8 as *const ::core::ffi::c_char,
            *cmsg_len as zend_long,
            data_offset as zend_long,
        );
        return;
    }
    num_elems = (*cmsg_len)
        .wrapping_sub(data_offset)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
        as uint32_t;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if num_elems <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(num_elems) as *mut zend_array
        }
    } else {
        _zend_new_array(num_elems) as *mut zend_array
    };
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as uint32_t;
    while i < num_elems {
        let mut elem: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut fd: ::core::ffi::c_int = 0;
        let mut statbuf: stat = stat {
            st_dev: 0,
            st_ino: 0,
            st_nlink: 0,
            st_mode: 0,
            st_uid: 0,
            st_gid: 0,
            __pad0: 0,
            st_rdev: 0,
            st_size: 0,
            st_blksize: 0,
            st_blocks: 0,
            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
            __glibc_reserved: [0; 3],
        };
        fd = *(data as *mut ::core::ffi::c_int).offset(i as isize);
        if fstat(fd, &raw mut statbuf) == -(1 as ::core::ffi::c_int) {
            do_to_zval_err(
                ctx,
                b"error creating resource for received file descriptor %d: fstat() call failed with errno %d\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fd,
                *__errno_location(),
            );
            return;
        }
        if statbuf.st_mode & __S_IFMT as __mode_t == 0o140000 as __mode_t {
            object_init_ex(&raw mut elem, socket_ce);
            let mut sock: *mut php_socket = socket_from_obj(
                elem.value.obj as *mut zend_object,
            );
            if !socket_import_file_descriptor(fd as PHP_SOCKET, sock) {
                do_to_zval_err(
                    ctx,
                    b"error getting protocol descriptor %d: getsockopt() call failed with errno %d\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fd,
                    *__errno_location(),
                );
                zval_ptr_dtor(&raw mut elem);
                return;
            }
        } else {
            let mut stream: *mut php_stream = _php_stream_fopen_from_fd(
                fd,
                b"rw\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
                false_0 != 0,
            );
            let mut __z_0: *mut zval = &raw mut elem;
            (*__z_0).value.res = (*stream).res;
            (*__z_0).u1.type_info = IS_RESOURCE_EX as uint32_t;
            (*stream).set___exposed(1 as uint16_t as uint16_t);
        }
        add_next_index_zval(zv, &raw mut elem);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn free_from_zval_allocation(
    mut alloc_ptr_ptr: *mut ::core::ffi::c_void,
) {
    _efree(*(alloc_ptr_ptr as *mut *mut ::core::ffi::c_void));
}
#[no_mangle]
pub unsafe extern "C" fn from_zval_run_conversions(
    mut container: *const zval,
    mut sock: *mut php_socket,
    mut writer: Option<from_zval_write_field>,
    mut struct_size: size_t,
    mut top_name: *const ::core::ffi::c_char,
    mut allocations: *mut *mut zend_llist,
    mut err: *mut err_s,
) -> *mut ::core::ffi::c_void {
    let mut ctx: ser_context = _ser_context {
        params: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null_mut::<uint32_t>(),
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        err: err_s {
            has_error: 0,
            msg: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            level: 0,
            should_free: 0,
        },
        keys: _zend_llist {
            head: ::core::ptr::null_mut::<zend_llist_element>(),
            tail: ::core::ptr::null_mut::<zend_llist_element>(),
            count: 0,
            size: 0,
            dtor: None,
            persistent: 0,
            traverse_ptr: ::core::ptr::null_mut::<zend_llist_element>(),
        },
        allocations: _zend_llist {
            head: ::core::ptr::null_mut::<zend_llist_element>(),
            tail: ::core::ptr::null_mut::<zend_llist_element>(),
            count: 0,
            size: 0,
            dtor: None,
            persistent: 0,
            traverse_ptr: ::core::ptr::null_mut::<zend_llist_element>(),
        },
        sock: ::core::ptr::null_mut::<php_socket>(),
    };
    let mut structure: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    *allocations = ::core::ptr::null_mut::<zend_llist>();
    if php_zend_type_core::value_is_nonzero((*err).has_error) {
        return NULL_0;
    }
    memset(
        &raw mut ctx as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ser_context>() as size_t,
    );
    _zend_hash_init(
        &raw mut ctx.params,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    zend_llist_init(
        &raw mut ctx.keys,
        ::core::mem::size_of::<*const ::core::ffi::c_char>() as size_t,
        None,
        0 as ::core::ffi::c_uchar,
    );
    zend_llist_init(
        &raw mut ctx.allocations,
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
        Some(
            free_from_zval_allocation
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
        0 as ::core::ffi::c_uchar,
    );
    ctx.sock = sock;
    structure = _ecalloc(1 as size_t, struct_size) as *mut ::core::ffi::c_char;
    zend_llist_add_element(
        &raw mut ctx.keys,
        &raw mut top_name as *const ::core::ffi::c_void,
    );
    zend_llist_add_element(
        &raw mut ctx.allocations,
        &raw mut structure as *const ::core::ffi::c_void,
    );
    writer.expect("non-null function pointer")(container, structure, &raw mut ctx);
    if php_zend_type_core::value_is_nonzero(ctx.err.has_error) {
        zend_llist_destroy(&raw mut ctx.allocations);
        structure = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *err = ctx.err;
    } else {
        *allocations = (if 0 != 0 {
            if ::core::mem::size_of::<zend_llist>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_llist>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_llist>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<zend_llist>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_llist>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_llist>() as size_t)
        }) as *mut zend_llist;
        **allocations = ctx.allocations;
    }
    zend_llist_destroy(&raw mut ctx.keys);
    zend_hash_destroy(&raw mut ctx.params);
    return structure as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn to_zval_run_conversions(
    mut structure: *const ::core::ffi::c_char,
    mut reader: Option<to_zval_read_field>,
    mut top_name: *const ::core::ffi::c_char,
    mut key_value_pairs: *const key_value,
    mut err: *mut err_s,
    mut zv: *mut zval,
) -> *mut zval {
    let mut ctx: res_context = _res_context {
        params: _zend_array {
            gc: _zend_refcounted_h {
                refcount: 0,
                u: C2RustUnnamed_5 { type_info: 0 },
            },
            u: C2RustUnnamed_6 {
                v: C2RustUnnamed_7 {
                    flags: 0,
                    _unused: 0,
                    nIteratorsCount: 0,
                    _unused2: 0,
                },
            },
            nTableMask: 0,
            c2rust_unnamed: C2RustUnnamed_4 {
                arHash: ::core::ptr::null_mut::<uint32_t>(),
            },
            nNumUsed: 0,
            nNumOfElements: 0,
            nTableSize: 0,
            nInternalPointer: 0,
            nNextFreeElement: 0,
            pDestructor: None,
        },
        err: err_s {
            has_error: 0,
            msg: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            level: 0,
            should_free: 0,
        },
        keys: _zend_llist {
            head: ::core::ptr::null_mut::<zend_llist_element>(),
            tail: ::core::ptr::null_mut::<zend_llist_element>(),
            count: 0,
            size: 0,
            dtor: None,
            persistent: 0,
            traverse_ptr: ::core::ptr::null_mut::<zend_llist_element>(),
        },
    };
    let mut kv: *const key_value = ::core::ptr::null::<key_value>();
    if php_zend_type_core::value_is_nonzero((*err).has_error) {
        return ::core::ptr::null_mut::<zval>();
    }
    memset(
        &raw mut ctx as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<res_context>() as size_t,
    );
    zend_llist_init(
        &raw mut ctx.keys,
        ::core::mem::size_of::<*const ::core::ffi::c_char>() as size_t,
        None,
        0 as ::core::ffi::c_uchar,
    );
    zend_llist_add_element(
        &raw mut ctx.keys,
        &raw mut top_name as *const ::core::ffi::c_void,
    );
    _zend_hash_init(
        &raw mut ctx.params,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    kv = key_value_pairs;
    while php_zend_type_core::ptr_is_present((*kv).key.is_null()) {
        zend_hash_str_update_ptr(
            &raw mut ctx.params,
            (*kv).key,
            (*kv).key_size.wrapping_sub(1 as ::core::ffi::c_uint) as size_t,
            (*kv).value,
        );
        kv = kv.offset(1);
    }
    (*zv).u1.type_info = IS_NULL as uint32_t;
    reader.expect("non-null function pointer")(structure, zv, &raw mut ctx);
    if php_zend_type_core::value_is_nonzero(ctx.err.has_error) {
        zval_ptr_dtor(zv as *mut zval);
        (*zv).u1.type_info = IS_UNDEF as uint32_t;
        *err = ctx.err;
    }
    zend_llist_destroy(&raw mut ctx.keys);
    zend_hash_destroy(&raw mut ctx.params);
    return if zval_get_type(zv) as ::core::ffi::c_int == IS_UNDEF {
        ::core::ptr::null_mut::<zval>()
    } else {
        zv
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 12454567488504559551;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 12454567488504559551;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        12454567488504559551 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;
pub const UINT_MAX: ::core::ffi::c_uint = (__INT_MAX__ as ::core::ffi::c_uint)
    .wrapping_mul(2 as ::core::ffi::c_uint)
    .wrapping_add(1 as ::core::ffi::c_uint);
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
