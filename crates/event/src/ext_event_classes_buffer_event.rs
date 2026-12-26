#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct event_base {
    _private: [u8; 0],
}
#[repr(C)]
pub struct bufferevent {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evbuffer {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evdns_base {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_ctx_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_cipher_st {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn explicit_bzero(__s: *mut ::core::ffi::c_void, __n: size_t);
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_is_callable(
        callable: *mut zval,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
    ) -> bool;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_objects_store_del(object: *mut zend_object);
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn evutil_make_socket_nonblocking(sock: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn evutil_closesocket(sock: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn evutil_parse_sockaddr_port(
        str: *const ::core::ffi::c_char,
        out: *mut sockaddr,
        outlen: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn evutil_gai_strerror(err: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn event_base_free(_: *mut event_base);
    fn bufferevent_socket_new(
        base: *mut event_base,
        fd: ::core::ffi::c_int,
        options: ::core::ffi::c_int,
    ) -> *mut bufferevent;
    fn bufferevent_socket_connect(
        _: *mut bufferevent,
        _: *const sockaddr,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn bufferevent_socket_connect_hostname(
        _: *mut bufferevent,
        _: *mut evdns_base,
        _: ::core::ffi::c_int,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn bufferevent_socket_get_dns_error(bev: *mut bufferevent) -> ::core::ffi::c_int;
    fn bufferevent_priority_set(
        bufev: *mut bufferevent,
        pri: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn bufferevent_free(bufev: *mut bufferevent);
    fn bufferevent_setcb(
        bufev: *mut bufferevent,
        readcb: bufferevent_data_cb,
        writecb: bufferevent_data_cb,
        eventcb: bufferevent_event_cb,
        cbarg: *mut ::core::ffi::c_void,
    );
    fn bufferevent_getfd(bufev: *mut bufferevent) -> ::core::ffi::c_int;
    fn bufferevent_write(
        bufev: *mut bufferevent,
        data: *const ::core::ffi::c_void,
        size: size_t,
    ) -> ::core::ffi::c_int;
    fn bufferevent_write_buffer(
        bufev: *mut bufferevent,
        buf: *mut evbuffer,
    ) -> ::core::ffi::c_int;
    fn bufferevent_read(
        bufev: *mut bufferevent,
        data: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> size_t;
    fn bufferevent_read_buffer(
        bufev: *mut bufferevent,
        buf: *mut evbuffer,
    ) -> ::core::ffi::c_int;
    fn bufferevent_get_input(bufev: *mut bufferevent) -> *mut evbuffer;
    fn bufferevent_get_output(bufev: *mut bufferevent) -> *mut evbuffer;
    fn bufferevent_enable(
        bufev: *mut bufferevent,
        event: ::core::ffi::c_short,
    ) -> ::core::ffi::c_int;
    fn bufferevent_disable(
        bufev: *mut bufferevent,
        event: ::core::ffi::c_short,
    ) -> ::core::ffi::c_int;
    fn bufferevent_get_enabled(bufev: *mut bufferevent) -> ::core::ffi::c_short;
    fn bufferevent_set_timeouts(
        bufev: *mut bufferevent,
        timeout_read: *const timeval,
        timeout_write: *const timeval,
    ) -> ::core::ffi::c_int;
    fn bufferevent_setwatermark(
        bufev: *mut bufferevent,
        events: ::core::ffi::c_short,
        lowmark: size_t,
        highmark: size_t,
    );
    fn bufferevent_pair_new(
        base: *mut event_base,
        options: ::core::ffi::c_int,
        pair: *mut *mut bufferevent,
    ) -> ::core::ffi::c_int;
    fn bufferevent_openssl_filter_new(
        base: *mut event_base,
        underlying: *mut bufferevent,
        ssl: *mut ssl_st,
        state: bufferevent_ssl_state,
        options: ::core::ffi::c_int,
    ) -> *mut bufferevent;
    fn bufferevent_openssl_socket_new(
        base: *mut event_base,
        fd: ::core::ffi::c_int,
        ssl: *mut ssl_st,
        state: bufferevent_ssl_state,
        options: ::core::ffi::c_int,
    ) -> *mut bufferevent;
    fn bufferevent_openssl_get_ssl(bufev: *mut bufferevent) -> *mut ssl_st;
    fn bufferevent_ssl_renegotiate(bev: *mut bufferevent) -> ::core::ffi::c_int;
    fn bufferevent_get_openssl_error(bev: *mut bufferevent) -> ::core::ffi::c_ulong;
    fn ERR_error_string(
        e: ::core::ffi::c_ulong,
        buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn CRYPTO_free(
        ptr: *mut ::core::ffi::c_void,
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
    );
    fn SSL_get_current_cipher(s: *const SSL) -> *const SSL_CIPHER;
    fn SSL_CIPHER_get_version(c: *const SSL_CIPHER) -> *const ::core::ffi::c_char;
    fn SSL_CIPHER_get_name(c: *const SSL_CIPHER) -> *const ::core::ffi::c_char;
    fn SSL_new(ctx: *mut SSL_CTX) -> *mut SSL;
    fn SSL_get_version(s: *const SSL) -> *const ::core::ffi::c_char;
    fn SSL_CIPHER_description(
        _: *const SSL_CIPHER,
        buf: *mut ::core::ffi::c_char,
        size: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn SSL_set_ex_data(
        ssl: *mut SSL,
        idx: ::core::ffi::c_int,
        data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn php_event_zval_to_fd(pfd: *mut zval) -> php_socket_t;
    fn php_event_call_or_break(
        base: *mut event_base,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        cleanup_cb: php_event_break_loop_cleanup,
        cleanup_data: *mut ::core::ffi::c_void,
    );
    static mut php_event_ssl_data_index: ::core::ffi::c_int;
    static mut php_event_base_ce: *mut zend_class_entry;
    static mut php_event_bevent_ce: *mut zend_class_entry;
    static mut php_event_buffer_ce: *mut zend_class_entry;
    static mut php_event_ssl_context_ce: *mut zend_class_entry;
    static mut php_event_dns_base_ce: *mut zend_class_entry;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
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
pub struct _zend_fcall_info {
    pub size: size_t,
    pub function_name: zval,
    pub retval: *mut zval,
    pub params: *mut zval,
    pub object: *mut zend_object,
    pub param_count: uint32_t,
    pub named_params: *mut HashTable,
}
pub type zend_fcall_info = _zend_fcall_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::core::ffi::c_char; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_storage {
    pub ss_family: sa_family_t,
    pub __ss_padding: [::core::ffi::c_char; 118],
    pub __ss_align: ::core::ffi::c_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_un {
    pub sun_family: sa_family_t,
    pub sun_path: [::core::ffi::c_char; 108],
}
pub type zend_bool = bool;
pub type php_socket_t = ::core::ffi::c_int;
pub type bufferevent_data_cb = Option<
    unsafe extern "C" fn(*mut bufferevent, *mut ::core::ffi::c_void) -> (),
>;
pub type bufferevent_event_cb = Option<
    unsafe extern "C" fn(
        *mut bufferevent,
        ::core::ffi::c_short,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type bufferevent_options = ::core::ffi::c_uint;
pub const BEV_OPT_UNLOCK_CALLBACKS: bufferevent_options = 8;
pub const BEV_OPT_DEFER_CALLBACKS: bufferevent_options = 4;
pub const BEV_OPT_THREADSAFE: bufferevent_options = 2;
pub const BEV_OPT_CLOSE_ON_FREE: bufferevent_options = 1;
pub type bufferevent_ssl_state = ::core::ffi::c_uint;
pub const BUFFEREVENT_SSL_ACCEPTING: bufferevent_ssl_state = 2;
pub const BUFFEREVENT_SSL_CONNECTING: bufferevent_ssl_state = 1;
pub const BUFFEREVENT_SSL_OPEN: bufferevent_ssl_state = 0;
pub type SSL = ssl_st;
pub type SSL_CTX = ssl_ctx_st;
pub type SSL_CIPHER = ssl_cipher_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_callback_t {
    pub func_name: zval,
    pub fci_cache: zend_fcall_info_cache,
}
pub type php_event_callback_t = _php_event_callback_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_base_t {
    pub base: *mut event_base,
    pub deferred: *mut event_base,
    pub bound_events: ::core::ffi::c_uint,
    pub internal: zend_bool,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_base_t = _php_event_base_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_bevent_t {
    pub bevent: *mut bufferevent,
    pub _internal: ::core::ffi::c_int,
    pub self_0: zval,
    pub data: zval,
    pub input: zval,
    pub output: zval,
    pub base: zval,
    pub cb_read: php_event_callback_t,
    pub cb_write: php_event_callback_t,
    pub cb_event: php_event_callback_t,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_bevent_t = _php_event_bevent_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_buffer_t {
    pub internal: zend_bool,
    pub buf: *mut evbuffer,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_buffer_t = _php_event_buffer_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_dns_base_t {
    pub dns_base: *mut evdns_base,
    pub base_obj: *mut zend_object,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_dns_base_t = _php_event_dns_base_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_ssl_context_t {
    pub ctx: *mut SSL_CTX,
    pub ht: *mut HashTable,
    pub allow_self_signed: zend_bool,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_ssl_context_t = _php_event_ssl_context_t;
pub type php_event_break_loop_cleanup = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_OBJ_FREE_CALLED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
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
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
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
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent as ::core::ffi::c_int != 0 {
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
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
pub const PF_UNSPEC: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PF_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PF_UNIX: ::core::ffi::c_int = PF_LOCAL;
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PF_INET6: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const AF_UNSPEC: ::core::ffi::c_int = PF_UNSPEC;
pub const AF_UNIX: ::core::ffi::c_int = PF_UNIX;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const AF_INET6: ::core::ffi::c_int = PF_INET6;
pub const PHP_EVENT_SUN_PREFIX: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"unix:\0")
};
#[inline(always)]
unsafe extern "C" fn php_event_init_callback(mut cb: *mut php_event_callback_t) {
    (*cb).func_name.u1.type_info = IS_UNDEF as uint32_t;
    (*cb).fci_cache = empty_fcall_info_cache;
}
#[inline(always)]
unsafe extern "C" fn php_event_free_callback(mut cb: *mut php_event_callback_t) {
    if !(zval_get_type(&raw mut (*cb).func_name) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*cb).func_name);
    }
}
#[inline(always)]
unsafe extern "C" fn php_event_copy_callback(
    mut cb: *mut php_event_callback_t,
    mut zcb: *mut zval,
) {
    let mut _z1: *mut zval = &raw mut (*cb).func_name;
    let mut _z2: *const zval = zcb;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    (*cb).fci_cache = empty_fcall_info_cache;
}
#[inline(always)]
unsafe extern "C" fn php_event_replace_callback(
    mut cb: *mut php_event_callback_t,
    mut zcb: *mut zval,
) {
    php_event_free_callback(cb);
    php_event_copy_callback(cb, zcb);
}
#[inline(always)]
unsafe extern "C" fn php_event_copy_zval(mut zdst: *mut zval, mut zsrc: *mut zval) {
    if !zsrc.is_null() {
        let mut _z1: *mut zval = zdst;
        let mut _z2: *const zval = zsrc;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    } else {
        (*zdst).u1.type_info = IS_UNDEF as uint32_t;
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_replace_zval(mut zdst: *mut zval, mut zsrc: *mut zval) {
    if !zsrc.is_null() {
        if !(zval_get_type(zdst) as ::core::ffi::c_int == IS_UNDEF) {
            zval_ptr_dtor(zdst as *mut zval);
        }
        php_event_copy_zval(zdst, zsrc);
    }
}
#[inline(always)]
unsafe extern "C" fn php_event_base_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_base_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut php_event_base_t
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_buffer_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_buffer_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut php_event_buffer_t
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_bevent_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_bevent_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(272 as ::core::ffi::c_ulong as isize))
            as *mut php_event_bevent_t
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_dns_base_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_dns_base_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut php_event_dns_base_t
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn php_event_release_base(mut base_obj: *mut zend_object) {
    let mut b: *mut php_event_base_t = php_event_base_fetch_object(base_obj);
    (*b).bound_events = (*b).bound_events.wrapping_sub(1);
    if (*b).bound_events == 0 && !(*b).deferred.is_null()
        && zval_gc_flags((*base_obj).gc.u.type_info) & IS_OBJ_FREE_CALLED as uint32_t
            != 0
    {
        event_base_free((*b).deferred);
        (*b).deferred = ::core::ptr::null_mut::<event_base>();
    }
    zend_object_release(base_obj);
}
#[inline(always)]
unsafe extern "C" fn php_event_base_zval_copy(mut dst: *mut zval, mut zbase: *mut zval) {
    let mut _z1: *mut zval = dst;
    let mut _z2: *const zval = zbase;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    if zval_get_type(dst) as ::core::ffi::c_int == IS_OBJECT {
        let ref mut fresh0 = (*php_event_base_fetch_object(
            (*dst).value.obj as *mut zend_object,
        ))
            .bound_events;
        *fresh0 = (*fresh0).wrapping_add(1);
    }
}
#[inline(always)]
unsafe extern "C" fn php_event_base_zval_release(mut zv: *mut zval) {
    if zval_get_type(zv) as ::core::ffi::c_int == IS_OBJECT {
        let mut base_obj: *mut zend_object = (*zv).value.obj as *mut zend_object;
        (*zv).u1.type_info = IS_UNDEF as uint32_t;
        php_event_release_base(base_obj);
    }
}
#[inline(always)]
unsafe extern "C" fn php_event_ssl_context_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_ssl_context_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut php_event_ssl_context_t
    } else {
        ::core::ptr::null_mut::<php_event_ssl_context_t>()
    };
}
#[inline(always)]
unsafe extern "C" fn get_base(mut bev: *mut php_event_bevent_t) -> *mut event_base {
    let mut b: *mut php_event_base_t = ::core::ptr::null_mut::<php_event_base_t>();
    if bev.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<event_base>();
    }
    if (zval_get_type(&raw mut (*bev).base) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<event_base>();
    }
    b = if !(&raw mut (*bev).base).is_null() as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_event_base_fetch_object((*bev).base.value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    if b.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<event_base>();
    }
    return (*b).base;
}
#[inline(always)]
unsafe extern "C" fn call_function(
    mut fci: *mut zend_fcall_info,
    mut fcc: *mut zend_fcall_info_cache,
    mut bev: *mut php_event_bevent_t,
) {
    let mut base: *mut event_base = get_base(bev);
    if base.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    php_event_call_or_break(base, fci, fcc, None, NULL);
}
#[inline(always)]
unsafe extern "C" fn bevent_rw_cb(
    mut bevent: *mut bufferevent,
    mut bev: *mut php_event_bevent_t,
    mut pcb: *mut php_event_callback_t,
) {
    let mut argv: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut func_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fci: zend_fcall_info = _zend_fcall_info {
        size: 0,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut zcallable: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut zcallable;
    let mut _z2: *const zval = &raw mut (*pcb).func_name;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    if !zend_is_callable(&raw mut zcallable, 0 as uint32_t, &raw mut func_name) {
        zend_string_release(func_name as *mut zend_string);
        return;
    }
    zend_string_release(func_name as *mut zend_string);
    if zval_get_type(&raw mut (*bev).self_0) as ::core::ffi::c_int == IS_UNDEF {
        argv[0 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _z1_0: *mut zval = (&raw mut argv as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2_0: *const zval = &raw mut (*bev).self_0;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    }
    if zval_get_type(&raw mut (*bev).data) as ::core::ffi::c_int == IS_UNDEF {
        argv[1 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _z1_1: *mut zval = (&raw mut argv as *mut zval)
            .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2_1: *const zval = &raw mut (*bev).data;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if _t_1 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
    }
    zend_fcall_info_init(
        &raw mut zcallable,
        0 as uint32_t,
        &raw mut fci,
        &raw mut (*pcb).fci_cache,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    );
    fci.retval = &raw mut retval;
    fci.params = &raw mut argv as *mut zval;
    fci.param_count = 2 as uint32_t;
    call_function(&raw mut fci, &raw mut (*pcb).fci_cache, bev);
    zval_ptr_dtor(&raw mut zcallable);
    if !(zval_get_type(
        (&raw mut argv as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    ) as ::core::ffi::c_int == IS_UNDEF)
    {
        zval_ptr_dtor(
            (&raw mut argv as *mut zval).offset(0 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
    }
    if !(zval_get_type(
        (&raw mut argv as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    ) as ::core::ffi::c_int == IS_UNDEF)
    {
        zval_ptr_dtor(
            (&raw mut argv as *mut zval).offset(1 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
    }
}
unsafe extern "C" fn bevent_read_cb(
    mut bevent: *mut bufferevent,
    mut ptr: *mut ::core::ffi::c_void,
) {
    let mut bev: *mut php_event_bevent_t = ptr as *mut php_event_bevent_t;
    bevent_rw_cb(bevent, bev, &raw mut (*bev).cb_read);
}
unsafe extern "C" fn bevent_write_cb(
    mut bevent: *mut bufferevent,
    mut ptr: *mut ::core::ffi::c_void,
) {
    let mut bev: *mut php_event_bevent_t = ptr as *mut php_event_bevent_t;
    bevent_rw_cb(bevent, bev, &raw mut (*bev).cb_write);
}
unsafe extern "C" fn bevent_event_cb(
    mut bevent: *mut bufferevent,
    mut events: ::core::ffi::c_short,
    mut ptr: *mut ::core::ffi::c_void,
) {
    let mut bev: *mut php_event_bevent_t = ptr as *mut php_event_bevent_t;
    let mut fci: zend_fcall_info = _zend_fcall_info {
        size: 0,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut argv: [zval; 3] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 3];
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut func_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zcallable: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut zcallable;
    let mut _z2: *const zval = &raw mut (*bev).cb_event.func_name;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    if !zend_is_callable(&raw mut zcallable, 0 as uint32_t, &raw mut func_name) {
        zend_string_release(func_name as *mut zend_string);
        return;
    }
    zend_string_release(func_name as *mut zend_string);
    if zval_get_type(&raw mut (*bev).self_0) as ::core::ffi::c_int == IS_UNDEF {
        argv[0 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _z1_0: *mut zval = (&raw mut argv as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2_0: *const zval = &raw mut (*bev).self_0;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    }
    let mut __z: *mut zval = (&raw mut argv as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z).value.lval = events as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    if zval_get_type(&raw mut (*bev).data) as ::core::ffi::c_int == IS_UNDEF {
        argv[2 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut _z1_1: *mut zval = (&raw mut argv as *mut zval)
            .offset(2 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2_1: *const zval = &raw mut (*bev).data;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if _t_1 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
    }
    zend_fcall_info_init(
        &raw mut zcallable,
        0 as uint32_t,
        &raw mut fci,
        &raw mut (*bev).cb_event.fci_cache,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    );
    fci.retval = &raw mut retval;
    fci.params = &raw mut argv as *mut zval;
    fci.param_count = 3 as uint32_t;
    call_function(&raw mut fci, &raw mut (*bev).cb_event.fci_cache, bev);
    zval_ptr_dtor(&raw mut zcallable);
    if !(zval_get_type(
        (&raw mut argv as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    ) as ::core::ffi::c_int == IS_UNDEF)
    {
        zval_ptr_dtor(
            (&raw mut argv as *mut zval).offset(0 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
    }
    if !(zval_get_type(
        (&raw mut argv as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    ) as ::core::ffi::c_int == IS_UNDEF)
    {
        zval_ptr_dtor(
            (&raw mut argv as *mut zval).offset(1 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
    }
    if !(zval_get_type(
        (&raw mut argv as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    ) as ::core::ffi::c_int == IS_UNDEF)
    {
        zval_ptr_dtor(
            (&raw mut argv as *mut zval).offset(2 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
    }
}
#[inline(always)]
unsafe extern "C" fn is_valid_ssl_state(mut state: zend_long) -> zend_bool {
    return state == BUFFEREVENT_SSL_OPEN as ::core::ffi::c_int as zend_long
        || state == BUFFEREVENT_SSL_CONNECTING as ::core::ffi::c_int as zend_long
        || state == BUFFEREVENT_SSL_ACCEPTING as ::core::ffi::c_int as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zself: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut zbase: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut base: *mut php_event_base_t = ::core::ptr::null_mut::<php_event_base_t>();
    let mut pzfd: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fd: ::core::ffi::c_int = 0;
    let mut options: zend_long = 0 as zend_long;
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut bevent: *mut bufferevent = ::core::ptr::null_mut::<bufferevent>();
    let mut fci_read: zend_fcall_info = _zend_fcall_info {
        size: 0 as size_t,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut fci_write: zend_fcall_info = _zend_fcall_info {
        size: 0 as size_t,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut fci_event: zend_fcall_info = _zend_fcall_info {
        size: 0 as size_t,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut fcc_read: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut fcc_write: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut fcc_event: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut zarg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut read_cb: bufferevent_data_cb = None;
    let mut write_cb: bufferevent_data_cb = None;
    let mut event_cb: bufferevent_event_cb = None;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|z!lf!f!f!z!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbase,
        php_event_base_ce,
        &raw mut pzfd,
        &raw mut options,
        &raw mut fci_read,
        &raw mut fcc_read,
        &raw mut fci_write,
        &raw mut fcc_write,
        &raw mut fci_event,
        &raw mut fcc_event,
        &raw mut zarg,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !pzfd.is_null() {
        fd = php_event_zval_to_fd(pzfd) as ::core::ffi::c_int;
        if fd < 0 as ::core::ffi::c_int {
            return;
        }
        evutil_make_socket_nonblocking(fd);
    } else {
        fd = -(1 as ::core::ffi::c_int);
        options |= BEV_OPT_CLOSE_ON_FREE as ::core::ffi::c_int as zend_long;
    }
    base = if !zbase.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_base_fetch_object((*zbase).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    bev = if !zself.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zself).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    bevent = bufferevent_socket_new((*base).base, fd, options as ::core::ffi::c_int);
    if bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_ERROR,
            b"Failed to allocate bufferevent for socket\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*bev)._internal = 0 as ::core::ffi::c_int;
    (*bev).bevent = bevent;
    let mut _z1: *mut zval = &raw mut (*bev).self_0;
    let mut _z2: *const zval = zself;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    php_event_base_zval_copy(&raw mut (*bev).base, zbase);
    (*bev).input.u1.type_info = IS_UNDEF as uint32_t;
    (*bev).output.u1.type_info = IS_UNDEF as uint32_t;
    if fci_read.size != 0 as size_t {
        read_cb = Some(
            bevent_read_cb
                as unsafe extern "C" fn(*mut bufferevent, *mut ::core::ffi::c_void) -> (),
        ) as bufferevent_data_cb;
        php_event_replace_callback(
            &raw mut (*bev).cb_read,
            &raw mut fci_read.function_name,
        );
    } else {
        php_event_init_callback(&raw mut (*bev).cb_read);
        read_cb = None;
    }
    if fci_write.size != 0 as size_t {
        write_cb = Some(
            bevent_write_cb
                as unsafe extern "C" fn(*mut bufferevent, *mut ::core::ffi::c_void) -> (),
        ) as bufferevent_data_cb;
        php_event_replace_callback(
            &raw mut (*bev).cb_write,
            &raw mut fci_write.function_name,
        );
    } else {
        php_event_init_callback(&raw mut (*bev).cb_write);
        write_cb = None;
    }
    if fci_event.size != 0 as size_t {
        event_cb = Some(
            bevent_event_cb
                as unsafe extern "C" fn(
                    *mut bufferevent,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ) as bufferevent_event_cb;
        php_event_replace_callback(
            &raw mut (*bev).cb_event,
            &raw mut fci_event.function_name,
        );
    } else {
        php_event_init_callback(&raw mut (*bev).cb_event);
        event_cb = None;
    }
    if !zarg.is_null() {
        let mut _z1_0: *mut zval = &raw mut (*bev).data;
        let mut _z2_0: *const zval = zarg;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if _t_0 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    } else {
        (*bev).data.u1.type_info = IS_UNDEF as uint32_t;
    }
    if read_cb.is_some() || write_cb.is_some() || event_cb.is_some() || !zarg.is_null() {
        bufferevent_setcb(
            (*bev).bevent,
            read_cb,
            write_cb,
            event_cb,
            bev as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_free(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if !(*bev).bevent.is_null() {
        if (*bev)._internal == 0 {
            bufferevent_free((*bev).bevent);
        }
        (*bev).bevent = ::core::ptr::null_mut::<bufferevent>();
        if (*bev)._internal != 0
            && !(zval_get_type(&raw mut (*bev).self_0) as ::core::ffi::c_int == IS_UNDEF)
        {
            zval_ptr_dtor(&raw mut (*bev).self_0);
            (*bev).self_0.u1.type_info = IS_UNDEF as uint32_t;
        }
        php_event_base_zval_release(&raw mut (*bev).base);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut fd: ::core::ffi::c_int = 0;
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if !(*bev).bevent.is_null() {
        fd = bufferevent_getfd((*bev).bevent);
        if fd != -(1 as ::core::ffi::c_int) {
            if evutil_closesocket(fd) != -(1 as ::core::ffi::c_int) {
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return;
            }
        }
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_createPair(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbase: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut base: *mut php_event_base_t = ::core::ptr::null_mut::<php_event_base_t>();
    let mut options: zend_long = 0 as zend_long;
    let mut zbev: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut b: [*mut php_event_bevent_t; 2] = [::core::ptr::null_mut::<
        php_event_bevent_t,
    >(); 2];
    let mut bevent_pair: [*mut bufferevent; 2] = [::core::ptr::null_mut::<
        bufferevent,
    >(); 2];
    let mut i: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbase,
        php_event_base_ce,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    base = if !zbase.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_base_fetch_object((*zbase).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    if bufferevent_pair_new(
        (*base).base,
        options as ::core::ffi::c_int,
        &raw mut bevent_pair as *mut *mut bufferevent,
    ) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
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
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_int;
    while i < 2 as ::core::ffi::c_int {
        object_init_ex(
            (&raw mut zbev as *mut zval).offset(i as isize) as *mut zval,
            php_event_bevent_ce,
        );
        b[i as usize] = if !((&raw mut zbev as *mut zval).offset(i as isize)
            as *mut zval)
            .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            php_event_bevent_fetch_object(zbev[i as usize].value.obj as *mut zend_object)
        } else {
            ::core::ptr::null_mut::<php_event_bevent_t>()
        };
        (*b[i as usize]).bevent = bevent_pair[i as usize];
        let mut _z1: *mut zval = &raw mut (**(&raw mut b as *mut *mut php_event_bevent_t)
            .offset(i as isize))
            .self_0;
        let mut _z2: *const zval = (&raw mut zbev as *mut zval).offset(i as isize)
            as *mut zval;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        php_event_base_zval_copy(
            &raw mut (**(&raw mut b as *mut *mut php_event_bevent_t).offset(i as isize))
                .base,
            zbase,
        );
        add_next_index_zval(
            return_value,
            (&raw mut zbev as *mut zval).offset(i as isize) as *mut zval,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_connect(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut addr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut addr_len: size_t = 0;
    let mut ss: sockaddr_storage = sockaddr_storage {
        ss_family: 0,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut ss_len: ::core::ffi::c_int = ::core::mem::size_of::<sockaddr_storage>()
        as ::core::ffi::c_int;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut addr,
        &raw mut addr_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    explicit_bzero(
        &raw mut ss as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<sockaddr_storage>() as size_t,
    );
    if strncasecmp(
        addr,
        PHP_EVENT_SUN_PREFIX.as_ptr(),
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        let mut s_un: *mut sockaddr_un = ::core::ptr::null_mut::<sockaddr_un>();
        s_un = &raw mut ss as *mut sockaddr_un;
        (*s_un).sun_family = AF_UNIX as sa_family_t;
        ss_len = ::core::mem::size_of::<sockaddr_un>() as ::core::ffi::c_int;
        strlcpy(
            &raw mut (*s_un).sun_path as *mut ::core::ffi::c_char,
            addr
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize)),
            ::core::mem::size_of::<[::core::ffi::c_char; 108]>() as size_t,
        );
    } else if evutil_parse_sockaddr_port(
        addr,
        &raw mut ss as *mut sockaddr,
        &raw mut ss_len,
    ) != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed parsing address: the address is not well-formed, or the port is out of range\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if bufferevent_socket_connect((*bev).bevent, &raw mut ss as *mut sockaddr, ss_len)
        != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_connectHost(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut hostname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut hostname_len: size_t = 0;
    let mut port: zend_long = 0;
    let mut family: zend_long = AF_UNSPEC as zend_long;
    let mut dnsb: *mut php_event_dns_base_t = ::core::ptr::null_mut::<
        php_event_dns_base_t,
    >();
    let mut zdns_base: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O!sl|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zdns_base,
        php_event_dns_base_ce,
        &raw mut hostname,
        &raw mut hostname_len,
        &raw mut port,
        &raw mut family,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if family & !(AF_INET | AF_INET6 | AF_UNSPEC) as zend_long != 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid address family specified\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !zdns_base.is_null() {
        dnsb = if !zdns_base.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            php_event_dns_base_fetch_object((*zdns_base).value.obj as *mut zend_object)
        } else {
            ::core::ptr::null_mut::<php_event_dns_base_t>()
        };
    }
    if bufferevent_socket_connect_hostname(
        (*bev).bevent,
        if !zdns_base.is_null() {
            (*dnsb).dns_base
        } else {
            ::core::ptr::null_mut::<evdns_base>()
        },
        family as ::core::ffi::c_int,
        hostname,
        port as ::core::ffi::c_int,
    ) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_getDnsErrorString(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut err: ::core::ffi::c_int = 0;
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    err = bufferevent_socket_get_dns_error((*bev).bevent);
    if err == 0 as ::core::ffi::c_int {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = evutil_gai_strerror(err);
    let mut __z_0: *mut zval = return_value;
    let mut __s_0: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_setCallbacks(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut fci_read: zend_fcall_info = _zend_fcall_info {
        size: 0 as size_t,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut fci_write: zend_fcall_info = _zend_fcall_info {
        size: 0 as size_t,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut fci_event: zend_fcall_info = _zend_fcall_info {
        size: 0 as size_t,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut fcc_read: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut fcc_write: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut fcc_event: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut zarg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut read_cb: bufferevent_data_cb = None;
    let mut write_cb: bufferevent_data_cb = None;
    let mut event_cb: bufferevent_event_cb = None;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"f!f!f!|z!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fci_read,
        &raw mut fcc_read,
        &raw mut fci_write,
        &raw mut fcc_write,
        &raw mut fci_event,
        &raw mut fcc_event,
        &raw mut zarg,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if fci_read.size != 0 as size_t {
        read_cb = Some(
            bevent_read_cb
                as unsafe extern "C" fn(*mut bufferevent, *mut ::core::ffi::c_void) -> (),
        ) as bufferevent_data_cb;
        php_event_replace_callback(
            &raw mut (*bev).cb_read,
            &raw mut fci_read.function_name,
        );
    } else {
        php_event_free_callback(&raw mut (*bev).cb_read);
        read_cb = None;
    }
    if fci_write.size != 0 as size_t {
        write_cb = Some(
            bevent_write_cb
                as unsafe extern "C" fn(*mut bufferevent, *mut ::core::ffi::c_void) -> (),
        ) as bufferevent_data_cb;
        php_event_replace_callback(
            &raw mut (*bev).cb_write,
            &raw mut fci_write.function_name,
        );
    } else {
        php_event_free_callback(&raw mut (*bev).cb_write);
        write_cb = None;
    }
    if fci_event.size != 0 as size_t {
        event_cb = Some(
            bevent_event_cb
                as unsafe extern "C" fn(
                    *mut bufferevent,
                    ::core::ffi::c_short,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ) as bufferevent_event_cb;
        php_event_replace_callback(
            &raw mut (*bev).cb_event,
            &raw mut fci_event.function_name,
        );
    } else {
        php_event_free_callback(&raw mut (*bev).cb_event);
        event_cb = None;
    }
    php_event_replace_zval(&raw mut (*bev).data, zarg);
    bufferevent_setcb(
        (*bev).bevent,
        read_cb,
        write_cb,
        event_cb,
        bev as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_enable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut events: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut events,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if bufferevent_enable((*bev).bevent, events as ::core::ffi::c_short) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_disable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut events: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut events,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if bufferevent_disable((*bev).bevent, events as ::core::ffi::c_short) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_getEnabled(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = bufferevent_get_enabled((*bev).bevent) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_getInput(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    object_init_ex(return_value, php_event_buffer_ce);
    b = if !return_value.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*return_value).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    (*b).buf = bufferevent_get_input((*bev).bevent);
    (*b).internal = 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_getOutput(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    object_init_ex(return_value, php_event_buffer_ce);
    b = if !return_value.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*return_value).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    (*b).buf = bufferevent_get_output((*bev).bevent);
    (*b).internal = 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_setWatermark(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut events: zend_long = 0;
    let mut lowmark: zend_long = 0;
    let mut highmark: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut events,
        &raw mut lowmark,
        &raw mut highmark,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    bufferevent_setwatermark(
        (*bev).bevent,
        events as ::core::ffi::c_short,
        lowmark as size_t,
        highmark as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_write(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut data_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut data,
        &raw mut data_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if bufferevent_write((*bev).bevent, data as *const ::core::ffi::c_void, data_len)
        != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_writeBuffer(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut zbuf: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbuf,
        php_event_buffer_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if bufferevent_write_buffer((*bev).bevent, (*b).buf) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_read(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut size: zend_long = 0;
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ret: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut size,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if size < 0 as zend_long {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    data = _safe_emalloc(
        size as size_t,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        1 as size_t,
    ) as *mut ::core::ffi::c_char;
    ret = bufferevent_read(
        (*bev).bevent,
        data as *mut ::core::ffi::c_void,
        size as size_t,
    ) as zend_long;
    if ret > 0 as zend_long {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            data,
            ret as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
    }
    _efree(data as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_readBuffer(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut zbuf: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbuf,
        php_event_buffer_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if bufferevent_read_buffer((*bev).bevent, (*b).buf) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_setPriority(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut priority: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut priority,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if bufferevent_priority_set((*bev).bevent, priority as ::core::ffi::c_int) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_setTimeouts(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut timeout_read: ::core::ffi::c_double = 0.;
    let mut timeout_write: ::core::ffi::c_double = 0.;
    let mut tv_read: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut tv_write: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dd\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut timeout_read,
        &raw mut timeout_write,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    tv_read.tv_sec = timeout_read as zend_long as __time_t;
    tv_read.tv_usec = ((timeout_read - tv_read.tv_sec as ::core::ffi::c_double) * 1e6f64)
        as zend_long as __suseconds_t;
    tv_write.tv_sec = timeout_write as zend_long as __time_t;
    tv_write.tv_usec = ((timeout_write - tv_write.tv_sec as ::core::ffi::c_double)
        * 1e6f64) as zend_long as __suseconds_t;
    if bufferevent_set_timeouts((*bev).bevent, &raw mut tv_read, &raw mut tv_write) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_createSslFilter(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut base: *mut php_event_base_t = ::core::ptr::null_mut::<php_event_base_t>();
    let mut zunderlying: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut bev_underlying: *mut php_event_bevent_t = ::core::ptr::null_mut::<
        php_event_bevent_t,
    >();
    let mut zctx: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ectx: *mut php_event_ssl_context_t = ::core::ptr::null_mut::<
        php_event_ssl_context_t,
    >();
    let mut state: zend_long = 0;
    let mut options: zend_long = 0 as zend_long;
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut bevent: *mut bufferevent = ::core::ptr::null_mut::<bufferevent>();
    let mut ssl: *mut SSL = ::core::ptr::null_mut::<SSL>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OOl|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zunderlying,
        php_event_bevent_ce,
        &raw mut zctx,
        php_event_ssl_context_ce,
        &raw mut state,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !is_valid_ssl_state(state) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid state specified\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    bev_underlying = if !zunderlying.is_null() as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        php_event_bevent_fetch_object((*zunderlying).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev_underlying).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    base = if !(&raw mut (*bev_underlying).base).is_null() as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        php_event_base_fetch_object((*bev_underlying).base.value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    ectx = if !zctx.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_ssl_context_fetch_object((*zctx).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_ssl_context_t>()
    };
    object_init_ex(return_value, php_event_bevent_ce);
    bev = if !return_value.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*return_value).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*ectx).ctx.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ssl = SSL_new((*ectx).ctx);
    if ssl.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Event: Failed creating SSL handle\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    SSL_set_ex_data(ssl, php_event_ssl_data_index, ectx as *mut ::core::ffi::c_void);
    bevent = bufferevent_openssl_filter_new(
        (*base).base,
        (*bev_underlying).bevent,
        ssl as *mut ssl_st,
        state as bufferevent_ssl_state,
        options as ::core::ffi::c_int,
    );
    if bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to allocate bufferevent filter\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*bev).bevent = bevent;
    let mut _z1: *mut zval = &raw mut (*bev).self_0;
    let mut _z2: *const zval = return_value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    php_event_base_zval_copy(&raw mut (*bev).base, &raw mut (*bev_underlying).base);
    (*bev).input.u1.type_info = IS_UNDEF as uint32_t;
    (*bev).output.u1.type_info = IS_UNDEF as uint32_t;
    (*bev).data.u1.type_info = IS_UNDEF as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_sslSocket(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbase: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut base: *mut php_event_base_t = ::core::ptr::null_mut::<php_event_base_t>();
    let mut zctx: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ectx: *mut php_event_ssl_context_t = ::core::ptr::null_mut::<
        php_event_ssl_context_t,
    >();
    let mut pzfd: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fd: ::core::ffi::c_int = 0;
    let mut state: zend_long = 0;
    let mut options: zend_long = 0 as zend_long;
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut bevent: *mut bufferevent = ::core::ptr::null_mut::<bufferevent>();
    let mut ssl: *mut SSL = ::core::ptr::null_mut::<SSL>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OzOl|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbase,
        php_event_base_ce,
        &raw mut pzfd,
        &raw mut zctx,
        php_event_ssl_context_ce,
        &raw mut state,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !is_valid_ssl_state(state) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid state specified\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    base = if !zbase.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_base_fetch_object((*zbase).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    ectx = if !zctx.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_ssl_context_fetch_object((*zctx).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_ssl_context_t>()
    };
    object_init_ex(return_value, php_event_bevent_ce);
    bev = if !return_value.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*return_value).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if zval_get_type(pzfd) as ::core::ffi::c_int == IS_NULL {
        fd = -(1 as ::core::ffi::c_int);
    } else {
        fd = php_event_zval_to_fd(pzfd) as ::core::ffi::c_int;
        if fd < 0 as ::core::ffi::c_int {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    ssl = SSL_new((*ectx).ctx);
    if ssl.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Event: Failed creating SSL handle\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    SSL_set_ex_data(ssl, php_event_ssl_data_index, ectx as *mut ::core::ffi::c_void);
    bevent = bufferevent_openssl_socket_new(
        (*base).base,
        fd,
        ssl as *mut ssl_st,
        state as bufferevent_ssl_state,
        options as ::core::ffi::c_int,
    );
    if bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_ERROR,
            b"Failed to allocate bufferevent filter\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*bev).bevent = bevent;
    let mut _z1: *mut zval = &raw mut (*bev).self_0;
    let mut _z2: *const zval = return_value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    php_event_base_zval_copy(&raw mut (*bev).base, zbase);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_sslError(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut buf: [::core::ffi::c_char; 512] = [0; 512];
    let mut e: zend_ulong = 0;
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    e = bufferevent_get_openssl_error((*bev).bevent) as zend_ulong;
    if e != 0 {
        let mut _s: *const ::core::ffi::c_char = ERR_error_string(
            e as ::core::ffi::c_ulong,
            &raw mut buf as *mut ::core::ffi::c_char,
        );
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_sslRenegotiate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    bufferevent_ssl_renegotiate((*bev).bevent);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_sslGetCipherInfo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut ssl: *mut ssl_st = ::core::ptr::null_mut::<ssl_st>();
    let mut desc: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cipher: *const SSL_CIPHER = ::core::ptr::null::<SSL_CIPHER>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ssl = bufferevent_openssl_get_ssl((*bev).bevent);
    if !ssl.is_null() {
        cipher = SSL_get_current_cipher(ssl);
        if !cipher.is_null() {
            desc = SSL_CIPHER_description(
                cipher,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                128 as ::core::ffi::c_int,
            );
            let mut _s: *const ::core::ffi::c_char = desc;
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            CRYPTO_free(
                desc as *mut ::core::ffi::c_void,
                b"/home/hatch/workspace/php-rust/tmp/r617-event/build/classes/buffer_event.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1239 as ::core::ffi::c_int,
            );
            return;
        }
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_sslGetCipherName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut ssl: *mut ssl_st = ::core::ptr::null_mut::<ssl_st>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ssl = bufferevent_openssl_get_ssl((*bev).bevent);
    if !ssl.is_null() {
        let mut _s: *const ::core::ffi::c_char = SSL_CIPHER_get_name(
            SSL_get_current_cipher(ssl),
        );
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_sslGetCipherVersion(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut ssl: *mut ssl_st = ::core::ptr::null_mut::<ssl_st>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ssl = bufferevent_openssl_get_ssl((*bev).bevent);
    if !ssl.is_null() {
        let mut _s: *const ::core::ffi::c_char = SSL_CIPHER_get_version(
            SSL_get_current_cipher(ssl),
        );
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBufferEvent_sslGetProtocol(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbevent: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut bev: *mut php_event_bevent_t = ::core::ptr::null_mut::<php_event_bevent_t>();
    let mut ssl: *mut ssl_st = ::core::ptr::null_mut::<ssl_st>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    bev = if !zbevent.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_bevent_fetch_object((*zbevent).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    if (*bev).bevent.is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Buffer Event is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ssl = bufferevent_openssl_get_ssl((*bev).bevent);
    if !ssl.is_null() {
        let mut _s: *const ::core::ffi::c_char = SSL_get_version(ssl);
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
