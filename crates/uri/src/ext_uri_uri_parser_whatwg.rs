// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber_context {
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
    fn zend_update_property_ex(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *mut zend_string,
        value: *mut zval,
    );
    fn zend_update_property(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: *mut zval,
    );
    fn zend_update_property_string(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: *const ::core::ffi::c_char,
    );
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_handle_delayed_oom();
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    static mut zend_known_strings: *mut *mut zend_string;
    static zend_empty_array: HashTable;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    static mut php_uri_ce_whatwg_invalid_url_exception: *mut zend_class_entry;
    static mut php_uri_ce_whatwg_url_validation_error_type: *mut zend_class_entry;
    static mut php_uri_ce_whatwg_url_validation_error: *mut zend_class_entry;
    fn lexbor_mraw_init(mraw: *mut lexbor_mraw_t, chunk_size: size_t) -> lxb_status_t;
    fn lexbor_mraw_destroy(mraw: *mut lexbor_mraw_t, destroy_self: bool) -> *mut lexbor_mraw_t;
    fn lexbor_str_init_append(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        data: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_array_obj_pop(array: *mut lexbor_array_obj_t) -> *mut ::core::ffi::c_void;
    fn lxb_unicode_idna_init(idna: *mut lxb_unicode_idna_t) -> lxb_status_t;
    fn lxb_unicode_idna_clean(idna: *mut lxb_unicode_idna_t);
    fn lxb_unicode_idna_destroy(
        idna: *mut lxb_unicode_idna_t,
        self_destroy: bool,
    ) -> *mut lxb_unicode_idna_t;
    fn lxb_url_parser_init(parser: *mut lxb_url_parser_t, mraw: *mut lexbor_mraw_t)
        -> lxb_status_t;
    fn lxb_url_parser_clean(parser: *mut lxb_url_parser_t);
    fn lxb_url_parser_destroy(
        parser: *mut lxb_url_parser_t,
        destroy_self: bool,
    ) -> *mut lxb_url_parser_t;
    fn lxb_url_parse(
        parser: *mut lxb_url_parser_t,
        base_url: *const lxb_url_t,
        data: *const lxb_char_t,
        length: size_t,
    ) -> *mut lxb_url_t;
    fn lxb_url_destroy(url: *mut lxb_url_t) -> *mut lxb_url_t;
    fn lxb_url_api_protocol_set(
        url: *mut lxb_url_t,
        parser: *mut lxb_url_parser_t,
        protocol: *const lxb_char_t,
        length: size_t,
    ) -> lxb_status_t;
    fn lxb_url_api_username_set(
        url: *mut lxb_url_t,
        username: *const lxb_char_t,
        length: size_t,
    ) -> lxb_status_t;
    fn lxb_url_api_password_set(
        url: *mut lxb_url_t,
        password: *const lxb_char_t,
        length: size_t,
    ) -> lxb_status_t;
    fn lxb_url_api_hostname_set(
        url: *mut lxb_url_t,
        parser: *mut lxb_url_parser_t,
        hostname: *const lxb_char_t,
        length: size_t,
    ) -> lxb_status_t;
    fn lxb_url_api_port_set(
        url: *mut lxb_url_t,
        parser: *mut lxb_url_parser_t,
        port: *const lxb_char_t,
        length: size_t,
    ) -> lxb_status_t;
    fn lxb_url_api_pathname_set(
        url: *mut lxb_url_t,
        parser: *mut lxb_url_parser_t,
        pathname: *const lxb_char_t,
        length: size_t,
    ) -> lxb_status_t;
    fn lxb_url_api_search_set(
        url: *mut lxb_url_t,
        parser: *mut lxb_url_parser_t,
        search: *const lxb_char_t,
        length: size_t,
    ) -> lxb_status_t;
    fn lxb_url_api_hash_set(
        url: *mut lxb_url_t,
        parser: *mut lxb_url_parser_t,
        hash: *const lxb_char_t,
        length: size_t,
    ) -> lxb_status_t;
    fn lxb_url_serialize(
        url: *const lxb_url_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
        exclude_fragment: bool,
    ) -> lxb_status_t;
    fn lxb_url_serialize_idna(
        idna: *mut lxb_unicode_idna_t,
        url: *const lxb_url_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
        exclude_fragment: bool,
    ) -> lxb_status_t;
    fn lxb_url_serialize_host_unicode(
        idna: *mut lxb_unicode_idna_t,
        host: *const lxb_url_host_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_url_serialize_host_ipv4(
        ipv4: uint32_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_url_serialize_host_ipv6(
        ipv6: *const uint16_t,
        cb: lexbor_serialize_cb_f,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lxb_url_clone(mraw: *mut lexbor_mraw_t, url: *const lxb_url_t) -> *mut lxb_url_t;
    fn zend_enum_get_case_cstr(
        ce: *mut zend_class_entry,
        name: *const ::core::ffi::c_char,
    ) -> *mut zend_object;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_bool_s {
    pub value: bool,
}
pub type zend_atomic_bool = zend_atomic_bool_s;
pub type zend_uchar = ::core::ffi::c_uchar;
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
pub type zend_object_get_properties_for_t =
    Option<unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array>;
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
    pub module_startup_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub module_shutdown_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub request_startup_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub request_shutdown_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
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
pub type zif_handler = Option<unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> ()>;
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
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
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
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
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
    pub get_static_method:
        Option<unsafe extern "C" fn(*mut zend_class_entry, *mut zend_string) -> *mut zend_function>,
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
    pub get_current_data: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval>,
    pub get_current_key: Option<unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> ()>,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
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
    pub create_object: Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(*mut zend_class_entry, *mut zend_class_entry) -> ::core::ffi::c_int,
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
pub type zend_object_compare_t =
    Option<unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int>;
pub type zend_object_do_operation_t =
    Option<unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result>;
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
pub type zend_object_get_debug_info_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable>;
pub type zend_object_count_elements_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result>;
pub type zend_object_cast_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result>;
pub type zend_object_get_class_name_t =
    Option<unsafe extern "C" fn(*const zend_object) -> *mut zend_string>;
pub type zend_object_get_constructor_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_function>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut HashTable>;
pub type zend_object_unset_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval) -> ()>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_string, *mut *mut ::core::ffi::c_void) -> (),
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
pub type zend_object_write_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> ()>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int, *mut zval) -> *mut zval,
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
pub type zend_object_clone_obj_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_object>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type HashPosition = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _HashTableIterator {
    pub ht: *mut HashTable,
    pub pos: HashPosition,
    pub next_copy: uint32_t,
}
pub type HashTableIterator = _HashTableIterator;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
pub type zend_oom_state = _zend_oom_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oom_info {
    pub state: zend_oom_state,
    pub lineno: uint32_t,
    pub message: *mut zend_string,
    pub filename: *mut zend_string,
}
pub type zend_oom_info = _zend_oom_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type _zend_known_string_id = ::core::ffi::c_uint;
pub const ZEND_STR_LAST_KNOWN: _zend_known_string_id = 88;
pub const ZEND_STR_8_DOT_5: _zend_known_string_id = 87;
pub const ZEND_STR_8_DOT_4: _zend_known_string_id = 86;
pub const ZEND_STR_8_DOT_3: _zend_known_string_id = 85;
pub const ZEND_STR_8_DOT_2: _zend_known_string_id = 84;
pub const ZEND_STR_8_DOT_1: _zend_known_string_id = 83;
pub const ZEND_STR_8_DOT_0: _zend_known_string_id = 82;
pub const ZEND_STR_SET: _zend_known_string_id = 81;
pub const ZEND_STR_GET: _zend_known_string_id = 80;
pub const ZEND_STR_SINCE: _zend_known_string_id = 79;
pub const ZEND_STR_DEPRECATED_CAPITALIZED: _zend_known_string_id = 78;
pub const ZEND_STR_CONST_EXPR_PLACEHOLDER: _zend_known_string_id = 77;
pub const ZEND_STR_SENSITIVEPARAMETER: _zend_known_string_id = 76;
pub const ZEND_STR_COUNT: _zend_known_string_id = 75;
pub const ZEND_STR_AUTOGLOBAL_REQUEST: _zend_known_string_id = 74;
pub const ZEND_STR_AUTOGLOBAL_ENV: _zend_known_string_id = 73;
pub const ZEND_STR_AUTOGLOBAL_SERVER: _zend_known_string_id = 72;
pub const ZEND_STR_TRYFROM_LOWERCASE: _zend_known_string_id = 71;
pub const ZEND_STR_TRYFROM: _zend_known_string_id = 70;
pub const ZEND_STR_FROM: _zend_known_string_id = 69;
pub const ZEND_STR_CASES: _zend_known_string_id = 68;
pub const ZEND_STR_WAKEUP: _zend_known_string_id = 67;
pub const ZEND_STR_SLEEP: _zend_known_string_id = 66;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
pub const ZEND_STR_TRAVERSABLE: _zend_known_string_id = 63;
pub const ZEND_STR_MIXED: _zend_known_string_id = 62;
pub const ZEND_STR_NULL_LOWERCASE: _zend_known_string_id = 61;
pub const ZEND_STR_TRUE: _zend_known_string_id = 60;
pub const ZEND_STR_FALSE: _zend_known_string_id = 59;
pub const ZEND_STR_NEVER: _zend_known_string_id = 58;
pub const ZEND_STR_VOID: _zend_known_string_id = 57;
pub const ZEND_STR_ITERABLE: _zend_known_string_id = 56;
pub const ZEND_STR_CALLABLE: _zend_known_string_id = 55;
pub const ZEND_STR_FLOAT: _zend_known_string_id = 54;
pub const ZEND_STR_INT: _zend_known_string_id = 53;
pub const ZEND_STR_BOOL: _zend_known_string_id = 52;
pub const ZEND_STR_ARRAY_CAPITALIZED: _zend_known_string_id = 51;
pub const ZEND_STR_ARGC: _zend_known_string_id = 50;
pub const ZEND_STR_ARGV: _zend_known_string_id = 49;
pub const ZEND_STR_NAME: _zend_known_string_id = 48;
pub const ZEND_STR_CLOSED_RESOURCE: _zend_known_string_id = 47;
pub const ZEND_STR_RESOURCE: _zend_known_string_id = 46;
pub const ZEND_STR_ARRAY: _zend_known_string_id = 45;
pub const ZEND_STR_DOUBLE: _zend_known_string_id = 44;
pub const ZEND_STR_INTEGER: _zend_known_string_id = 43;
pub const ZEND_STR_BOOLEAN: _zend_known_string_id = 42;
pub const ZEND_STR_NULL: _zend_known_string_id = 41;
pub const ZEND_STR_FRAGMENT: _zend_known_string_id = 40;
pub const ZEND_STR_QUERY: _zend_known_string_id = 39;
pub const ZEND_STR_PATH: _zend_known_string_id = 38;
pub const ZEND_STR_PASSWORD: _zend_known_string_id = 37;
pub const ZEND_STR_PASS: _zend_known_string_id = 36;
pub const ZEND_STR_USERNAME: _zend_known_string_id = 35;
pub const ZEND_STR_USER: _zend_known_string_id = 34;
pub const ZEND_STR_PORT: _zend_known_string_id = 33;
pub const ZEND_STR_HOST: _zend_known_string_id = 32;
pub const ZEND_STR_SCHEME: _zend_known_string_id = 31;
pub const ZEND_STR_TRACE: _zend_known_string_id = 30;
pub const ZEND_STR_STRING: _zend_known_string_id = 29;
pub const ZEND_STR_SEVERITY: _zend_known_string_id = 28;
pub const ZEND_STR_MESSAGE: _zend_known_string_id = 27;
pub const ZEND_STR_CODE: _zend_known_string_id = 26;
pub const ZEND_STR_PREVIOUS: _zend_known_string_id = 25;
pub const ZEND_STR_MAGIC_INVOKE: _zend_known_string_id = 24;
pub const ZEND_STR_KEY: _zend_known_string_id = 23;
pub const ZEND_STR_VALUE: _zend_known_string_id = 22;
pub const ZEND_STR_THIS: _zend_known_string_id = 21;
pub const ZEND_STR_STATIC: _zend_known_string_id = 20;
pub const ZEND_STR_ERROR_REPORTING: _zend_known_string_id = 19;
pub const ZEND_STR_SCALAR: _zend_known_string_id = 18;
pub const ZEND_STR_REQUIRE_ONCE: _zend_known_string_id = 17;
pub const ZEND_STR_INCLUDE_ONCE: _zend_known_string_id = 16;
pub const ZEND_STR_REQUIRE: _zend_known_string_id = 15;
pub const ZEND_STR_INCLUDE: _zend_known_string_id = 14;
pub const ZEND_STR_EVAL: _zend_known_string_id = 13;
pub const ZEND_STR_CLONE: _zend_known_string_id = 12;
pub const ZEND_STR_EXIT: _zend_known_string_id = 11;
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
pub const ZEND_STR_UNKNOWN: _zend_known_string_id = 9;
pub const ZEND_STR_ARGS: _zend_known_string_id = 8;
pub const ZEND_STR_PAAMAYIM_NEKUDOTAYIM: _zend_known_string_id = 7;
pub const ZEND_STR_OBJECT_OPERATOR: _zend_known_string_id = 6;
pub const ZEND_STR_TYPE: _zend_known_string_id = 5;
pub const ZEND_STR_OBJECT: _zend_known_string_id = 4;
pub const ZEND_STR_CLASS: _zend_known_string_id = 3;
pub const ZEND_STR_FUNCTION: _zend_known_string_id = 2;
pub const ZEND_STR_LINE: _zend_known_string_id = 1;
pub const ZEND_STR_FILE: _zend_known_string_id = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_executor_globals {
    pub uninitialized_zval: zval,
    pub error_zval: zval,
    pub symtable_cache: [*mut zend_array; 32],
    pub symtable_cache_limit: *mut *mut zend_array,
    pub symtable_cache_ptr: *mut *mut zend_array,
    pub symbol_table: zend_array,
    pub included_files: HashTable,
    pub bailout: *mut sigjmp_buf,
    pub error_reporting: ::core::ffi::c_int,
    pub fatal_error_backtrace_on: bool,
    pub last_fatal_error_backtrace: zval,
    pub exit_status: ::core::ffi::c_int,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub zend_constants: *mut HashTable,
    pub vm_stack_top: *mut zval,
    pub vm_stack_end: *mut zval,
    pub vm_stack: zend_vm_stack,
    pub vm_stack_page_size: size_t,
    pub current_execute_data: *mut _zend_execute_data,
    pub fake_scope: *const zend_class_entry,
    pub jit_trace_num: uint32_t,
    pub current_observed_frame: *mut zend_execute_data,
    pub ticks_count: ::core::ffi::c_int,
    pub precision: zend_long,
    pub persistent_constants_count: uint32_t,
    pub persistent_functions_count: uint32_t,
    pub persistent_classes_count: uint32_t,
    pub no_extensions: bool,
    pub full_tables_cleanup: bool,
    pub vm_interrupt: zend_atomic_bool,
    pub timed_out: zend_atomic_bool,
    pub in_autoload: *mut HashTable,
    pub hard_timeout: zend_long,
    pub stack_base: *mut ::core::ffi::c_void,
    pub stack_limit: *mut ::core::ffi::c_void,
    pub regular_list: HashTable,
    pub persistent_list: HashTable,
    pub user_error_handler_error_reporting: ::core::ffi::c_int,
    pub exception_ignore_args: bool,
    pub user_error_handler: zval,
    pub user_exception_handler: zval,
    pub user_error_handlers_error_reporting: zend_stack,
    pub user_error_handlers: zend_stack,
    pub user_exception_handlers: zend_stack,
    pub exception_class: *mut zend_class_entry,
    pub error_handling: zend_error_handling_t,
    pub capture_warnings_during_sccp: ::core::ffi::c_int,
    pub timeout_seconds: zend_long,
    pub ini_directives: *mut HashTable,
    pub modified_ini_directives: *mut HashTable,
    pub error_reporting_ini_entry: *mut zend_ini_entry,
    pub objects_store: zend_objects_store,
    pub lazy_objects_store: zend_lazy_objects_store,
    pub exception: *mut zend_object,
    pub prev_exception: *mut zend_object,
    pub opline_before_exception: *const zend_op,
    pub exception_op: [zend_op; 3],
    pub current_module: *mut _zend_module_entry,
    pub active: bool,
    pub flags: uint8_t,
    pub assertions: zend_long,
    pub ht_iterators_count: uint32_t,
    pub ht_iterators_used: uint32_t,
    pub ht_iterators: *mut HashTableIterator,
    pub ht_iterators_slots: [HashTableIterator; 16],
    pub saved_fpu_cw_ptr: *mut ::core::ffi::c_void,
    pub trampoline: zend_function,
    pub call_trampoline_op: zend_op,
    pub weakrefs: HashTable,
    pub exception_string_param_max_len: zend_long,
    pub get_gc_buffer: zend_get_gc_buffer,
    pub main_fiber_context: *mut zend_fiber_context,
    pub current_fiber_context: *mut zend_fiber_context,
    pub active_fiber: *mut zend_fiber,
    pub fiber_stack_size: size_t,
    pub record_errors: bool,
    pub num_errors: uint32_t,
    pub errors: *mut *mut zend_error_info,
    pub filename_override: *mut zend_string,
    pub lineno_override: zend_long,
    pub call_stack: zend_call_stack,
    pub max_allowed_stack_size: zend_long,
    pub reserved_stack_size: zend_ulong,
    pub strtod_state: zend_strtod_state,
    pub reserved: [*mut ::core::ffi::c_void; 6],
    pub delayed_oom: zend_oom_info,
}
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri_parser {
    pub name: *const ::core::ffi::c_char,
    pub parse: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            size_t,
            *const ::core::ffi::c_void,
            *mut zval,
            bool,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub clone: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void>,
    pub to_string: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            php_uri_recomposition_mode,
            bool,
        ) -> *mut zend_string,
    >,
    pub destroy: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub property_handler: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub scheme: php_uri_property_handler,
    pub username: php_uri_property_handler,
    pub password: php_uri_property_handler,
    pub host: php_uri_property_handler,
    pub port: php_uri_property_handler,
    pub path: php_uri_property_handler,
    pub query: php_uri_property_handler,
    pub fragment: php_uri_property_handler,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri_property_handler {
    pub read: php_uri_property_handler_read,
    pub write: php_uri_property_handler_write,
}
pub type php_uri_property_handler_write =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut zval, *mut zval) -> zend_result>;
pub type php_uri_property_handler_read = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        php_uri_component_read_mode,
        *mut zval,
    ) -> zend_result,
>;
pub type php_uri_component_read_mode = ::core::ffi::c_uint;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_UNICODE: php_uri_component_read_mode = 2;
pub const PHP_URI_COMPONENT_READ_MODE_NORMALIZED_ASCII: php_uri_component_read_mode = 1;
pub const PHP_URI_COMPONENT_READ_MODE_RAW: php_uri_component_read_mode = 0;
pub type php_uri_recomposition_mode = ::core::ffi::c_uint;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_UNICODE: php_uri_recomposition_mode = 3;
pub const PHP_URI_RECOMPOSITION_MODE_NORMALIZED_ASCII: php_uri_recomposition_mode = 2;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_UNICODE: php_uri_recomposition_mode = 1;
pub const PHP_URI_RECOMPOSITION_MODE_RAW_ASCII: php_uri_recomposition_mode = 0;
pub type lxb_codepoint_t = uint32_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const LXB_STATUS_WARNING: C2RustUnnamed_16 = 20;
pub const LXB_STATUS_STOP: C2RustUnnamed_16 = 19;
pub const LXB_STATUS_NEXT: C2RustUnnamed_16 = 18;
pub const LXB_STATUS_STOPPED: C2RustUnnamed_16 = 17;
pub const LXB_STATUS_ABORTED: C2RustUnnamed_16 = 16;
pub const LXB_STATUS_SMALL_BUFFER: C2RustUnnamed_16 = 15;
pub const LXB_STATUS_CONTINUE: C2RustUnnamed_16 = 14;
pub const LXB_STATUS_ERROR_OVERFLOW: C2RustUnnamed_16 = 13;
pub const LXB_STATUS_ERROR_UNEXPECTED_DATA: C2RustUnnamed_16 = 12;
pub const LXB_STATUS_ERROR_UNEXPECTED_RESULT: C2RustUnnamed_16 = 11;
pub const LXB_STATUS_ERROR_WRONG_STAGE: C2RustUnnamed_16 = 10;
pub const LXB_STATUS_ERROR_WRONG_ARGS: C2RustUnnamed_16 = 9;
pub const LXB_STATUS_ERROR_NOT_EXISTS: C2RustUnnamed_16 = 8;
pub const LXB_STATUS_ERROR_TOO_SMALL_SIZE: C2RustUnnamed_16 = 7;
pub const LXB_STATUS_ERROR_NO_FREE_SLOT: C2RustUnnamed_16 = 6;
pub const LXB_STATUS_ERROR_INCOMPLETE_OBJECT: C2RustUnnamed_16 = 5;
pub const LXB_STATUS_ERROR_SMALL_BUFFER: C2RustUnnamed_16 = 4;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: C2RustUnnamed_16 = 3;
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: C2RustUnnamed_16 = 2;
pub const LXB_STATUS_ERROR: C2RustUnnamed_16 = 1;
pub const LXB_STATUS_OK: C2RustUnnamed_16 = 0;
pub type lexbor_serialize_cb_f = Option<
    unsafe extern "C" fn(*const lxb_char_t, size_t, *mut ::core::ffi::c_void) -> lxb_status_t,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_plog_entry_t {
    pub data: *const lxb_char_t,
    pub context: *mut ::core::ffi::c_void,
    pub id: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_plog_t {
    pub list: lexbor_array_obj_t,
}
pub type lxb_unicode_quick_type_t = uint8_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_unicode_normalizer {
    pub decomposition: lxb_unicode_de_handler_f,
    pub composition: lxb_unicode_co_handler_f,
    pub starter: *mut lxb_unicode_buffer_t,
    pub buf: *mut lxb_unicode_buffer_t,
    pub end: *const lxb_unicode_buffer_t,
    pub p: *mut lxb_unicode_buffer_t,
    pub ican: *mut lxb_unicode_buffer_t,
    pub tmp: [lxb_char_t; 4],
    pub tmp_lenght: uint8_t,
    pub quick_ccc: uint8_t,
    pub quick_type: lxb_unicode_quick_type_t,
    pub flush_cp: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_unicode_buffer_t {
    pub cp: lxb_codepoint_t,
    pub ccc: uint8_t,
}
pub type lxb_unicode_co_handler_f = Option<
    unsafe extern "C" fn(
        *mut lxb_unicode_buffer_t,
        *mut lxb_unicode_buffer_t,
        *mut lxb_unicode_buffer_t,
    ) -> (),
>;
pub type lxb_unicode_de_handler_f = Option<
    unsafe extern "C" fn(
        *mut lxb_unicode_normalizer_t,
        lxb_codepoint_t,
        *mut *mut lxb_unicode_buffer_t,
        *mut *const lxb_unicode_buffer_t,
    ) -> *mut lxb_unicode_buffer_t,
>;
pub type lxb_unicode_normalizer_t = lxb_unicode_normalizer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_unicode_idna_t {
    pub normalizer: lxb_unicode_normalizer_t,
}
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const LXB_URL_ERROR_TYPE__LAST_ENTRY: C2RustUnnamed_17 = 29;
pub const LXB_URL_ERROR_TYPE_FILE_INVALID_WINDOWS_DRIVE_LETTER_HOST: C2RustUnnamed_17 = 28;
pub const LXB_URL_ERROR_TYPE_FILE_INVALID_WINDOWS_DRIVE_LETTER: C2RustUnnamed_17 = 27;
pub const LXB_URL_ERROR_TYPE_PORT_INVALID: C2RustUnnamed_17 = 26;
pub const LXB_URL_ERROR_TYPE_PORT_OUT_OF_RANGE: C2RustUnnamed_17 = 25;
pub const LXB_URL_ERROR_TYPE_HOST_MISSING: C2RustUnnamed_17 = 24;
pub const LXB_URL_ERROR_TYPE_INVALID_CREDENTIALS: C2RustUnnamed_17 = 23;
pub const LXB_URL_ERROR_TYPE_INVALID_REVERSE_SOLIDUS: C2RustUnnamed_17 = 22;
pub const LXB_URL_ERROR_TYPE_MISSING_SCHEME_NON_RELATIVE_URL: C2RustUnnamed_17 = 21;
pub const LXB_URL_ERROR_TYPE_SPECIAL_SCHEME_MISSING_FOLLOWING_SOLIDUS: C2RustUnnamed_17 = 20;
pub const LXB_URL_ERROR_TYPE_INVALID_URL_UNIT: C2RustUnnamed_17 = 19;
pub const LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_TOO_FEW_PARTS: C2RustUnnamed_17 = 18;
pub const LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_OUT_OF_RANGE_PART: C2RustUnnamed_17 = 17;
pub const LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_INVALID_CODE_POINT: C2RustUnnamed_17 = 16;
pub const LXB_URL_ERROR_TYPE_IPV4_IN_IPV6_TOO_MANY_PIECES: C2RustUnnamed_17 = 15;
pub const LXB_URL_ERROR_TYPE_IPV6_TOO_FEW_PIECES: C2RustUnnamed_17 = 14;
pub const LXB_URL_ERROR_TYPE_IPV6_INVALID_CODE_POINT: C2RustUnnamed_17 = 13;
pub const LXB_URL_ERROR_TYPE_IPV6_MULTIPLE_COMPRESSION: C2RustUnnamed_17 = 12;
pub const LXB_URL_ERROR_TYPE_IPV6_TOO_MANY_PIECES: C2RustUnnamed_17 = 11;
pub const LXB_URL_ERROR_TYPE_IPV6_INVALID_COMPRESSION: C2RustUnnamed_17 = 10;
pub const LXB_URL_ERROR_TYPE_IPV6_UNCLOSED: C2RustUnnamed_17 = 9;
pub const LXB_URL_ERROR_TYPE_IPV4_OUT_OF_RANGE_PART: C2RustUnnamed_17 = 8;
pub const LXB_URL_ERROR_TYPE_IPV4_NON_DECIMAL_PART: C2RustUnnamed_17 = 7;
pub const LXB_URL_ERROR_TYPE_IPV4_NON_NUMERIC_PART: C2RustUnnamed_17 = 6;
pub const LXB_URL_ERROR_TYPE_IPV4_TOO_MANY_PARTS: C2RustUnnamed_17 = 5;
pub const LXB_URL_ERROR_TYPE_IPV4_EMPTY_PART: C2RustUnnamed_17 = 4;
pub const LXB_URL_ERROR_TYPE_HOST_INVALID_CODE_POINT: C2RustUnnamed_17 = 3;
pub const LXB_URL_ERROR_TYPE_DOMAIN_INVALID_CODE_POINT: C2RustUnnamed_17 = 2;
pub const LXB_URL_ERROR_TYPE_DOMAIN_TO_UNICODE: C2RustUnnamed_17 = 1;
pub const LXB_URL_ERROR_TYPE_DOMAIN_TO_ASCII: C2RustUnnamed_17 = 0;
pub type lxb_url_scheme_type_t = ::core::ffi::c_uint;
pub const LXB_URL_SCHEMEL_TYPE__LAST_ENTRY: lxb_url_scheme_type_t = 8;
pub const LXB_URL_SCHEMEL_TYPE_FILE: lxb_url_scheme_type_t = 7;
pub const LXB_URL_SCHEMEL_TYPE_FTP: lxb_url_scheme_type_t = 6;
pub const LXB_URL_SCHEMEL_TYPE_WSS: lxb_url_scheme_type_t = 5;
pub const LXB_URL_SCHEMEL_TYPE_WS: lxb_url_scheme_type_t = 4;
pub const LXB_URL_SCHEMEL_TYPE_HTTPS: lxb_url_scheme_type_t = 3;
pub const LXB_URL_SCHEMEL_TYPE_HTTP: lxb_url_scheme_type_t = 2;
pub const LXB_URL_SCHEMEL_TYPE__UNKNOWN: lxb_url_scheme_type_t = 1;
pub const LXB_URL_SCHEMEL_TYPE__UNDEF: lxb_url_scheme_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_scheme_t {
    pub name: lexbor_str_t,
    pub type_0: lxb_url_scheme_type_t,
}
pub type lxb_url_host_type_t = ::core::ffi::c_uint;
pub const LXB_URL_HOST_TYPE_EMPTY: lxb_url_host_type_t = 5;
pub const LXB_URL_HOST_TYPE_IPV6: lxb_url_host_type_t = 4;
pub const LXB_URL_HOST_TYPE_IPV4: lxb_url_host_type_t = 3;
pub const LXB_URL_HOST_TYPE_OPAQUE: lxb_url_host_type_t = 2;
pub const LXB_URL_HOST_TYPE_DOMAIN: lxb_url_host_type_t = 1;
pub const LXB_URL_HOST_TYPE__UNDEF: lxb_url_host_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_host_t {
    pub type_0: lxb_url_host_type_t,
    pub u: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
    pub ipv6: [uint16_t; 8],
    pub ipv4: uint32_t,
    pub opaque: lexbor_str_t,
    pub domain: lexbor_str_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_path_t {
    pub str_0: lexbor_str_t,
    pub length: size_t,
    pub opaque: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_t {
    pub scheme: lxb_url_scheme_t,
    pub host: lxb_url_host_t,
    pub username: lexbor_str_t,
    pub password: lexbor_str_t,
    pub port: uint16_t,
    pub has_port: bool,
    pub path: lxb_url_path_t,
    pub query: lexbor_str_t,
    pub fragment: lexbor_str_t,
    pub mraw: *mut lexbor_mraw_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_url_parser_t {
    pub url: *mut lxb_url_t,
    pub mraw: *mut lexbor_mraw_t,
    pub log: *mut lexbor_plog_t,
    pub idna: *mut lxb_unicode_idna_t,
    pub buffer: *mut lxb_char_t,
}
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
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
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
unsafe extern "C" fn add_next_index_zval(mut arg: *mut zval, mut value: *mut zval) -> zend_result {
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, value as *mut zval)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info &=
        !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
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
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string =
        zend_string_safe_falloc(len, 1 as size_t, 0 as size_t, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut fallible: bool,
) -> *mut zend_string {
    if len > 1 as size_t {
        return zend_string_finit(str, len, 0 as ::core::ffi::c_int != 0, fallible);
    } else if php_zend_type_core::value_is_zero(len) {
        return zend_empty_string;
    } else {
        return zend_one_char_string[*str as zend_uchar as usize];
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_init_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zend_string {
    return zend_string_finit_fast(str, len, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_frealloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            }) as *mut zend_string;
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0
                && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_realloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_frealloc(s, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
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
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
pub const PHP_URI_PARSER_WHATWG: [::core::ffi::c_char; 15] = unsafe {
    ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"Uri\\WhatWg\\Url\0")
};
#[inline]
unsafe extern "C" fn lexbor_array_obj_length(mut array: *mut lexbor_array_obj_t) -> size_t {
    return (*array).length;
}
#[inline]
unsafe extern "C" fn lexbor_plog_length(mut plog: *mut lexbor_plog_t) -> size_t {
    return lexbor_array_obj_length(&raw mut (*plog).list);
}
static mut lexbor_mraw: lexbor_mraw_t = lexbor_mraw_t {
    mem: ::core::ptr::null::<lexbor_mem_t>() as *mut lexbor_mem_t,
    cache: ::core::ptr::null::<lexbor_bst_t>() as *mut lexbor_bst_t,
    ref_count: 0,
};
static mut lexbor_parser: lxb_url_parser_t = lxb_url_parser_t {
    url: ::core::ptr::null::<lxb_url_t>() as *mut lxb_url_t,
    mraw: ::core::ptr::null::<lexbor_mraw_t>() as *mut lexbor_mraw_t,
    log: ::core::ptr::null::<lexbor_plog_t>() as *mut lexbor_plog_t,
    idna: ::core::ptr::null::<lxb_unicode_idna_t>() as *mut lxb_unicode_idna_t,
    buffer: ::core::ptr::null::<lxb_char_t>() as *mut lxb_char_t,
};
static mut lexbor_idna: lxb_unicode_idna_t = lxb_unicode_idna_t {
    normalizer: lxb_unicode_normalizer {
        decomposition: None,
        composition: None,
        starter: ::core::ptr::null::<lxb_unicode_buffer_t>() as *mut lxb_unicode_buffer_t,
        buf: ::core::ptr::null::<lxb_unicode_buffer_t>() as *mut lxb_unicode_buffer_t,
        end: ::core::ptr::null::<lxb_unicode_buffer_t>(),
        p: ::core::ptr::null::<lxb_unicode_buffer_t>() as *mut lxb_unicode_buffer_t,
        ican: ::core::ptr::null::<lxb_unicode_buffer_t>() as *mut lxb_unicode_buffer_t,
        tmp: [0; 4],
        tmp_lenght: 0,
        quick_ccc: 0,
        quick_type: 0,
        flush_cp: 0,
    },
};
static mut lexbor_mraw_byte_size: size_t = 8192 as size_t;
#[inline(always)]
unsafe extern "C" fn zval_string_or_null_to_lexbor_str(
    mut value: *mut zval,
    mut lexbor_str: *mut lexbor_str_t,
) {
    if zval_get_type(value) as ::core::ffi::c_int == IS_STRING
        && (*(*value).value.str_0).len > 0 as size_t
    {
        (*lexbor_str).data =
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char as *mut lxb_char_t;
        (*lexbor_str).length = (*(*value).value.str_0).len;
    } else {
        (*lexbor_str).data = b"\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        (*lexbor_str).length = 0 as size_t;
    };
}
#[inline(always)]
unsafe extern "C" fn zval_long_or_null_to_lexbor_str(
    mut value: *mut zval,
    mut lexbor_str: *mut lexbor_str_t,
) -> bool {
    if zval_get_type(value) as ::core::ffi::c_int == IS_LONG {
        let mut __z: *mut zval = value;
        let mut __s: *mut zend_string = zend_long_to_str((*value).value.lval);
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        let mut appended: *const lxb_char_t = lexbor_str_init_append(
            lexbor_str,
            lexbor_parser.mraw,
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char as *const lxb_char_t,
            (*(*value).value.str_0).len,
        );
        zval_ptr_dtor_str(value as *mut zval);
        if php_zend_type_core::ptr_is_absent(appended.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return false_0 != 0;
        }
    } else {
        (*lexbor_str).data = b"\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t;
        (*lexbor_str).length = 0 as size_t;
    }
    return true_0 != 0;
}
unsafe extern "C" fn fill_errors(mut errors: *mut zval) -> *const ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_absent(lexbor_parser.log.is_null()) || lexbor_plog_length(lexbor_parser.log) == 0 as size_t {
        let mut __z: *mut zval = errors;
        (*__z).value.arr = &raw const zend_empty_array as *mut zend_array as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY as uint32_t;
        return ::core::ptr::null::<::core::ffi::c_char>();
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
    let mut __z_0: *mut zval = errors;
    (*__z_0).value.arr = __arr as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut result: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut lxb_error: *mut lexbor_plog_entry_t = ::core::ptr::null_mut::<lexbor_plog_entry_t>();
    loop {
        lxb_error =
            lexbor_array_obj_pop(&raw mut (*lexbor_parser.log).list) as *mut lexbor_plog_entry_t;
        if php_zend_type_core::ptr_is_absent(lxb_error.is_null()) {
            break;
        }
        let mut error: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        object_init_ex(&raw mut error, php_uri_ce_whatwg_url_validation_error);
        zend_update_property_string(
            php_uri_ce_whatwg_url_validation_error,
            error.value.obj as *mut zend_object,
            b"context\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            (*lxb_error).data as *const ::core::ffi::c_char,
        );
        let mut error_str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut failure: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        match (*lxb_error).id {
            0 => {
                error_str = b"DomainToAscii\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            1 => {
                error_str = b"DomainToUnicode\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_FALSE as uint32_t;
            }
            2 => {
                error_str = b"DomainInvalidCodePoint\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            3 => {
                error_str = b"HostInvalidCodePoint\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            4 => {
                error_str = b"Ipv4EmptyPart\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_FALSE as uint32_t;
            }
            5 => {
                error_str = b"Ipv4TooManyParts\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            6 => {
                error_str = b"Ipv4NonNumericPart\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            7 => {
                error_str = b"Ipv4NonDecimalPart\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_FALSE as uint32_t;
            }
            8 => {
                error_str = b"Ipv4OutOfRangePart\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            9 => {
                error_str = b"Ipv6Unclosed\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            10 => {
                error_str = b"Ipv6InvalidCompression\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            11 => {
                error_str = b"Ipv6TooManyPieces\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            12 => {
                error_str = b"Ipv6MultipleCompression\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            13 => {
                error_str = b"Ipv6InvalidCodePoint\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            14 => {
                error_str = b"Ipv6TooFewPieces\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            15 => {
                error_str = b"Ipv4InIpv6TooManyPieces\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            16 => {
                error_str =
                    b"Ipv4InIpv6InvalidCodePoint\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            17 => {
                error_str =
                    b"Ipv4InIpv6OutOfRangePart\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            18 => {
                error_str = b"Ipv4InIpv6TooFewParts\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            19 => {
                error_str = b"InvalidUrlUnit\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_FALSE as uint32_t;
            }
            20 => {
                error_str = b"SpecialSchemeMissingFollowingSolidus\0" as *const u8
                    as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_FALSE as uint32_t;
            }
            21 => {
                error_str =
                    b"MissingSchemeNonRelativeUrl\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            22 => {
                error_str = b"InvalidReverseSoldius\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_FALSE as uint32_t;
            }
            23 => {
                error_str = b"InvalidCredentials\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_FALSE as uint32_t;
            }
            24 => {
                error_str = b"HostMissing\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            25 => {
                error_str = b"PortOutOfRange\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            26 => {
                error_str = b"PortInvalid\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_TRUE as uint32_t;
            }
            27 => {
                error_str =
                    b"FileInvalidWindowsDriveLetter\0" as *const u8 as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_FALSE as uint32_t;
            }
            28 => {
                error_str = b"FileInvalidWindowsDriveLetterHost\0" as *const u8
                    as *const ::core::ffi::c_char;
                failure.u1.type_info = IS_FALSE as uint32_t;
            }
            _ => {
                unreachable!();
            }
        }
        let mut error_type: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z_1: *mut zval = &raw mut error_type;
        (*__z_1).value.obj =
            zend_enum_get_case_cstr(php_uri_ce_whatwg_url_validation_error_type, error_str)
                as *mut zend_object;
        (*__z_1).u1.type_info = IS_OBJECT_EX as uint32_t;
        zend_update_property_ex(
            php_uri_ce_whatwg_url_validation_error,
            error.value.obj as *mut zend_object,
            *zend_known_strings.offset(ZEND_STR_TYPE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            &raw mut error_type,
        );
        zend_update_property(
            php_uri_ce_whatwg_url_validation_error,
            error.value.obj as *mut zend_object,
            b"failure\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut failure,
        );
        if zval_get_type(&raw mut failure) as ::core::ffi::c_int == IS_TRUE {
            result = error_str;
        }
        add_next_index_zval(errors, &raw mut error);
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            break;
        }
    }
    return result;
}
unsafe extern "C" fn throw_invalid_url_exception_during_write(
    mut errors: *mut zval,
    mut component: *const ::core::ffi::c_char,
) {
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_handle_delayed_oom();
        return;
    }
    let mut err: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut reason: *const ::core::ffi::c_char = fill_errors(&raw mut err);
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zval_ptr_dtor(&raw mut err);
        zend_handle_delayed_oom();
        return;
    }
    let mut exception: *mut zend_object = zend_throw_exception_ex(
        php_uri_ce_whatwg_invalid_url_exception,
        0 as zend_long,
        b"The specified %s is malformed%s%s%s\0" as *const u8 as *const ::core::ffi::c_char,
        component,
        if php_zend_type_core::ptr_is_present(reason.is_null()) {
            b" (\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if php_zend_type_core::ptr_is_present(reason.is_null()) {
            reason
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        if php_zend_type_core::ptr_is_present(reason.is_null()) {
            b")\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    zend_update_property(
        (*exception).ce,
        exception,
        b"errors\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
        &raw mut err,
    );
    if php_zend_type_core::ptr_is_present(errors.is_null()) {
        zval_ptr_dtor(errors as *mut zval);
        let mut _z1: *mut zval = errors;
        let mut _z2: *const zval = &raw mut err;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zval_ptr_dtor(&raw mut err);
    };
}
unsafe extern "C" fn serialize_to_smart_str_callback(
    mut data: *const lxb_char_t,
    mut length: size_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut uri_str: *mut smart_str = ctx as *mut smart_str;
    if php_zend_type_core::ptr_is_present(data.is_null()) && php_zend_type_core::value_is_positive(length) {
        smart_str_appendl(uri_str, data as *const ::core::ffi::c_char, length);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
unsafe extern "C" fn php_uri_parser_whatwg_scheme_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *const lxb_url_t = uri as *const lxb_url_t;
    let mut __z: *mut zval = retval;
    let mut __s: *mut zend_string = zend_string_init(
        (*lexbor_uri).scheme.name.data as *const ::core::ffi::c_char,
        (*lexbor_uri).scheme.name.length,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_scheme_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *mut lxb_url_t = uri as *mut lxb_url_t;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    zval_string_or_null_to_lexbor_str(value, &raw mut str);
    lxb_url_parser_clean(&raw mut lexbor_parser);
    if lxb_url_api_protocol_set(lexbor_uri, &raw mut lexbor_parser, str.data, str.length)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        throw_invalid_url_exception_during_write(
            errors,
            b"scheme\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn includes_credentials(mut lexbor_uri: *const lxb_url_t) -> bool {
    return php_zend_type_core::value_is_positive((*lexbor_uri).username.length)
        || php_zend_type_core::value_is_positive((*lexbor_uri).password.length);
}
unsafe extern "C" fn php_uri_parser_whatwg_username_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *const lxb_url_t = uri as *const lxb_url_t;
    if includes_credentials(lexbor_uri) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init_fast(
            (*lexbor_uri).username.data as *const ::core::ffi::c_char,
            (*lexbor_uri).username.length,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_username_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *mut lxb_url_t = uri as *mut lxb_url_t;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    zval_string_or_null_to_lexbor_str(value, &raw mut str);
    lxb_url_parser_clean(&raw mut lexbor_parser);
    if lxb_url_api_username_set(lexbor_uri, str.data, str.length)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        throw_invalid_url_exception_during_write(
            errors,
            b"username\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_password_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *const lxb_url_t = uri as *const lxb_url_t;
    if includes_credentials(lexbor_uri) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init_fast(
            (*lexbor_uri).password.data as *const ::core::ffi::c_char,
            (*lexbor_uri).password.length,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_password_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *mut lxb_url_t = uri as *mut lxb_url_t;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    zval_string_or_null_to_lexbor_str(value, &raw mut str);
    lxb_url_parser_clean(&raw mut lexbor_parser);
    if lxb_url_api_password_set(lexbor_uri, str.data, str.length)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        throw_invalid_url_exception_during_write(
            errors,
            b"password\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_host_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *const lxb_url_t = uri as *const lxb_url_t;
    if (*lexbor_uri).host.type_0 as ::core::ffi::c_uint
        == LXB_URL_HOST_TYPE_IPV4 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut host_str: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        lxb_url_serialize_host_ipv4(
            (*lexbor_uri).host.u.ipv4,
            Some(
                serialize_to_smart_str_callback
                    as unsafe extern "C" fn(
                        *const lxb_char_t,
                        size_t,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            &raw mut host_str as *mut ::core::ffi::c_void,
        );
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            smart_str_free(&raw mut host_str);
            return FAILURE;
        }
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = smart_str_extract(&raw mut host_str);
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else if (*lexbor_uri).host.type_0 as ::core::ffi::c_uint
        == LXB_URL_HOST_TYPE_IPV6 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut host_str_0: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        smart_str_appendc(&raw mut host_str_0, '[' as i32 as ::core::ffi::c_char);
        lxb_url_serialize_host_ipv6(
            &raw const (*lexbor_uri).host.u.ipv6 as *const uint16_t,
            Some(
                serialize_to_smart_str_callback
                    as unsafe extern "C" fn(
                        *const lxb_char_t,
                        size_t,
                        *mut ::core::ffi::c_void,
                    ) -> lxb_status_t,
            ),
            &raw mut host_str_0 as *mut ::core::ffi::c_void,
        );
        smart_str_appendc(&raw mut host_str_0, ']' as i32 as ::core::ffi::c_char);
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            smart_str_free(&raw mut host_str_0);
            return FAILURE;
        }
        let mut __z_0: *mut zval = retval;
        let mut __s_0: *mut zend_string = smart_str_extract(&raw mut host_str_0);
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    } else if (*lexbor_uri).host.type_0 as ::core::ffi::c_uint
        == LXB_URL_HOST_TYPE_EMPTY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut __z_1: *mut zval = retval;
        let mut __s_1: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else if (*lexbor_uri).host.type_0 as ::core::ffi::c_uint
        != LXB_URL_HOST_TYPE__UNDEF as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        match read_mode as ::core::ffi::c_uint {
            2 => {
                let mut host_str_1: smart_str = smart_str {
                    s: ::core::ptr::null_mut::<zend_string>(),
                    a: 0,
                };
                lxb_url_serialize_host_unicode(
                    &raw mut lexbor_idna,
                    &raw const (*lexbor_uri).host,
                    Some(
                        serialize_to_smart_str_callback
                            as unsafe extern "C" fn(
                                *const lxb_char_t,
                                size_t,
                                *mut ::core::ffi::c_void,
                            ) -> lxb_status_t,
                    ),
                    &raw mut host_str_1 as *mut ::core::ffi::c_void,
                );
                lxb_unicode_idna_clean(&raw mut lexbor_idna);
                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    smart_str_free(&raw mut host_str_1);
                    return FAILURE;
                }
                let mut __z_2: *mut zval = retval;
                let mut __s_2: *mut zend_string = smart_str_extract(&raw mut host_str_1);
                (*__z_2).value.str_0 = __s_2 as *mut zend_string;
                (*__z_2).u1.type_info =
                    (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
            }
            1 | 0 => {
                let mut __z_3: *mut zval = retval;
                let mut __s_3: *mut zend_string = zend_string_init(
                    (*lexbor_uri).host.u.domain.data as *const ::core::ffi::c_char,
                    (*lexbor_uri).host.u.domain.length,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_3).value.str_0 = __s_3 as *mut zend_string;
                (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
            }
            _ => {
                unreachable!();
            }
        }
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_host_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *mut lxb_url_t = uri as *mut lxb_url_t;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    zval_string_or_null_to_lexbor_str(value, &raw mut str);
    lxb_url_parser_clean(&raw mut lexbor_parser);
    if lxb_url_api_hostname_set(lexbor_uri, &raw mut lexbor_parser, str.data, str.length)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        throw_invalid_url_exception_during_write(
            errors,
            b"host\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_port_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *const lxb_url_t = uri as *const lxb_url_t;
    if (*lexbor_uri).has_port {
        let mut __z: *mut zval = retval;
        (*__z).value.lval = (*lexbor_uri).port as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_port_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *mut lxb_url_t = uri as *mut lxb_url_t;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    if !zval_long_or_null_to_lexbor_str(value, &raw mut str) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_handle_delayed_oom();
        return FAILURE;
    }
    lxb_url_parser_clean(&raw mut lexbor_parser);
    if lxb_url_api_port_set(lexbor_uri, &raw mut lexbor_parser, str.data, str.length)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        throw_invalid_url_exception_during_write(
            errors,
            b"port\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_path_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *const lxb_url_t = uri as *const lxb_url_t;
    if php_zend_type_core::value_is_positive((*lexbor_uri).path.str_0.length) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            (*lexbor_uri).path.str_0.data as *const ::core::ffi::c_char,
            (*lexbor_uri).path.str_0.length,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        let mut __z_0: *mut zval = retval;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_path_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *mut lxb_url_t = uri as *mut lxb_url_t;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    zval_string_or_null_to_lexbor_str(value, &raw mut str);
    lxb_url_parser_clean(&raw mut lexbor_parser);
    if lxb_url_api_pathname_set(lexbor_uri, &raw mut lexbor_parser, str.data, str.length)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        throw_invalid_url_exception_during_write(
            errors,
            b"path\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_query_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *const lxb_url_t = uri as *const lxb_url_t;
    if php_zend_type_core::ptr_is_present((*lexbor_uri).query.data.is_null()) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            (*lexbor_uri).query.data as *const ::core::ffi::c_char,
            (*lexbor_uri).query.length,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_query_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *mut lxb_url_t = uri as *mut lxb_url_t;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    zval_string_or_null_to_lexbor_str(value, &raw mut str);
    lxb_url_parser_clean(&raw mut lexbor_parser);
    if lxb_url_api_search_set(lexbor_uri, &raw mut lexbor_parser, str.data, str.length)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        throw_invalid_url_exception_during_write(
            errors,
            b"query string\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_fragment_read(
    mut uri: *mut ::core::ffi::c_void,
    mut read_mode: php_uri_component_read_mode,
    mut retval: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *const lxb_url_t = uri as *const lxb_url_t;
    if php_zend_type_core::ptr_is_present((*lexbor_uri).fragment.data.is_null()) {
        let mut __z: *mut zval = retval;
        let mut __s: *mut zend_string = zend_string_init(
            (*lexbor_uri).fragment.data as *const ::core::ffi::c_char,
            (*lexbor_uri).fragment.length,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*retval).u1.type_info = IS_NULL as uint32_t;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_uri_parser_whatwg_fragment_write(
    mut uri: *mut ::core::ffi::c_void,
    mut value: *mut zval,
    mut errors: *mut zval,
) -> zend_result {
    let mut lexbor_uri: *mut lxb_url_t = uri as *mut lxb_url_t;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    zval_string_or_null_to_lexbor_str(value, &raw mut str);
    lxb_url_parser_clean(&raw mut lexbor_parser);
    if lxb_url_api_hash_set(lexbor_uri, &raw mut lexbor_parser, str.data, str.length)
        != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t
    {
        throw_invalid_url_exception_during_write(
            errors,
            b"fragment\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_activate_uri_parser_whatwg(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    let mut status: lxb_status_t = 0;
    status = lexbor_mraw_init(&raw mut lexbor_mraw, lexbor_mraw_byte_size);
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        status = lxb_url_parser_init(&raw mut lexbor_parser, &raw mut lexbor_mraw);
        if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
            status = lxb_unicode_idna_init(&raw mut lexbor_idna);
            if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
                return SUCCESS;
            }
        }
    }
    lxb_unicode_idna_destroy(&raw mut lexbor_idna, false_0 != 0);
    memset(
        &raw mut lexbor_idna as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_unicode_idna_t>() as size_t,
    );
    lxb_url_parser_destroy(&raw mut lexbor_parser, false_0 != 0);
    memset(
        &raw mut lexbor_parser as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_url_parser_t>() as size_t,
    );
    lexbor_mraw_destroy(&raw mut lexbor_mraw, false_0 != 0);
    memset(
        &raw mut lexbor_mraw as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lexbor_mraw_t>() as size_t,
    );
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zm_post_zend_deactivate_uri_parser_whatwg() -> zend_result {
    lxb_unicode_idna_destroy(&raw mut lexbor_idna, false_0 != 0);
    memset(
        &raw mut lexbor_idna as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_unicode_idna_t>() as size_t,
    );
    lxb_url_parser_destroy(&raw mut lexbor_parser, false_0 != 0);
    memset(
        &raw mut lexbor_parser as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lxb_url_parser_t>() as size_t,
    );
    lexbor_mraw_destroy(&raw mut lexbor_mraw, false_0 != 0);
    memset(
        &raw mut lexbor_mraw as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lexbor_mraw_t>() as size_t,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_uri_parser_whatwg_parse_ex(
    mut uri_str: *const ::core::ffi::c_char,
    mut uri_str_len: size_t,
    mut lexbor_base_url: *const lxb_url_t,
    mut errors: *mut zval,
    mut silent: bool,
) -> *mut lxb_url_t {
    lxb_url_parser_clean(&raw mut lexbor_parser);
    let mut url: *mut lxb_url_t = lxb_url_parse(
        &raw mut lexbor_parser,
        lexbor_base_url,
        uri_str as *mut ::core::ffi::c_uchar,
        uri_str_len,
    );
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_handle_delayed_oom();
        return url;
    }
    if php_zend_type_core::ptr_is_absent(url.is_null()) && !silent || php_zend_type_core::ptr_is_present(errors.is_null()) {
        let mut err: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut reason: *const ::core::ffi::c_char = fill_errors(&raw mut err);
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zval_ptr_dtor(&raw mut err);
            zend_handle_delayed_oom();
            return url;
        }
        if php_zend_type_core::ptr_is_absent(url.is_null()) && !silent {
            let mut exception: *mut zend_object = zend_throw_exception_ex(
                php_uri_ce_whatwg_invalid_url_exception,
                0 as zend_long,
                b"The specified URI is malformed%s%s%s\0" as *const u8
                    as *const ::core::ffi::c_char,
                if php_zend_type_core::ptr_is_present(reason.is_null()) {
                    b" (\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if php_zend_type_core::ptr_is_present(reason.is_null()) {
                    reason
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if php_zend_type_core::ptr_is_present(reason.is_null()) {
                    b")\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            zend_update_property(
                (*exception).ce,
                exception,
                b"errors\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut err,
            );
        }
        if php_zend_type_core::ptr_is_present(errors.is_null()) {
            zval_ptr_dtor(errors as *mut zval);
            let mut _z1: *mut zval = errors;
            let mut _z2: *const zval = &raw mut err;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        } else {
            zval_ptr_dtor(&raw mut err);
        }
    }
    return url;
}
unsafe extern "C" fn php_uri_parser_whatwg_parse(
    mut uri_str: *const ::core::ffi::c_char,
    mut uri_str_len: size_t,
    mut base_url: *const ::core::ffi::c_void,
    mut errors: *mut zval,
    mut silent: bool,
) -> *mut ::core::ffi::c_void {
    return php_uri_parser_whatwg_parse_ex(
        uri_str,
        uri_str_len,
        base_url as *const lxb_url_t,
        errors,
        silent,
    ) as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn php_uri_parser_whatwg_clone(
    mut uri: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut lexbor_uri: *const lxb_url_t = uri as *const lxb_url_t;
    return lxb_url_clone(lexbor_parser.mraw, lexbor_uri) as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn php_uri_parser_whatwg_to_string(
    mut uri: *mut ::core::ffi::c_void,
    mut recomposition_mode: php_uri_recomposition_mode,
    mut exclude_fragment: bool,
) -> *mut zend_string {
    let mut lexbor_uri: *const lxb_url_t = uri as *const lxb_url_t;
    let mut uri_str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    match recomposition_mode as ::core::ffi::c_uint {
        1 | 3 => {
            lxb_url_serialize_idna(
                &raw mut lexbor_idna,
                lexbor_uri,
                Some(
                    serialize_to_smart_str_callback
                        as unsafe extern "C" fn(
                            *const lxb_char_t,
                            size_t,
                            *mut ::core::ffi::c_void,
                        ) -> lxb_status_t,
                ),
                &raw mut uri_str as *mut ::core::ffi::c_void,
                exclude_fragment,
            );
            lxb_unicode_idna_clean(&raw mut lexbor_idna);
        }
        0 | 2 => {
            lxb_url_serialize(
                lexbor_uri,
                Some(
                    serialize_to_smart_str_callback
                        as unsafe extern "C" fn(
                            *const lxb_char_t,
                            size_t,
                            *mut ::core::ffi::c_void,
                        ) -> lxb_status_t,
                ),
                &raw mut uri_str as *mut ::core::ffi::c_void,
                exclude_fragment,
            );
        }
        _ => {
            unreachable!();
        }
    }
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        smart_str_free(&raw mut uri_str);
        return ::core::ptr::null_mut::<zend_string>();
    }
    return smart_str_extract(&raw mut uri_str);
}
unsafe extern "C" fn php_uri_parser_whatwg_destroy(mut uri: *mut ::core::ffi::c_void) {
    let mut lexbor_uri: *mut lxb_url_t = uri as *mut lxb_url_t;
    lxb_url_destroy(lexbor_uri);
}
#[no_mangle]
pub static mut php_uri_parser_whatwg: php_uri_parser = unsafe {
    php_uri_parser {
        name: PHP_URI_PARSER_WHATWG.as_ptr(),
        parse: Some(
            php_uri_parser_whatwg_parse
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    *const ::core::ffi::c_void,
                    *mut zval,
                    bool,
                ) -> *mut ::core::ffi::c_void,
        ),
        clone: Some(
            php_uri_parser_whatwg_clone
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
        ),
        to_string: Some(
            php_uri_parser_whatwg_to_string
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    php_uri_recomposition_mode,
                    bool,
                ) -> *mut zend_string,
        ),
        destroy: Some(
            php_uri_parser_whatwg_destroy as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
        property_handler: C2RustUnnamed_15 {
            scheme: php_uri_property_handler {
                read: Some(
                    php_uri_parser_whatwg_scheme_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_whatwg_scheme_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            username: php_uri_property_handler {
                read: Some(
                    php_uri_parser_whatwg_username_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_whatwg_username_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            password: php_uri_property_handler {
                read: Some(
                    php_uri_parser_whatwg_password_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_whatwg_password_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            host: php_uri_property_handler {
                read: Some(
                    php_uri_parser_whatwg_host_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_whatwg_host_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            port: php_uri_property_handler {
                read: Some(
                    php_uri_parser_whatwg_port_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_whatwg_port_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            path: php_uri_property_handler {
                read: Some(
                    php_uri_parser_whatwg_path_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_whatwg_path_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            query: php_uri_property_handler {
                read: Some(
                    php_uri_parser_whatwg_query_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_whatwg_query_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
            fragment: php_uri_property_handler {
                read: Some(
                    php_uri_parser_whatwg_fragment_read
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            php_uri_component_read_mode,
                            *mut zval,
                        ) -> zend_result,
                ),
                write: Some(
                    php_uri_parser_whatwg_fragment_write
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut zval,
                            *mut zval,
                        ) -> zend_result,
                ),
            },
        },
    }
};
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 12324347975379282865;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 12324347975379282865;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        12324347975379282865 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success_0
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
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, false_0 != 0);
    return result;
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
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc((*str).s as *mut zend_string, (*(*str).s).len, persistent)
            as *mut zend_string;
        (*str).a = (*(*str).s).len;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        smart_str_0(str);
        smart_str_trim_to_size_ex(str, persistent);
        res = (*str).s;
        (*str).s = ::core::ptr::null_mut::<zend_string>();
        return res;
    } else {
        return zend_empty_string as *mut zend_string;
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract(mut dest: *mut smart_str) -> *mut zend_string {
    return smart_str_extract_ex(dest, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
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
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
