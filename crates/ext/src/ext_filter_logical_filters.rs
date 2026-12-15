#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
#[repr(C)]
pub struct pcre2_real_match_data_8 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct pcre2_real_match_context_8 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct pcre2_real_code_8 {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _is_numeric_string_ex(
        str: *const ::core::ffi::c_char,
        length: size_t,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
        allow_errors: bool,
        oflow_info: *mut ::core::ffi::c_int,
        trailing_data: *mut bool,
    ) -> uint8_t;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    static mut executor_globals: zend_executor_globals;
    fn get_active_function_name() -> *const ::core::ffi::c_char;
    fn php_filter_url(
        value: *mut zval,
        flags: zend_long,
        option_array: *mut zval,
        charset: *mut ::core::ffi::c_char,
    ) -> zend_result;
    // Round 508: bundled-pcre2 rename, mapped like ext_pcre (build.rs).
    #[link_name = "pcre2_match_8"]
    fn php_pcre2_match(
        _: *const pcre2_code_8,
        _: PCRE2_SPTR8,
        _: size_t,
        _: size_t,
        _: uint32_t,
        _: *mut pcre2_match_data_8,
        _: *mut pcre2_match_context_8,
    ) -> ::core::ffi::c_int;
    fn pcre_get_compiled_regex(
        regex: *mut zend_string,
        capture_count: *mut uint32_t,
    ) -> *mut pcre2_code_8;
    fn php_pcre_mctx() -> *mut pcre2_match_context_8;
    fn php_pcre_create_match_data(
        _: uint32_t,
        _: *mut pcre2_code_8,
    ) -> *mut pcre2_match_data_8;
    fn php_pcre_free_match_data(_: *mut pcre2_match_data_8);
    fn php_uri_get_parser(uri_parser_name: *mut zend_string) -> *const php_uri_parser;
    fn php_uri_parse_to_struct(
        uri_parser: *const php_uri_parser,
        uri_str: *const ::core::ffi::c_char,
        uri_str_len: size_t,
        read_mode: php_uri_component_read_mode,
        silent: bool,
    ) -> *mut php_uri;
    fn php_uri_struct_free(uri: *mut php_uri);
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
pub type HashPosition = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _HashTableIterator {
    pub ht: *mut HashTable,
    pub pos: HashPosition,
    pub next_copy: uint32_t,
}
pub type HashTableIterator = _HashTableIterator;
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
pub type zend_oom_info = _zend_oom_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oom_info {
    pub state: zend_oom_state,
    pub lineno: uint32_t,
    pub message: *mut zend_string,
    pub filename: *mut zend_string,
}
pub type zend_oom_state = _zend_oom_state;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
pub type zend_strtod_state = _zend_strtod_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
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
    pub clone: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
    >,
    pub to_string: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            php_uri_recomposition_mode,
            bool,
        ) -> *mut zend_string,
    >,
    pub destroy: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub property_handler: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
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
pub type php_uri_property_handler_write = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut zval, *mut zval) -> zend_result,
>;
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
pub type pcre2_match_data_8 = pcre2_real_match_data_8;
pub type pcre2_match_context_8 = pcre2_real_match_context_8;
pub type PCRE2_SPTR8 = *const PCRE2_UCHAR8;
pub type PCRE2_UCHAR8 = uint8_t;
pub type pcre2_code_8 = pcre2_real_code_8;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_uri {
    pub scheme: *mut zend_string,
    pub user: *mut zend_string,
    pub password: *mut zend_string,
    pub host: *mut zend_string,
    pub port: zend_long,
    pub path: *mut zend_string,
    pub query: *mut zend_string,
    pub fragment: *mut zend_string,
}
pub const INT64_MIN: ::core::ffi::c_long = -(9223372036854775807 as ::core::ffi::c_long)
    - 1 as ::core::ffi::c_long;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const ZEND_LONG_MIN: ::core::ffi::c_long = INT64_MIN;
pub const MAX_LENGTH_OF_LONG: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_deref(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_str_find(ht, str, len);
    if !zv.is_null() {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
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
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_double(mut op: *const zval) -> ::core::ffi::c_double {
    return if (zval_get_type(op) as ::core::ffi::c_int == 5 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.dval
    } else {
        zval_get_double_func(op)
    };
}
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
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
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
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
pub const PHP_URI_PARSER_PHP_PARSE_URL: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"parse_url\0")
};
pub const SIZEOF_LONG: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const FILTER_NULL_ON_FAILURE: ::core::ffi::c_int = 0x8000000 as ::core::ffi::c_int;
pub const FILTER_THROW_ON_FAILURE: ::core::ffi::c_int = 0x10000000 as ::core::ffi::c_int;
pub const FILTER_FLAG_ALLOW_OCTAL: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const FILTER_FLAG_ALLOW_HEX: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const FILTER_FLAG_ALLOW_THOUSAND: ::core::ffi::c_int = 0x2000 as ::core::ffi::c_int;
pub const FILTER_FLAG_PATH_REQUIRED: ::core::ffi::c_int = 0x40000 as ::core::ffi::c_int;
pub const FILTER_FLAG_QUERY_REQUIRED: ::core::ffi::c_int = 0x80000 as ::core::ffi::c_int;
pub const FILTER_FLAG_IPV4: ::core::ffi::c_int = 0x100000 as ::core::ffi::c_int;
pub const FILTER_FLAG_IPV6: ::core::ffi::c_int = 0x200000 as ::core::ffi::c_int;
pub const FILTER_FLAG_NO_RES_RANGE: ::core::ffi::c_int = 0x400000 as ::core::ffi::c_int;
pub const FILTER_FLAG_NO_PRIV_RANGE: ::core::ffi::c_int = 0x800000 as ::core::ffi::c_int;
pub const FILTER_FLAG_GLOBAL_RANGE: ::core::ffi::c_int = 0x20000000
    as ::core::ffi::c_int;
pub const FILTER_FLAG_HOSTNAME: ::core::ffi::c_int = 0x100000 as ::core::ffi::c_int;
pub const FILTER_FLAG_EMAIL_UNICODE: ::core::ffi::c_int = 0x100000 as ::core::ffi::c_int;
pub const FORMAT_IPV4: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const FORMAT_IPV6: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
unsafe extern "C" fn php_filter_parse_int(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut ret: *mut zend_long,
) -> bool {
    let mut ctx_value: zend_long = 0;
    let mut is_negative: bool = false_0 != 0;
    let mut digit: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut end: *const ::core::ffi::c_char = str.offset(str_len as isize);
    let mut current_block_2: u64;
    match *str as ::core::ffi::c_int {
        45 => {
            is_negative = true_0 != 0;
            current_block_2 = 3011712693135250152;
        }
        43 => {
            current_block_2 = 3011712693135250152;
        }
        _ => {
            current_block_2 = 15240798224410183470;
        }
    }
    match current_block_2 {
        3011712693135250152 => {
            str = str.offset(1);
        }
        _ => {}
    }
    if *str as ::core::ffi::c_int == '0' as i32
        && str.offset(1 as ::core::ffi::c_int as isize) == end
    {
        return true_0 != 0;
    }
    if str < end && *str as ::core::ffi::c_int >= '1' as i32
        && *str as ::core::ffi::c_int <= '9' as i32
    {
        let fresh0 = str;
        str = str.offset(1);
        ctx_value = ((if is_negative as ::core::ffi::c_int != 0 {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }) * (*fresh0 as ::core::ffi::c_int - '0' as i32)) as zend_long;
    } else {
        return false_0 != 0
    }
    if end.offset_from(str) as ::core::ffi::c_long
        > (MAX_LENGTH_OF_LONG - 1 as ::core::ffi::c_int) as ::core::ffi::c_long
        || SIZEOF_LONG == 4 as ::core::ffi::c_int
            && end.offset_from(str) as ::core::ffi::c_long
                == (MAX_LENGTH_OF_LONG - 1 as ::core::ffi::c_int) as ::core::ffi::c_long
            && *str as ::core::ffi::c_int > '2' as i32
    {
        return false_0 != 0;
    }
    while str < end {
        if *str as ::core::ffi::c_int >= '0' as i32
            && *str as ::core::ffi::c_int <= '9' as i32
        {
            let fresh1 = str;
            str = str.offset(1);
            digit = *fresh1 as ::core::ffi::c_int - '0' as i32;
            if !is_negative
                && ctx_value
                    <= (ZEND_LONG_MAX as zend_long - digit as zend_long)
                        / 10 as zend_long
            {
                ctx_value = ctx_value * 10 as zend_long + digit as zend_long;
            } else if is_negative as ::core::ffi::c_int != 0
                && ctx_value
                    >= (ZEND_LONG_MIN as zend_long + digit as zend_long)
                        / 10 as zend_long
            {
                ctx_value = ctx_value * 10 as zend_long - digit as zend_long;
            } else {
                return false_0 != 0
            }
        } else {
            return false_0 != 0
        }
    }
    *ret = ctx_value;
    return true_0 != 0;
}
unsafe extern "C" fn php_filter_parse_octal(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut ret: *mut zend_long,
) -> bool {
    let mut ctx_value: zend_ulong = 0 as zend_ulong;
    let mut end: *const ::core::ffi::c_char = str.offset(str_len as isize);
    while str < end {
        if *str as ::core::ffi::c_int >= '0' as i32
            && *str as ::core::ffi::c_int <= '7' as i32
        {
            let fresh2 = str;
            str = str.offset(1);
            let mut n: zend_ulong = (*fresh2 as ::core::ffi::c_int - '0' as i32)
                as zend_ulong;
            if ctx_value
                > (!(0 as ::core::ffi::c_int as zend_long) as zend_ulong)
                    .wrapping_div(8 as zend_ulong)
                || {
                    ctx_value = ctx_value.wrapping_mul(8 as zend_ulong);
                    ctx_value
                        > (!(0 as ::core::ffi::c_int as zend_long) as zend_ulong)
                            .wrapping_sub(n)
                }
            {
                return false_0 != 0;
            }
            ctx_value = ctx_value.wrapping_add(n);
        } else {
            return false_0 != 0
        }
    }
    *ret = ctx_value as zend_long;
    return true_0 != 0;
}
unsafe extern "C" fn php_filter_parse_hex(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut ret: *mut zend_long,
) -> bool {
    let mut ctx_value: zend_ulong = 0 as zend_ulong;
    let mut end: *const ::core::ffi::c_char = str.offset(str_len as isize);
    let mut n: zend_ulong = 0;
    while str < end {
        if *str as ::core::ffi::c_int >= '0' as i32
            && *str as ::core::ffi::c_int <= '9' as i32
        {
            let fresh3 = str;
            str = str.offset(1);
            n = (*fresh3 as ::core::ffi::c_int - '0' as i32) as zend_ulong;
        } else if *str as ::core::ffi::c_int >= 'a' as i32
            && *str as ::core::ffi::c_int <= 'f' as i32
        {
            let fresh4 = str;
            str = str.offset(1);
            n = (*fresh4 as ::core::ffi::c_int - ('a' as i32 - 10 as ::core::ffi::c_int))
                as zend_ulong;
        } else if *str as ::core::ffi::c_int >= 'A' as i32
            && *str as ::core::ffi::c_int <= 'F' as i32
        {
            let fresh5 = str;
            str = str.offset(1);
            n = (*fresh5 as ::core::ffi::c_int - ('A' as i32 - 10 as ::core::ffi::c_int))
                as zend_ulong;
        } else {
            return false_0 != 0
        }
        if ctx_value
            > (!(0 as ::core::ffi::c_int as zend_long) as zend_ulong)
                .wrapping_div(16 as zend_ulong)
            || {
                ctx_value = ctx_value.wrapping_mul(16 as zend_ulong);
                ctx_value
                    > (!(0 as ::core::ffi::c_int as zend_long) as zend_ulong)
                        .wrapping_sub(n)
            }
        {
            return false_0 != 0;
        }
        ctx_value = ctx_value.wrapping_add(n);
    }
    *ret = ctx_value as zend_long;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_filter_int(
    mut value: *mut zval,
    mut flags: zend_long,
    mut option_array: *mut zval,
    mut charset: *mut ::core::ffi::c_char,
) -> zend_result {
    let mut option_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut min_range: zend_long = 0;
    let mut max_range: zend_long = 0;
    let mut option_flags: zend_long = 0;
    let mut min_range_set: ::core::ffi::c_int = 0;
    let mut max_range_set: ::core::ffi::c_int = 0;
    let mut allow_octal: bool = false_0 != 0;
    let mut allow_hex: bool = false_0 != 0;
    let mut len: size_t = 0;
    let mut error: bool = false_0 != 0;
    let mut ctx_value: zend_long = 0;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    min_range = 0 as zend_long;
    min_range_set = 0 as ::core::ffi::c_int;
    if !option_array.is_null() {
        option_val = zend_hash_str_find(
            (*option_array).value.arr,
            b"min_range\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !option_val.is_null() {
            min_range = zval_get_long(option_val);
            min_range_set = 1 as ::core::ffi::c_int;
        }
    }
    max_range = 0 as zend_long;
    max_range_set = 0 as ::core::ffi::c_int;
    if !option_array.is_null() {
        option_val = zend_hash_str_find(
            (*option_array).value.arr,
            b"max_range\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !option_val.is_null() {
            max_range = zval_get_long(option_val);
            max_range_set = 1 as ::core::ffi::c_int;
        }
    }
    option_flags = flags;
    len = (*(*value).value.str_0).len;
    if len == 0 as size_t {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    if option_flags & FILTER_FLAG_ALLOW_OCTAL as zend_long != 0 {
        allow_octal = true_0 != 0;
    }
    if option_flags & FILTER_FLAG_ALLOW_HEX as zend_long != 0 {
        allow_hex = true_0 != 0;
    }
    p = &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char;
    ctx_value = 0 as zend_long;
    while len > 0 as size_t
        && (*p as ::core::ffi::c_int == ' ' as i32
            || *p as ::core::ffi::c_int == '\t' as i32
            || *p as ::core::ffi::c_int == '\r' as i32
            || *p as ::core::ffi::c_int == '\u{b}' as i32
            || *p as ::core::ffi::c_int == '\n' as i32)
    {
        p = p.offset(1);
        len = len.wrapping_sub(1);
    }
    if len < 1 as size_t && 1 as ::core::ffi::c_int != 0 {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    if len > 0 as size_t {
        while *p.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
            == ' ' as i32
            || *p.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\t' as i32
            || *p.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\r' as i32
            || *p.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\u{b}' as i32
            || *p.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\n' as i32
        {
            len = len.wrapping_sub(1);
        }
    }
    if *p as ::core::ffi::c_int == '0' as i32 {
        p = p.offset(1);
        len = len.wrapping_sub(1);
        if allow_hex as ::core::ffi::c_int != 0
            && (*p as ::core::ffi::c_int == 'x' as i32
                || *p as ::core::ffi::c_int == 'X' as i32)
        {
            p = p.offset(1);
            len = len.wrapping_sub(1);
            if len == 0 as size_t {
                if !executor_globals.exception.is_null() {
                    return SUCCESS
                } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                    zval_ptr_dtor(value as *mut zval);
                    (*value).u1.type_info = IS_NULL as uint32_t;
                    return FAILURE;
                } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                    zval_ptr_dtor(value as *mut zval);
                    (*value).u1.type_info = IS_NULL as uint32_t;
                } else {
                    zval_ptr_dtor(value as *mut zval);
                    (*value).u1.type_info = IS_FALSE as uint32_t;
                }
                return SUCCESS;
            }
            if !php_filter_parse_hex(p, len, &raw mut ctx_value) {
                error = true_0 != 0;
            }
        } else if allow_octal {
            if *p as ::core::ffi::c_int == 'o' as i32
                || *p as ::core::ffi::c_int == 'O' as i32
            {
                p = p.offset(1);
                len = len.wrapping_sub(1);
                if len == 0 as size_t {
                    if !executor_globals.exception.is_null() {
                        return SUCCESS
                    } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                        zval_ptr_dtor(value as *mut zval);
                        (*value).u1.type_info = IS_NULL as uint32_t;
                        return FAILURE;
                    } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                        zval_ptr_dtor(value as *mut zval);
                        (*value).u1.type_info = IS_NULL as uint32_t;
                    } else {
                        zval_ptr_dtor(value as *mut zval);
                        (*value).u1.type_info = IS_FALSE as uint32_t;
                    }
                    return SUCCESS;
                }
            }
            if !php_filter_parse_octal(p, len, &raw mut ctx_value) {
                error = true_0 != 0;
            }
        } else if len != 0 as size_t {
            error = true_0 != 0;
        }
    } else if !php_filter_parse_int(p, len, &raw mut ctx_value) {
        error = true_0 != 0;
    }
    if error as ::core::ffi::c_int != 0 || min_range_set != 0 && ctx_value < min_range
        || max_range_set != 0 && ctx_value > max_range
    {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    } else {
        zval_ptr_dtor(value as *mut zval);
        let mut __z: *mut zval = value;
        (*__z).value.lval = ctx_value;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_filter_boolean(
    mut value: *mut zval,
    mut flags: zend_long,
    mut option_array: *mut zval,
    mut charset: *mut ::core::ffi::c_char,
) -> zend_result {
    let mut str: *const ::core::ffi::c_char = &raw mut (*(*value).value.str_0).val
        as *mut ::core::ffi::c_char;
    let mut len: size_t = (*(*value).value.str_0).len;
    let mut ret: ::core::ffi::c_int = 0;
    while len > 0 as size_t
        && (*str as ::core::ffi::c_int == ' ' as i32
            || *str as ::core::ffi::c_int == '\t' as i32
            || *str as ::core::ffi::c_int == '\r' as i32
            || *str as ::core::ffi::c_int == '\u{b}' as i32
            || *str as ::core::ffi::c_int == '\n' as i32)
    {
        str = str.offset(1);
        len = len.wrapping_sub(1);
    }
    if len < 1 as size_t && 0 as ::core::ffi::c_int != 0 {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    if len > 0 as size_t {
        while *str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
            == ' ' as i32
            || *str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\t' as i32
            || *str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\r' as i32
            || *str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\u{b}' as i32
            || *str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\n' as i32
        {
            len = len.wrapping_sub(1);
        }
    }
    match len {
        0 => {
            ret = 0 as ::core::ffi::c_int;
        }
        1 => {
            if *str as ::core::ffi::c_int == '1' as i32 {
                ret = 1 as ::core::ffi::c_int;
            } else if *str as ::core::ffi::c_int == '0' as i32 {
                ret = 0 as ::core::ffi::c_int;
            } else {
                ret = -(1 as ::core::ffi::c_int);
            }
        }
        2 => {
            if strncasecmp(
                str,
                b"on\0" as *const u8 as *const ::core::ffi::c_char,
                2 as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                ret = 1 as ::core::ffi::c_int;
            } else if strncasecmp(
                str,
                b"no\0" as *const u8 as *const ::core::ffi::c_char,
                2 as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                ret = 0 as ::core::ffi::c_int;
            } else {
                ret = -(1 as ::core::ffi::c_int);
            }
        }
        3 => {
            if strncasecmp(
                str,
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
                3 as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                ret = 1 as ::core::ffi::c_int;
            } else if strncasecmp(
                str,
                b"off\0" as *const u8 as *const ::core::ffi::c_char,
                3 as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                ret = 0 as ::core::ffi::c_int;
            } else {
                ret = -(1 as ::core::ffi::c_int);
            }
        }
        4 => {
            if strncasecmp(
                str,
                b"true\0" as *const u8 as *const ::core::ffi::c_char,
                4 as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                ret = 1 as ::core::ffi::c_int;
            } else {
                ret = -(1 as ::core::ffi::c_int);
            }
        }
        5 => {
            if strncasecmp(
                str,
                b"false\0" as *const u8 as *const ::core::ffi::c_char,
                5 as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                ret = 0 as ::core::ffi::c_int;
            } else {
                ret = -(1 as ::core::ffi::c_int);
            }
        }
        _ => {
            ret = -(1 as ::core::ffi::c_int);
        }
    }
    if ret == -(1 as ::core::ffi::c_int) {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    } else {
        zval_ptr_dtor(value as *mut zval);
        (*value).u1.type_info = (if ret != 0 { IS_TRUE } else { IS_FALSE }) as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_filter_float(
    mut value: *mut zval,
    mut flags: zend_long,
    mut option_array: *mut zval,
    mut charset: *mut ::core::ffi::c_char,
) -> zend_result {
    let mut current_block: u64;
    let mut len: size_t = 0;
    let mut str: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut num: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut option_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut decimal: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut decimal_set: ::core::ffi::c_int = 0;
    let mut decimal_len: size_t = 0;
    let mut dec_sep: ::core::ffi::c_char = '.' as i32 as ::core::ffi::c_char;
    let mut thousand: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut thousand_set: ::core::ffi::c_int = 0;
    let mut thousand_len: size_t = 0;
    let mut tsd_sep: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut lval: zend_long = 0;
    let mut dval: ::core::ffi::c_double = 0.;
    let mut min_range: ::core::ffi::c_double = 0.;
    let mut max_range: ::core::ffi::c_double = 0.;
    let mut min_range_set: ::core::ffi::c_int = 0;
    let mut max_range_set: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    len = (*(*value).value.str_0).len;
    str = &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char;
    while len > 0 as size_t
        && (*str as ::core::ffi::c_int == ' ' as i32
            || *str as ::core::ffi::c_int == '\t' as i32
            || *str as ::core::ffi::c_int == '\r' as i32
            || *str as ::core::ffi::c_int == '\u{b}' as i32
            || *str as ::core::ffi::c_int == '\n' as i32)
    {
        str = str.offset(1);
        len = len.wrapping_sub(1);
    }
    if len < 1 as size_t && 1 as ::core::ffi::c_int != 0 {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    if len > 0 as size_t {
        while *str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
            == ' ' as i32
            || *str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\t' as i32
            || *str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\r' as i32
            || *str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\u{b}' as i32
            || *str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '\n' as i32
        {
            len = len.wrapping_sub(1);
        }
    }
    end = str.offset(len as isize);
    decimal = ::core::ptr::null_mut::<::core::ffi::c_char>();
    decimal_set = 0 as ::core::ffi::c_int;
    decimal_len = 0 as size_t;
    if !option_array.is_null() {
        option_val = zend_hash_str_find_deref(
            (*option_array).value.arr,
            b"decimal\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !option_val.is_null() {
            if zval_get_type(option_val) as ::core::ffi::c_int == IS_STRING {
                decimal = &raw mut (*(*option_val).value.str_0).val
                    as *mut ::core::ffi::c_char;
                decimal_len = (*(*option_val).value.str_0).len;
                decimal_set = 1 as ::core::ffi::c_int;
            }
        }
    }
    if decimal_set != 0 {
        if decimal_len != 1 as size_t {
            zend_value_error(
                b"%s(): \"decimal\" option must be one character long\0" as *const u8
                    as *const ::core::ffi::c_char,
                get_active_function_name(),
            );
            if !executor_globals.exception.is_null() {
                return SUCCESS
            } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
                return FAILURE;
            } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
            } else {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_FALSE as uint32_t;
            }
            return SUCCESS;
        } else {
            dec_sep = *decimal;
        }
    }
    thousand = ::core::ptr::null_mut::<::core::ffi::c_char>();
    thousand_set = 0 as ::core::ffi::c_int;
    thousand_len = 0 as size_t;
    if !option_array.is_null() {
        option_val = zend_hash_str_find_deref(
            (*option_array).value.arr,
            b"thousand\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !option_val.is_null() {
            if zval_get_type(option_val) as ::core::ffi::c_int == IS_STRING {
                thousand = &raw mut (*(*option_val).value.str_0).val
                    as *mut ::core::ffi::c_char;
                thousand_len = (*(*option_val).value.str_0).len;
                thousand_set = 1 as ::core::ffi::c_int;
            }
        }
    }
    if thousand_set != 0 {
        if thousand_len < 1 as size_t {
            zend_value_error(
                b"%s(): \"thousand\" option must not be empty\0" as *const u8
                    as *const ::core::ffi::c_char,
                get_active_function_name(),
            );
            if !executor_globals.exception.is_null() {
                return SUCCESS
            } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
                return FAILURE;
            } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
            } else {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_FALSE as uint32_t;
            }
            return SUCCESS;
        } else {
            tsd_sep = thousand;
        }
    } else {
        tsd_sep = b"',.\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    min_range = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
    min_range_set = 0 as ::core::ffi::c_int;
    if !option_array.is_null() {
        option_val = zend_hash_str_find(
            (*option_array).value.arr,
            b"min_range\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !option_val.is_null() {
            min_range = zval_get_double(option_val);
            min_range_set = 1 as ::core::ffi::c_int;
        }
    }
    max_range = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
    max_range_set = 0 as ::core::ffi::c_int;
    if !option_array.is_null() {
        option_val = zend_hash_str_find(
            (*option_array).value.arr,
            b"max_range\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !option_val.is_null() {
            max_range = zval_get_double(option_val);
            max_range_set = 1 as ::core::ffi::c_int;
        }
    }
    p = (if 0 != 0 {
        if len.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if len.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if len.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if len.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if len.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if len.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if len.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if len.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if len.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if len.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if len.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if len.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if len.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if len.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if len.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if len.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if len.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if len.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if len.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if len.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if len.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if len.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if len.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if len.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if len.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if len.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if len.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if len.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if len.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if len.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(len.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(len.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(len.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    num = p;
    if str < end
        && (*str as ::core::ffi::c_int == '+' as i32
            || *str as ::core::ffi::c_int == '-' as i32)
    {
        let fresh6 = str;
        str = str.offset(1);
        let fresh7 = p;
        p = p.offset(1);
        *fresh7 = *fresh6;
    }
    let mut first: bool = true_0 != 0;
    loop {
        n = 0 as ::core::ffi::c_int;
        while str < end && *str as ::core::ffi::c_int >= '0' as i32
            && *str as ::core::ffi::c_int <= '9' as i32
        {
            n += 1;
            let fresh8 = str;
            str = str.offset(1);
            let fresh9 = p;
            p = p.offset(1);
            *fresh9 = *fresh8;
        }
        if str == end || *str as ::core::ffi::c_int == dec_sep as ::core::ffi::c_int
            || *str as ::core::ffi::c_int == 'e' as i32
            || *str as ::core::ffi::c_int == 'E' as i32
        {
            if !first && n != 3 as ::core::ffi::c_int {
                current_block = 297269164980893549;
                break;
            }
            if *str as ::core::ffi::c_int == dec_sep as ::core::ffi::c_int {
                let fresh10 = p;
                p = p.offset(1);
                *fresh10 = '.' as i32 as ::core::ffi::c_char;
                str = str.offset(1);
                while str < end && *str as ::core::ffi::c_int >= '0' as i32
                    && *str as ::core::ffi::c_int <= '9' as i32
                {
                    let fresh11 = str;
                    str = str.offset(1);
                    let fresh12 = p;
                    p = p.offset(1);
                    *fresh12 = *fresh11;
                }
            }
            if *str as ::core::ffi::c_int == 'e' as i32
                || *str as ::core::ffi::c_int == 'E' as i32
            {
                let fresh13 = str;
                str = str.offset(1);
                let fresh14 = p;
                p = p.offset(1);
                *fresh14 = *fresh13;
                if str < end
                    && (*str as ::core::ffi::c_int == '+' as i32
                        || *str as ::core::ffi::c_int == '-' as i32)
                {
                    let fresh15 = str;
                    str = str.offset(1);
                    let fresh16 = p;
                    p = p.offset(1);
                    *fresh16 = *fresh15;
                }
                while str < end && *str as ::core::ffi::c_int >= '0' as i32
                    && *str as ::core::ffi::c_int <= '9' as i32
                {
                    let fresh17 = str;
                    str = str.offset(1);
                    let fresh18 = p;
                    p = p.offset(1);
                    *fresh18 = *fresh17;
                }
            }
            current_block = 4338462691184853296;
            break;
        } else {
            if !(flags & FILTER_FLAG_ALLOW_THOUSAND as zend_long != 0
                && !strchr(tsd_sep, *str as ::core::ffi::c_int).is_null())
            {
                current_block = 297269164980893549;
                break;
            }
            if if first as ::core::ffi::c_int != 0 {
                (n < 1 as ::core::ffi::c_int || n > 3 as ::core::ffi::c_int)
                    as ::core::ffi::c_int
            } else {
                (n != 3 as ::core::ffi::c_int) as ::core::ffi::c_int
            } != 0
            {
                current_block = 297269164980893549;
                break;
            }
            first = false_0 != 0;
            str = str.offset(1);
        }
    }
    match current_block {
        4338462691184853296 => {
            if !(str != end) {
                *p = 0 as ::core::ffi::c_char;
                match is_numeric_string(
                    num,
                    p.offset_from(num) as ::core::ffi::c_long as size_t,
                    &raw mut lval,
                    &raw mut dval,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int
                {
                    IS_LONG => {
                        current_block = 7088304678058811280;
                        match current_block {
                            4147808916260999942 => {
                                if dval == 0.
                                    && p.offset_from(num) as ::core::ffi::c_long
                                        > 1 as ::core::ffi::c_long
                                    && !strpbrk(
                                            num,
                                            b"123456789\0" as *const u8 as *const ::core::ffi::c_char,
                                        )
                                        .is_null() || dval.is_finite() as i32 == 0
                                {
                                    current_block = 297269164980893549;
                                } else if min_range_set != 0 && dval < min_range
                                    || max_range_set != 0 && dval > max_range
                                {
                                    current_block = 297269164980893549;
                                } else {
                                    zval_ptr_dtor(value as *mut zval);
                                    let mut __z_0: *mut zval = value;
                                    (*__z_0).value.dval = dval;
                                    (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                                    current_block = 12045739402850935335;
                                }
                            }
                            _ => {
                                if min_range_set != 0
                                    && (lval as ::core::ffi::c_double) < min_range
                                    || max_range_set != 0
                                        && lval as ::core::ffi::c_double > max_range
                                {
                                    current_block = 297269164980893549;
                                } else {
                                    zval_ptr_dtor(value as *mut zval);
                                    let mut __z: *mut zval = value;
                                    (*__z).value.dval = lval as ::core::ffi::c_double;
                                    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
                                    current_block = 12045739402850935335;
                                }
                            }
                        }
                        match current_block {
                            297269164980893549 => {}
                            _ => {
                                _efree(num as *mut ::core::ffi::c_void);
                                return SUCCESS;
                            }
                        }
                    }
                    IS_DOUBLE => {
                        current_block = 4147808916260999942;
                        match current_block {
                            4147808916260999942 => {
                                if dval == 0.
                                    && p.offset_from(num) as ::core::ffi::c_long
                                        > 1 as ::core::ffi::c_long
                                    && !strpbrk(
                                            num,
                                            b"123456789\0" as *const u8 as *const ::core::ffi::c_char,
                                        )
                                        .is_null() || dval.is_finite() as i32 == 0
                                {
                                    current_block = 297269164980893549;
                                } else if min_range_set != 0 && dval < min_range
                                    || max_range_set != 0 && dval > max_range
                                {
                                    current_block = 297269164980893549;
                                } else {
                                    zval_ptr_dtor(value as *mut zval);
                                    let mut __z_0: *mut zval = value;
                                    (*__z_0).value.dval = dval;
                                    (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                                    current_block = 12045739402850935335;
                                }
                            }
                            _ => {
                                if min_range_set != 0
                                    && (lval as ::core::ffi::c_double) < min_range
                                    || max_range_set != 0
                                        && lval as ::core::ffi::c_double > max_range
                                {
                                    current_block = 297269164980893549;
                                } else {
                                    zval_ptr_dtor(value as *mut zval);
                                    let mut __z: *mut zval = value;
                                    (*__z).value.dval = lval as ::core::ffi::c_double;
                                    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
                                    current_block = 12045739402850935335;
                                }
                            }
                        }
                        match current_block {
                            297269164980893549 => {}
                            _ => {
                                _efree(num as *mut ::core::ffi::c_void);
                                return SUCCESS;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    _efree(num as *mut ::core::ffi::c_void);
    if !executor_globals.exception.is_null() {
        return SUCCESS
    } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
        zval_ptr_dtor(value as *mut zval);
        (*value).u1.type_info = IS_NULL as uint32_t;
        return FAILURE;
    } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
        zval_ptr_dtor(value as *mut zval);
        (*value).u1.type_info = IS_NULL as uint32_t;
    } else {
        zval_ptr_dtor(value as *mut zval);
        (*value).u1.type_info = IS_FALSE as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_filter_validate_regexp(
    mut value: *mut zval,
    mut flags: zend_long,
    mut option_array: *mut zval,
    mut charset: *mut ::core::ffi::c_char,
) -> zend_result {
    let mut option_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut regexp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut regexp_set: ::core::ffi::c_int = 0;
    let mut re: *mut pcre2_code_8 = ::core::ptr::null_mut::<pcre2_code_8>();
    let mut match_data: *mut pcre2_match_data_8 = ::core::ptr::null_mut::<
        pcre2_match_data_8,
    >();
    let mut capture_count: uint32_t = 0;
    let mut rc: ::core::ffi::c_int = 0;
    regexp = ::core::ptr::null_mut::<zend_string>();
    regexp_set = 0 as ::core::ffi::c_int;
    if !option_array.is_null() {
        option_val = zend_hash_str_find_deref(
            (*option_array).value.arr,
            b"regexp\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !option_val.is_null() {
            if zval_get_type(option_val) as ::core::ffi::c_int == IS_STRING {
                regexp = (*option_val).value.str_0 as *mut zend_string;
                regexp_set = 1 as ::core::ffi::c_int;
            }
        }
    }
    if regexp_set == 0 {
        zend_value_error(
            b"%s(): \"regexp\" option is missing\0" as *const u8
                as *const ::core::ffi::c_char,
            get_active_function_name(),
        );
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    re = pcre_get_compiled_regex(regexp, &raw mut capture_count);
    if re.is_null() {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    match_data = php_pcre_create_match_data(capture_count, re);
    if match_data.is_null() {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    rc = php_pcre2_match(
        re,
        &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char as PCRE2_SPTR8,
        (*(*value).value.str_0).len,
        0 as size_t,
        0 as uint32_t,
        match_data,
        php_pcre_mctx(),
    );
    php_pcre_free_match_data(match_data);
    if rc < 0 as ::core::ffi::c_int {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_filter_validate_domain_ex(
    mut domain: *const zend_string,
    mut flags: zend_long,
) -> bool {
    let mut e: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut t: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut l: size_t = 0;
    let mut hostname: ::core::ffi::c_int = (flags & FILTER_FLAG_HOSTNAME as zend_long)
        as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_uchar = 1 as ::core::ffi::c_uchar;
    s = &raw const (*domain).val as *const ::core::ffi::c_char;
    l = (*domain).len;
    e = s.offset(l as isize);
    t = e.offset(-(1 as ::core::ffi::c_int as isize));
    if l > 0 as size_t && *t as ::core::ffi::c_int == '.' as i32 {
        e = t;
        l = l.wrapping_sub(1);
    }
    if l > 253 as size_t {
        return false_0 != 0;
    }
    if *s as ::core::ffi::c_int == '.' as i32
        || hostname != 0
            && *(*__ctype_b_loc())
                .offset(*s as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int == 0
    {
        return false_0 != 0;
    }
    while s < e {
        if *s as ::core::ffi::c_int == '.' as i32 {
            if *s.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '.' as i32
                || hostname != 0
                    && (*(*__ctype_b_loc())
                        .offset(
                            *s.offset(-(1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                        ) as ::core::ffi::c_int
                        & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int == 0
                        || *(*__ctype_b_loc())
                            .offset(
                                *s.offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                            ) as ::core::ffi::c_int
                            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort
                                as ::core::ffi::c_int == 0)
            {
                return false_0 != 0;
            }
            i = 1 as ::core::ffi::c_uchar;
        } else {
            if i as ::core::ffi::c_int > 63 as ::core::ffi::c_int
                || hostname != 0
                    && (*s as ::core::ffi::c_int != '-' as i32
                        || *s.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == '\0' as i32)
                    && *(*__ctype_b_loc())
                        .offset(
                            *s as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                        ) as ::core::ffi::c_int
                        & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int == 0
            {
                return false_0 != 0;
            }
            i = i.wrapping_add(1);
        }
        s = s.offset(1);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_filter_validate_domain(
    mut value: *mut zval,
    mut flags: zend_long,
    mut option_array: *mut zval,
    mut charset: *mut ::core::ffi::c_char,
) -> zend_result {
    if !php_filter_validate_domain_ex((*value).value.str_0, flags) {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    return SUCCESS;
}
unsafe extern "C" fn is_userinfo_valid(mut str: *const zend_string) -> bool {
    let mut p: *const ::core::ffi::c_char = &raw const (*str).val
        as *const ::core::ffi::c_char;
    while (p.offset_from(&raw const (*str).val as *const ::core::ffi::c_char)
        as ::core::ffi::c_long as size_t) < (*str).len
    {
        static mut valid: *const ::core::ffi::c_char = b"-._~!$&'()*+,;=:\0" as *const u8
            as *const ::core::ffi::c_char;
        if *(*__ctype_b_loc())
            .offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
            || *(*__ctype_b_loc())
                .offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
            || !strchr(valid, *p as ::core::ffi::c_int).is_null()
        {
            p = p.offset(1);
        } else if *p as ::core::ffi::c_int == '%' as i32
            && p.offset_from(&raw const (*str).val as *const ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t <= (*str).len.wrapping_sub(3 as size_t)
            && *(*__ctype_b_loc())
                .offset(
                    *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                        as ::core::ffi::c_int as isize,
                ) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
            && *(*__ctype_b_loc())
                .offset(
                    *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                        as ::core::ffi::c_int as isize,
                ) as ::core::ffi::c_int
                & _ISxdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
        {
            p = p.offset(3 as ::core::ffi::c_int as isize);
        } else {
            return false_0 != 0
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn php_filter_is_valid_ipv6_hostname(
    mut s: *const zend_string,
) -> bool {
    let mut e: *const ::core::ffi::c_char = (&raw const (*s).val
        as *const ::core::ffi::c_char)
        .offset((*s).len as isize);
    let mut t: *const ::core::ffi::c_char = e
        .offset(-(1 as ::core::ffi::c_int as isize));
    return *(&raw const (*s).val as *const ::core::ffi::c_char) as ::core::ffi::c_int
        == '[' as i32 && *t as ::core::ffi::c_int == ']' as i32
        && _php_filter_validate_ipv6(
            (&raw const (*s).val as *const ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            (*s).len.wrapping_sub(2 as size_t),
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ) as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_filter_validate_url(
    mut value: *mut zval,
    mut flags: zend_long,
    mut option_array: *mut zval,
    mut charset: *mut ::core::ffi::c_char,
) -> zend_result {
    let mut old_len: size_t = (*(*value).value.str_0).len;
    php_filter_url(value, flags, option_array, charset);
    if zval_get_type(value) as ::core::ffi::c_int != IS_STRING
        || old_len != (*(*value).value.str_0).len
    {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    let mut option_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut parser_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut parser_name_set: ::core::ffi::c_int = 0;
    parser_name = ::core::ptr::null_mut::<zend_string>();
    parser_name_set = 0 as ::core::ffi::c_int;
    if !option_array.is_null() {
        option_val = zend_hash_str_find_deref(
            (*option_array).value.arr,
            b"uri_parser_class\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !option_val.is_null() {
            if zval_get_type(option_val) as ::core::ffi::c_int == IS_STRING {
                parser_name = (*option_val).value.str_0 as *mut zend_string;
                parser_name_set = 1 as ::core::ffi::c_int;
            }
        }
    }
    let mut uri_parser: *const php_uri_parser = php_uri_get_parser(
        if parser_name_set != 0 {
            parser_name
        } else {
            ::core::ptr::null_mut::<zend_string>()
        },
    );
    if uri_parser.is_null() {
        zend_value_error(
            b"%s(): \"uri_parser_class\" option has invalid value\0" as *const u8
                as *const ::core::ffi::c_char,
            get_active_function_name(),
        );
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    let mut uri: *mut php_uri = php_uri_parse_to_struct(
        uri_parser,
        &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
        (*(*value).value.str_0).len,
        PHP_URI_COMPONENT_READ_MODE_RAW,
        true_0 != 0,
    );
    if uri.is_null() {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    if !(*uri).scheme.is_null()
        && ((*(*uri).scheme).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*(*uri).scheme).val as *mut ::core::ffi::c_char,
                (*(*uri).scheme).len,
                b"http\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
            || (*(*uri).scheme).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*(*uri).scheme).val as *mut ::core::ffi::c_char,
                    (*(*uri).scheme).len,
                    b"https\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0)
    {
        if (*uri).host.is_null() {
            php_uri_struct_free(uri);
            if !executor_globals.exception.is_null() {
                return SUCCESS
            } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
                return FAILURE;
            } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
            } else {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_FALSE as uint32_t;
            }
            return SUCCESS;
        }
        if strcmp((*uri_parser).name, PHP_URI_PARSER_PHP_PARSE_URL.as_ptr())
            == 0 as ::core::ffi::c_int && !php_filter_is_valid_ipv6_hostname((*uri).host)
            && !php_filter_validate_domain_ex(
                (*uri).host,
                FILTER_FLAG_HOSTNAME as zend_long,
            )
        {
            php_uri_struct_free(uri);
            if !executor_globals.exception.is_null() {
                return SUCCESS
            } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
                return FAILURE;
            } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
            } else {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_FALSE as uint32_t;
            }
            return SUCCESS;
        }
    }
    if (*uri).scheme.is_null()
        || (*uri).host.is_null()
            && (!zend_string_equals_cstr(
                (*uri).scheme,
                b"mailto\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_sub(1 as size_t),
            )
                && !zend_string_equals_cstr(
                    (*uri).scheme,
                    b"news\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                )
                && !zend_string_equals_cstr(
                    (*uri).scheme,
                    b"file\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ))
        || flags & FILTER_FLAG_PATH_REQUIRED as zend_long != 0 && (*uri).path.is_null()
        || flags & FILTER_FLAG_QUERY_REQUIRED as zend_long != 0 && (*uri).query.is_null()
    {
        php_uri_struct_free(uri);
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    if strcmp((*uri_parser).name, PHP_URI_PARSER_PHP_PARSE_URL.as_ptr())
        == 0 as ::core::ffi::c_int
        && (!(*uri).user.is_null() && !is_userinfo_valid((*uri).user)
            || !(*uri).password.is_null() && !is_userinfo_valid((*uri).password))
    {
        php_uri_struct_free(uri);
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    php_uri_struct_free(uri);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_filter_validate_email(
    mut value: *mut zval,
    mut flags: zend_long,
    mut option_array: *mut zval,
    mut charset: *mut ::core::ffi::c_char,
) -> zend_result {
    let mut re: *mut pcre2_code_8 = ::core::ptr::null_mut::<pcre2_code_8>();
    let mut match_data: *mut pcre2_match_data_8 = ::core::ptr::null_mut::<
        pcre2_match_data_8,
    >();
    let mut capture_count: uint32_t = 0;
    let mut sregexp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut rc: ::core::ffi::c_int = 0;
    let regexp0: [::core::ffi::c_char; 1098] = ::core::mem::transmute::<
        [u8; 1098],
        [::core::ffi::c_char; 1098],
    >(
        *b"/^(?!(?:(?:\\x22?\\x5C[\\x00-\\x7E]\\x22?)|(?:\\x22?[^\\x5C\\x22]\\x22?)){255,})(?!(?:(?:\\x22?\\x5C[\\x00-\\x7E]\\x22?)|(?:\\x22?[^\\x5C\\x22]\\x22?)){65,}@)(?:(?:[\\x21\\x23-\\x27\\x2A\\x2B\\x2D\\x2F-\\x39\\x3D\\x3F\\x5E-\\x7E\\pL\\pN]+)|(?:\\x22(?:[\\x01-\\x08\\x0B\\x0C\\x0E-\\x1F\\x21\\x23-\\x5B\\x5D-\\x7F\\pL\\pN]|(?:\\x5C[\\x00-\\x7F]))*\\x22))(?:\\.(?:(?:[\\x21\\x23-\\x27\\x2A\\x2B\\x2D\\x2F-\\x39\\x3D\\x3F\\x5E-\\x7E\\pL\\pN]+)|(?:\\x22(?:[\\x01-\\x08\\x0B\\x0C\\x0E-\\x1F\\x21\\x23-\\x5B\\x5D-\\x7F\\pL\\pN]|(?:\\x5C[\\x00-\\x7F]))*\\x22)))*@(?:(?:(?!.*[^.]{64,})(?:(?:(?:xn--)?[a-z0-9]+(?:-+[a-z0-9]+)*\\.){1,126}){1,}(?:(?:[a-z][a-z0-9]*)|(?:(?:xn--)[a-z0-9]+))(?:-+[a-z0-9]+)*)|(?:\\[(?:(?:IPv6:(?:(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){7})|(?:(?!(?:.*[a-f0-9][:\\]]){7,})(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,5})?::(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,5})?)))|(?:(?:IPv6:(?:(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){5}:)|(?:(?!(?:.*[a-f0-9]:){5,})(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,3})?::(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,3}:)?)))?(?:(?:25[0-5])|(?:2[0-4][0-9])|(?:1[0-9]{2})|(?:[1-9]?[0-9]))(?:\\.(?:(?:25[0-5])|(?:2[0-4][0-9])|(?:1[0-9]{2})|(?:[1-9]?[0-9]))){3}))\\]))$/iDu\0",
    );
    let regexp1: [::core::ffi::c_char; 1073] = ::core::mem::transmute::<
        [u8; 1073],
        [::core::ffi::c_char; 1073],
    >(
        *b"/^(?!(?:(?:\\x22?\\x5C[\\x00-\\x7E]\\x22?)|(?:\\x22?[^\\x5C\\x22]\\x22?)){255,})(?!(?:(?:\\x22?\\x5C[\\x00-\\x7E]\\x22?)|(?:\\x22?[^\\x5C\\x22]\\x22?)){65,}@)(?:(?:[\\x21\\x23-\\x27\\x2A\\x2B\\x2D\\x2F-\\x39\\x3D\\x3F\\x5E-\\x7E]+)|(?:\\x22(?:[\\x01-\\x08\\x0B\\x0C\\x0E-\\x1F\\x21\\x23-\\x5B\\x5D-\\x7F]|(?:\\x5C[\\x00-\\x7F]))*\\x22))(?:\\.(?:(?:[\\x21\\x23-\\x27\\x2A\\x2B\\x2D\\x2F-\\x39\\x3D\\x3F\\x5E-\\x7E]+)|(?:\\x22(?:[\\x01-\\x08\\x0B\\x0C\\x0E-\\x1F\\x21\\x23-\\x5B\\x5D-\\x7F]|(?:\\x5C[\\x00-\\x7F]))*\\x22)))*@(?:(?:(?!.*[^.]{64,})(?:(?:(?:xn--)?[a-z0-9]+(?:-+[a-z0-9]+)*\\.){1,126}){1,}(?:(?:[a-z][a-z0-9]*)|(?:(?:xn--)[a-z0-9]+))(?:-+[a-z0-9]+)*)|(?:\\[(?:(?:IPv6:(?:(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){7})|(?:(?!(?:.*[a-f0-9][:\\]]){7,})(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,5})?::(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,5})?)))|(?:(?:IPv6:(?:(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){5}:)|(?:(?!(?:.*[a-f0-9]:){5,})(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,3})?::(?:[a-f0-9]{1,4}(?::[a-f0-9]{1,4}){0,3}:)?)))?(?:(?:25[0-5])|(?:2[0-4][0-9])|(?:1[0-9]{2})|(?:[1-9]?[0-9]))(?:\\.(?:(?:25[0-5])|(?:2[0-4][0-9])|(?:1[0-9]{2})|(?:[1-9]?[0-9]))){3}))\\]))$/iD\0",
    );
    let mut regexp: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut regexp_len: size_t = 0;
    if flags & FILTER_FLAG_EMAIL_UNICODE as zend_long != 0 {
        regexp = &raw const regexp0 as *const ::core::ffi::c_char;
        regexp_len = (::core::mem::size_of::<[::core::ffi::c_char; 1098]>() as usize)
            .wrapping_sub(1 as usize) as size_t;
    } else {
        regexp = &raw const regexp1 as *const ::core::ffi::c_char;
        regexp_len = (::core::mem::size_of::<[::core::ffi::c_char; 1073]>() as usize)
            .wrapping_sub(1 as usize) as size_t;
    }
    if (*(*value).value.str_0).len > 320 as size_t {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    sregexp = zend_string_init(regexp, regexp_len, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    re = pcre_get_compiled_regex(sregexp, &raw mut capture_count);
    zend_string_release_ex(sregexp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    if re.is_null() {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    match_data = php_pcre_create_match_data(capture_count, re);
    if match_data.is_null() {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    rc = php_pcre2_match(
        re,
        &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char as PCRE2_SPTR8,
        (*(*value).value.str_0).len,
        0 as size_t,
        0 as uint32_t,
        match_data,
        php_pcre_mctx(),
    );
    php_pcre_free_match_data(match_data);
    if rc < 0 as ::core::ffi::c_int {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    return SUCCESS;
}
unsafe extern "C" fn _php_filter_validate_ipv4(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut ip: *mut ::core::ffi::c_int,
) -> bool {
    let mut end: *const ::core::ffi::c_char = str.offset(str_len as isize);
    let mut num: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while str < end {
        let mut leading_zero: bool = false;
        if (*str as ::core::ffi::c_int) < '0' as i32
            || *str as ::core::ffi::c_int > '9' as i32
        {
            return false_0 != 0;
        }
        leading_zero = *str as ::core::ffi::c_int == '0' as i32;
        m = 1 as ::core::ffi::c_int;
        let fresh23 = str;
        str = str.offset(1);
        num = *fresh23 as ::core::ffi::c_int - '0' as i32;
        while str < end
            && (*str as ::core::ffi::c_int >= '0' as i32
                && *str as ::core::ffi::c_int <= '9' as i32)
        {
            let fresh24 = str;
            str = str.offset(1);
            num = num * 10 as ::core::ffi::c_int
                + (*fresh24 as ::core::ffi::c_int - '0' as i32);
            if num > 255 as ::core::ffi::c_int
                || {
                    m += 1;
                    m > 3 as ::core::ffi::c_int
                }
            {
                return false_0 != 0;
            }
        }
        if leading_zero as ::core::ffi::c_int != 0
            && (num != 0 as ::core::ffi::c_int || m > 1 as ::core::ffi::c_int)
        {
            return false_0 != 0;
        }
        let fresh25 = n;
        n = n + 1;
        *ip.offset(fresh25 as isize) = num;
        if n == 4 as ::core::ffi::c_int {
            return str == end
        } else if str >= end
            || {
                let fresh26 = str;
                str = str.offset(1);
                *fresh26 as ::core::ffi::c_int != '.' as i32
            }
        {
            return false_0 != 0
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn _php_filter_validate_ipv6(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut ip: *mut ::core::ffi::c_int,
) -> bool {
    let mut compressed_pos: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut blocks: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut num: ::core::ffi::c_uint = 0;
    let mut n: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut ipv4: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ip4elm: [::core::ffi::c_int; 4] = [0; 4];
    let mut s: *const ::core::ffi::c_char = str;
    if memchr(str as *const ::core::ffi::c_void, ':' as i32, str_len).is_null() {
        return 0 as ::core::ffi::c_int != 0;
    }
    ipv4 = memchr(str as *const ::core::ffi::c_void, '.' as i32, str_len)
        as *const ::core::ffi::c_char;
    if !ipv4.is_null() {
        while ipv4 > str
            && *ipv4.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                != ':' as i32
        {
            ipv4 = ipv4.offset(-1);
        }
        if !_php_filter_validate_ipv4(
            ipv4,
            str_len.wrapping_sub(ipv4.offset_from(str) as ::core::ffi::c_long as size_t),
            &raw mut ip4elm as *mut ::core::ffi::c_int,
        ) {
            return 0 as ::core::ffi::c_int != 0;
        }
        str_len = ipv4.offset_from(str) as ::core::ffi::c_long as size_t;
        if str_len < 2 as size_t {
            return 0 as ::core::ffi::c_int != 0;
        }
        if *ipv4.offset(-(2 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
            != ':' as i32
        {
            str_len = str_len.wrapping_sub(1);
        }
        blocks = 2 as ::core::ffi::c_int;
    }
    end = str.offset(str_len as isize);
    while str < end {
        if *str as ::core::ffi::c_int == ':' as i32 {
            str = str.offset(1);
            if str >= end {
                return false_0 != 0;
            }
            if *str as ::core::ffi::c_int == ':' as i32 {
                if compressed_pos >= 0 as ::core::ffi::c_int {
                    return false_0 != 0;
                }
                if !ip.is_null() && blocks < 8 as ::core::ffi::c_int {
                    *ip.offset(blocks as isize) = -(1 as ::core::ffi::c_int);
                }
                let fresh19 = blocks;
                blocks = blocks + 1;
                compressed_pos = fresh19;
                str = str.offset(1);
                if str == end {
                    if blocks > 8 as ::core::ffi::c_int {
                        return false_0 != 0;
                    }
                    break;
                }
            } else if str.offset(-(1 as ::core::ffi::c_int as isize)) == s {
                return false_0 != 0
            }
        }
        n = 0 as ::core::ffi::c_uint;
        num = n;
        while str < end {
            if *str as ::core::ffi::c_int >= '0' as i32
                && *str as ::core::ffi::c_int <= '9' as i32
            {
                num = (16 as ::core::ffi::c_uint)
                    .wrapping_mul(num)
                    .wrapping_add(
                        (*str as ::core::ffi::c_int - '0' as i32) as ::core::ffi::c_uint,
                    );
            } else if *str as ::core::ffi::c_int >= 'a' as i32
                && *str as ::core::ffi::c_int <= 'f' as i32
            {
                num = (16 as ::core::ffi::c_uint)
                    .wrapping_mul(num)
                    .wrapping_add(
                        (*str as ::core::ffi::c_int - 'a' as i32) as ::core::ffi::c_uint,
                    )
                    .wrapping_add(10 as ::core::ffi::c_uint);
            } else {
                if !(*str as ::core::ffi::c_int >= 'A' as i32
                    && *str as ::core::ffi::c_int <= 'F' as i32)
                {
                    break;
                }
                num = (16 as ::core::ffi::c_uint)
                    .wrapping_mul(num)
                    .wrapping_add(
                        (*str as ::core::ffi::c_int - 'A' as i32) as ::core::ffi::c_uint,
                    )
                    .wrapping_add(10 as ::core::ffi::c_uint);
            }
            n = n.wrapping_add(1);
            str = str.offset(1);
        }
        if !ip.is_null() && blocks < 8 as ::core::ffi::c_int {
            *ip.offset(blocks as isize) = num as ::core::ffi::c_int;
        }
        if n < 1 as ::core::ffi::c_uint || n > 4 as ::core::ffi::c_uint {
            return false_0 != 0;
        }
        blocks += 1;
        if blocks > 8 as ::core::ffi::c_int {
            return false_0 != 0;
        }
    }
    if !ip.is_null() && !ipv4.is_null() {
        i = 0 as ::core::ffi::c_int;
        while i < 5 as ::core::ffi::c_int {
            *ip.offset(i as isize) = 0 as ::core::ffi::c_int;
            i += 1;
        }
        let fresh20 = i;
        i = i + 1;
        *ip.offset(fresh20 as isize) = 0xffff as ::core::ffi::c_int;
        let fresh21 = i;
        i = i + 1;
        *ip.offset(fresh21 as isize) = 256 as ::core::ffi::c_int
            * ip4elm[0 as ::core::ffi::c_int as usize]
            + ip4elm[1 as ::core::ffi::c_int as usize];
        let fresh22 = i;
        i = i + 1;
        *ip.offset(fresh22 as isize) = 256 as ::core::ffi::c_int
            * ip4elm[2 as ::core::ffi::c_int as usize]
            + ip4elm[3 as ::core::ffi::c_int as usize];
    } else if !ip.is_null() && compressed_pos >= 0 as ::core::ffi::c_int
        && blocks <= 8 as ::core::ffi::c_int
    {
        let mut offset: ::core::ffi::c_int = 8 as ::core::ffi::c_int - blocks;
        i = 7 as ::core::ffi::c_int;
        while i > compressed_pos + offset {
            *ip.offset(i as isize) = *ip.offset((i - offset) as isize);
            i -= 1;
        }
        i = compressed_pos + offset;
        while i >= compressed_pos {
            *ip.offset(i as isize) = 0 as ::core::ffi::c_int;
            i -= 1;
        }
    }
    return compressed_pos >= 0 as ::core::ffi::c_int && blocks <= 8 as ::core::ffi::c_int
        || blocks == 8 as ::core::ffi::c_int;
}
unsafe extern "C" fn ipv4_get_status_flags(
    mut ip: *const ::core::ffi::c_int,
    mut global: *mut bool,
    mut reserved: *mut bool,
    mut private: *mut bool,
) -> bool {
    *global = false_0 != 0;
    *reserved = false_0 != 0;
    *private = false_0 != 0;
    if *ip.offset(0 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int {
        *reserved = true_0 != 0;
    } else if *ip.offset(0 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(1 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(2 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(3 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
    {
        *reserved = true_0 != 0;
    } else if *ip.offset(0 as ::core::ffi::c_int as isize) == 10 as ::core::ffi::c_int {
        *private = true_0 != 0;
    } else if !(*ip.offset(0 as ::core::ffi::c_int as isize) == 100 as ::core::ffi::c_int
        && *ip.offset(1 as ::core::ffi::c_int as isize) >= 64 as ::core::ffi::c_int
        && *ip.offset(1 as ::core::ffi::c_int as isize) <= 127 as ::core::ffi::c_int)
    {
        if *ip.offset(0 as ::core::ffi::c_int as isize) == 127 as ::core::ffi::c_int {
            *reserved = true_0 != 0;
        } else if *ip.offset(0 as ::core::ffi::c_int as isize)
            == 169 as ::core::ffi::c_int
            && *ip.offset(1 as ::core::ffi::c_int as isize) == 254 as ::core::ffi::c_int
        {
            *reserved = true_0 != 0;
        } else if *ip.offset(0 as ::core::ffi::c_int as isize)
            == 172 as ::core::ffi::c_int
            && *ip.offset(1 as ::core::ffi::c_int as isize) >= 16 as ::core::ffi::c_int
            && *ip.offset(1 as ::core::ffi::c_int as isize) <= 31 as ::core::ffi::c_int
        {
            *private = true_0 != 0;
        } else if !(*ip.offset(0 as ::core::ffi::c_int as isize)
            == 192 as ::core::ffi::c_int
            && *ip.offset(1 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
            && *ip.offset(2 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int)
        {
            if !(*ip.offset(0 as ::core::ffi::c_int as isize)
                == 192 as ::core::ffi::c_int
                && *ip.offset(1 as ::core::ffi::c_int as isize)
                    == 0 as ::core::ffi::c_int
                && *ip.offset(2 as ::core::ffi::c_int as isize)
                    == 0 as ::core::ffi::c_int
                && *ip.offset(3 as ::core::ffi::c_int as isize)
                    >= 0 as ::core::ffi::c_int
                && *ip.offset(3 as ::core::ffi::c_int as isize)
                    <= 7 as ::core::ffi::c_int)
            {
                if !(*ip.offset(0 as ::core::ffi::c_int as isize)
                    == 192 as ::core::ffi::c_int
                    && *ip.offset(1 as ::core::ffi::c_int as isize)
                        == 0 as ::core::ffi::c_int
                    && *ip.offset(2 as ::core::ffi::c_int as isize)
                        == 2 as ::core::ffi::c_int)
                {
                    if *ip.offset(0 as ::core::ffi::c_int as isize)
                        == 192 as ::core::ffi::c_int
                        && *ip.offset(1 as ::core::ffi::c_int as isize)
                            == 88 as ::core::ffi::c_int
                        && *ip.offset(2 as ::core::ffi::c_int as isize)
                            == 99 as ::core::ffi::c_int
                    {
                        *global = true_0 != 0;
                    } else if *ip.offset(0 as ::core::ffi::c_int as isize)
                        == 192 as ::core::ffi::c_int
                        && *ip.offset(1 as ::core::ffi::c_int as isize)
                            == 168 as ::core::ffi::c_int
                    {
                        *private = true_0 != 0;
                    } else if !(*ip.offset(0 as ::core::ffi::c_int as isize)
                        == 198 as ::core::ffi::c_int
                        && *ip.offset(1 as ::core::ffi::c_int as isize)
                            >= 18 as ::core::ffi::c_int
                        && *ip.offset(1 as ::core::ffi::c_int as isize)
                            <= 19 as ::core::ffi::c_int)
                    {
                        if !(*ip.offset(0 as ::core::ffi::c_int as isize)
                            == 198 as ::core::ffi::c_int
                            && *ip.offset(1 as ::core::ffi::c_int as isize)
                                == 51 as ::core::ffi::c_int
                            && *ip.offset(2 as ::core::ffi::c_int as isize)
                                == 100 as ::core::ffi::c_int)
                        {
                            if !(*ip.offset(0 as ::core::ffi::c_int as isize)
                                == 203 as ::core::ffi::c_int
                                && *ip.offset(1 as ::core::ffi::c_int as isize)
                                    == 0 as ::core::ffi::c_int
                                && *ip.offset(2 as ::core::ffi::c_int as isize)
                                    == 113 as ::core::ffi::c_int)
                            {
                                if *ip.offset(0 as ::core::ffi::c_int as isize)
                                    >= 240 as ::core::ffi::c_int
                                    && *ip.offset(1 as ::core::ffi::c_int as isize)
                                        <= 255 as ::core::ffi::c_int
                                {
                                    *reserved = true_0 != 0;
                                } else if *ip.offset(0 as ::core::ffi::c_int as isize)
                                    == 255 as ::core::ffi::c_int
                                    && *ip.offset(1 as ::core::ffi::c_int as isize)
                                        == 255 as ::core::ffi::c_int
                                    && *ip.offset(2 as ::core::ffi::c_int as isize)
                                        == 255 as ::core::ffi::c_int
                                    && *ip.offset(3 as ::core::ffi::c_int as isize)
                                        == 255 as ::core::ffi::c_int
                                {
                                    *reserved = true_0 != 0;
                                } else {
                                    return false_0 != 0
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn ipv6_get_status_flags(
    mut ip: *const ::core::ffi::c_int,
    mut global: *mut bool,
    mut reserved: *mut bool,
    mut private: *mut bool,
) -> bool {
    *global = false_0 != 0;
    *reserved = false_0 != 0;
    *private = false_0 != 0;
    if *ip.offset(0 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(1 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(2 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(3 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(4 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(5 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(6 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(7 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
    {
        *reserved = true_0 != 0;
    } else if *ip.offset(0 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(1 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(2 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(3 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(4 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(5 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(6 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(7 as ::core::ffi::c_int as isize) == 1 as ::core::ffi::c_int
    {
        *reserved = true_0 != 0;
    } else if *ip.offset(0 as ::core::ffi::c_int as isize) == 0x64 as ::core::ffi::c_int
        && *ip.offset(1 as ::core::ffi::c_int as isize) == 0xff9b as ::core::ffi::c_int
    {
        *global = true_0 != 0;
    } else if *ip.offset(0 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(1 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(2 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(3 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(4 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(5 as ::core::ffi::c_int as isize) == 0xffff as ::core::ffi::c_int
    {
        *reserved = true_0 != 0;
    } else if !(*ip.offset(0 as ::core::ffi::c_int as isize)
        == 0x100 as ::core::ffi::c_int
        && *ip.offset(1 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(2 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
        && *ip.offset(3 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int)
    {
        if !(*ip.offset(0 as ::core::ffi::c_int as isize) == 0x2001 as ::core::ffi::c_int
            && *ip.offset(1 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int)
        {
            if !(*ip.offset(0 as ::core::ffi::c_int as isize)
                == 0x2001 as ::core::ffi::c_int
                && *ip.offset(1 as ::core::ffi::c_int as isize)
                    <= 0x1ff as ::core::ffi::c_int)
            {
                if !(*ip.offset(0 as ::core::ffi::c_int as isize)
                    == 0x2001 as ::core::ffi::c_int
                    && *ip.offset(1 as ::core::ffi::c_int as isize)
                        == 0x2 as ::core::ffi::c_int
                    && *ip.offset(2 as ::core::ffi::c_int as isize)
                        == 0 as ::core::ffi::c_int)
                {
                    if !(*ip.offset(0 as ::core::ffi::c_int as isize)
                        == 0x2001 as ::core::ffi::c_int
                        && *ip.offset(1 as ::core::ffi::c_int as isize)
                            == 0xdb8 as ::core::ffi::c_int)
                    {
                        if !(*ip.offset(0 as ::core::ffi::c_int as isize)
                            == 0x2001 as ::core::ffi::c_int
                            && *ip.offset(1 as ::core::ffi::c_int as isize)
                                >= 0x10 as ::core::ffi::c_int
                            && *ip.offset(1 as ::core::ffi::c_int as isize)
                                <= 0x1f as ::core::ffi::c_int)
                        {
                            if !(*ip.offset(0 as ::core::ffi::c_int as isize)
                                == 0x2002 as ::core::ffi::c_int)
                            {
                                if *ip.offset(0 as ::core::ffi::c_int as isize)
                                    >= 0xfc00 as ::core::ffi::c_int
                                    && *ip.offset(0 as ::core::ffi::c_int as isize)
                                        <= 0xfdff as ::core::ffi::c_int
                                {
                                    *private = true_0 != 0;
                                } else if *ip.offset(0 as ::core::ffi::c_int as isize)
                                    >= 0xfe80 as ::core::ffi::c_int
                                    && *ip.offset(0 as ::core::ffi::c_int as isize)
                                        <= 0xfebf as ::core::ffi::c_int
                                {
                                    *reserved = true_0 != 0;
                                } else {
                                    return false_0 != 0
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_filter_validate_ip(
    mut value: *mut zval,
    mut flags: zend_long,
    mut option_array: *mut zval,
    mut charset: *mut ::core::ffi::c_char,
) -> zend_result {
    let mut ip: [::core::ffi::c_int; 8] = [0; 8];
    let mut mode: ::core::ffi::c_int = 0;
    let mut flag_global: bool = false;
    let mut flag_reserved: bool = false;
    let mut flag_private: bool = false;
    if !memchr(
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            ':' as i32,
            (*(*value).value.str_0).len,
        )
        .is_null()
    {
        mode = FORMAT_IPV6;
    } else if !memchr(
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            '.' as i32,
            (*(*value).value.str_0).len,
        )
        .is_null()
    {
        mode = FORMAT_IPV4;
    } else {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    if !(flags & FILTER_FLAG_IPV4 as zend_long != 0
        && flags & FILTER_FLAG_IPV6 as zend_long != 0)
    {
        if flags & FILTER_FLAG_IPV4 as zend_long != 0 && mode == FORMAT_IPV6 {
            if !executor_globals.exception.is_null() {
                return SUCCESS
            } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
                return FAILURE;
            } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
            } else {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_FALSE as uint32_t;
            }
            return SUCCESS;
        } else if flags & FILTER_FLAG_IPV6 as zend_long != 0 && mode == FORMAT_IPV4 {
            if !executor_globals.exception.is_null() {
                return SUCCESS
            } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
                return FAILURE;
            } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
            } else {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_FALSE as uint32_t;
            }
            return SUCCESS;
        }
    }
    if mode == FORMAT_IPV4 {
        if !_php_filter_validate_ipv4(
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*value).value.str_0).len,
            &raw mut ip as *mut ::core::ffi::c_int,
        ) {
            if !executor_globals.exception.is_null() {
                return SUCCESS
            } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
                return FAILURE;
            } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
            } else {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_FALSE as uint32_t;
            }
            return SUCCESS;
        }
        if !ipv4_get_status_flags(
            &raw mut ip as *mut ::core::ffi::c_int as *const ::core::ffi::c_int,
            &raw mut flag_global,
            &raw mut flag_reserved,
            &raw mut flag_private,
        ) {
            return SUCCESS;
        }
    } else if mode == FORMAT_IPV6 {
        if !_php_filter_validate_ipv6(
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*value).value.str_0).len,
            &raw mut ip as *mut ::core::ffi::c_int,
        ) {
            if !executor_globals.exception.is_null() {
                return SUCCESS
            } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
                return FAILURE;
            } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
            } else {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_FALSE as uint32_t;
            }
            return SUCCESS;
        }
        if !ipv6_get_status_flags(
            &raw mut ip as *mut ::core::ffi::c_int as *const ::core::ffi::c_int,
            &raw mut flag_global,
            &raw mut flag_reserved,
            &raw mut flag_private,
        ) {
            return SUCCESS;
        }
    }
    if flags & FILTER_FLAG_GLOBAL_RANGE as zend_long != 0
        && flag_global as ::core::ffi::c_int != true_0
    {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    if flags & FILTER_FLAG_NO_PRIV_RANGE as zend_long != 0
        && flag_private as ::core::ffi::c_int == true_0
    {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    if flags & FILTER_FLAG_NO_RES_RANGE as zend_long != 0
        && flag_reserved as ::core::ffi::c_int == true_0
    {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_filter_validate_mac(
    mut value: *mut zval,
    mut flags: zend_long,
    mut option_array: *mut zval,
    mut charset: *mut ::core::ffi::c_char,
) -> zend_result {
    let mut input: *const ::core::ffi::c_char = &raw mut (*(*value).value.str_0).val
        as *mut ::core::ffi::c_char;
    let mut input_len: size_t = (*(*value).value.str_0).len;
    let mut tokens: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut exp_separator_set: ::core::ffi::c_int = 0;
    let mut exp_separator_len: size_t = 0;
    let mut separator: ::core::ffi::c_char = 0;
    let mut exp_separator: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ret: zend_long = 0 as zend_long;
    let mut option_val: *mut zval = ::core::ptr::null_mut::<zval>();
    exp_separator = ::core::ptr::null_mut::<::core::ffi::c_char>();
    exp_separator_set = 0 as ::core::ffi::c_int;
    exp_separator_len = 0 as size_t;
    if !option_array.is_null() {
        option_val = zend_hash_str_find_deref(
            (*option_array).value.arr,
            b"separator\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if !option_val.is_null() {
            if zval_get_type(option_val) as ::core::ffi::c_int == IS_STRING {
                exp_separator = &raw mut (*(*option_val).value.str_0).val
                    as *mut ::core::ffi::c_char;
                exp_separator_len = (*(*option_val).value.str_0).len;
                exp_separator_set = 1 as ::core::ffi::c_int;
            }
        }
    }
    if exp_separator_set != 0 && exp_separator_len != 1 as size_t {
        zend_value_error(
            b"%s(): \"separator\" option must be one character long\0" as *const u8
                as *const ::core::ffi::c_char,
            get_active_function_name(),
        );
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    if 14 as size_t == input_len {
        tokens = 3 as ::core::ffi::c_int;
        length = 4 as ::core::ffi::c_int;
        separator = '.' as i32 as ::core::ffi::c_char;
    } else if 17 as size_t == input_len
        && *input.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '-' as i32
    {
        tokens = 6 as ::core::ffi::c_int;
        length = 2 as ::core::ffi::c_int;
        separator = '-' as i32 as ::core::ffi::c_char;
    } else if 17 as size_t == input_len
        && *input.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ':' as i32
    {
        tokens = 6 as ::core::ffi::c_int;
        length = 2 as ::core::ffi::c_int;
        separator = ':' as i32 as ::core::ffi::c_char;
    } else {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    if exp_separator_set != 0
        && separator as ::core::ffi::c_int
            != *exp_separator.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
    {
        if !executor_globals.exception.is_null() {
            return SUCCESS
        } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
            return FAILURE;
        } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_NULL as uint32_t;
        } else {
            zval_ptr_dtor(value as *mut zval);
            (*value).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS;
    }
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < tokens {
        let mut offset: ::core::ffi::c_int = i * (length + 1 as ::core::ffi::c_int);
        if i < tokens - 1 as ::core::ffi::c_int
            && *input.offset((offset + length) as isize) as ::core::ffi::c_int
                != separator as ::core::ffi::c_int
        {
            if !executor_globals.exception.is_null() {
                return SUCCESS
            } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
                return FAILURE;
            } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
            } else {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_FALSE as uint32_t;
            }
            return SUCCESS;
        }
        if !php_filter_parse_hex(
            input.offset(offset as isize),
            length as size_t,
            &raw mut ret,
        ) {
            if !executor_globals.exception.is_null() {
                return SUCCESS
            } else if flags & FILTER_THROW_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
                return FAILURE;
            } else if flags & FILTER_NULL_ON_FAILURE as zend_long != 0 {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_NULL as uint32_t;
            } else {
                zval_ptr_dtor(value as *mut zval);
                (*value).u1.type_info = IS_FALSE as uint32_t;
            }
            return SUCCESS;
        }
        i += 1;
    }
    return SUCCESS;
}
