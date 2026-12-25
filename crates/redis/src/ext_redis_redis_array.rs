// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    static std_object_handlers: zend_object_handlers;
    fn zend_get_parameters_array_ex(
        param_count: uint32_t,
        argument_array: *mut zval,
    ) -> zend_result;
    fn zend_zval_type_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn object_properties_init(
        object: *mut zend_object,
        class_type: *mut zend_class_entry,
    );
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
    ) -> zend_result;
    fn _call_user_function_impl(
        object: *mut zval,
        function_name: *mut zval,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    ) -> zend_result;
    fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_type_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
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
    fn redis_conf_double(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        dval: *mut ::core::ffi::c_double,
    );
    fn redis_conf_zend_bool(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        bval: *mut zend_bool,
    );
    fn redis_conf_long(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        lval: *mut zend_long,
    );
    fn redis_conf_string(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: size_t,
        sval: *mut *mut zend_string,
    );
    fn redis_conf_zval(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        keylen: size_t,
        zret: *mut zval,
        copy: ::core::ffi::c_int,
        dtor: ::core::ffi::c_int,
    );
    fn redis_conf_auth(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: size_t,
        user: *mut *mut zend_string,
        pass: *mut *mut zend_string,
    );
    fn ra_load_array(name: *const ::core::ffi::c_char) -> *mut RedisArray;
    fn ra_make_array(
        hosts: *mut HashTable,
        z_fun: *mut zval,
        z_dist: *mut zval,
        hosts_prev: *mut HashTable,
        b_index: zend_bool,
        b_pconnect: zend_bool,
        retry_interval: ::core::ffi::c_long,
        b_lazy_connect: zend_bool,
        connect_timeout: ::core::ffi::c_double,
        read_timeout: ::core::ffi::c_double,
        consistent: zend_bool,
        algorithm: *mut zend_string,
        auth: *mut zend_string,
        pass: *mut zend_string,
    ) -> *mut RedisArray;
    fn ra_find_node_by_name(ra: *mut RedisArray, host: *mut zend_string) -> *mut zval;
    fn ra_find_node(
        ra: *mut RedisArray,
        key: *const ::core::ffi::c_char,
        key_len: ::core::ffi::c_int,
        out_pos: *mut ::core::ffi::c_int,
    ) -> *mut zval;
    fn ra_move_key(
        key: *const ::core::ffi::c_char,
        key_len: ::core::ffi::c_int,
        z_from: *mut zval,
        z_to: *mut zval,
    );
    fn ra_index_multi(z_redis: *mut zval, multi_value: ::core::ffi::c_long);
    fn ra_index_key(
        key: *const ::core::ffi::c_char,
        key_len: ::core::ffi::c_int,
        z_redis: *mut zval,
    );
    fn ra_index_keys(z_pairs: *mut zval, z_redis: *mut zval);
    fn ra_index_del(z_keys: *mut zval, z_redis: *mut zval);
    fn ra_index_exec(
        z_redis: *mut zval,
        return_value: *mut zval,
        keep_all: ::core::ffi::c_int,
    );
    fn ra_index_discard(z_redis: *mut zval, return_value: *mut zval);
    fn ra_index_unwatch(z_redis: *mut zval, return_value: *mut zval);
    fn ra_is_write_cmd(
        ra: *mut RedisArray,
        cmd: *const ::core::ffi::c_char,
        cmd_len: ::core::ffi::c_int,
    ) -> zend_bool;
    fn ra_rehash(
        ra: *mut RedisArray,
        z_cb: *mut zend_fcall_info,
        z_cb_cache: *mut zend_fcall_info_cache,
    );
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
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
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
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
pub type zend_function_entry = _zend_function_entry;
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
pub type zend_bool = bool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ContinuumPoint {
    pub value: uint32_t,
    pub index: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Continuum {
    pub nb_points: size_t,
    pub points: *mut ContinuumPoint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisArray_ {
    pub count: ::core::ffi::c_int,
    pub hosts: *mut *mut zend_string,
    pub redis: *mut zval,
    pub z_multi_exec: *mut zval,
    pub index: zend_bool,
    pub auto_rehash: zend_bool,
    pub pconnect: zend_bool,
    pub z_fun: zval,
    pub z_dist: zval,
    pub algorithm: *mut zend_string,
    pub pure_cmds: *mut HashTable,
    pub connect_timeout: ::core::ffi::c_double,
    pub read_timeout: ::core::ffi::c_double,
    pub continuum: *mut Continuum,
    pub prev: *mut RedisArray_,
}
pub type RedisArray = RedisArray_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redis_array_object {
    pub ra: *mut RedisArray,
    pub std: zend_object,
}
pub type zend_attribute = _zend_attribute;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_attribute {
    pub name: *mut zend_string,
    pub lcname: *mut zend_string,
    pub validation_error: *mut zend_string,
    pub flags: uint32_t,
    pub lineno: uint32_t,
    pub offset: uint32_t,
    pub argc: uint32_t,
    pub args: [zend_attribute_arg; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
pub const GC_REFERENCE: ::core::ffi::c_int = IS_REFERENCE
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
pub const IS_REFERENCE_EX: ::core::ffi::c_int = IS_REFERENCE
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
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
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 29 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_index_zval(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_index_update(
            (*arg).value.arr as *mut HashTable,
            index,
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
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_UNEXPECTED_EXTRA_NAMED: ::core::ffi::c_int = 11
    as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK_OR_NULL: ::core::ffi::c_int = 12
    as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool_ex(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = 1 as ::core::ffi::c_int != 0;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if frameless {
        return zend_flf_parse_arg_bool_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_bool_slow(arg, dest, arg_num)
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_bool_ex(arg, dest, is_null, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long_ex(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num)
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num)
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut or_object: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
            && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_func(
    mut arg: *mut zval,
    mut dest_fci: *mut zend_fcall_info,
    mut dest_fcc: *mut zend_fcall_info_cache,
    mut check_null: bool,
    mut error: *mut *mut ::core::ffi::c_char,
    mut free_trampoline: bool,
) -> bool {
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*dest_fci).size = 0 as size_t;
        (*dest_fcc).function_handler = ::core::ptr::null_mut::<zend_function>();
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else if (zend_fcall_info_init(
        arg,
        0 as uint32_t,
        dest_fci,
        dest_fcc,
        ::core::ptr::null_mut::<*mut zend_string>(),
        error,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0
    }
    if free_trampoline {
        zend_release_fcall_info_cache(dest_fcc);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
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
    return zend_string_falloc(len, persistent, php_zend_type_core::value_is_nonzero(false_0));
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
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
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_object_properties_size(
    mut ce: *mut zend_class_entry,
) -> size_t {
    return (::core::mem::size_of::<zval>() as size_t)
        .wrapping_mul(
            ((*ce).default_properties_count
                - (if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
                    0 as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                })) as size_t,
        );
}
#[inline(always)]
unsafe extern "C" fn redis_class_deny_serialization(mut ce: *mut zend_class_entry) {}
#[inline(always)]
unsafe extern "C" fn phpredis_zval_object(mut zv: *mut zval) -> *mut zend_object {
    return (*zv).value.obj as *mut zend_object;
}
pub const MULTI: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PIPELINE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn ra_call_failed(
    mut rv: *mut zval,
    mut cmd: *const ::core::ffi::c_char,
) -> zend_bool {
    return zval_get_type(rv) as ::core::ffi::c_int == IS_FALSE
        || zval_get_type(rv) as ::core::ffi::c_int == IS_ARRAY
            && zend_hash_num_elements((*rv).value.arr) == 0 as uint32_t
        || zval_get_type(rv) as ::core::ffi::c_int == IS_LONG
            && php_zend_type_core::value_is_zero((*rv).value.lval)
            && strcasecmp(cmd, b"TYPE\0" as *const u8 as *const ::core::ffi::c_char)
                == 0;
}
#[no_mangle]
pub static mut redis_array_ce: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
#[no_mangle]
pub static mut redis_array_object_handlers: zend_object_handlers = _zend_object_handlers {
    offset: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    clone_obj_with: None,
    read_property: None,
    write_property: None,
    read_dimension: None,
    write_dimension: None,
    get_property_ptr_ptr: None,
    has_property: None,
    unset_property: None,
    has_dimension: None,
    unset_dimension: None,
    get_properties: None,
    get_method: None,
    get_constructor: None,
    get_class_name: None,
    cast_object: None,
    count_elements: None,
    get_debug_info: None,
    get_closure: None,
    get_gc: None,
    do_operation: None,
    compare: None,
    get_properties_for: None,
};
unsafe extern "C" fn redis_array_free(mut ra: *mut RedisArray) {
    let mut i: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present((*ra).continuum.is_null()) {
        _efree((*(*ra).continuum).points as *mut ::core::ffi::c_void);
        _efree((*ra).continuum as *mut ::core::ffi::c_void);
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*ra).count {
        zval_ptr_dtor_nogc((*ra).redis.offset(i as isize) as *mut zval);
        zend_string_release(*(*ra).hosts.offset(i as isize) as *mut zend_string);
        i += 1;
    }
    _efree((*ra).redis as *mut ::core::ffi::c_void);
    _efree((*ra).hosts as *mut ::core::ffi::c_void);
    zval_ptr_dtor_nogc(&raw mut (*ra).z_fun);
    zval_ptr_dtor_nogc(&raw mut (*ra).z_dist);
    if php_zend_type_core::ptr_is_present((*ra).algorithm.is_null()) {
        zend_string_release((*ra).algorithm as *mut zend_string);
    }
    zend_hash_destroy((*ra).pure_cmds);
    if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _efree_8((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _efree_16((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _efree_24((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _efree_32((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _efree_40((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _efree_48((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _efree_56((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _efree_64((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _efree_80((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _efree_96((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _efree_112((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _efree_128((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _efree_160((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _efree_192((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _efree_224((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _efree_256((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _efree_320((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _efree_384((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _efree_448((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _efree_512((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _efree_640((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _efree_768((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _efree_896((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _efree_1024((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _efree_1280((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _efree_1536((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _efree_1792((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _efree_2048((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _efree_2560((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _efree_3072((*ra).pure_cmds as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _efree_large(
                (*ra).pure_cmds as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        } else {
            _efree_huge(
                (*ra).pure_cmds as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        }
    } else {
        _efree((*ra).pure_cmds as *mut ::core::ffi::c_void);
    }
    _efree(ra as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn free_redis_array_object(mut object: *mut zend_object) {
    let mut obj: *mut redis_array_object = (object as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut redis_array_object;
    if php_zend_type_core::ptr_is_present((*obj).ra.is_null()) {
        if !(*(*obj).ra).prev.is_null() {
            redis_array_free((*(*obj).ra).prev as *mut RedisArray);
        }
        redis_array_free((*obj).ra);
    }
    zend_object_std_dtor(&raw mut (*obj).std);
}
unsafe extern "C" fn redis_array_init_object_handlers() {
    memcpy(
        &raw mut redis_array_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    redis_array_object_handlers.offset = 8 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    redis_array_object_handlers.free_obj = Some(
        free_redis_array_object as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    redis_array_object_handlers.clone_obj = None;
}
#[no_mangle]
pub unsafe extern "C" fn create_redis_array_object(
    mut ce: *mut zend_class_entry,
) -> *mut zend_object {
    let mut obj: *mut redis_array_object = _ecalloc(
        1 as size_t,
        (::core::mem::size_of::<redis_array_object>() as size_t)
            .wrapping_add(zend_object_properties_size(ce)),
    ) as *mut redis_array_object;
    (*obj).ra = ::core::ptr::null_mut::<RedisArray>();
    zend_object_std_init(&raw mut (*obj).std, ce);
    object_properties_init(&raw mut (*obj).std, ce);
    (*obj).std.handlers = &raw mut redis_array_object_handlers;
    return &raw mut (*obj).std;
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_redis_array(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    redis_array_ce = register_class_RedisArray();
    (*redis_array_ce).c2rust_unnamed_0.create_object = Some(
        create_redis_array_object
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    redis_class_deny_serialization(redis_array_ce);
    redis_array_init_object_handlers();
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn redis_array_get(mut id: *mut zval) -> *mut RedisArray {
    let mut obj: *mut redis_array_object = ::core::ptr::null_mut::<redis_array_object>();
    if zval_get_type(id) as ::core::ffi::c_int == IS_OBJECT {
        obj = (phpredis_zval_object(id) as *mut ::core::ffi::c_char)
            .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut redis_array_object;
        return (*obj).ra;
    }
    return ::core::ptr::null_mut::<RedisArray>();
}
unsafe extern "C" fn redis_array_get_no_args(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) -> *mut RedisArray {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<RedisArray>();
    }
    return redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut z0: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_dist: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zpData: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_opts: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut b_index: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut b_autorehash: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut b_pconnect: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut consistent: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut hPrev: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut hOpts: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut l_retry_interval: zend_long = 0 as zend_long;
    let mut b_lazy_connect: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut d_connect_timeout: ::core::ffi::c_double = 0 as ::core::ffi::c_int
        as ::core::ffi::c_double;
    let mut read_timeout: ::core::ffi::c_double = 0.0f64;
    let mut algorithm: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut user: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pass: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut obj: *mut redis_array_object = ::core::ptr::null_mut::<redis_array_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 17020603795727957434;
            } else {
                current_block_70 = 1109700713171191020;
            }
        } else {
            current_block_70 = 1109700713171191020;
        }
        match current_block_70 {
            17020603795727957434 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                zend_parse_arg_zval_deref(
                    _arg,
                    &raw mut z0,
                    0 as ::core::ffi::c_int != 0,
                );
                _optional = 1 as ::core::ffi::c_int != 0;
                _i = _i.wrapping_add(1);
                if _optional {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_70 = 17020603795727957434;
                    } else {
                        current_block_70 = 13678349939556791712;
                    }
                } else {
                    current_block_70 = 13678349939556791712;
                }
                match current_block_70 {
                    17020603795727957434 => {}
                    _ => {
                        _real_arg = _real_arg.offset(1);
                        _arg = _real_arg;
                        if !zend_parse_arg_array(
                            _arg,
                            &raw mut z_opts,
                            0 as ::core::ffi::c_int != 0,
                            0 as ::core::ffi::c_int != 0,
                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        {
                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_ARRAY as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    if zval_get_type(z0) as ::core::ffi::c_int != IS_ARRAY
        && zval_get_type(z0) as ::core::ffi::c_int != IS_STRING
    {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be of type string|array, %s given\0" as *const u8
                as *const ::core::ffi::c_char,
            zend_zval_type_name(z0),
        );
        return;
    }
    if zval_get_type(z0) as ::core::ffi::c_int == IS_STRING {
        ra = ra_load_array(
            &raw mut (*(*z0).value.str_0).val as *mut ::core::ffi::c_char,
        );
    } else {
        z_fun.u1.type_info = IS_NULL as uint32_t;
        z_dist.u1.type_info = IS_NULL as uint32_t;
        if php_zend_type_core::ptr_is_present(z_opts.is_null()) {
            hOpts = (*z_opts).value.arr as *mut HashTable;
            zpData = zend_hash_str_find(
                hOpts,
                b"previous\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_present(zpData.is_null())
                && zval_get_type(zpData) as ::core::ffi::c_int == IS_ARRAY
                && zend_hash_num_elements((*zpData).value.arr) > 0 as uint32_t
            {
                hPrev = (*zpData).value.arr as *mut HashTable;
            }
            redis_conf_auth(
                hOpts,
                b"auth\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut user,
                &raw mut pass,
            );
            redis_conf_zval(
                hOpts,
                b"function\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut z_fun,
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            redis_conf_zval(
                hOpts,
                b"distributor\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut z_dist,
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            redis_conf_string(
                hOpts,
                b"algorithm\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut algorithm,
            );
            redis_conf_zend_bool(
                hOpts,
                b"index\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                &raw mut b_index,
            );
            redis_conf_zend_bool(
                hOpts,
                b"autorehash\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                &raw mut b_autorehash,
            );
            redis_conf_zend_bool(
                hOpts,
                b"pconnect\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                &raw mut b_pconnect,
            );
            redis_conf_long(
                hOpts,
                b"retry_interval\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                &raw mut l_retry_interval,
            );
            redis_conf_zend_bool(
                hOpts,
                b"lazy_connect\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                &raw mut b_lazy_connect,
            );
            redis_conf_zend_bool(
                hOpts,
                b"consistent\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                &raw mut consistent,
            );
            redis_conf_double(
                hOpts,
                b"connect_timeout\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                &raw mut d_connect_timeout,
            );
            redis_conf_double(
                hOpts,
                b"read_timeout\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                &raw mut read_timeout,
            );
        }
        ra = ra_make_array(
            (*z0).value.arr as *mut HashTable,
            &raw mut z_fun,
            &raw mut z_dist,
            hPrev,
            b_index,
            b_pconnect,
            l_retry_interval as ::core::ffi::c_long,
            b_lazy_connect,
            d_connect_timeout,
            read_timeout,
            consistent,
            algorithm,
            user,
            pass,
        );
        if php_zend_type_core::ptr_is_present(algorithm.is_null()) {
            zend_string_release(algorithm as *mut zend_string);
        }
        if php_zend_type_core::ptr_is_present(user.is_null()) {
            zend_string_release(user as *mut zend_string);
        }
        if php_zend_type_core::ptr_is_present(pass.is_null()) {
            zend_string_release(pass as *mut zend_string);
        }
        zval_ptr_dtor_nogc(&raw mut z_dist);
        zval_ptr_dtor_nogc(&raw mut z_fun);
    }
    if php_zend_type_core::ptr_is_present(ra.is_null()) {
        (*ra).auto_rehash = b_autorehash;
        (*ra).connect_timeout = d_connect_timeout;
        if php_zend_type_core::ptr_is_present((*ra).prev.is_null()) {
            (*(*ra).prev).auto_rehash = b_autorehash;
        }
        obj = (phpredis_zval_object(
            (if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            }),
        ) as *mut ::core::ffi::c_char)
            .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut redis_array_object;
        (*obj).ra = ra;
    }
}
unsafe extern "C" fn ra_forward_call(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut ra: *mut RedisArray,
    mut cmd: *const ::core::ffi::c_char,
    mut cmd_len: ::core::ffi::c_int,
    mut z_args: *mut zval,
    mut z_new_target: *mut zval,
) {
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut redis_inst: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_callargs: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zp_tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_int = 0;
    let mut key_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut argc: ::core::ffi::c_int = 0;
    let mut h_args: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut b_write_cmd: zend_bool = 0 as ::core::ffi::c_int != 0;
    h_args = (*z_args).value.arr as *mut HashTable;
    argc = zend_hash_num_elements(h_args) as ::core::ffi::c_int;
    if argc == 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present((*ra).z_multi_exec.is_null()) {
        redis_inst = (*ra).z_multi_exec;
    } else {
        zp_tmp = zend_hash_index_find(h_args, 0 as zend_ulong) as *mut zval;
        if php_zend_type_core::ptr_is_absent(zp_tmp.is_null()) || zval_get_type(zp_tmp) as ::core::ffi::c_int != IS_STRING {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_ERROR,
                b"Could not find key\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        key = &raw mut (*(*zp_tmp).value.str_0).val as *mut ::core::ffi::c_char;
        key_len = (*(*zp_tmp).value.str_0).len as ::core::ffi::c_int;
        redis_inst = ra_find_node(
            ra,
            key,
            key_len,
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        );
        if php_zend_type_core::ptr_is_absent(redis_inst.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_ERROR,
                b"Could not find any redis servers for this key.\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    let mut __z: *mut zval = &raw mut z_fun;
    let mut __s: *mut zend_string = zend_string_init(
        cmd,
        cmd_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    z_callargs = _ecalloc(argc as size_t, ::core::mem::size_of::<zval>() as size_t)
        as *mut zval;
    i = 0 as ::core::ffi::c_int;
    let mut __ht: *const HashTable = h_args;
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
            zp_tmp = _z;
            let mut __z_0: *mut zval = z_callargs.offset(i as isize) as *mut zval;
            let mut __zv: *mut zval = zp_tmp;
            if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                    let mut _z1: *mut zval = __z_0;
                    let mut _z2: *const zval = __zv;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                } else {
                    let mut _z1_0: *mut zval = __z_0;
                    let mut _z2_0: *const zval = __zv;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                }
            } else {
                let mut _z1_1: *mut zval = __z_0;
                let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
                let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                (*_z1_1).value.counted = _gc_1;
                (*_z1_1).u1.type_info = _t_1;
                if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_1).gc);
                }
                if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                    zval_ptr_dtor(__zv as *mut zval);
                }
            }
            i += 1;
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    if php_zend_type_core::ptr_is_present((*ra).z_multi_exec.is_null()) {
        _call_user_function_impl(
            (*ra).z_multi_exec,
            &raw mut z_fun,
            return_value,
            argc as uint32_t,
            z_callargs as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
        zval_ptr_dtor_nogc(return_value as *mut zval);
        zval_ptr_dtor_nogc(&raw mut z_fun);
        i = 0 as ::core::ffi::c_int;
        while i < argc {
            zval_ptr_dtor_nogc(z_callargs.offset(i as isize) as *mut zval);
            i += 1;
        }
        _efree(z_callargs as *mut ::core::ffi::c_void);
        let mut __z_1: *mut zval = return_value;
        let mut __zv_0: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
            as ::core::ffi::c_int == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        };
        if !(zval_get_type(__zv_0) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                let mut _z1_2: *mut zval = __z_1;
                let mut _z2_2: *const zval = __zv_0;
                let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                (*_z1_2).value.counted = _gc_2;
                (*_z1_2).u1.type_info = _t_2;
                if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_2).gc);
                }
            } else {
                let mut _z1_3: *mut zval = __z_1;
                let mut _z2_3: *const zval = __zv_0;
                let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
                let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
                (*_z1_3).value.counted = _gc_3;
                (*_z1_3).u1.type_info = _t_3;
            }
        } else {
            let mut _z1_4: *mut zval = __z_1;
            let mut _z2_4: *const zval = &raw mut (*(*__zv_0).value.ref_0).val;
            let mut _gc_4: *mut zend_refcounted = (*_z2_4).value.counted;
            let mut _t_4: uint32_t = (*_z2_4).u1.type_info;
            (*_z1_4).value.counted = _gc_4;
            (*_z1_4).u1.type_info = _t_4;
            if php_zend_type_core::flags_any_set(_t_4, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_4).gc);
            }
            if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                zval_ptr_dtor(__zv_0 as *mut zval);
            }
        }
        return;
    }
    b_write_cmd = ra_is_write_cmd(ra, cmd, cmd_len);
    if php_zend_type_core::value_is_nonzero((*ra).index as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(b_write_cmd as ::core::ffi::c_int) {
        ra_index_multi(redis_inst, MULTI as ::core::ffi::c_long);
        _call_user_function_impl(
            redis_inst,
            &raw mut z_fun,
            return_value,
            argc as uint32_t,
            z_callargs as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
        zval_ptr_dtor_nogc(return_value as *mut zval);
        ra_index_key(key, key_len, redis_inst);
        ra_index_exec(redis_inst, return_value, 0 as ::core::ffi::c_int);
    } else {
        _call_user_function_impl(
            redis_inst,
            &raw mut z_fun,
            return_value,
            argc as uint32_t,
            z_callargs as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
        if !b_write_cmd {
            if php_zend_type_core::ptr_is_present((*ra).prev.is_null())
                && php_zend_type_core::value_is_nonzero(ra_call_failed(return_value, cmd) as ::core::ffi::c_int)
            {
                zval_ptr_dtor_nogc(return_value as *mut zval);
                ra_forward_call(
                    execute_data,
                    return_value,
                    (*ra).prev as *mut RedisArray,
                    cmd,
                    cmd_len,
                    z_args,
                    if php_zend_type_core::ptr_is_present(z_new_target.is_null()) { z_new_target } else { redis_inst },
                );
            }
            if php_zend_type_core::value_is_nonzero((*ra).auto_rehash as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(z_new_target.is_null())
                && !ra_call_failed(return_value, cmd)
            {
                ra_move_key(key, key_len, redis_inst, z_new_target);
            }
        }
    }
    zval_ptr_dtor_nogc(&raw mut z_fun);
    i = 0 as ::core::ffi::c_int;
    while i < argc {
        zval_ptr_dtor_nogc(z_callargs.offset(i as isize) as *mut zval);
        i += 1;
    }
    _efree(z_callargs as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray___call(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut z_args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut cmd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cmd_len: size_t = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 17515716450947708786;
            } else {
                current_block_70 = 12147880666119273379;
            }
        } else {
            current_block_70 = 12147880666119273379;
        }
        match current_block_70 {
            17515716450947708786 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut cmd,
                    &raw mut cmd_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_70 = 17515716450947708786;
                        } else {
                            current_block_70 = 14220266465818359136;
                        }
                    } else {
                        current_block_70 = 14220266465818359136;
                    }
                    match current_block_70 {
                        17515716450947708786 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array(
                                _arg,
                                &raw mut z_args,
                                0 as ::core::ffi::c_int != 0,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ra_forward_call(
        execute_data,
        return_value,
        ra,
        cmd,
        cmd_len as ::core::ffi::c_int,
        z_args,
        ::core::ptr::null_mut::<zval>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray__hosts(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    ra = redis_array_get_no_args(execute_data, return_value);
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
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
    while i < (*ra).count {
        add_next_index_stringl(
            return_value,
            &raw mut (**(*ra).hosts.offset(i as isize)).val as *mut ::core::ffi::c_char,
            (**(*ra).hosts.offset(i as isize)).len,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray__target(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key_len: size_t = 0;
    let mut redis_inst: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut i: ::core::ffi::c_int = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 3160140712158701372;
            } else {
                current_block_41 = 5601891728916014340;
            }
        } else {
            current_block_41 = 5601891728916014340;
        }
        match current_block_41 {
            3160140712158701372 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut key,
                    &raw mut key_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    redis_inst = ra_find_node(ra, key, key_len as ::core::ffi::c_int, &raw mut i);
    if php_zend_type_core::ptr_is_present(redis_inst.is_null()) {
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut (**(*ra).hosts.offset(i as isize)).val as *mut ::core::ffi::c_char,
            (**(*ra).hosts.offset(i as isize)).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray__instance(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut host: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut z_redis: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 12381812505308290051;
            } else {
                current_block_41 = 26972500619410423;
            }
        } else {
            current_block_41 = 26972500619410423;
        }
        match current_block_41 {
            12381812505308290051 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut host,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    z_redis = ra_find_node_by_name(ra, host);
    if php_zend_type_core::ptr_is_absent(z_redis.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __zv_0: *mut zval = z_redis;
    if !(zval_get_type(__zv_0) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
            let mut _z1: *mut zval = __z_0;
            let mut _z2: *const zval = __zv_0;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        } else {
            let mut _z1_0: *mut zval = __z_0;
            let mut _z2_0: *const zval = __zv_0;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        }
    } else {
        let mut _z1_1: *mut zval = __z_0;
        let mut _z2_1: *const zval = &raw mut (*(*__zv_0).value.ref_0).val;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
        if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv_0 as *mut zval);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray__function(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    ra = redis_array_get_no_args(execute_data, return_value);
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __zv: *mut zval = &raw mut (*ra).z_fun;
    if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
            let mut _z1: *mut zval = __z;
            let mut _z2: *const zval = __zv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        } else {
            let mut _z1_0: *mut zval = __z;
            let mut _z2_0: *const zval = __zv;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        }
    } else {
        let mut _z1_1: *mut zval = __z;
        let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
        if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv as *mut zval);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray__distributor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    ra = redis_array_get_no_args(execute_data, return_value);
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __zv: *mut zval = &raw mut (*ra).z_dist;
    if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
            let mut _z1: *mut zval = __z;
            let mut _z2: *const zval = __zv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        } else {
            let mut _z1_0: *mut zval = __z;
            let mut _z2_0: *const zval = __zv;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        }
    } else {
        let mut _z1_1: *mut zval = __z;
        let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
        if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv as *mut zval);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray__rehash(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut z_cb: zend_fcall_info = _zend_fcall_info {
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
    let mut z_cb_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_46: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_46 = 13678349939556791712;
            } else {
                current_block_46 = 224731115979188411;
            }
        } else {
            current_block_46 = 224731115979188411;
        }
        match current_block_46 {
            13678349939556791712 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_func(
                    _arg,
                    &raw mut z_cb,
                    &raw mut z_cb_cache,
                    0 as ::core::ffi::c_int != 0,
                    &raw mut _error,
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if php_zend_type_core::ptr_is_absent(_error.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_FUNC as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CALLBACK
                        };
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args) {
        ra_rehash(
            ra,
            ::core::ptr::null_mut::<zend_fcall_info>(),
            ::core::ptr::null_mut::<zend_fcall_info_cache>(),
        );
    } else {
        ra_rehash(ra, &raw mut z_cb, &raw mut z_cb_cache);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray__continuum(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    ra = redis_array_get_no_args(execute_data, return_value);
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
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
    if php_zend_type_core::ptr_is_present((*ra).continuum.is_null()) {
        i = 0 as ::core::ffi::c_int;
        while (i as size_t) < (*(*ra).continuum).nb_points {
            let mut __arr_0: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_0: *mut zval = &raw mut z_ret;
            (*__z_0).value.arr = __arr_0 as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_long(
                &raw mut z_ret,
                b"index\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*(*ra).continuum).points.offset(i as isize)).index as zend_long,
            );
            add_assoc_long(
                &raw mut z_ret,
                b"value\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*(*ra).continuum).points.offset(i as isize)).value as zend_long,
            );
            add_next_index_zval(return_value, &raw mut z_ret);
            i += 1;
        }
    }
}
unsafe extern "C" fn multihost_distribute_call(
    mut ra: *mut RedisArray,
    mut return_value: *mut zval,
    mut z_fun: *mut zval,
    mut argc: ::core::ffi::c_int,
    mut argv: *mut zval,
) {
    let mut z_tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_int = 0;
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
    while i < (*ra).count {
        _call_user_function_impl(
            (*ra).redis.offset(i as isize) as *mut zval,
            z_fun,
            &raw mut z_tmp,
            argc as uint32_t,
            argv as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
        add_assoc_zval_ex(
            return_value,
            &raw mut (**(*ra).hosts.offset(i as isize)).val as *mut ::core::ffi::c_char,
            (**(*ra).hosts.offset(i as isize)).len,
            &raw mut z_tmp,
        );
        i += 1;
    }
}
unsafe extern "C" fn multihost_distribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut method_name: *const ::core::ffi::c_char,
) {
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    ra = redis_array_get_no_args(execute_data, return_value);
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = method_name;
    let mut __z: *mut zval = &raw mut z_fun;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    multihost_distribute_call(
        ra,
        return_value,
        &raw mut z_fun,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<zval>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun);
}
unsafe extern "C" fn multihost_distribute_flush(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut method_name: *const ::core::ffi::c_char,
) {
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut async_0: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 1345366029464561491;
            } else {
                current_block_42 = 224731115979188411;
            }
        } else {
            current_block_42 = 224731115979188411;
        }
        match current_block_42 {
            1345366029464561491 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_bool(
                    _arg,
                    &raw mut async_0,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_BOOL as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _s: *const ::core::ffi::c_char = method_name;
    let mut __z_0: *mut zval = &raw mut z_fun;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    z_args[0 as ::core::ffi::c_int as usize].u1.type_info = (if async_0
        as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    multihost_distribute_call(
        ra,
        return_value,
        &raw mut z_fun,
        1 as ::core::ffi::c_int,
        &raw mut z_args as *mut zval,
    );
    zval_ptr_dtor_nogc(&raw mut z_fun);
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_info(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    multihost_distribute(
        execute_data,
        return_value,
        b"INFO\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_ping(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    multihost_distribute(
        execute_data,
        return_value,
        b"PING\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_flushdb(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    multihost_distribute_flush(
        execute_data,
        return_value,
        b"FLUSHDB\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_flushall(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    multihost_distribute_flush(
        execute_data,
        return_value,
        b"FLUSHALL\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_save(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    multihost_distribute(
        execute_data,
        return_value,
        b"SAVE\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_bgsave(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    multihost_distribute(
        execute_data,
        return_value,
        b"BGSAVE\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_keys(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pattern_len: size_t = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 1434579379687443766;
            } else {
                current_block_41 = 12147880666119273379;
            }
        } else {
            current_block_41 = 12147880666119273379;
        }
        match current_block_41 {
            1434579379687443766 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut pattern,
                    &raw mut pattern_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = &raw mut z_fun;
    let mut __s: *mut zend_string = zend_string_init(
        b"KEYS\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_1: *mut zval = &raw mut z_args as *mut zval;
    let mut __s_0: *mut zend_string = zend_string_init(
        pattern,
        pattern_len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    multihost_distribute_call(
        ra,
        return_value,
        &raw mut z_fun,
        1 as ::core::ffi::c_int,
        &raw mut z_args as *mut zval,
    );
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(&raw mut z_fun);
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_getOption(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut opt: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 12381812505308290051;
            } else {
                current_block_41 = 26972500619410423;
            }
        } else {
            current_block_41 = 26972500619410423;
        }
        match current_block_41 {
            12381812505308290051 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut opt,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = &raw mut z_fun;
    let mut __s: *mut zend_string = zend_string_init(
        b"getOption\0" as *const u8 as *const ::core::ffi::c_char,
        9 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_1: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_1).value.lval = opt;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    multihost_distribute_call(
        ra,
        return_value,
        &raw mut z_fun,
        1 as ::core::ffi::c_int,
        &raw mut z_args as *mut zval,
    );
    zval_ptr_dtor_nogc(&raw mut z_fun);
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_setOption(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut opt: zend_long = 0;
    let mut val_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut val_len: size_t = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 3736434875406665187;
            } else {
                current_block_70 = 5601891728916014340;
            }
        } else {
            current_block_70 = 5601891728916014340;
        }
        match current_block_70 {
            3736434875406665187 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut opt,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_70 = 3736434875406665187;
                        } else {
                            current_block_70 = 3689906465960840878;
                        }
                    } else {
                        current_block_70 = 3689906465960840878;
                    }
                    match current_block_70 {
                        3736434875406665187 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut val_str,
                                &raw mut val_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_1: *mut zval = &raw mut z_fun;
    let mut __s: *mut zend_string = zend_string_init(
        b"setOption\0" as *const u8 as *const ::core::ffi::c_char,
        9 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_1).value.str_0 = __s as *mut zend_string;
    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_2: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_2).value.lval = opt;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    let mut __z_3: *mut zval = (&raw mut z_args as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s_0: *mut zend_string = zend_string_init(
        val_str,
        val_len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_3).value.str_0 = __s_0 as *mut zend_string;
    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
    multihost_distribute_call(
        ra,
        return_value,
        &raw mut z_fun,
        2 as ::core::ffi::c_int,
        &raw mut z_args as *mut zval,
    );
    zval_ptr_dtor_nogc(
        (&raw mut z_args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_nogc(&raw mut z_fun);
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_select(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut opt: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 12381812505308290051;
            } else {
                current_block_41 = 26972500619410423;
            }
        } else {
            current_block_41 = 26972500619410423;
        }
        match current_block_41 {
            12381812505308290051 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut opt,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = &raw mut z_fun;
    let mut __s: *mut zend_string = zend_string_init(
        b"select\0" as *const u8 as *const ::core::ffi::c_char,
        6 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_1: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_1).value.lval = opt;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    multihost_distribute_call(
        ra,
        return_value,
        &raw mut z_fun,
        1 as ::core::ffi::c_int,
        &raw mut z_args as *mut zval,
    );
    zval_ptr_dtor_nogc(&raw mut z_fun);
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_mget(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut z_keys: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_cur: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_tmp_array: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_arg: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut argv: *mut *mut zval = ::core::ptr::null_mut::<*mut zval>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut pos: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut argc: ::core::ffi::c_int = 0;
    let mut argc_each: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
    let mut h_keys: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(ra.is_null()) && php_zend_type_core::ptr_is_present((*ra).z_multi_exec.is_null()) {
        let mut i_0: ::core::ffi::c_int = 0;
        let mut num_varargs: ::core::ffi::c_int = 0;
        let mut varargs: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut z_arg_array: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut _min_num_args: uint32_t = 0 as uint32_t;
        let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
        let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
        let mut _i: uint32_t = 0 as uint32_t;
        let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
        let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
        let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
        let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
        if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
            }
            _error_code = ZPP_ERROR_FAILURE;
        } else {
            _real_arg = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            let mut _num_varargs: uint32_t = _num_args
                .wrapping_sub(_i)
                .wrapping_sub(0 as uint32_t);
            if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                varargs = _real_arg.offset(1 as ::core::ffi::c_int as isize);
                num_varargs = _num_varargs as ::core::ffi::c_int;
                _i = _i.wrapping_add(_num_varargs);
                _real_arg = _real_arg.offset(_num_varargs as isize);
            } else {
                varargs = ::core::ptr::null_mut::<zval>();
                num_varargs = 0 as ::core::ffi::c_int;
            }
            if ((*execute_data).This.u1.type_info
                & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                _error_code = ZPP_ERROR_UNEXPECTED_EXTRA_NAMED;
            }
        }
        if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameter_error(
                    _error_code,
                    _i,
                    _error,
                    _expected_type,
                    _arg,
                );
            }
            (*return_value).u1.type_info = 2 as uint32_t;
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
        let mut __z: *mut zval = &raw mut z_arg_array;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        i_0 = 0 as ::core::ffi::c_int;
        while i_0 < num_varargs {
            let mut z_tmp: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __z_0: *mut zval = &raw mut z_tmp;
            let mut __zv: *mut zval = varargs.offset(i_0 as isize) as *mut zval;
            if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                    let mut _z1: *mut zval = __z_0;
                    let mut _z2: *const zval = __zv;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                } else {
                    let mut _z1_0: *mut zval = __z_0;
                    let mut _z2_0: *const zval = __zv;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                }
            } else {
                let mut _z1_1: *mut zval = __z_0;
                let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
                let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                (*_z1_1).value.counted = _gc_1;
                (*_z1_1).u1.type_info = _t_1;
                if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_1).gc);
                }
                if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                    zval_ptr_dtor(__zv as *mut zval);
                }
            }
            add_next_index_zval(&raw mut z_arg_array, &raw mut z_tmp);
            i_0 += 1;
        }
        ra_forward_call(
            execute_data,
            return_value,
            ra,
            b"MGET\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            &raw mut z_arg_array,
            ::core::ptr::null_mut::<zval>(),
        );
        zval_ptr_dtor_nogc(&raw mut z_arg_array);
        return;
    }
    let _flags_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args_0: uint32_t = 1 as uint32_t;
    let mut _max_num_args_0: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args_0: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i_0: uint32_t = 0 as uint32_t;
    let mut _real_arg_0: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg_0: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type_0: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy_0: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional_0: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code_0: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_137: u64;
    if (_num_args_0 < _min_num_args_0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args_0 > _max_num_args_0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        if php_zend_type_core::flags_are_clear(_flags_0, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args_0, _max_num_args_0);
        }
        _error_code_0 = ZPP_ERROR_FAILURE;
    } else {
        _real_arg_0 = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i_0 = _i_0.wrapping_add(1);
        if _optional_0 {
            if (_i_0 > _num_args_0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_137 = 355541881813056170;
            } else {
                current_block_137 = 6478348674394853609;
            }
        } else {
            current_block_137 = 6478348674394853609;
        }
        match current_block_137 {
            355541881813056170 => {}
            _ => {
                _real_arg_0 = _real_arg_0.offset(1);
                _arg_0 = _real_arg_0;
                if !zend_parse_arg_array(
                    _arg_0,
                    &raw mut z_keys,
                    0 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type_0 = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code_0 = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code_0 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags_0, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(
                _error_code_0,
                _i_0,
                _error_0,
                _expected_type_0,
                _arg_0,
            );
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    h_keys = (*z_keys).value.arr as *mut HashTable;
    argc = zend_hash_num_elements(h_keys) as ::core::ffi::c_int;
    if argc == 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    argv = _ecalloc(argc as size_t, ::core::mem::size_of::<*mut zval>() as size_t)
        as *mut *mut zval;
    pos = _ecalloc(
        argc as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    ) as *mut ::core::ffi::c_int;
    argc_each = _ecalloc(
        (*ra).count as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    ) as *mut ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    let mut __ht: *const HashTable = h_keys;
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
    loop {
        if !(php_zend_type_core::value_is_positive(_count)) {
            current_block = 13193481930143188038;
            break;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            data = _z;
            let mut key_len: ::core::ffi::c_uint = 0;
            let mut kbuf: [::core::ffi::c_char; 40] = [0; 40];
            let mut key_lookup: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            if (zval_get_type(data) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                data = &raw mut (*(*data).value.ref_0).val as *mut zval;
            }
            if zval_get_type(data) as ::core::ffi::c_int == IS_STRING {
                key_len = (*(*data).value.str_0).len as ::core::ffi::c_uint;
                key_lookup = &raw mut (*(*data).value.str_0).val
                    as *mut ::core::ffi::c_char;
            } else if zval_get_type(data) as ::core::ffi::c_int == IS_LONG {
                key_len = ap_php_snprintf(
                    &raw mut kbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t,
                    b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                    (*data).value.lval,
                ) as ::core::ffi::c_uint;
                key_lookup = &raw mut kbuf as *mut ::core::ffi::c_char;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_ERROR,
                    b"MGET: all keys must be strings or longs\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                current_block = 13410162588723110868;
                break;
            }
            if ra_find_node(
                    ra,
                    key_lookup,
                    key_len as ::core::ffi::c_int,
                    pos.offset(i as isize) as *mut ::core::ffi::c_int,
                )
                .is_null()
            {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                current_block = 13410162588723110868;
                break;
            } else {
                let ref mut fresh6 = *argc_each.offset(*pos.offset(i as isize) as isize);
                *fresh6 += 1;
                let fresh7 = i;
                i = i + 1;
                let ref mut fresh8 = *argv.offset(fresh7 as isize);
                *fresh8 = data;
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    match current_block {
        13193481930143188038 => {
            let mut __arr_1: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_2: *mut zval = &raw mut z_tmp_array;
            (*__z_2).value.arr = __arr_1 as *mut zend_array;
            (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
            let mut __z_3: *mut zval = &raw mut z_fun;
            let mut __s: *mut zend_string = zend_string_init(
                b"MGET\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_3).value.str_0 = __s as *mut zend_string;
            (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
            n = 0 as ::core::ffi::c_int;
            loop {
                if !(n < (*ra).count) {
                    current_block = 6837155546206671799;
                    break;
                }
                if !(*argc_each.offset(n as isize) == 0) {
                    let mut __arr_2: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z_4: *mut zval = &raw mut z_arg;
                    (*__z_4).value.arr = __arr_2 as *mut zend_array;
                    (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
                    i = 0 as ::core::ffi::c_int;
                    while i < argc {
                        if *pos.offset(i as isize) == n {
                            let mut __z_5: *mut zval = &raw mut z_ret;
                            let mut __zv_1: *mut zval = *argv.offset(i as isize);
                            if !(zval_get_type(__zv_1) as ::core::ffi::c_int
                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                if 1 as ::core::ffi::c_int != 0
                                    && 0 as ::core::ffi::c_int == 0
                                {
                                    let mut _z1_2: *mut zval = __z_5;
                                    let mut _z2_2: *const zval = __zv_1;
                                    let mut _gc_2: *mut zend_refcounted = (*_z2_2)
                                        .value
                                        .counted;
                                    let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                                    (*_z1_2).value.counted = _gc_2;
                                    (*_z1_2).u1.type_info = _t_2;
                                    if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
                                        zend_gc_addref(&raw mut (*_gc_2).gc);
                                    }
                                } else {
                                    let mut _z1_3: *mut zval = __z_5;
                                    let mut _z2_3: *const zval = __zv_1;
                                    let mut _gc_3: *mut zend_refcounted = (*_z2_3)
                                        .value
                                        .counted;
                                    let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
                                    (*_z1_3).value.counted = _gc_3;
                                    (*_z1_3).u1.type_info = _t_3;
                                }
                            } else {
                                let mut _z1_4: *mut zval = __z_5;
                                let mut _z2_4: *const zval = &raw mut (*(*__zv_1)
                                    .value
                                    .ref_0)
                                    .val;
                                let mut _gc_4: *mut zend_refcounted = (*_z2_4)
                                    .value
                                    .counted;
                                let mut _t_4: uint32_t = (*_z2_4).u1.type_info;
                                (*_z1_4).value.counted = _gc_4;
                                (*_z1_4).u1.type_info = _t_4;
                                if php_zend_type_core::flags_any_set(_t_4, Z_TYPE_FLAGS_MASK as uint32_t) {
                                    zend_gc_addref(&raw mut (*_gc_4).gc);
                                }
                                if 0 as ::core::ffi::c_int != 0
                                    || 1 as ::core::ffi::c_int == 0
                                {
                                    zval_ptr_dtor(__zv_1 as *mut zval);
                                }
                            }
                            add_next_index_zval(&raw mut z_arg, &raw mut z_ret);
                        }
                        i += 1;
                    }
                    _call_user_function_impl(
                        (*ra).redis.offset(n as isize) as *mut zval,
                        &raw mut z_fun,
                        &raw mut z_ret,
                        1 as uint32_t,
                        &raw mut z_arg,
                        ::core::ptr::null_mut::<HashTable>(),
                    );
                    zval_ptr_dtor_nogc(&raw mut z_arg);
                    if zval_get_type(&raw mut z_ret) as ::core::ffi::c_int != IS_ARRAY {
                        zval_ptr_dtor_nogc(&raw mut z_ret);
                        zval_ptr_dtor_nogc(&raw mut z_tmp_array);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        current_block = 13410162588723110868;
                        break;
                    } else {
                        i = 0 as ::core::ffi::c_int;
                        j = 0 as ::core::ffi::c_int;
                        while i < argc {
                            if !(*pos.offset(i as isize) != n
                                || {
                                    let fresh9 = j;
                                    j = j + 1;
                                    z_cur = zend_hash_index_find(
                                        z_ret.value.arr,
                                        fresh9 as zend_ulong,
                                    ) as *mut zval;
                                    php_zend_type_core::ptr_is_absent(z_cur.is_null())
                                })
                            {
                                let mut __z_6: *mut zval = &raw mut z_arg;
                                let mut __zv_2: *mut zval = z_cur;
                                if !(zval_get_type(__zv_2) as ::core::ffi::c_int
                                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    if 1 as ::core::ffi::c_int != 0
                                        && 0 as ::core::ffi::c_int == 0
                                    {
                                        let mut _z1_5: *mut zval = __z_6;
                                        let mut _z2_5: *const zval = __zv_2;
                                        let mut _gc_5: *mut zend_refcounted = (*_z2_5)
                                            .value
                                            .counted;
                                        let mut _t_5: uint32_t = (*_z2_5).u1.type_info;
                                        (*_z1_5).value.counted = _gc_5;
                                        (*_z1_5).u1.type_info = _t_5;
                                        if php_zend_type_core::flags_any_set(_t_5, Z_TYPE_FLAGS_MASK as uint32_t) {
                                            zend_gc_addref(&raw mut (*_gc_5).gc);
                                        }
                                    } else {
                                        let mut _z1_6: *mut zval = __z_6;
                                        let mut _z2_6: *const zval = __zv_2;
                                        let mut _gc_6: *mut zend_refcounted = (*_z2_6)
                                            .value
                                            .counted;
                                        let mut _t_6: uint32_t = (*_z2_6).u1.type_info;
                                        (*_z1_6).value.counted = _gc_6;
                                        (*_z1_6).u1.type_info = _t_6;
                                    }
                                } else {
                                    let mut _z1_7: *mut zval = __z_6;
                                    let mut _z2_7: *const zval = &raw mut (*(*__zv_2)
                                        .value
                                        .ref_0)
                                        .val;
                                    let mut _gc_7: *mut zend_refcounted = (*_z2_7)
                                        .value
                                        .counted;
                                    let mut _t_7: uint32_t = (*_z2_7).u1.type_info;
                                    (*_z1_7).value.counted = _gc_7;
                                    (*_z1_7).u1.type_info = _t_7;
                                    if php_zend_type_core::flags_any_set(_t_7, Z_TYPE_FLAGS_MASK as uint32_t) {
                                        zend_gc_addref(&raw mut (*_gc_7).gc);
                                    }
                                    if 0 as ::core::ffi::c_int != 0
                                        || 1 as ::core::ffi::c_int == 0
                                    {
                                        zval_ptr_dtor(__zv_2 as *mut zval);
                                    }
                                }
                                add_index_zval(
                                    &raw mut z_tmp_array,
                                    i as zend_ulong,
                                    &raw mut z_arg,
                                );
                            }
                            i += 1;
                        }
                        zval_ptr_dtor_nogc(&raw mut z_ret);
                    }
                }
                n += 1;
            }
            match current_block {
                13410162588723110868 => {}
                _ => {
                    zval_ptr_dtor_nogc(&raw mut z_fun);
                    let mut __arr_3: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z_7: *mut zval = return_value;
                    (*__z_7).value.arr = __arr_3 as *mut zend_array;
                    (*__z_7).u1.type_info = IS_ARRAY_EX as uint32_t;
                    i = 0 as ::core::ffi::c_int;
                    while i < argc {
                        z_cur = zend_hash_index_find(
                            z_tmp_array.value.arr,
                            i as zend_ulong,
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_present(z_cur.is_null()) {
                            let mut __z_8: *mut zval = &raw mut z_arg;
                            let mut __zv_3: *mut zval = z_cur;
                            if !(zval_get_type(__zv_3) as ::core::ffi::c_int
                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                if 1 as ::core::ffi::c_int != 0
                                    && 0 as ::core::ffi::c_int == 0
                                {
                                    let mut _z1_8: *mut zval = __z_8;
                                    let mut _z2_8: *const zval = __zv_3;
                                    let mut _gc_8: *mut zend_refcounted = (*_z2_8)
                                        .value
                                        .counted;
                                    let mut _t_8: uint32_t = (*_z2_8).u1.type_info;
                                    (*_z1_8).value.counted = _gc_8;
                                    (*_z1_8).u1.type_info = _t_8;
                                    if php_zend_type_core::flags_any_set(_t_8, Z_TYPE_FLAGS_MASK as uint32_t) {
                                        zend_gc_addref(&raw mut (*_gc_8).gc);
                                    }
                                } else {
                                    let mut _z1_9: *mut zval = __z_8;
                                    let mut _z2_9: *const zval = __zv_3;
                                    let mut _gc_9: *mut zend_refcounted = (*_z2_9)
                                        .value
                                        .counted;
                                    let mut _t_9: uint32_t = (*_z2_9).u1.type_info;
                                    (*_z1_9).value.counted = _gc_9;
                                    (*_z1_9).u1.type_info = _t_9;
                                }
                            } else {
                                let mut _z1_10: *mut zval = __z_8;
                                let mut _z2_10: *const zval = &raw mut (*(*__zv_3)
                                    .value
                                    .ref_0)
                                    .val;
                                let mut _gc_10: *mut zend_refcounted = (*_z2_10)
                                    .value
                                    .counted;
                                let mut _t_10: uint32_t = (*_z2_10).u1.type_info;
                                (*_z1_10).value.counted = _gc_10;
                                (*_z1_10).u1.type_info = _t_10;
                                if php_zend_type_core::flags_any_set(_t_10, Z_TYPE_FLAGS_MASK as uint32_t) {
                                    zend_gc_addref(&raw mut (*_gc_10).gc);
                                }
                                if 0 as ::core::ffi::c_int != 0
                                    || 1 as ::core::ffi::c_int == 0
                                {
                                    zval_ptr_dtor(__zv_3 as *mut zval);
                                }
                            }
                            add_next_index_zval(return_value, &raw mut z_arg);
                        }
                        i += 1;
                    }
                    zval_ptr_dtor_nogc(&raw mut z_tmp_array);
                }
            }
        }
        _ => {}
    }
    _efree(argv as *mut ::core::ffi::c_void);
    _efree(pos as *mut ::core::ffi::c_void);
    _efree(argc_each as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_mset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut z_keys: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_argarray: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut argv: *mut *mut zval = ::core::ptr::null_mut::<*mut zval>();
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut n: ::core::ffi::c_int = 0;
    let mut pos: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut argc: ::core::ffi::c_int = 0;
    let mut argc_each: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
    let mut key_len: ::core::ffi::c_int = 0;
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut h_keys: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut kbuf: [::core::ffi::c_char; 40] = [0; 40];
    let mut keys: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
    let mut zkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut idx: zend_ulong = 0;
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(ra.is_null()) && php_zend_type_core::ptr_is_present((*ra).z_multi_exec.is_null()) {
        let mut i_0: ::core::ffi::c_int = 0;
        let mut num_varargs: ::core::ffi::c_int = 0;
        let mut varargs: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut z_arg_array: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut _min_num_args: uint32_t = 0 as uint32_t;
        let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
        let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
        let mut _i: uint32_t = 0 as uint32_t;
        let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
        let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
        let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
        let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
        if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
            }
            _error_code = ZPP_ERROR_FAILURE;
        } else {
            _real_arg = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            let mut _num_varargs: uint32_t = _num_args
                .wrapping_sub(_i)
                .wrapping_sub(0 as uint32_t);
            if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                varargs = _real_arg.offset(1 as ::core::ffi::c_int as isize);
                num_varargs = _num_varargs as ::core::ffi::c_int;
                _i = _i.wrapping_add(_num_varargs);
                _real_arg = _real_arg.offset(_num_varargs as isize);
            } else {
                varargs = ::core::ptr::null_mut::<zval>();
                num_varargs = 0 as ::core::ffi::c_int;
            }
            if ((*execute_data).This.u1.type_info
                & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                _error_code = ZPP_ERROR_UNEXPECTED_EXTRA_NAMED;
            }
        }
        if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameter_error(
                    _error_code,
                    _i,
                    _error,
                    _expected_type,
                    _arg,
                );
            }
            (*return_value).u1.type_info = 2 as uint32_t;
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
        let mut __z: *mut zval = &raw mut z_arg_array;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        i_0 = 0 as ::core::ffi::c_int;
        while i_0 < num_varargs {
            let mut z_tmp: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __z_0: *mut zval = &raw mut z_tmp;
            let mut __zv: *mut zval = varargs.offset(i_0 as isize) as *mut zval;
            if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                    let mut _z1: *mut zval = __z_0;
                    let mut _z2: *const zval = __zv;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                } else {
                    let mut _z1_0: *mut zval = __z_0;
                    let mut _z2_0: *const zval = __zv;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                }
            } else {
                let mut _z1_1: *mut zval = __z_0;
                let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
                let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                (*_z1_1).value.counted = _gc_1;
                (*_z1_1).u1.type_info = _t_1;
                if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_1).gc);
                }
                if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                    zval_ptr_dtor(__zv as *mut zval);
                }
            }
            add_next_index_zval(&raw mut z_arg_array, &raw mut z_tmp);
            i_0 += 1;
        }
        ra_forward_call(
            execute_data,
            return_value,
            ra,
            b"MSET\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            &raw mut z_arg_array,
            ::core::ptr::null_mut::<zval>(),
        );
        zval_ptr_dtor_nogc(&raw mut z_arg_array);
        return;
    }
    let _flags_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args_0: uint32_t = 1 as uint32_t;
    let mut _max_num_args_0: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args_0: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i_0: uint32_t = 0 as uint32_t;
    let mut _real_arg_0: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg_0: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type_0: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy_0: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional_0: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code_0: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_137: u64;
    if (_num_args_0 < _min_num_args_0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args_0 > _max_num_args_0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        if php_zend_type_core::flags_are_clear(_flags_0, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args_0, _max_num_args_0);
        }
        _error_code_0 = ZPP_ERROR_FAILURE;
    } else {
        _real_arg_0 = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i_0 = _i_0.wrapping_add(1);
        if _optional_0 {
            if (_i_0 > _num_args_0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_137 = 13174377073168946860;
            } else {
                current_block_137 = 8602574157404971894;
            }
        } else {
            current_block_137 = 8602574157404971894;
        }
        match current_block_137 {
            13174377073168946860 => {}
            _ => {
                _real_arg_0 = _real_arg_0.offset(1);
                _arg_0 = _real_arg_0;
                if !zend_parse_arg_array(
                    _arg_0,
                    &raw mut z_keys,
                    0 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type_0 = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code_0 = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code_0 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags_0, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(
                _error_code_0,
                _i_0,
                _error_0,
                _expected_type_0,
                _arg_0,
            );
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    h_keys = (*z_keys).value.arr as *mut HashTable;
    argc = zend_hash_num_elements(h_keys) as ::core::ffi::c_int;
    if argc == 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    argv = _ecalloc(argc as size_t, ::core::mem::size_of::<*mut zval>() as size_t)
        as *mut *mut zval;
    pos = _ecalloc(
        argc as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    ) as *mut ::core::ffi::c_int;
    keys = _ecalloc(argc as size_t, ::core::mem::size_of::<*mut zend_string>() as size_t)
        as *mut *mut zend_string;
    argc_each = _ecalloc(
        (*ra).count as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    ) as *mut ::core::ffi::c_int;
    let mut __ht: *const HashTable = h_keys;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut __z_2: *mut zval = ((*__ht).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while php_zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z_2;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z_2 = __z_2.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z_2 as *mut Bucket;
            __z_2 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            idx = __h;
            zkey = __key;
            data = _z;
            if php_zend_type_core::ptr_is_present(zkey.is_null()) {
                key_len = (*zkey).len as ::core::ffi::c_int;
                key = &raw mut (*zkey).val as *mut ::core::ffi::c_char;
            } else {
                key_len = ap_php_snprintf(
                    &raw mut kbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t,
                    b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                    idx,
                );
                key = &raw mut kbuf as *mut ::core::ffi::c_char;
            }
            if ra_find_node(
                    ra,
                    key,
                    key_len,
                    pos.offset(i as isize) as *mut ::core::ffi::c_int,
                )
                .is_null()
            {
                n = 0 as ::core::ffi::c_int;
                while n < i {
                    zend_string_release(*keys.offset(n as isize) as *mut zend_string);
                    n += 1;
                }
                _efree(keys as *mut ::core::ffi::c_void);
                _efree(argv as *mut ::core::ffi::c_void);
                _efree(pos as *mut ::core::ffi::c_void);
                _efree(argc_each as *mut ::core::ffi::c_void);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            let ref mut fresh3 = *argc_each.offset(*pos.offset(i as isize) as isize);
            *fresh3 += 1;
            let ref mut fresh4 = *keys.offset(i as isize);
            *fresh4 = (if php_zend_type_core::ptr_is_present(zkey.is_null()) {
                zend_string_copy(zkey as *mut zend_string)
            } else {
                zend_string_init(key, key_len as size_t, 0 as ::core::ffi::c_int != 0)
            }) as *mut zend_string;
            let ref mut fresh5 = *argv.offset(i as isize);
            *fresh5 = data;
            i += 1;
        }
        _count = _count.wrapping_sub(1);
    }
    let mut __z_3: *mut zval = &raw mut z_fun;
    let mut __s: *mut zend_string = zend_string_init(
        b"MSET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_3).value.str_0 = __s as *mut zend_string;
    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
    n = 0 as ::core::ffi::c_int;
    while n < (*ra).count {
        if !(*argc_each.offset(n as isize) == 0) {
            let mut found: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut __arr_1: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_4: *mut zval = &raw mut z_argarray;
            (*__z_4).value.arr = __arr_1 as *mut zend_array;
            (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
            i = 0 as ::core::ffi::c_int;
            while i < argc {
                if !(*pos.offset(i as isize) != n) {
                    if (*argv.offset(i as isize)).is_null() {
                        z_ret.u1.type_info = IS_NULL as uint32_t;
                    } else {
                        let mut __z_5: *mut zval = &raw mut z_ret;
                        let mut __zv_1: *mut zval = *argv.offset(i as isize);
                        if !(zval_get_type(__zv_1) as ::core::ffi::c_int
                            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            if 1 as ::core::ffi::c_int != 0
                                && 0 as ::core::ffi::c_int == 0
                            {
                                let mut _z1_2: *mut zval = __z_5;
                                let mut _z2_2: *const zval = __zv_1;
                                let mut _gc_2: *mut zend_refcounted = (*_z2_2)
                                    .value
                                    .counted;
                                let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                                (*_z1_2).value.counted = _gc_2;
                                (*_z1_2).u1.type_info = _t_2;
                                if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
                                    zend_gc_addref(&raw mut (*_gc_2).gc);
                                }
                            } else {
                                let mut _z1_3: *mut zval = __z_5;
                                let mut _z2_3: *const zval = __zv_1;
                                let mut _gc_3: *mut zend_refcounted = (*_z2_3)
                                    .value
                                    .counted;
                                let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
                                (*_z1_3).value.counted = _gc_3;
                                (*_z1_3).u1.type_info = _t_3;
                            }
                        } else {
                            let mut _z1_4: *mut zval = __z_5;
                            let mut _z2_4: *const zval = &raw mut (*(*__zv_1)
                                .value
                                .ref_0)
                                .val;
                            let mut _gc_4: *mut zend_refcounted = (*_z2_4).value.counted;
                            let mut _t_4: uint32_t = (*_z2_4).u1.type_info;
                            (*_z1_4).value.counted = _gc_4;
                            (*_z1_4).u1.type_info = _t_4;
                            if php_zend_type_core::flags_any_set(_t_4, Z_TYPE_FLAGS_MASK as uint32_t) {
                                zend_gc_addref(&raw mut (*_gc_4).gc);
                            }
                            if 0 as ::core::ffi::c_int != 0
                                || 1 as ::core::ffi::c_int == 0
                            {
                                zval_ptr_dtor(__zv_1 as *mut zval);
                            }
                        }
                    }
                    add_assoc_zval_ex(
                        &raw mut z_argarray,
                        &raw mut (**keys.offset(i as isize)).val
                            as *mut ::core::ffi::c_char,
                        (**keys.offset(i as isize)).len,
                        &raw mut z_ret,
                    );
                    found += 1;
                }
                i += 1;
            }
            if php_zend_type_core::value_is_zero(found) {
                zval_ptr_dtor_nogc(&raw mut z_argarray);
            } else {
                if (*ra).index {
                    ra_index_multi(
                        (*ra).redis.offset(n as isize) as *mut zval,
                        MULTI as ::core::ffi::c_long,
                    );
                    _call_user_function_impl(
                        (*ra).redis.offset(n as isize) as *mut zval,
                        &raw mut z_fun,
                        &raw mut z_ret,
                        1 as uint32_t,
                        &raw mut z_argarray,
                        ::core::ptr::null_mut::<HashTable>(),
                    );
                    ra_index_keys(
                        &raw mut z_argarray,
                        (*ra).redis.offset(n as isize) as *mut zval,
                    );
                    ra_index_exec(
                        (*ra).redis.offset(n as isize) as *mut zval,
                        ::core::ptr::null_mut::<zval>(),
                        0 as ::core::ffi::c_int,
                    );
                } else {
                    _call_user_function_impl(
                        (*ra).redis.offset(n as isize) as *mut zval,
                        &raw mut z_fun,
                        &raw mut z_ret,
                        1 as uint32_t,
                        &raw mut z_argarray,
                        ::core::ptr::null_mut::<HashTable>(),
                    );
                }
                zval_ptr_dtor_nogc(&raw mut z_argarray);
                zval_ptr_dtor_nogc(&raw mut z_ret);
            }
        }
        n += 1;
    }
    zval_ptr_dtor_nogc(&raw mut z_fun);
    i = 0 as ::core::ffi::c_int;
    while i < argc {
        zend_string_release(*keys.offset(i as isize) as *mut zend_string);
        i += 1;
    }
    _efree(keys as *mut ::core::ffi::c_void);
    _efree(argv as *mut ::core::ffi::c_void);
    _efree(pos as *mut ::core::ffi::c_void);
    _efree(argc_each as *mut ::core::ffi::c_void);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn ra_generic_del(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut kw: *mut ::core::ffi::c_char,
    mut kw_len: ::core::ffi::c_int,
) {
    let mut current_block: u64;
    let mut z_keys: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut argv: *mut *mut zval = ::core::ptr::null_mut::<*mut zval>();
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut pos: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut argc: ::core::ffi::c_int = (*execute_data).This.u2.num_args
        as ::core::ffi::c_int;
    let mut argc_each: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
    let mut free_zkeys: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut h_keys: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut total: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(ra.is_null()) && php_zend_type_core::ptr_is_present((*ra).z_multi_exec.is_null()) {
        let mut i_0: ::core::ffi::c_int = 0;
        let mut num_varargs: ::core::ffi::c_int = 0;
        let mut varargs: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut z_arg_array: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut _min_num_args: uint32_t = 0 as uint32_t;
        let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
        let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
        let mut _i: uint32_t = 0 as uint32_t;
        let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
        let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
        let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
        let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
        if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
            }
            _error_code = ZPP_ERROR_FAILURE;
        } else {
            _real_arg = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            let mut _num_varargs: uint32_t = _num_args
                .wrapping_sub(_i)
                .wrapping_sub(0 as uint32_t);
            if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                varargs = _real_arg.offset(1 as ::core::ffi::c_int as isize);
                num_varargs = _num_varargs as ::core::ffi::c_int;
                _i = _i.wrapping_add(_num_varargs);
                _real_arg = _real_arg.offset(_num_varargs as isize);
            } else {
                varargs = ::core::ptr::null_mut::<zval>();
                num_varargs = 0 as ::core::ffi::c_int;
            }
            if ((*execute_data).This.u1.type_info
                & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                _error_code = ZPP_ERROR_UNEXPECTED_EXTRA_NAMED;
            }
        }
        if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
                zend_wrong_parameter_error(
                    _error_code,
                    _i,
                    _error,
                    _expected_type,
                    _arg,
                );
            }
            (*return_value).u1.type_info = 2 as uint32_t;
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
        let mut __z: *mut zval = &raw mut z_arg_array;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        i_0 = 0 as ::core::ffi::c_int;
        while i_0 < num_varargs {
            let mut z_tmp: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __z_0: *mut zval = &raw mut z_tmp;
            let mut __zv: *mut zval = varargs.offset(i_0 as isize) as *mut zval;
            if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                    let mut _z1: *mut zval = __z_0;
                    let mut _z2: *const zval = __zv;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                } else {
                    let mut _z1_0: *mut zval = __z_0;
                    let mut _z2_0: *const zval = __zv;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                }
            } else {
                let mut _z1_1: *mut zval = __z_0;
                let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
                let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                (*_z1_1).value.counted = _gc_1;
                (*_z1_1).u1.type_info = _t_1;
                if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_1).gc);
                }
                if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                    zval_ptr_dtor(__zv as *mut zval);
                }
            }
            add_next_index_zval(&raw mut z_arg_array, &raw mut z_tmp);
            i_0 += 1;
        }
        ra_forward_call(
            execute_data,
            return_value,
            ra,
            kw,
            kw_len,
            &raw mut z_arg_array,
            ::core::ptr::null_mut::<zval>(),
        );
        zval_ptr_dtor_nogc(&raw mut z_arg_array);
        return;
    }
    z_args = _ecalloc(argc as size_t, ::core::mem::size_of::<zval>() as size_t)
        as *mut zval;
    if zend_get_parameters_array_ex(argc as uint32_t, z_args) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        _efree(z_args as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if argc == 1 as ::core::ffi::c_int
        && zval_get_type(z_args.offset(0 as ::core::ffi::c_int as isize) as *mut zval)
            as ::core::ffi::c_int == IS_ARRAY
    {
        z_keys = *z_args.offset(0 as ::core::ffi::c_int as isize);
    } else {
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_1: *mut zval = &raw mut z_keys;
        (*__z_1).value.arr = __arr_0 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
        i = 0 as ::core::ffi::c_int;
        while i < argc {
            let mut __z_2: *mut zval = &raw mut z_ret;
            let mut __zv_0: *mut zval = z_args.offset(i as isize) as *mut zval;
            if !(zval_get_type(__zv_0) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                    let mut _z1_2: *mut zval = __z_2;
                    let mut _z2_2: *const zval = __zv_0;
                    let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                    let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                    (*_z1_2).value.counted = _gc_2;
                    (*_z1_2).u1.type_info = _t_2;
                    if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc_2).gc);
                    }
                } else {
                    let mut _z1_3: *mut zval = __z_2;
                    let mut _z2_3: *const zval = __zv_0;
                    let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
                    let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
                    (*_z1_3).value.counted = _gc_3;
                    (*_z1_3).u1.type_info = _t_3;
                }
            } else {
                let mut _z1_4: *mut zval = __z_2;
                let mut _z2_4: *const zval = &raw mut (*(*__zv_0).value.ref_0).val;
                let mut _gc_4: *mut zend_refcounted = (*_z2_4).value.counted;
                let mut _t_4: uint32_t = (*_z2_4).u1.type_info;
                (*_z1_4).value.counted = _gc_4;
                (*_z1_4).u1.type_info = _t_4;
                if php_zend_type_core::flags_any_set(_t_4, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_4).gc);
                }
                if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                    zval_ptr_dtor(__zv_0 as *mut zval);
                }
            }
            add_next_index_zval(&raw mut z_keys, &raw mut z_ret);
            i += 1;
        }
        free_zkeys = 1 as ::core::ffi::c_int;
    }
    h_keys = z_keys.value.arr as *mut HashTable;
    argc = zend_hash_num_elements(h_keys) as ::core::ffi::c_int;
    if argc == 0 as ::core::ffi::c_int {
        if php_zend_type_core::value_is_nonzero(free_zkeys) {
            zval_ptr_dtor_nogc(&raw mut z_keys);
        }
        _efree(z_args as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    argv = _ecalloc(argc as size_t, ::core::mem::size_of::<*mut zval>() as size_t)
        as *mut *mut zval;
    pos = _ecalloc(
        argc as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    ) as *mut ::core::ffi::c_int;
    argc_each = _ecalloc(
        (*ra).count as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    ) as *mut ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    let mut __ht: *const HashTable = h_keys;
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
    loop {
        if !(php_zend_type_core::value_is_positive(_count)) {
            current_block = 6538935128550440286;
            break;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            data = _z;
            if zval_get_type(data) as ::core::ffi::c_int != IS_STRING {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_ERROR,
                    b"DEL: all keys must be string.\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                current_block = 13411647299234210149;
                break;
            } else if ra_find_node(
                    ra,
                    &raw mut (*(*data).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*data).value.str_0).len as ::core::ffi::c_int,
                    pos.offset(i as isize) as *mut ::core::ffi::c_int,
                )
                .is_null()
            {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                current_block = 13411647299234210149;
                break;
            } else {
                let ref mut fresh0 = *argc_each.offset(*pos.offset(i as isize) as isize);
                *fresh0 += 1;
                let fresh1 = i;
                i = i + 1;
                let ref mut fresh2 = *argv.offset(fresh1 as isize);
                *fresh2 = data;
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    match current_block {
        6538935128550440286 => {
            let mut __z_3: *mut zval = &raw mut z_fun;
            let mut __s: *mut zend_string = zend_string_init(
                kw,
                kw_len as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_3).value.str_0 = __s as *mut zend_string;
            (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
            n = 0 as ::core::ffi::c_int;
            loop {
                if !(n < (*ra).count) {
                    current_block = 11591941514213818729;
                    break;
                }
                if !(*argc_each.offset(n as isize) == 0) {
                    let mut found: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    let mut z_argarray: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut __arr_1: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z_4: *mut zval = &raw mut z_argarray;
                    (*__z_4).value.arr = __arr_1 as *mut zend_array;
                    (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
                    i = 0 as ::core::ffi::c_int;
                    while i < argc {
                        if *pos.offset(i as isize) == n {
                            let mut __z_5: *mut zval = &raw mut z_ret;
                            let mut __zv_1: *mut zval = *argv.offset(i as isize);
                            if !(zval_get_type(__zv_1) as ::core::ffi::c_int
                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                if 1 as ::core::ffi::c_int != 0
                                    && 0 as ::core::ffi::c_int == 0
                                {
                                    let mut _z1_5: *mut zval = __z_5;
                                    let mut _z2_5: *const zval = __zv_1;
                                    let mut _gc_5: *mut zend_refcounted = (*_z2_5)
                                        .value
                                        .counted;
                                    let mut _t_5: uint32_t = (*_z2_5).u1.type_info;
                                    (*_z1_5).value.counted = _gc_5;
                                    (*_z1_5).u1.type_info = _t_5;
                                    if php_zend_type_core::flags_any_set(_t_5, Z_TYPE_FLAGS_MASK as uint32_t) {
                                        zend_gc_addref(&raw mut (*_gc_5).gc);
                                    }
                                } else {
                                    let mut _z1_6: *mut zval = __z_5;
                                    let mut _z2_6: *const zval = __zv_1;
                                    let mut _gc_6: *mut zend_refcounted = (*_z2_6)
                                        .value
                                        .counted;
                                    let mut _t_6: uint32_t = (*_z2_6).u1.type_info;
                                    (*_z1_6).value.counted = _gc_6;
                                    (*_z1_6).u1.type_info = _t_6;
                                }
                            } else {
                                let mut _z1_7: *mut zval = __z_5;
                                let mut _z2_7: *const zval = &raw mut (*(*__zv_1)
                                    .value
                                    .ref_0)
                                    .val;
                                let mut _gc_7: *mut zend_refcounted = (*_z2_7)
                                    .value
                                    .counted;
                                let mut _t_7: uint32_t = (*_z2_7).u1.type_info;
                                (*_z1_7).value.counted = _gc_7;
                                (*_z1_7).u1.type_info = _t_7;
                                if php_zend_type_core::flags_any_set(_t_7, Z_TYPE_FLAGS_MASK as uint32_t) {
                                    zend_gc_addref(&raw mut (*_gc_7).gc);
                                }
                                if 0 as ::core::ffi::c_int != 0
                                    || 1 as ::core::ffi::c_int == 0
                                {
                                    zval_ptr_dtor(__zv_1 as *mut zval);
                                }
                            }
                            add_next_index_zval(&raw mut z_argarray, &raw mut z_ret);
                            found += 1;
                        }
                        i += 1;
                    }
                    if php_zend_type_core::value_is_zero(found) {
                        zval_ptr_dtor_nogc(&raw mut z_argarray);
                    } else {
                        if (*ra).index {
                            ra_index_multi(
                                (*ra).redis.offset(n as isize) as *mut zval,
                                MULTI as ::core::ffi::c_long,
                            );
                            _call_user_function_impl(
                                (*ra).redis.offset(n as isize) as *mut zval,
                                &raw mut z_fun,
                                &raw mut z_ret,
                                1 as uint32_t,
                                &raw mut z_argarray,
                                ::core::ptr::null_mut::<HashTable>(),
                            );
                            zval_ptr_dtor_nogc(&raw mut z_ret);
                            z_ret.u1.type_info = IS_NULL as uint32_t;
                            ra_index_del(
                                &raw mut z_argarray,
                                (*ra).redis.offset(n as isize) as *mut zval,
                            );
                            ra_index_exec(
                                (*ra).redis.offset(n as isize) as *mut zval,
                                &raw mut z_ret,
                                0 as ::core::ffi::c_int,
                            );
                        } else {
                            _call_user_function_impl(
                                (*ra).redis.offset(n as isize) as *mut zval,
                                &raw mut z_fun,
                                &raw mut z_ret,
                                1 as uint32_t,
                                &raw mut z_argarray,
                                ::core::ptr::null_mut::<HashTable>(),
                            );
                        }
                        zval_ptr_dtor_nogc(&raw mut z_argarray);
                        if zval_get_type(&raw mut z_ret) as ::core::ffi::c_int != IS_LONG
                        {
                            zval_ptr_dtor_nogc(&raw mut z_ret);
                            zval_ptr_dtor_nogc(&raw mut z_fun);
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            current_block = 13411647299234210149;
                            break;
                        } else {
                            total += z_ret.value.lval as ::core::ffi::c_long;
                            zval_ptr_dtor_nogc(&raw mut z_ret);
                        }
                    }
                }
                n += 1;
            }
            match current_block {
                13411647299234210149 => {}
                _ => {
                    zval_ptr_dtor_nogc(&raw mut z_fun);
                    let mut __z_6: *mut zval = return_value;
                    (*__z_6).value.lval = total as zend_long;
                    (*__z_6).u1.type_info = IS_LONG as uint32_t;
                }
            }
        }
        _ => {}
    }
    _efree(argv as *mut ::core::ffi::c_void);
    _efree(pos as *mut ::core::ffi::c_void);
    _efree(argc_each as *mut ::core::ffi::c_void);
    if php_zend_type_core::value_is_nonzero(free_zkeys) {
        zval_ptr_dtor_nogc(&raw mut z_keys);
    }
    _efree(z_args as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_del(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    ra_generic_del(
        execute_data,
        return_value,
        b"DEL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_unlink(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    ra_generic_del(
        execute_data,
        return_value,
        b"UNLINK\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn ra_generic_scan_cmd(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut kw: *const ::core::ffi::c_char,
    mut kw_len: ::core::ffi::c_int,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pattern: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut redis_inst: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_cursor: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 4] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 4];
    let mut count: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_128: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_128 = 12625034345703806147;
            } else {
                current_block_128 = 12147880666119273379;
            }
        } else {
            current_block_128 = 12147880666119273379;
        }
        match current_block_128 {
            12625034345703806147 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut key,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_128 = 12625034345703806147;
                        } else {
                            current_block_128 = 14220266465818359136;
                        }
                    } else {
                        current_block_128 = 14220266465818359136;
                    }
                    match current_block_128 {
                        12625034345703806147 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if (zval_get_type(_arg) as ::core::ffi::c_int
                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                _arg = &raw mut (*(*_arg).value.ref_0).val as *mut zval;
                            }
                            let mut _zv_0: *mut zval = _arg;
                            if zval_get_type(_zv_0) as ::core::ffi::c_int == IS_ARRAY {
                                let mut __zv_0: *mut zval = _zv_0;
                                let mut _arr_0: *mut zend_array = (*__zv_0).value.arr
                                    as *mut zend_array;
                                if (zend_gc_refcount(&raw mut (*_arr_0).gc) > 1 as uint32_t)
                                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    let mut __arr_0: *mut zend_array = zend_array_dup(_arr_0)
                                        as *mut zend_array;
                                    let mut __z_0: *mut zval = __zv_0;
                                    (*__z_0).value.arr = __arr_0 as *mut zend_array;
                                    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                                    zend_gc_try_delref(&raw mut (*_arr_0).gc);
                                }
                            }
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut z_cursor,
                                0 as ::core::ffi::c_int != 0,
                            );
                            _optional = 1 as ::core::ffi::c_int != 0;
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_128 = 12625034345703806147;
                                } else {
                                    current_block_128 = 10435735846551762309;
                                }
                            } else {
                                current_block_128 = 10435735846551762309;
                            }
                            match current_block_128 {
                                12625034345703806147 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_str(
                                        _arg,
                                        &raw mut pattern,
                                        1 as ::core::ffi::c_int != 0,
                                        _i,
                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                            Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                        } else {
                                            Z_EXPECTED_STRING as ::core::ffi::c_int
                                        }) as zend_expected_type;
                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                    } else {
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block_128 = 12625034345703806147;
                                            } else {
                                                current_block_128 = 7739940392431776979;
                                            }
                                        } else {
                                            current_block_128 = 7739940392431776979;
                                        }
                                        match current_block_128 {
                                            12625034345703806147 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                if !zend_parse_arg_long(
                                                    _arg,
                                                    &raw mut count,
                                                    &raw mut _dummy,
                                                    0 as ::core::ffi::c_int != 0,
                                                    _i,
                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                {
                                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                    } else {
                                                        Z_EXPECTED_LONG as ::core::ffi::c_int
                                                    }) as zend_expected_type;
                                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    redis_inst = ra_find_node(
        ra,
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    if php_zend_type_core::ptr_is_absent(redis_inst.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_ERROR,
            b"Could not find any redis servers for this key.\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_3: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string = key;
    (*__z_3).value.str_0 = __s as *mut zend_string;
    (*__z_3).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let mut _ref: *mut zend_reference = (if 0 != 0 {
        if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_reference>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<zend_reference>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_reference>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
    }) as *mut zend_reference;
    zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
    (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
    let mut _z1: *mut zval = &raw mut (*_ref).val;
    let mut _z2: *const zval = z_cursor;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
    z_args[1 as ::core::ffi::c_int as usize].value.ref_0 = _ref;
    z_args[1 as ::core::ffi::c_int as usize].u1.type_info = IS_REFERENCE_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(pattern.is_null()) {
        let mut __z_4: *mut zval = (&raw mut z_args as *mut zval)
            .offset(2 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s_0: *mut zend_string = pattern;
        (*__z_4).value.str_0 = __s_0 as *mut zend_string;
        (*__z_4).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    }
    let mut __z_5: *mut zval = (&raw mut z_args as *mut zval)
        .offset(3 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_5).value.lval = count;
    (*__z_5).u1.type_info = IS_LONG as uint32_t;
    let mut __z_6: *mut zval = &raw mut z_fun;
    let mut __s_1: *mut zend_string = zend_string_init(
        kw,
        kw_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_6).value.str_0 = __s_1 as *mut zend_string;
    (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        redis_inst,
        &raw mut z_fun,
        return_value,
        (*execute_data).This.u2.num_args,
        &raw mut z_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun);
    let mut __z_7: *mut zval = z_cursor;
    let mut __zv_3: *mut zval = (&raw mut z_args as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    if !(zval_get_type(__zv_3) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 0 as ::core::ffi::c_int != 0 && 1 as ::core::ffi::c_int == 0 {
            let mut _z1_0: *mut zval = __z_7;
            let mut _z2_0: *const zval = __zv_3;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
            if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_0).gc);
            }
        } else {
            let mut _z1_1: *mut zval = __z_7;
            let mut _z2_1: *const zval = __zv_3;
            let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
            let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
            (*_z1_1).value.counted = _gc_1;
            (*_z1_1).u1.type_info = _t_1;
        }
    } else {
        let mut _z1_2: *mut zval = __z_7;
        let mut _z2_2: *const zval = &raw mut (*(*__zv_3).value.ref_0).val;
        let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
        let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
        (*_z1_2).value.counted = _gc_2;
        (*_z1_2).u1.type_info = _t_2;
        if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_2).gc);
        }
        if 1 as ::core::ffi::c_int != 0 || 0 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv_3 as *mut zval);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_hscan(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    ra_generic_scan_cmd(
        execute_data,
        return_value,
        b"HSCAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_sscan(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    ra_generic_scan_cmd(
        execute_data,
        return_value,
        b"SSCAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_zscan(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    ra_generic_scan_cmd(
        execute_data,
        return_value,
        b"ZSCAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_scan(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut host: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pattern: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut redis_inst: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_iter: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_fun: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_args: [zval; 3] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 3];
    let mut count: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_128: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_128 = 12625034345703806147;
            } else {
                current_block_128 = 12147880666119273379;
            }
        } else {
            current_block_128 = 12147880666119273379;
        }
        match current_block_128 {
            12625034345703806147 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if (zval_get_type(_arg) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    _arg = &raw mut (*(*_arg).value.ref_0).val as *mut zval;
                }
                let mut _zv: *mut zval = _arg;
                if zval_get_type(_zv) as ::core::ffi::c_int == IS_ARRAY {
                    let mut __zv: *mut zval = _zv;
                    let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
                    if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        let mut __arr: *mut zend_array = zend_array_dup(_arr)
                            as *mut zend_array;
                        let mut __z: *mut zval = __zv;
                        (*__z).value.arr = __arr as *mut zend_array;
                        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                        zend_gc_try_delref(&raw mut (*_arr).gc);
                    }
                }
                zend_parse_arg_zval_deref(
                    _arg,
                    &raw mut z_iter,
                    0 as ::core::ffi::c_int != 0,
                );
                _i = _i.wrapping_add(1);
                if _optional {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_128 = 12625034345703806147;
                    } else {
                        current_block_128 = 14775119014532381840;
                    }
                } else {
                    current_block_128 = 14775119014532381840;
                }
                match current_block_128 {
                    12625034345703806147 => {}
                    _ => {
                        _real_arg = _real_arg.offset(1);
                        _arg = _real_arg;
                        if !zend_parse_arg_str(
                            _arg,
                            &raw mut host,
                            0 as ::core::ffi::c_int != 0,
                            _i,
                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        {
                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        } else {
                            _optional = 1 as ::core::ffi::c_int != 0;
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_128 = 12625034345703806147;
                                } else {
                                    current_block_128 = 10435735846551762309;
                                }
                            } else {
                                current_block_128 = 10435735846551762309;
                            }
                            match current_block_128 {
                                12625034345703806147 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_str(
                                        _arg,
                                        &raw mut pattern,
                                        1 as ::core::ffi::c_int != 0,
                                        _i,
                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                            Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                        } else {
                                            Z_EXPECTED_STRING as ::core::ffi::c_int
                                        }) as zend_expected_type;
                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                    } else {
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block_128 = 12625034345703806147;
                                            } else {
                                                current_block_128 = 7739940392431776979;
                                            }
                                        } else {
                                            current_block_128 = 7739940392431776979;
                                        }
                                        match current_block_128 {
                                            12625034345703806147 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                if !zend_parse_arg_long(
                                                    _arg,
                                                    &raw mut count,
                                                    &raw mut _dummy,
                                                    0 as ::core::ffi::c_int != 0,
                                                    _i,
                                                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                {
                                                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                                    } else {
                                                        Z_EXPECTED_LONG as ::core::ffi::c_int
                                                    }) as zend_expected_type;
                                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    redis_inst = ra_find_node_by_name(ra, host);
    if php_zend_type_core::ptr_is_absent(redis_inst.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut _ref: *mut zend_reference = (if 0 != 0 {
        if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_reference>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<zend_reference>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_reference>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
    }) as *mut zend_reference;
    zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
    (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
    let mut _z1: *mut zval = &raw mut (*_ref).val;
    let mut _z2: *const zval = z_iter;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
    z_args[0 as ::core::ffi::c_int as usize].value.ref_0 = _ref;
    z_args[0 as ::core::ffi::c_int as usize].u1.type_info = IS_REFERENCE_EX as uint32_t;
    if php_zend_type_core::ptr_is_present(pattern.is_null()) {
        let mut __z_3: *mut zval = (&raw mut z_args as *mut zval)
            .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s: *mut zend_string = pattern;
        (*__z_3).value.str_0 = __s as *mut zend_string;
        (*__z_3).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    }
    let mut __z_4: *mut zval = (&raw mut z_args as *mut zval)
        .offset(2 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_4).value.lval = count;
    (*__z_4).u1.type_info = IS_LONG as uint32_t;
    let mut _s: *const ::core::ffi::c_char = b"SCAN\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut __z_5: *mut zval = &raw mut z_fun;
    let mut __s_0: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z_5).value.str_0 = __s_0 as *mut zend_string;
    (*__z_5).u1.type_info = IS_STRING_EX as uint32_t;
    _call_user_function_impl(
        redis_inst,
        &raw mut z_fun,
        return_value,
        (*execute_data).This.u2.num_args.wrapping_sub(1 as uint32_t),
        &raw mut z_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor_nogc(&raw mut z_fun);
    let mut __z_6: *mut zval = z_iter;
    let mut __zv_3: *mut zval = (&raw mut z_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    if !(zval_get_type(__zv_3) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 0 as ::core::ffi::c_int != 0 && 1 as ::core::ffi::c_int == 0 {
            let mut _z1_0: *mut zval = __z_6;
            let mut _z2_0: *const zval = __zv_3;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
            if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_0).gc);
            }
        } else {
            let mut _z1_1: *mut zval = __z_6;
            let mut _z2_1: *const zval = __zv_3;
            let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
            let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
            (*_z1_1).value.counted = _gc_1;
            (*_z1_1).u1.type_info = _t_1;
        }
    } else {
        let mut _z1_2: *mut zval = __z_6;
        let mut _z2_2: *const zval = &raw mut (*(*__zv_3).value.ref_0).val;
        let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
        let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
        (*_z1_2).value.counted = _gc_2;
        (*_z1_2).u1.type_info = _t_2;
        if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_2).gc);
        }
        if 1 as ::core::ffi::c_int != 0 || 0 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv_3 as *mut zval);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_multi(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    let mut z_redis: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut host: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut multi_value: zend_long = MULTI as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 17020603795727957434;
            } else {
                current_block_71 = 12147880666119273379;
            }
        } else {
            current_block_71 = 12147880666119273379;
        }
        match current_block_71 {
            17020603795727957434 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut host,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_71 = 17020603795727957434;
                        } else {
                            current_block_71 = 13678349939556791712;
                        }
                    } else {
                        current_block_71 = 13678349939556791712;
                    }
                    match current_block_71 {
                        17020603795727957434 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut multi_value,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        (*return_value).u1.type_info = 2 as uint32_t;
        return;
    }
    ra = redis_array_get(
        if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        },
    );
    if php_zend_type_core::ptr_is_absent(ra.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    z_redis = ra_find_node_by_name(ra, host);
    if php_zend_type_core::ptr_is_absent(z_redis.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if multi_value != MULTI as zend_long && multi_value != PIPELINE as zend_long {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*ra).z_multi_exec = z_redis;
    ra_index_multi(z_redis, multi_value as ::core::ffi::c_long);
    let mut __z_1: *mut zval = return_value;
    let mut __zv_1: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    if !(zval_get_type(__zv_1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
            let mut _z1: *mut zval = __z_1;
            let mut _z2: *const zval = __zv_1;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        } else {
            let mut _z1_0: *mut zval = __z_1;
            let mut _z2_0: *const zval = __zv_1;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        }
    } else {
        let mut _z1_1: *mut zval = __z_1;
        let mut _z2_1: *const zval = &raw mut (*(*__zv_1).value.ref_0).val;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
        if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv_1 as *mut zval);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_exec(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    ra = redis_array_get_no_args(execute_data, return_value);
    if php_zend_type_core::ptr_is_absent(ra.is_null()) || php_zend_type_core::ptr_is_absent((*ra).z_multi_exec.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ra_index_exec((*ra).z_multi_exec, return_value, 1 as ::core::ffi::c_int);
    (*ra).z_multi_exec = ::core::ptr::null_mut::<zval>();
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_discard(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    ra = redis_array_get_no_args(execute_data, return_value);
    if php_zend_type_core::ptr_is_absent(ra.is_null()) || php_zend_type_core::ptr_is_absent((*ra).z_multi_exec.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ra_index_discard((*ra).z_multi_exec, return_value);
    (*ra).z_multi_exec = ::core::ptr::null_mut::<zval>();
}
#[no_mangle]
pub unsafe extern "C" fn zim_RedisArray_unwatch(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ra: *mut RedisArray = ::core::ptr::null_mut::<RedisArray>();
    ra = redis_array_get_no_args(execute_data, return_value);
    if php_zend_type_core::ptr_is_absent(ra.is_null()) || php_zend_type_core::ptr_is_absent((*ra).z_multi_exec.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ra_index_unwatch((*ra).z_multi_exec, return_value);
}
pub const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_add_parameter_attribute(
    mut func: *mut zend_function,
    mut offset: uint32_t,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    let mut flags: uint32_t = (if (*func).common.type_0 as ::core::ffi::c_int
        != ZEND_USER_FUNCTION
    {
        ZEND_ATTRIBUTE_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    return zend_add_attribute(
        &raw mut (*func).common.attributes,
        name,
        argc,
        flags,
        offset.wrapping_add(1 as uint32_t),
        0 as uint32_t,
    );
}
static mut arginfo_class_RedisArray___call: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_RedisArray___construct: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_RedisArray__continuum: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_RedisArray__distributor: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_RedisArray__instance: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_RedisArray__rehash: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_RedisArray__target: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_RedisArray_bgsave: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_RedisArray_del: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_RedisArray_discard: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_RedisArray_exec: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_RedisArray_getOption: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_RedisArray_hscan: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_class_RedisArray_keys: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_RedisArray_mget: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_RedisArray_mset: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_RedisArray_multi: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_RedisArray_scan: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_class_RedisArray_select: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_RedisArray_setOption: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut class_RedisArray_methods: [zend_function_entry; 32] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 32];
unsafe extern "C" fn register_class_RedisArray() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
        function_table: _zend_array {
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
        properties_info: _zend_array {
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
        constants_table: _zend_array {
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
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"RedisArray\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"RedisArray\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_RedisArray_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_NOT_SERIALIZABLE as uint32_t,
    );
    let mut attribute_name_SensitiveParameter_func___construct_arg1_0: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"SensitiveParameter\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        1 as uint32_t,
        attribute_name_SensitiveParameter_func___construct_arg1_0,
        0 as uint32_t,
    );
    zend_string_release(
        attribute_name_SensitiveParameter_func___construct_arg1_0 as *mut zend_string,
    );
    return class_entry;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
unsafe extern "C" fn run_static_initializers() {
    class_RedisArray_methods = [
        _zend_function_entry {
            fname: b"__call\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray___call
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray___call
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"_continuum\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray__continuum
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__continuum
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"_distributor\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray__distributor
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__distributor
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"_function\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray__function
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__distributor
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"_hosts\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray__hosts
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__continuum
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"_instance\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray__instance
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__instance
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"_rehash\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray__rehash
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__rehash
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"_target\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray__target
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__target
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"bgsave\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_bgsave
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_bgsave
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"del\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_del
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_del
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"discard\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_discard
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_discard
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"exec\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_exec
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_exec
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"flushall\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_flushall
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__continuum
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"flushdb\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_flushdb
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__continuum
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getOption\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_getOption
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_getOption
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"hscan\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_hscan
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_hscan
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"info\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_info
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__continuum
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"keys\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_keys
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_keys
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"mget\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_mget
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_mget
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"mset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_mset
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_mset
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"multi\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_multi
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_multi
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ping\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_ping
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__continuum
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"save\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_save
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray__continuum
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"scan\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_scan
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_scan
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"select\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_select
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_select
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setOption\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_setOption
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_setOption
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"sscan\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_sscan
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_hscan
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"unlink\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_unlink
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_del
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"unwatch\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_unwatch
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_discard
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zscan\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_RedisArray_zscan
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_RedisArray_hscan
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray_hscan = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"iterator\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"count\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_RedisArray_discard = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray_del = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"otherkeys\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray_setOption = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"opt\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray_select = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"index\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray_scan = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"iterator\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"node\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"count\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_RedisArray__continuum = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray_multi = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"RedisArray\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"host\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_RedisArray_mset = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pairs\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray_mget = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"keys\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray_keys = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray_getOption = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"opt\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray_exec = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray_bgsave = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray__target = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"key\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray__rehash = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"fn\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 12 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 12 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 12 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_RedisArray__instance = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Redis\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if 0 as ::core::ffi::c_int != 0 {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"host\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray__distributor = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_RedisArray___construct = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name_or_hosts\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_RedisArray___call = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"function_name\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"arguments\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
