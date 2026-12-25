extern "C" {







    fn strtoul(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulong;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_make_compiled_string_description(
        name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn add_assoc_bool_ex(arg: *mut zval, key: *const ::core::ffi::c_char, key_len: size_t, b: bool);
    fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_index_bool(arg: *mut zval, index: zend_ulong, b: bool);
    fn add_index_stringl(
        arg: *mut zval,
        index: zend_ulong,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
    ) -> zend_result;
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_arr(
        ref_0: *mut zend_reference,
        arr: *mut zend_array,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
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
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn _convert_to_string(op: *mut zval);
    static mut executor_globals: zend_executor_globals;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    static mut mbstring_globals: zend_mbstring_globals;
    static mut OnigEncodingASCII: OnigEncodingType;
    static mut OnigEncodingISO_8859_1: OnigEncodingType;
    static mut OnigEncodingISO_8859_2: OnigEncodingType;
    static mut OnigEncodingISO_8859_3: OnigEncodingType;
    static mut OnigEncodingISO_8859_4: OnigEncodingType;
    static mut OnigEncodingISO_8859_5: OnigEncodingType;
    static mut OnigEncodingISO_8859_6: OnigEncodingType;
    static mut OnigEncodingISO_8859_7: OnigEncodingType;
    static mut OnigEncodingISO_8859_8: OnigEncodingType;
    static mut OnigEncodingISO_8859_9: OnigEncodingType;
    static mut OnigEncodingISO_8859_10: OnigEncodingType;
    static mut OnigEncodingISO_8859_11: OnigEncodingType;
    static mut OnigEncodingISO_8859_13: OnigEncodingType;
    static mut OnigEncodingISO_8859_14: OnigEncodingType;
    static mut OnigEncodingISO_8859_15: OnigEncodingType;
    static mut OnigEncodingISO_8859_16: OnigEncodingType;
    static mut OnigEncodingUTF8: OnigEncodingType;
    static mut OnigEncodingUTF16_BE: OnigEncodingType;
    static mut OnigEncodingUTF16_LE: OnigEncodingType;
    static mut OnigEncodingUTF32_BE: OnigEncodingType;
    static mut OnigEncodingUTF32_LE: OnigEncodingType;
    static mut OnigEncodingEUC_JP: OnigEncodingType;
    static mut OnigEncodingEUC_TW: OnigEncodingType;
    static mut OnigEncodingEUC_KR: OnigEncodingType;
    static mut OnigEncodingEUC_CN: OnigEncodingType;
    static mut OnigEncodingSJIS: OnigEncodingType;
    static mut OnigEncodingKOI8_R: OnigEncodingType;
    static mut OnigEncodingBIG5: OnigEncodingType;
    static mut OnigSyntaxPosixBasic: OnigSyntaxType;
    static mut OnigSyntaxPosixExtended: OnigSyntaxType;
    static mut OnigSyntaxEmacs: OnigSyntaxType;
    static mut OnigSyntaxGrep: OnigSyntaxType;
    static mut OnigSyntaxGnuRegex: OnigSyntaxType;
    static mut OnigSyntaxJava: OnigSyntaxType;
    static mut OnigSyntaxPerl: OnigSyntaxType;
    static mut OnigSyntaxRuby: OnigSyntaxType;
    fn onig_init() -> ::core::ffi::c_int;
    fn onig_error_code_to_str(
        s: *mut OnigUChar,
        err_code: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn onig_new(
        _: *mut OnigRegex,
        pattern: *const OnigUChar,
        pattern_end: *const OnigUChar,
        option: OnigOptionType,
        enc: OnigEncoding,
        syntax: *mut OnigSyntaxType,
        einfo: *mut OnigErrorInfo,
    ) -> ::core::ffi::c_int;
    fn onig_free(_: OnigRegex);
    fn onig_search_with_param(
        _: OnigRegex,
        str: *const OnigUChar,
        end: *const OnigUChar,
        start: *const OnigUChar,
        range: *const OnigUChar,
        region: *mut OnigRegion,
        option: OnigOptionType,
        mp: *mut OnigMatchParam,
    ) -> ::core::ffi::c_int;
    fn onig_match_with_param(
        _: OnigRegex,
        str: *const OnigUChar,
        end: *const OnigUChar,
        at: *const OnigUChar,
        region: *mut OnigRegion,
        option: OnigOptionType,
        mp: *mut OnigMatchParam,
    ) -> ::core::ffi::c_int;
    fn onig_region_new() -> *mut OnigRegion;
    fn onig_region_free(region: *mut OnigRegion, free_self: ::core::ffi::c_int);
    fn onig_name_to_backref_number(
        reg: OnigRegex,
        name: *const OnigUChar,
        name_end: *const OnigUChar,
        region: *mut OnigRegion,
    ) -> ::core::ffi::c_int;
    fn onig_foreach_name(
        reg: OnigRegex,
        func: Option<
            unsafe extern "C" fn(
                *const OnigUChar,
                *const OnigUChar,
                ::core::ffi::c_int,
                *mut ::core::ffi::c_int,
                OnigRegex,
                *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
        >,
        arg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn onig_number_of_names(reg: OnigRegex) -> ::core::ffi::c_int;
    fn onig_noname_group_capture_is_active(reg: OnigRegex) -> ::core::ffi::c_int;
    fn onig_get_encoding(reg: OnigRegex) -> OnigEncoding;
    fn onig_get_options(reg: OnigRegex) -> OnigOptionType;
    fn onig_get_syntax(reg: OnigRegex) -> *mut OnigSyntaxType;
    fn onig_end() -> ::core::ffi::c_int;
    fn onig_new_match_param() -> *mut OnigMatchParam;
    fn onig_free_match_param(p: *mut OnigMatchParam);
    fn onig_initialize_match_param(mp: *mut OnigMatchParam) -> ::core::ffi::c_int;
    fn onig_set_match_stack_limit_size_of_match_param(
        param: *mut OnigMatchParam,
        limit: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn onig_set_retry_limit_in_match_of_match_param(
        param: *mut OnigMatchParam,
        limit: ::core::ffi::c_ulong,
    ) -> ::core::ffi::c_int;
    static mbfl_encoding_utf8: mbfl_encoding;
    fn mbfl_name2encoding(name: *const ::core::ffi::c_char) -> *const mbfl_encoding;
    fn php_mb_mbchar_bytes(s: *const ::core::ffi::c_char, enc: *const mbfl_encoding) -> size_t;
    fn php_mb_check_encoding(
        input: *const ::core::ffi::c_char,
        length: size_t,
        encoding: *const mbfl_encoding,
    ) -> bool;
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
pub type php_mb_regex_t = OnigRegexType;
pub type OnigRegexType = php_mb_re_pattern_buffer;
pub type OnigRegex = *mut OnigRegexType;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mb_regex_globals {
    pub default_mbctype: OnigEncoding,
    pub current_mbctype: OnigEncoding,
    pub current_mbctype_mbfl_encoding: *const mbfl_encoding,
    pub ht_rc: HashTable,
    pub search_str: zval,
    pub search_str_val: *mut zval,
    pub search_pos: size_t,
    pub search_re: *mut php_mb_regex_t,
    pub search_regs: *mut OnigRegion,
    pub regex_default_options: OnigOptionType,
    pub regex_default_syntax: *mut OnigSyntaxType,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct OnigSyntaxType {
    pub op: ::core::ffi::c_uint,
    pub op2: ::core::ffi::c_uint,
    pub behavior: ::core::ffi::c_uint,
    pub options: OnigOptionType,
    pub meta_char_table: OnigMetaCharTableType,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct OnigMetaCharTableType {
    pub esc: OnigCodePoint,
    pub anychar: OnigCodePoint,
    pub anytime: OnigCodePoint,
    pub zero_or_one_time: OnigCodePoint,
    pub one_or_more_time: OnigCodePoint,
    pub anychar_anytime: OnigCodePoint,
}
pub type OnigCodePoint = ::core::ffi::c_uint;
pub type OnigOptionType = ::core::ffi::c_uint;
pub type OnigRegion = php_mb_re_registers;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_mb_re_registers {
    pub allocated: ::core::ffi::c_int,
    pub num_regs: ::core::ffi::c_int,
    pub beg: *mut ::core::ffi::c_int,
    pub end: *mut ::core::ffi::c_int,
    pub history_root: *mut OnigCaptureTreeNode,
}
pub type OnigCaptureTreeNode = OnigCaptureTreeNodeStruct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct OnigCaptureTreeNodeStruct {
    pub group: ::core::ffi::c_int,
    pub beg: ::core::ffi::c_int,
    pub end: ::core::ffi::c_int,
    pub allocated: ::core::ffi::c_int,
    pub num_childs: ::core::ffi::c_int,
    pub childs: *mut *mut OnigCaptureTreeNodeStruct,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mbfl_encoding {
    pub no_encoding: mbfl_no_encoding,
    pub name: *const ::core::ffi::c_char,
    pub mime_name: *const ::core::ffi::c_char,
    pub aliases: *mut *const ::core::ffi::c_char,
    pub mblen_table: *const ::core::ffi::c_uchar,
    pub flag: ::core::ffi::c_uint,
    pub input_filter: *const mbfl_convert_vtbl,
    pub output_filter: *const mbfl_convert_vtbl,
    pub to_wchar: mb_to_wchar_fn,
    pub from_wchar: mb_from_wchar_fn,
    pub check: mb_check_fn,
    pub cut: mb_cut_fn,
}
pub type mb_cut_fn = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_uchar,
        size_t,
        size_t,
        *mut ::core::ffi::c_uchar,
    ) -> *mut zend_string,
>;
pub type mb_check_fn = Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, size_t) -> bool>;
pub type mb_from_wchar_fn =
    Option<unsafe extern "C" fn(*mut uint32_t, size_t, *mut mb_convert_buf, bool) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mb_convert_buf {
    pub out: *mut ::core::ffi::c_uchar,
    pub limit: *mut ::core::ffi::c_uchar,
    pub state: uint32_t,
    pub errors: uint32_t,
    pub replacement_char: uint32_t,
    pub error_mode: ::core::ffi::c_uint,
    pub str_0: *mut zend_string,
}
pub type mb_to_wchar_fn = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_uchar,
        *mut size_t,
        *mut uint32_t,
        size_t,
        *mut ::core::ffi::c_uint,
    ) -> size_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mbfl_convert_vtbl {
    pub from: mbfl_no_encoding,
    pub to: mbfl_no_encoding,
    pub filter_ctor: Option<unsafe extern "C" fn(*mut _mbfl_convert_filter) -> ()>,
    pub filter_dtor: Option<unsafe extern "C" fn(*mut _mbfl_convert_filter) -> ()>,
    pub filter_function: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *mut _mbfl_convert_filter) -> ::core::ffi::c_int,
    >,
    pub filter_flush: Option<unsafe extern "C" fn(*mut _mbfl_convert_filter) -> ::core::ffi::c_int>,
    pub filter_copy:
        Option<unsafe extern "C" fn(*mut _mbfl_convert_filter, *mut _mbfl_convert_filter) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _mbfl_convert_filter {
    pub filter_dtor: Option<unsafe extern "C" fn(*mut mbfl_convert_filter) -> ()>,
    pub filter_copy:
        Option<unsafe extern "C" fn(*mut mbfl_convert_filter, *mut mbfl_convert_filter) -> ()>,
    pub filter_function: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *mut mbfl_convert_filter) -> ::core::ffi::c_int,
    >,
    pub filter_flush: filter_flush_t,
    pub output_function: output_function_t,
    pub flush_function: flush_function_t,
    pub data: *mut ::core::ffi::c_void,
    pub status: ::core::ffi::c_int,
    pub cache: ::core::ffi::c_int,
    pub from: *const mbfl_encoding,
    pub to: *const mbfl_encoding,
    pub illegal_mode: ::core::ffi::c_int,
    pub illegal_substchar: uint32_t,
    pub num_illegalchar: size_t,
    pub opaque: *mut ::core::ffi::c_void,
}
pub type flush_function_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int>;
pub type output_function_t = Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type filter_flush_t =
    Option<unsafe extern "C" fn(*mut mbfl_convert_filter) -> ::core::ffi::c_int>;
pub type mbfl_convert_filter = _mbfl_convert_filter;
pub type mbfl_no_encoding = ::core::ffi::c_int;
pub const mbfl_no_encoding_charset_max: mbfl_no_encoding = 82;
pub const mbfl_no_encoding_cp50222: mbfl_no_encoding = 81;
pub const mbfl_no_encoding_cp50221: mbfl_no_encoding = 80;
pub const mbfl_no_encoding_cp50220: mbfl_no_encoding = 79;
pub const mbfl_no_encoding_cp850: mbfl_no_encoding = 78;
pub const mbfl_no_encoding_armscii8: mbfl_no_encoding = 77;
pub const mbfl_no_encoding_8859_16: mbfl_no_encoding = 76;
pub const mbfl_no_encoding_koi8u: mbfl_no_encoding = 75;
pub const mbfl_no_encoding_koi8r: mbfl_no_encoding = 74;
pub const mbfl_no_encoding_cp866: mbfl_no_encoding = 73;
pub const mbfl_no_encoding_cp1251: mbfl_no_encoding = 72;
pub const mbfl_no_encoding_hz: mbfl_no_encoding = 71;
pub const mbfl_no_encoding_uhc: mbfl_no_encoding = 70;
pub const mbfl_no_encoding_2022kr: mbfl_no_encoding = 69;
pub const mbfl_no_encoding_euc_kr: mbfl_no_encoding = 68;
pub const mbfl_no_encoding_cp950: mbfl_no_encoding = 67;
pub const mbfl_no_encoding_big5: mbfl_no_encoding = 66;
pub const mbfl_no_encoding_euc_tw: mbfl_no_encoding = 65;
pub const mbfl_no_encoding_cp936: mbfl_no_encoding = 64;
pub const mbfl_no_encoding_euc_cn: mbfl_no_encoding = 63;
pub const mbfl_no_encoding_8859_15: mbfl_no_encoding = 62;
pub const mbfl_no_encoding_8859_14: mbfl_no_encoding = 61;
pub const mbfl_no_encoding_8859_13: mbfl_no_encoding = 60;
pub const mbfl_no_encoding_8859_10: mbfl_no_encoding = 59;
pub const mbfl_no_encoding_8859_9: mbfl_no_encoding = 58;
pub const mbfl_no_encoding_8859_8: mbfl_no_encoding = 57;
pub const mbfl_no_encoding_8859_7: mbfl_no_encoding = 56;
pub const mbfl_no_encoding_8859_6: mbfl_no_encoding = 55;
pub const mbfl_no_encoding_8859_5: mbfl_no_encoding = 54;
pub const mbfl_no_encoding_8859_4: mbfl_no_encoding = 53;
pub const mbfl_no_encoding_8859_3: mbfl_no_encoding = 52;
pub const mbfl_no_encoding_8859_2: mbfl_no_encoding = 51;
pub const mbfl_no_encoding_8859_1: mbfl_no_encoding = 50;
pub const mbfl_no_encoding_cp1254: mbfl_no_encoding = 49;
pub const mbfl_no_encoding_cp1252: mbfl_no_encoding = 48;
pub const mbfl_no_encoding_gb18030_2022: mbfl_no_encoding = 47;
pub const mbfl_no_encoding_gb18030: mbfl_no_encoding = 46;
pub const mbfl_no_encoding_2022jpms: mbfl_no_encoding = 45;
pub const mbfl_no_encoding_2022jp_kddi: mbfl_no_encoding = 44;
pub const mbfl_no_encoding_2022jp_2004: mbfl_no_encoding = 43;
pub const mbfl_no_encoding_2022jp: mbfl_no_encoding = 42;
pub const mbfl_no_encoding_jis: mbfl_no_encoding = 41;
pub const mbfl_no_encoding_cp51932: mbfl_no_encoding = 40;
pub const mbfl_no_encoding_sjiswin: mbfl_no_encoding = 39;
pub const mbfl_no_encoding_cp932: mbfl_no_encoding = 38;
pub const mbfl_no_encoding_sjis2004: mbfl_no_encoding = 37;
pub const mbfl_no_encoding_sjis_mac: mbfl_no_encoding = 36;
pub const mbfl_no_encoding_sjis_sb: mbfl_no_encoding = 35;
pub const mbfl_no_encoding_sjis_kddi: mbfl_no_encoding = 34;
pub const mbfl_no_encoding_sjis_docomo: mbfl_no_encoding = 33;
pub const mbfl_no_encoding_eucjp_win: mbfl_no_encoding = 32;
pub const mbfl_no_encoding_sjis: mbfl_no_encoding = 31;
pub const mbfl_no_encoding_eucjp2004: mbfl_no_encoding = 30;
pub const mbfl_no_encoding_euc_jp: mbfl_no_encoding = 29;
pub const mbfl_no_encoding_ascii: mbfl_no_encoding = 28;
pub const mbfl_no_encoding_utf7imap: mbfl_no_encoding = 27;
pub const mbfl_no_encoding_utf7: mbfl_no_encoding = 26;
pub const mbfl_no_encoding_utf8_sb: mbfl_no_encoding = 25;
pub const mbfl_no_encoding_utf8_kddi_b: mbfl_no_encoding = 24;
pub const mbfl_no_encoding_utf8_kddi_a: mbfl_no_encoding = 23;
pub const mbfl_no_encoding_utf8_docomo: mbfl_no_encoding = 22;
pub const mbfl_no_encoding_utf8: mbfl_no_encoding = 21;
pub const mbfl_no_encoding_utf16le: mbfl_no_encoding = 20;
pub const mbfl_no_encoding_utf16be: mbfl_no_encoding = 19;
pub const mbfl_no_encoding_utf16: mbfl_no_encoding = 18;
pub const mbfl_no_encoding_utf32le: mbfl_no_encoding = 17;
pub const mbfl_no_encoding_utf32be: mbfl_no_encoding = 16;
pub const mbfl_no_encoding_utf32: mbfl_no_encoding = 15;
pub const mbfl_no_encoding_ucs2le: mbfl_no_encoding = 14;
pub const mbfl_no_encoding_ucs2be: mbfl_no_encoding = 13;
pub const mbfl_no_encoding_ucs2: mbfl_no_encoding = 12;
pub const mbfl_no_encoding_ucs4le: mbfl_no_encoding = 11;
pub const mbfl_no_encoding_ucs4be: mbfl_no_encoding = 10;
pub const mbfl_no_encoding_ucs4: mbfl_no_encoding = 9;
pub const mbfl_no_encoding_charset_min: mbfl_no_encoding = 8;
pub const mbfl_no_encoding_8bit: mbfl_no_encoding = 7;
pub const mbfl_no_encoding_7bit: mbfl_no_encoding = 6;
pub const mbfl_no_encoding_qprint: mbfl_no_encoding = 5;
pub const mbfl_no_encoding_html_ent: mbfl_no_encoding = 4;
pub const mbfl_no_encoding_uuencode: mbfl_no_encoding = 3;
pub const mbfl_no_encoding_base64: mbfl_no_encoding = 2;
pub const mbfl_no_encoding_wchar: mbfl_no_encoding = 1;
pub const mbfl_no_encoding_pass: mbfl_no_encoding = 0;
pub const mbfl_no_encoding_invalid: mbfl_no_encoding = -1;
pub type OnigEncoding = *mut OnigEncodingType;
pub type OnigEncodingType = OnigEncodingTypeST;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct OnigEncodingTypeST {
    pub mbc_enc_len: Option<unsafe extern "C" fn(*const OnigUChar) -> ::core::ffi::c_int>,
    pub name: *const ::core::ffi::c_char,
    pub max_enc_len: ::core::ffi::c_int,
    pub min_enc_len: ::core::ffi::c_int,
    pub is_mbc_newline:
        Option<unsafe extern "C" fn(*const OnigUChar, *const OnigUChar) -> ::core::ffi::c_int>,
    pub mbc_to_code:
        Option<unsafe extern "C" fn(*const OnigUChar, *const OnigUChar) -> OnigCodePoint>,
    pub code_to_mbclen: Option<unsafe extern "C" fn(OnigCodePoint) -> ::core::ffi::c_int>,
    pub code_to_mbc:
        Option<unsafe extern "C" fn(OnigCodePoint, *mut OnigUChar) -> ::core::ffi::c_int>,
    pub mbc_case_fold: Option<
        unsafe extern "C" fn(
            OnigCaseFoldType,
            *mut *const OnigUChar,
            *const OnigUChar,
            *mut OnigUChar,
        ) -> ::core::ffi::c_int,
    >,
    pub apply_all_case_fold: Option<
        unsafe extern "C" fn(
            OnigCaseFoldType,
            OnigApplyAllCaseFoldFunc,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub get_case_fold_codes_by_str: Option<
        unsafe extern "C" fn(
            OnigCaseFoldType,
            *const OnigUChar,
            *const OnigUChar,
            *mut OnigCaseFoldCodeItem,
        ) -> ::core::ffi::c_int,
    >,
    pub property_name_to_ctype: Option<
        unsafe extern "C" fn(
            *mut OnigEncodingTypeST,
            *mut OnigUChar,
            *mut OnigUChar,
        ) -> ::core::ffi::c_int,
    >,
    pub is_code_ctype: Option<unsafe extern "C" fn(OnigCodePoint, OnigCtype) -> ::core::ffi::c_int>,
    pub get_ctype_code_range: Option<
        unsafe extern "C" fn(
            OnigCtype,
            *mut OnigCodePoint,
            *mut *const OnigCodePoint,
        ) -> ::core::ffi::c_int,
    >,
    pub left_adjust_char_head:
        Option<unsafe extern "C" fn(*const OnigUChar, *const OnigUChar) -> *mut OnigUChar>,
    pub is_allowed_reverse_match:
        Option<unsafe extern "C" fn(*const OnigUChar, *const OnigUChar) -> ::core::ffi::c_int>,
    pub init: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub is_initialized: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub is_valid_mbc_string:
        Option<unsafe extern "C" fn(*const OnigUChar, *const OnigUChar) -> ::core::ffi::c_int>,
    pub flag: ::core::ffi::c_uint,
    pub sb_range: OnigCodePoint,
    pub index: ::core::ffi::c_int,
}
pub type OnigUChar = ::core::ffi::c_uchar;
pub type OnigCtype = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct OnigCaseFoldCodeItem {
    pub byte_len: ::core::ffi::c_int,
    pub code_len: ::core::ffi::c_int,
    pub code: [OnigCodePoint; 3],
}
pub type OnigCaseFoldType = ::core::ffi::c_uint;
pub type OnigApplyAllCaseFoldFunc = Option<
    unsafe extern "C" fn(
        OnigCodePoint,
        *mut OnigCodePoint,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type zend_mbstring_globals = _zend_mbstring_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mbstring_globals {
    pub internal_encoding_name: *mut ::core::ffi::c_char,
    pub internal_encoding: *const mbfl_encoding,
    pub current_internal_encoding: *const mbfl_encoding,
    pub http_output_encoding: *const mbfl_encoding,
    pub current_http_output_encoding: *const mbfl_encoding,
    pub http_input_identify: *const mbfl_encoding,
    pub http_input_identify_get: *const mbfl_encoding,
    pub http_input_identify_post: *const mbfl_encoding,
    pub http_input_identify_cookie: *const mbfl_encoding,
    pub http_input_identify_string: *const mbfl_encoding,
    pub http_input_list: *mut *const mbfl_encoding,
    pub http_input_list_size: size_t,
    pub detect_order_list: *mut *const mbfl_encoding,
    pub detect_order_list_size: size_t,
    pub current_detect_order_list: *mut *const mbfl_encoding,
    pub current_detect_order_list_size: size_t,
    pub default_detect_order_list: *mut mbfl_no_encoding,
    pub default_detect_order_list_size: size_t,
    pub all_encodings_list: *mut HashTable,
    pub filter_illegal_mode: ::core::ffi::c_int,
    pub filter_illegal_substchar: uint32_t,
    pub current_filter_illegal_mode: ::core::ffi::c_int,
    pub current_filter_illegal_substchar: uint32_t,
    pub language: mbfl_no_language,
    pub encoding_translation: bool,
    pub strict_detection: bool,
    pub illegalchars: size_t,
    pub outconv_enabled: bool,
    pub outconv_state: ::core::ffi::c_uint,
    pub http_output_conv_mimetypes: *mut ::core::ffi::c_void,
    pub mb_regex_globals: *mut _zend_mb_regex_globals,
    pub regex_stack_limit: zend_long,
    pub last_used_encoding_name: *mut zend_string,
    pub last_used_encoding: *const mbfl_encoding,
    pub internal_encoding_set: bool,
    pub http_output_set: bool,
    pub http_input_set: bool,
    pub regex_retry_limit: zend_long,
}
pub type mbfl_no_language = ::core::ffi::c_int;
pub const mbfl_no_language_max: mbfl_no_language = 24;
pub const mbfl_no_language_turkish: mbfl_no_language = 23;
pub const mbfl_no_language_armenian: mbfl_no_language = 22;
pub const mbfl_no_language_ukrainian: mbfl_no_language = 21;
pub const mbfl_no_language_russian: mbfl_no_language = 20;
pub const mbfl_no_language_traditional_chinese: mbfl_no_language = 19;
pub const mbfl_no_language_simplified_chinese: mbfl_no_language = 18;
pub const mbfl_no_language_swedish: mbfl_no_language = 17;
pub const mbfl_no_language_portuguese: mbfl_no_language = 16;
pub const mbfl_no_language_polish: mbfl_no_language = 15;
pub const mbfl_no_language_dutch: mbfl_no_language = 14;
pub const mbfl_no_language_korean: mbfl_no_language = 13;
pub const mbfl_no_language_japanese: mbfl_no_language = 12;
pub const mbfl_no_language_italian: mbfl_no_language = 11;
pub const mbfl_no_language_french: mbfl_no_language = 10;
pub const mbfl_no_language_spanish: mbfl_no_language = 9;
pub const mbfl_no_language_greek: mbfl_no_language = 8;
pub const mbfl_no_language_estonian: mbfl_no_language = 7;
pub const mbfl_no_language_english: mbfl_no_language = 6;
pub const mbfl_no_language_german: mbfl_no_language = 5;
pub const mbfl_no_language_danish: mbfl_no_language = 4;
pub const mbfl_no_language_catalan: mbfl_no_language = 3;
pub const mbfl_no_language_min: mbfl_no_language = 2;
pub const mbfl_no_language_uni: mbfl_no_language = 1;
pub const mbfl_no_language_neutral: mbfl_no_language = 0;
pub const mbfl_no_language_invalid: mbfl_no_language = -1;
pub type php_mb_regex_enc_name_map_t = _php_mb_regex_enc_name_map_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_mb_regex_enc_name_map_t {
    pub names: *const ::core::ffi::c_char,
    pub code: OnigEncoding,
}
pub type zend_mb_regex_globals = _zend_mb_regex_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct OnigErrorInfo {
    pub enc: OnigEncoding,
    pub par: *mut OnigUChar,
    pub par_end: *mut OnigUChar,
}
pub type OnigMatchParam = OnigMatchParamStruct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mb_regex_groups_iter_args {
    pub groups: *mut zval,
    pub search_str: *mut ::core::ffi::c_char,
    pub search_len: size_t,
    pub region: *mut OnigRegion,
}
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init_size(mut zv: *mut zval, mut size: uint32_t) -> *mut zval {
    let mut arr: *mut zend_array = if 0 != 0 {
        if size <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(size) as *mut zend_array
        }
    } else {
        _zend_new_array(size) as *mut zend_array
    };
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ref_0: *mut zend_reference = (*zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if zend_try_assign_typed_ref_arr(ref_0, arr) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<zval>();
            }
            return &raw mut (*ref_0).val;
        }
        zv = &raw mut (*ref_0).val as *mut zval;
    }
    zval_ptr_safe_dtor(zv as *mut zval);
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return zv;
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init(mut zv: *mut zval) -> *mut zval {
    return zend_try_array_init_size(zv, 0 as uint32_t);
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
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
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
    return zend_string_frealloc(s, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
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
        current_block_11 = 6382703284350472978;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 6382703284350472978;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        6382703284350472978 => {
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
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, php_zend_type_core::value_is_nonzero(false_0));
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
    return smart_str_extract_ex(dest, php_zend_type_core::value_is_nonzero(false_0));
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
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return php_zend_type_core::value_is_nonzero(true_0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, php_zend_type_core::value_is_nonzero(false_0));
}
#[no_mangle]
pub static mut php_mb_oniguruma_version: [::core::ffi::c_char; 256] = [0; 256];
unsafe extern "C" fn php_mb_regex_free_cache(mut el: *mut zval) {
    onig_free((*el).value.ptr as OnigRegex);
}
unsafe extern "C" fn _php_mb_regex_globals_ctor(
    mut pglobals: *mut zend_mb_regex_globals,
) -> ::core::ffi::c_int {
    (*pglobals).default_mbctype = &raw mut OnigEncodingUTF8 as OnigEncoding;
    (*pglobals).current_mbctype = &raw mut OnigEncodingUTF8 as OnigEncoding;
    (*pglobals).current_mbctype_mbfl_encoding = &raw const mbfl_encoding_utf8;
    (*pglobals).search_str.u1.type_info = IS_UNDEF as uint32_t;
    (*pglobals).search_re = NULL_0 as *mut php_mb_regex_t;
    (*pglobals).search_pos = 0 as size_t;
    (*pglobals).search_regs = NULL_0 as *mut OnigRegion;
    (*pglobals).regex_default_options =
        (ONIG_OPTION_MULTILINE | ONIG_OPTION_SINGLELINE) as OnigOptionType;
    (*pglobals).regex_default_syntax = &raw mut OnigSyntaxRuby;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_mb_regex_globals_alloc() -> *mut zend_mb_regex_globals {
    let mut pglobals: *mut zend_mb_regex_globals = (if 1 as ::core::ffi::c_int != 0 {
        __zend_malloc(::core::mem::size_of::<zend_mb_regex_globals>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_mb_regex_globals>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<zend_mb_regex_globals>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_mb_regex_globals>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_mb_regex_globals>() as size_t)
    }) as *mut zend_mb_regex_globals;
    if SUCCESS as ::core::ffi::c_int != _php_mb_regex_globals_ctor(pglobals) {
        if 1 as ::core::ffi::c_int != 0 {
            free(pglobals as *mut ::core::ffi::c_void);
        } else {
            _efree(pglobals as *mut ::core::ffi::c_void);
        };
        return ::core::ptr::null_mut::<zend_mb_regex_globals>();
    }
    return pglobals;
}
#[no_mangle]
pub unsafe extern "C" fn php_mb_regex_globals_free(mut pglobals: *mut zend_mb_regex_globals) {
    if php_zend_type_core::ptr_is_absent(pglobals.is_null()) {
        return;
    }
    if 1 as ::core::ffi::c_int != 0 {
        free(pglobals as *mut ::core::ffi::c_void);
    } else {
        _efree(pglobals as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_mb_regex(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    onig_init();
    ap_php_snprintf(
        &raw mut php_mb_oniguruma_version as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
        b"%d.%d.%d\0" as *const u8 as *const ::core::ffi::c_char,
        ONIGURUMA_VERSION_MAJOR,
        ONIGURUMA_VERSION_MINOR,
        ONIGURUMA_VERSION_TEENY,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_mb_regex(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    onig_end();
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_activate_mb_regex(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if php_zend_type_core::ptr_is_absent(mbstring_globals.mb_regex_globals.is_null()) {
        return FAILURE;
    }
    _zend_hash_init(
        &raw mut (*mbstring_globals.mb_regex_globals).ht_rc,
        0 as uint32_t,
        Some(php_mb_regex_free_cache as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_deactivate_mb_regex(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    (*mbstring_globals.mb_regex_globals).current_mbctype =
        (*mbstring_globals.mb_regex_globals).default_mbctype;
    (*mbstring_globals.mb_regex_globals).current_mbctype_mbfl_encoding =
        mbfl_name2encoding(php_mb_regex_get_default_mbctype());
    if !(zval_get_type(&raw mut (*mbstring_globals.mb_regex_globals).search_str)
        as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut (*mbstring_globals.mb_regex_globals).search_str);
        (*mbstring_globals.mb_regex_globals).search_str.u1.type_info = IS_UNDEF as uint32_t;
    }
    (*mbstring_globals.mb_regex_globals).search_pos = 0 as size_t;
    (*mbstring_globals.mb_regex_globals).search_re = ::core::ptr::null_mut::<php_mb_regex_t>();
    if php_zend_type_core::ptr_is_present((*mbstring_globals.mb_regex_globals).search_regs.is_null()) {
        onig_region_free(
            (*mbstring_globals.mb_regex_globals).search_regs,
            1 as ::core::ffi::c_int,
        );
        (*mbstring_globals.mb_regex_globals).search_regs = NULL_0 as *mut OnigRegion;
    }
    zend_hash_destroy(&raw mut (*mbstring_globals.mb_regex_globals).ht_rc);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_mb_regex(mut zend_module: *mut zend_module_entry) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Multibyte (japanese) regex support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ap_php_snprintf(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
        b"%d.%d.%d\0" as *const u8 as *const ::core::ffi::c_char,
        ONIGURUMA_VERSION_MAJOR,
        ONIGURUMA_VERSION_MINOR,
        ONIGURUMA_VERSION_TEENY,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Multibyte regex (oniguruma) version\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut buf as *mut ::core::ffi::c_char,
    );
    php_info_print_table_end();
}
static mut enc_name_map: [php_mb_regex_enc_name_map_t; 29] = unsafe {
    [
        _php_mb_regex_enc_name_map_t {
            names: b"EUC-JP\0EUCJP\0X-EUC-JP\0UJIS\0EUCJP\0EUCJP-WIN\0\0" as *const u8
                as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingEUC_JP as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"UTF-8\0UTF8\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingUTF8 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"UTF-16\0UTF-16BE\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingUTF16_BE as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"UTF-16LE\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingUTF16_LE as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"UCS-4\0UTF-32\0UTF-32BE\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingUTF32_BE as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"UCS-4LE\0UTF-32LE\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingUTF32_LE as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"SJIS\0CP932\0MS932\0SHIFT_JIS\0SJIS-WIN\0WINDOWS-31J\0\0" as *const u8
                as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingSJIS as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"BIG5\0BIG-5\0BIGFIVE\0CN-BIG5\0BIG-FIVE\0\0" as *const u8
                as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingBIG5 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"EUC-CN\0EUCCN\0EUC_CN\0GB-2312\0GB2312\0\0" as *const u8
                as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingEUC_CN as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"EUC-TW\0EUCTW\0EUC_TW\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingEUC_TW as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"EUC-KR\0EUCKR\0EUC_KR\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingEUC_KR as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"KOI8R\0KOI8-R\0KOI-8R\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingKOI8_R as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-1\0ISO8859-1\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_1 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-2\0ISO8859-2\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_2 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-3\0ISO8859-3\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_3 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-4\0ISO8859-4\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_4 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-5\0ISO8859-5\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_5 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-6\0ISO8859-6\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_6 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-7\0ISO8859-7\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_7 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-8\0ISO8859-8\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_8 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-9\0ISO8859-9\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_9 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-10\0ISO8859-10\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_10 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-11\0ISO8859-11\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_11 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-13\0ISO8859-13\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_13 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-14\0ISO8859-14\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_14 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-15\0ISO8859-15\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_15 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ISO-8859-16\0ISO8859-16\0\0" as *const u8 as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingISO_8859_16 as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: b"ASCII\0US-ASCII\0US_ASCII\0ISO646\0\0" as *const u8
                as *const ::core::ffi::c_char,
            code: &raw const OnigEncodingASCII as OnigEncoding,
        },
        _php_mb_regex_enc_name_map_t {
            names: ::core::ptr::null::<::core::ffi::c_char>(),
            code: ONIG_ENCODING_UNDEF,
        },
    ]
};
unsafe extern "C" fn _php_mb_regex_name2mbctype(
    mut pname: *const ::core::ffi::c_char,
) -> OnigEncoding {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut mapping: *const php_mb_regex_enc_name_map_t =
        ::core::ptr::null::<php_mb_regex_enc_name_map_t>();
    if php_zend_type_core::ptr_is_absent(pname.is_null()) || *pname == 0 {
        return ONIG_ENCODING_UNDEF;
    }
    mapping = &raw const enc_name_map as *const php_mb_regex_enc_name_map_t;
    while php_zend_type_core::ptr_is_present((*mapping).names.is_null()) {
        p = (*mapping).names;
        while *p as ::core::ffi::c_int != '\0' as i32 {
            if strcasecmp(p, pname) == 0 as ::core::ffi::c_int {
                return (*mapping).code;
            }
            p = p.offset(strlen(p).wrapping_add(1 as size_t) as isize);
        }
        mapping = mapping.offset(1);
    }
    return ONIG_ENCODING_UNDEF;
}
unsafe extern "C" fn _php_mb_regex_mbctype2name(
    mut mbctype: OnigEncoding,
) -> *const ::core::ffi::c_char {
    let mut mapping: *const php_mb_regex_enc_name_map_t =
        ::core::ptr::null::<php_mb_regex_enc_name_map_t>();
    mapping = &raw const enc_name_map as *const php_mb_regex_enc_name_map_t;
    while php_zend_type_core::ptr_is_present((*mapping).names.is_null()) {
        if (*mapping).code == mbctype {
            return (*mapping).names;
        }
        mapping = mapping.offset(1);
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn php_mb_regex_set_mbctype(
    mut encname: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut mbctype: OnigEncoding = _php_mb_regex_name2mbctype(encname);
    if php_zend_type_core::ptr_is_absent(mbctype.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    let mut mbfl_enc: *const mbfl_encoding = mbfl_name2encoding(encname);
    if php_zend_type_core::ptr_is_absent(mbfl_enc.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    (*mbstring_globals.mb_regex_globals).current_mbctype = mbctype;
    (*mbstring_globals.mb_regex_globals).current_mbctype_mbfl_encoding = mbfl_enc;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_mb_regex_set_default_mbctype(
    mut encname: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut mbctype: OnigEncoding = _php_mb_regex_name2mbctype(encname);
    if php_zend_type_core::ptr_is_absent(mbctype.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    (*mbstring_globals.mb_regex_globals).default_mbctype = mbctype;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_mb_regex_get_mbctype() -> *const ::core::ffi::c_char {
    return _php_mb_regex_mbctype2name((*mbstring_globals.mb_regex_globals).current_mbctype);
}
#[no_mangle]
pub unsafe extern "C" fn php_mb_regex_get_mbctype_encoding() -> *const mbfl_encoding {
    return (*mbstring_globals.mb_regex_globals).current_mbctype_mbfl_encoding;
}
#[no_mangle]
pub unsafe extern "C" fn php_mb_regex_get_default_mbctype() -> *const ::core::ffi::c_char {
    return _php_mb_regex_mbctype2name((*mbstring_globals.mb_regex_globals).default_mbctype);
}
unsafe extern "C" fn php_mbregex_compile_pattern(
    mut pattern: *const ::core::ffi::c_char,
    mut patlen: size_t,
    mut options: OnigOptionType,
    mut syntax: *mut OnigSyntaxType,
) -> *mut php_mb_regex_t {
    let mut err_code: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut retval: *mut php_mb_regex_t = ::core::ptr::null_mut::<php_mb_regex_t>();
    let mut rc: *mut php_mb_regex_t = ::core::ptr::null_mut::<php_mb_regex_t>();
    let mut err_info: OnigErrorInfo = OnigErrorInfo {
        enc: ::core::ptr::null_mut::<OnigEncodingType>(),
        par: ::core::ptr::null_mut::<OnigUChar>(),
        par_end: ::core::ptr::null_mut::<OnigUChar>(),
    };
    let mut err_str: [OnigUChar; 90] = [0; 90];
    let mut enc: OnigEncoding = (*mbstring_globals.mb_regex_globals).current_mbctype;
    if !php_mb_check_encoding(pattern, patlen, php_mb_regex_get_mbctype_encoding()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Pattern is not valid under %s encoding\0" as *const u8 as *const ::core::ffi::c_char,
            _php_mb_regex_mbctype2name(enc),
        );
        return ::core::ptr::null_mut::<php_mb_regex_t>();
    }
    rc = zend_hash_str_find_ptr(
        &raw mut (*mbstring_globals.mb_regex_globals).ht_rc,
        pattern as *mut ::core::ffi::c_char,
        patlen,
    ) as *mut php_mb_regex_t;
    if php_zend_type_core::ptr_is_absent(rc.is_null())
        || onig_get_options(rc as OnigRegex) != options
        || onig_get_encoding(rc as OnigRegex) != enc
        || onig_get_syntax(rc as OnigRegex) != syntax
    {
        err_code = onig_new(
            &raw mut retval,
            pattern as *mut OnigUChar,
            pattern.offset(patlen as isize) as *mut OnigUChar,
            options,
            enc,
            syntax,
            &raw mut err_info,
        );
        if err_code != ONIG_NORMAL {
            onig_error_code_to_str(
                &raw mut err_str as *mut OnigUChar,
                err_code,
                &raw mut err_info,
            );
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"mbregex compile err: %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut err_str as *mut OnigUChar,
            );
            return ::core::ptr::null_mut::<php_mb_regex_t>();
        }
        if rc == (*mbstring_globals.mb_regex_globals).search_re {
            (*mbstring_globals.mb_regex_globals).search_re =
                ::core::ptr::null_mut::<php_mb_regex_t>();
            if php_zend_type_core::ptr_is_present((*mbstring_globals.mb_regex_globals).search_regs.is_null()) {
                onig_region_free(
                    (*mbstring_globals.mb_regex_globals).search_regs,
                    1 as ::core::ffi::c_int,
                );
                (*mbstring_globals.mb_regex_globals).search_regs =
                    ::core::ptr::null_mut::<OnigRegion>();
            }
        }
        zend_hash_str_update_ptr(
            &raw mut (*mbstring_globals.mb_regex_globals).ht_rc,
            pattern as *mut ::core::ffi::c_char,
            patlen,
            retval as *mut ::core::ffi::c_void,
        );
    } else {
        retval = rc;
    }
    return retval;
}
unsafe extern "C" fn _php_mb_regex_get_option_string(
    mut str: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut option: OnigOptionType,
    mut syntax: *mut OnigSyntaxType,
) -> size_t {
    let mut len_left: size_t = len;
    let mut len_req: size_t = 0 as size_t;
    let mut p: *mut ::core::ffi::c_char = str;
    let mut c: ::core::ffi::c_char = 0;
    if php_zend_type_core::flags_any_set(option as ::core::ffi::c_uint, ONIG_OPTION_IGNORECASE) {
        if php_zend_type_core::value_is_positive(len_left) {
            len_left = len_left.wrapping_sub(1);
            let fresh0 = p;
            p = p.offset(1);
            *fresh0 = 'i' as i32 as ::core::ffi::c_char;
        }
        len_req = len_req.wrapping_add(1);
    }
    if php_zend_type_core::flags_any_set(option as ::core::ffi::c_uint, ONIG_OPTION_EXTEND) {
        if php_zend_type_core::value_is_positive(len_left) {
            len_left = len_left.wrapping_sub(1);
            let fresh1 = p;
            p = p.offset(1);
            *fresh1 = 'x' as i32 as ::core::ffi::c_char;
        }
        len_req = len_req.wrapping_add(1);
    }
    if option as ::core::ffi::c_uint & (ONIG_OPTION_MULTILINE | ONIG_OPTION_SINGLELINE)
        == ONIG_OPTION_MULTILINE | ONIG_OPTION_SINGLELINE
    {
        if php_zend_type_core::value_is_positive(len_left) {
            len_left = len_left.wrapping_sub(1);
            let fresh2 = p;
            p = p.offset(1);
            *fresh2 = 'p' as i32 as ::core::ffi::c_char;
        }
        len_req = len_req.wrapping_add(1);
    } else {
        if php_zend_type_core::flags_any_set(option as ::core::ffi::c_uint, ONIG_OPTION_MULTILINE) {
            if php_zend_type_core::value_is_positive(len_left) {
                len_left = len_left.wrapping_sub(1);
                let fresh3 = p;
                p = p.offset(1);
                *fresh3 = 'm' as i32 as ::core::ffi::c_char;
            }
            len_req = len_req.wrapping_add(1);
        }
        if php_zend_type_core::flags_any_set(option as ::core::ffi::c_uint, ONIG_OPTION_SINGLELINE) {
            if php_zend_type_core::value_is_positive(len_left) {
                len_left = len_left.wrapping_sub(1);
                let fresh4 = p;
                p = p.offset(1);
                *fresh4 = 's' as i32 as ::core::ffi::c_char;
            }
            len_req = len_req.wrapping_add(1);
        }
    }
    if php_zend_type_core::flags_any_set(option as ::core::ffi::c_uint, ONIG_OPTION_FIND_LONGEST) {
        if php_zend_type_core::value_is_positive(len_left) {
            len_left = len_left.wrapping_sub(1);
            let fresh5 = p;
            p = p.offset(1);
            *fresh5 = 'l' as i32 as ::core::ffi::c_char;
        }
        len_req = len_req.wrapping_add(1);
    }
    if php_zend_type_core::flags_any_set(option as ::core::ffi::c_uint, ONIG_OPTION_FIND_NOT_EMPTY) {
        if php_zend_type_core::value_is_positive(len_left) {
            len_left = len_left.wrapping_sub(1);
            let fresh6 = p;
            p = p.offset(1);
            *fresh6 = 'n' as i32 as ::core::ffi::c_char;
        }
        len_req = len_req.wrapping_add(1);
    }
    c = 0 as ::core::ffi::c_char;
    if syntax == &raw mut OnigSyntaxJava {
        c = 'j' as i32 as ::core::ffi::c_char;
    } else if syntax == &raw mut OnigSyntaxGnuRegex {
        c = 'u' as i32 as ::core::ffi::c_char;
    } else if syntax == &raw mut OnigSyntaxGrep {
        c = 'g' as i32 as ::core::ffi::c_char;
    } else if syntax == &raw mut OnigSyntaxEmacs {
        c = 'c' as i32 as ::core::ffi::c_char;
    } else if syntax == &raw mut OnigSyntaxRuby {
        c = 'r' as i32 as ::core::ffi::c_char;
    } else if syntax == &raw mut OnigSyntaxPerl {
        c = 'z' as i32 as ::core::ffi::c_char;
    } else if syntax == &raw mut OnigSyntaxPosixBasic {
        c = 'b' as i32 as ::core::ffi::c_char;
    } else if syntax == &raw mut OnigSyntaxPosixExtended {
        c = 'd' as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::value_is_nonzero(c as ::core::ffi::c_int) {
        if php_zend_type_core::value_is_positive(len_left) {
            len_left = len_left.wrapping_sub(1);
            let fresh7 = p;
            p = p.offset(1);
            *fresh7 = c;
        }
        len_req = len_req.wrapping_add(1);
    }
    if php_zend_type_core::value_is_positive(len_left) {
        len_left = len_left.wrapping_sub(1);
        let fresh8 = p;
        p = p.offset(1);
        *fresh8 = '\0' as i32 as ::core::ffi::c_char;
    }
    len_req = len_req.wrapping_add(1);
    if len < len_req {
        return len_req;
    }
    return 0 as size_t;
}
unsafe extern "C" fn _php_mb_regex_init_options(
    mut parg: *const ::core::ffi::c_char,
    mut narg: size_t,
    mut option: *mut OnigOptionType,
    mut syntax: *mut *mut OnigSyntaxType,
) -> bool {
    let mut n: size_t = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut optm: OnigOptionType = 0 as OnigOptionType;
    *syntax = &raw mut OnigSyntaxRuby;
    if php_zend_type_core::ptr_is_present(parg.is_null()) {
        n = 0 as size_t;
        while n < narg {
            let fresh9 = n;
            n = n.wrapping_add(1);
            c = *parg.offset(fresh9 as isize);
            match c as ::core::ffi::c_int {
                105 => {
                    optm |= ONIG_OPTION_IGNORECASE;
                }
                120 => {
                    optm |= ONIG_OPTION_EXTEND;
                }
                109 => {
                    optm |= ONIG_OPTION_MULTILINE;
                }
                115 => {
                    optm |= ONIG_OPTION_SINGLELINE;
                }
                112 => {
                    optm |= ONIG_OPTION_MULTILINE | ONIG_OPTION_SINGLELINE;
                }
                108 => {
                    optm |= ONIG_OPTION_FIND_LONGEST;
                }
                110 => {
                    optm |= ONIG_OPTION_FIND_NOT_EMPTY;
                }
                106 => {
                    *syntax = &raw mut OnigSyntaxJava;
                }
                117 => {
                    *syntax = &raw mut OnigSyntaxGnuRegex;
                }
                103 => {
                    *syntax = &raw mut OnigSyntaxGrep;
                }
                99 => {
                    *syntax = &raw mut OnigSyntaxEmacs;
                }
                114 => {
                    *syntax = &raw mut OnigSyntaxRuby;
                }
                122 => {
                    *syntax = &raw mut OnigSyntaxPerl;
                }
                98 => {
                    *syntax = &raw mut OnigSyntaxPosixBasic;
                }
                100 => {
                    *syntax = &raw mut OnigSyntaxPosixExtended;
                }
                _ => {
                    zend_value_error(
                        b"Option \"%c\" is not supported\0" as *const u8
                            as *const ::core::ffi::c_char,
                        c as ::core::ffi::c_int,
                    );
                    return php_zend_type_core::value_is_nonzero(false_0);
                }
            }
        }
        if php_zend_type_core::ptr_is_present(option.is_null()) {
            *option |= optm;
        }
    }
    return php_zend_type_core::value_is_nonzero(true_0);
}
unsafe extern "C" fn mb_regex_groups_iter(
    mut name: *const OnigUChar,
    mut name_end: *const OnigUChar,
    mut ngroup_num: ::core::ffi::c_int,
    mut group_nums: *mut ::core::ffi::c_int,
    mut reg: *mut php_mb_regex_t,
    mut parg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut args: *mut mb_regex_groups_iter_args = parg as *mut mb_regex_groups_iter_args;
    let mut gn: ::core::ffi::c_int = 0;
    let mut beg: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    gn = onig_name_to_backref_number(reg as OnigRegex, name, name_end, (*args).region);
    beg = *(*(*args).region).beg.offset(gn as isize);
    end = *(*(*args).region).end.offset(gn as isize);
    if beg >= 0 as ::core::ffi::c_int && beg < end && end as size_t <= (*args).search_len {
        add_assoc_stringl_ex(
            (*args).groups,
            name as *mut ::core::ffi::c_char,
            name_end.offset_from(name) as ::core::ffi::c_long as size_t,
            (*args).search_str.offset(beg as isize) as *mut ::core::ffi::c_char,
            (end - beg) as size_t,
        );
    } else {
        add_assoc_bool_ex(
            (*args).groups,
            name as *mut ::core::ffi::c_char,
            name_end.offset_from(name) as ::core::ffi::c_long as size_t,
            0 as ::core::ffi::c_int != 0,
        );
    }
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn mb_regex_substitute(
    mut pbuf: *mut smart_str,
    mut subject: *const ::core::ffi::c_char,
    mut subject_len: size_t,
    mut replace: *mut ::core::ffi::c_char,
    mut replace_len: size_t,
    mut regexp: *mut php_mb_regex_t,
    mut regs: *mut OnigRegion,
    mut enc: *const mbfl_encoding,
) {
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut sp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut eos: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut no: ::core::ffi::c_int = 0;
    let mut clen: ::core::ffi::c_int = 0;
    p = replace;
    eos = replace.offset(replace_len as isize);
    while p < eos {
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return;
        }
        clen = php_mb_mbchar_bytes(p, enc) as ::core::ffi::c_int;
        if clen != 1 as ::core::ffi::c_int
            || p == eos
            || *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '\\' as i32
        {
            smart_str_appendl(pbuf, p, clen as size_t);
            p = p.offset(clen as isize);
        } else {
            sp = p;
            p = p.offset(1);
            clen = php_mb_mbchar_bytes(p, enc) as ::core::ffi::c_int;
            if clen != 1 as ::core::ffi::c_int || p == eos {
                smart_str_appendl(pbuf, sp, p.offset_from(sp) as ::core::ffi::c_long as size_t);
            } else {
                no = -(1 as ::core::ffi::c_int);
                match *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
                    48 => {
                        no = 0 as ::core::ffi::c_int;
                        p = p.offset(1);
                    }
                    49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                        if onig_noname_group_capture_is_active(regexp as OnigRegex) == 0 {
                            p = p.offset(1);
                            smart_str_appendl(
                                pbuf,
                                sp,
                                p.offset_from(sp) as ::core::ffi::c_long as size_t,
                            );
                            continue;
                        } else {
                            no = *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                - '0' as i32;
                            p = p.offset(1);
                        }
                    }
                    107 => {
                        p = p.offset(1);
                        clen = php_mb_mbchar_bytes(p, enc) as ::core::ffi::c_int;
                        if clen != 1 as ::core::ffi::c_int
                            || p == eos
                            || *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                != '<' as i32
                                && *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                                    != '\'' as i32
                        {
                            p = if p.offset(clen as isize) < eos {
                                p.offset(clen as isize)
                            } else {
                                eos
                            };
                            smart_str_appendl(
                                pbuf,
                                sp,
                                p.offset_from(sp) as ::core::ffi::c_long as size_t,
                            );
                            continue;
                        } else {
                            let mut delim: ::core::ffi::c_char =
                                (if *p.offset(0 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int
                                    == '<' as i32
                                {
                                    '>' as i32
                                } else {
                                    '\'' as i32
                                }) as ::core::ffi::c_char;
                            let mut name: *mut ::core::ffi::c_char =
                                ::core::ptr::null_mut::<::core::ffi::c_char>();
                            let mut name_end: *mut ::core::ffi::c_char =
                                ::core::ptr::null_mut::<::core::ffi::c_char>();
                            let mut maybe_num: ::core::ffi::c_char = 1 as ::core::ffi::c_char;
                            name = p.offset(1 as ::core::ffi::c_int as isize);
                            name_end = name;
                            while name_end < eos {
                                clen = php_mb_mbchar_bytes(name_end, enc) as ::core::ffi::c_int;
                                if clen != 1 as ::core::ffi::c_int {
                                    name_end = name_end.offset(clen as isize);
                                    maybe_num = 0 as ::core::ffi::c_char;
                                } else {
                                    if *name_end.offset(0 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int
                                        == delim as ::core::ffi::c_int
                                    {
                                        break;
                                    }
                                    if php_zend_type_core::value_is_nonzero(maybe_num as ::core::ffi::c_int)
                                        && *(*__ctype_b_loc()).offset(
                                            *name_end.offset(0 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_uchar
                                                as ::core::ffi::c_int
                                                as isize,
                                        )
                                            as ::core::ffi::c_int
                                            & _ISdigit as ::core::ffi::c_int
                                                as ::core::ffi::c_ushort
                                                as ::core::ffi::c_int
                                            == 0
                                    {
                                        maybe_num = 0 as ::core::ffi::c_char;
                                    }
                                    name_end = name_end.offset(1);
                                }
                            }
                            if (name_end.offset_from(name) as ::core::ffi::c_long)
                                < 1 as ::core::ffi::c_long
                                || name_end >= eos
                            {
                                p = if name_end.offset(1 as ::core::ffi::c_int as isize) < eos {
                                    name_end.offset(1 as ::core::ffi::c_int as isize)
                                } else {
                                    eos
                                };
                                smart_str_appendl(
                                    pbuf,
                                    sp,
                                    p.offset_from(sp) as ::core::ffi::c_long as size_t,
                                );
                                continue;
                            } else {
                                p = name_end.offset(1 as ::core::ffi::c_int as isize);
                                if php_zend_type_core::value_is_nonzero(maybe_num) {
                                    if onig_noname_group_capture_is_active(regexp as OnigRegex) == 0
                                    {
                                        smart_str_appendl(
                                            pbuf,
                                            sp,
                                            p.offset_from(sp) as ::core::ffi::c_long as size_t,
                                        );
                                        continue;
                                    } else if name_end.offset_from(name) as ::core::ffi::c_long
                                        == 1 as ::core::ffi::c_long
                                    {
                                        no = *name.offset(0 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_int
                                            - '0' as i32;
                                    } else if !(*name.offset(0 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int
                                        == '0' as i32)
                                    {
                                        no = strtoul(
                                            name,
                                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                            10 as ::core::ffi::c_int,
                                        )
                                            as ::core::ffi::c_int;
                                    }
                                } else {
                                    no = onig_name_to_backref_number(
                                        regexp as OnigRegex,
                                        name as *mut OnigUChar,
                                        name_end as *mut OnigUChar,
                                        regs,
                                    );
                                }
                            }
                        }
                    }
                    _ => {
                        smart_str_appendl(
                            pbuf,
                            sp,
                            p.offset_from(sp) as ::core::ffi::c_long as size_t,
                        );
                        continue;
                    }
                }
                if no < 0 as ::core::ffi::c_int || no >= (*regs).num_regs {
                    smart_str_appendl(pbuf, sp, p.offset_from(sp) as ::core::ffi::c_long as size_t);
                } else if *(*regs).beg.offset(no as isize) >= 0 as ::core::ffi::c_int
                    && *(*regs).beg.offset(no as isize) < *(*regs).end.offset(no as isize)
                    && *(*regs).end.offset(no as isize) as size_t <= subject_len
                {
                    smart_str_appendl(
                        pbuf,
                        subject.offset(*(*regs).beg.offset(no as isize) as isize),
                        (*(*regs).end.offset(no as isize) - *(*regs).beg.offset(no as isize))
                            as size_t,
                    );
                }
            }
        }
    }
    if p < eos {
        smart_str_appendl(pbuf, p, eos.offset_from(p) as ::core::ffi::c_long as size_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_regex_encoding(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut encoding: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut encoding_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut encoding,
        &raw mut encoding_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(encoding.is_null()) {
        let mut retval: *const ::core::ffi::c_char = php_mb_regex_get_mbctype();
        let mut _s: *const ::core::ffi::c_char = retval;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else {
        if php_mb_regex_set_mbctype(encoding) == FAILURE as ::core::ffi::c_int {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be a valid encoding, \"%s\" given\0" as *const u8
                    as *const ::core::ffi::c_char,
                encoding,
            );
            return;
        }
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
unsafe extern "C" fn _php_mb_onig_search(
    mut reg: *mut php_mb_regex_t,
    mut str: *const OnigUChar,
    mut end: *const OnigUChar,
    mut start: *const OnigUChar,
    mut range: *const OnigUChar,
    mut region: *mut OnigRegion,
    mut option: OnigOptionType,
) -> ::core::ffi::c_int {
    let mut mp: *mut OnigMatchParam = onig_new_match_param();
    let mut err: ::core::ffi::c_int = 0;
    onig_initialize_match_param(mp);
    if (php_zend_type_core::value_is_negative(mbstring_globals.regex_stack_limit)
        || mbstring_globals.regex_stack_limit
            > (2147483647 as ::core::ffi::c_int as ::core::ffi::c_uint)
                .wrapping_mul(2 as ::core::ffi::c_uint)
                .wrapping_add(1 as ::core::ffi::c_uint) as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long
        == 0
    {
        onig_set_match_stack_limit_size_of_match_param(
            mp,
            mbstring_globals.regex_stack_limit as ::core::ffi::c_uint,
        );
    }
    if (php_zend_type_core::value_is_negative(mbstring_globals.regex_retry_limit)
        || mbstring_globals.regex_retry_limit
            > (2147483647 as ::core::ffi::c_int as ::core::ffi::c_uint)
                .wrapping_mul(2 as ::core::ffi::c_uint)
                .wrapping_add(1 as ::core::ffi::c_uint) as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long
        == 0
    {
        onig_set_retry_limit_in_match_of_match_param(
            mp,
            mbstring_globals.regex_retry_limit as ::core::ffi::c_uint as ::core::ffi::c_ulong,
        );
    }
    err = onig_search_with_param(reg as OnigRegex, str, end, start, range, region, option, mp);
    onig_free_match_param(mp);
    return err;
}
unsafe extern "C" fn _php_mb_regex_ereg_exec(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut icase: ::core::ffi::c_int,
) {
    let mut array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg_pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arg_pattern_len: size_t = 0;
    let mut string_len: size_t = 0;
    let mut re: *mut php_mb_regex_t = ::core::ptr::null_mut::<php_mb_regex_t>();
    let mut regs: *mut OnigRegion = ::core::ptr::null_mut::<OnigRegion>();
    let mut i: ::core::ffi::c_int = 0;
    let mut beg: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut options: OnigOptionType = 0;
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss|z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut arg_pattern,
        &raw mut arg_pattern_len,
        &raw mut string,
        &raw mut string_len,
        &raw mut array,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(arg_pattern_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if php_zend_type_core::ptr_is_present(array.is_null()) {
        array = zend_try_array_init(array);
        if php_zend_type_core::ptr_is_absent(array.is_null()) {
            return;
        }
    }
    if !php_mb_check_encoding(string, string_len, php_mb_regex_get_mbctype_encoding()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    options = (*mbstring_globals.mb_regex_globals).regex_default_options;
    if php_zend_type_core::value_is_nonzero(icase) {
        options |= ONIG_OPTION_IGNORECASE;
    }
    re = php_mbregex_compile_pattern(
        arg_pattern,
        arg_pattern_len,
        options,
        (*mbstring_globals.mb_regex_globals).regex_default_syntax,
    );
    if php_zend_type_core::ptr_is_absent(re.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        regs = onig_region_new();
        if _php_mb_onig_search(
            re,
            string as *mut OnigUChar,
            string.offset(string_len as isize) as *mut OnigUChar,
            string as *mut OnigUChar,
            string.offset(string_len as isize) as *mut OnigUChar,
            regs,
            0 as OnigOptionType,
        ) < 0 as ::core::ffi::c_int
        {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            str = string;
            if php_zend_type_core::ptr_is_present(array.is_null()) {
                i = 0 as ::core::ffi::c_int;
                while i < (*regs).num_regs {
                    beg = *(*regs).beg.offset(i as isize);
                    end = *(*regs).end.offset(i as isize);
                    if beg >= 0 as ::core::ffi::c_int && beg < end && end as size_t <= string_len {
                        add_index_stringl(
                            array,
                            i as zend_ulong,
                            str.offset(beg as isize) as *mut ::core::ffi::c_char,
                            (end - beg) as size_t,
                        );
                    } else {
                        add_index_bool(array, i as zend_ulong, 0 as ::core::ffi::c_int != 0);
                    }
                    i += 1;
                }
                if onig_number_of_names(re as OnigRegex) > 0 as ::core::ffi::c_int {
                    let mut args: mb_regex_groups_iter_args = mb_regex_groups_iter_args {
                        groups: array,
                        search_str: string,
                        search_len: string_len,
                        region: regs,
                    };
                    onig_foreach_name(
                        re as OnigRegex,
                        Some(
                            mb_regex_groups_iter
                                as unsafe extern "C" fn(
                                    *const OnigUChar,
                                    *const OnigUChar,
                                    ::core::ffi::c_int,
                                    *mut ::core::ffi::c_int,
                                    *mut php_mb_regex_t,
                                    *mut ::core::ffi::c_void,
                                )
                                    -> ::core::ffi::c_int,
                        ),
                        &raw mut args as *mut ::core::ffi::c_void,
                    );
                }
            }
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
        }
    }
    if php_zend_type_core::ptr_is_present(regs.is_null()) {
        onig_region_free(regs, 1 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_ereg(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    _php_mb_regex_ereg_exec(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_eregi(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    _php_mb_regex_ereg_exec(execute_data, return_value, 1 as ::core::ffi::c_int);
}
unsafe extern "C" fn _php_mb_regex_ereg_replace_exec(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut options: OnigOptionType,
    mut is_callable: ::core::ffi::c_int,
) {
    let mut arg_pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arg_pattern_len: size_t = 0;
    let mut replace: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut replace_len: size_t = 0;
    let mut arg_replace_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut arg_replace_fci_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut string_len: size_t = 0;
    let mut re: *mut php_mb_regex_t = ::core::ptr::null_mut::<php_mb_regex_t>();
    let mut syntax: *mut OnigSyntaxType = ::core::ptr::null_mut::<OnigSyntaxType>();
    let mut regs: *mut OnigRegion = ::core::ptr::null_mut::<OnigRegion>();
    let mut out_buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut eval_buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut pbuf: *mut smart_str = ::core::ptr::null_mut::<smart_str>();
    let mut err: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut pos: *mut OnigUChar = ::core::ptr::null_mut::<OnigUChar>();
    let mut string_lim: *mut OnigUChar = ::core::ptr::null_mut::<OnigUChar>();
    let mut description: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut enc: *const mbfl_encoding = php_mb_regex_get_mbctype_encoding();
    let mut option_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut option_str_len: size_t = 0 as size_t;
    if php_zend_type_core::value_is_zero(is_callable) {
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"sss|s!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut arg_pattern,
            &raw mut arg_pattern_len,
            &raw mut replace,
            &raw mut replace_len,
            &raw mut string,
            &raw mut string_len,
            &raw mut option_str,
            &raw mut option_str_len,
        ) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            return;
        }
    } else if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sfs|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut arg_pattern,
        &raw mut arg_pattern_len,
        &raw mut arg_replace_fci,
        &raw mut arg_replace_fci_cache,
        &raw mut string,
        &raw mut string_len,
        &raw mut option_str,
        &raw mut option_str_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !php_mb_check_encoding(string, string_len, enc) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(option_str.is_null()) {
        if !_php_mb_regex_init_options(
            option_str,
            option_str_len,
            &raw mut options,
            &raw mut syntax,
        ) {
            return;
        }
    } else {
        options |= (*mbstring_globals.mb_regex_globals).regex_default_options;
        syntax = (*mbstring_globals.mb_regex_globals).regex_default_syntax;
    }
    re = php_mbregex_compile_pattern(arg_pattern, arg_pattern_len, options, syntax);
    if php_zend_type_core::ptr_is_absent(re.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_nonzero(is_callable) {
        pbuf = &raw mut eval_buf;
        description = zend_make_compiled_string_description(
            b"mbregex replace\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        pbuf = &raw mut out_buf;
        description = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    err = 0 as ::core::ffi::c_int;
    pos = string as *mut OnigUChar;
    string_lim = string.offset(string_len as isize) as *mut OnigUChar;
    regs = onig_region_new();
    while err >= 0 as ::core::ffi::c_int {
        err = _php_mb_onig_search(
            re,
            string as *mut OnigUChar,
            string_lim,
            pos,
            string_lim,
            regs,
            0 as OnigOptionType,
        );
        if err <= -(2 as ::core::ffi::c_int) {
            let mut err_str: [OnigUChar; 90] = [0; 90];
            onig_error_code_to_str(&raw mut err_str as *mut OnigUChar, err);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"mbregex search failure in php_mbereg_replace_exec(): %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut err_str as *mut OnigUChar,
            );
            break;
        } else {
            if err >= 0 as ::core::ffi::c_int {
                smart_str_appendl(
                    &raw mut out_buf,
                    pos as *mut ::core::ffi::c_char,
                    (string.offset(*(*regs).beg.offset(0 as ::core::ffi::c_int as isize) as isize)
                        as *mut OnigUChar)
                        .offset_from(pos) as ::core::ffi::c_long as size_t,
                );
                if php_zend_type_core::value_is_zero(is_callable) {
                    mb_regex_substitute(
                        pbuf,
                        string,
                        string_len,
                        replace,
                        replace_len,
                        re,
                        regs,
                        enc,
                    );
                }
                if php_zend_type_core::value_is_nonzero(is_callable) {
                    let mut args: [zval; 1] = [_zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    }; 1];
                    let mut subpats: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut retval: zval = _zval_struct {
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
                    let mut __z: *mut zval = &raw mut subpats;
                    (*__z).value.arr = __arr as *mut zend_array;
                    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                    i = 0 as ::core::ffi::c_int;
                    while i < (*regs).num_regs {
                        add_next_index_stringl(
                            &raw mut subpats,
                            string.offset(*(*regs).beg.offset(i as isize) as isize),
                            (*(*regs).end.offset(i as isize) - *(*regs).beg.offset(i as isize))
                                as size_t,
                        );
                        i += 1;
                    }
                    if onig_number_of_names(re as OnigRegex) > 0 as ::core::ffi::c_int {
                        let mut args_0: mb_regex_groups_iter_args = mb_regex_groups_iter_args {
                            groups: &raw mut subpats,
                            search_str: string,
                            search_len: string_len,
                            region: regs,
                        };
                        onig_foreach_name(
                            re as OnigRegex,
                            Some(
                                mb_regex_groups_iter
                                    as unsafe extern "C" fn(
                                        *const OnigUChar,
                                        *const OnigUChar,
                                        ::core::ffi::c_int,
                                        *mut ::core::ffi::c_int,
                                        *mut php_mb_regex_t,
                                        *mut ::core::ffi::c_void,
                                    )
                                        -> ::core::ffi::c_int,
                            ),
                            &raw mut args_0 as *mut ::core::ffi::c_void,
                        );
                    }
                    let mut _z1: *mut zval = (&raw mut args as *mut zval)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut zval;
                    let mut _z2: *const zval = &raw mut subpats;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    smart_str_0(&raw mut eval_buf);
                    arg_replace_fci.param_count = 1 as uint32_t;
                    arg_replace_fci.params = &raw mut args as *mut zval;
                    arg_replace_fci.retval = &raw mut retval;
                    if zend_call_function(&raw mut arg_replace_fci, &raw mut arg_replace_fci_cache)
                        as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                        && !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF)
                    {
                        if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_STRING {
                            _convert_to_string(&raw mut retval);
                        }
                        smart_str_appendl(
                            &raw mut out_buf,
                            &raw mut (*retval.value.str_0).val as *mut ::core::ffi::c_char,
                            (*retval.value.str_0).len,
                        );
                        smart_str_free(&raw mut eval_buf);
                        zval_ptr_dtor(&raw mut retval);
                    }
                    zval_ptr_dtor(&raw mut subpats);
                }
                n = *(*regs).end.offset(0 as ::core::ffi::c_int as isize);
                if (pos.offset_from(string as *mut OnigUChar) as ::core::ffi::c_long)
                    < n as ::core::ffi::c_long
                {
                    pos = (string as *mut OnigUChar).offset(n as isize);
                } else {
                    if pos < string_lim {
                        smart_str_appendl(
                            &raw mut out_buf,
                            pos as *mut ::core::ffi::c_char,
                            1 as size_t,
                        );
                    }
                    pos = pos.offset(1);
                }
            } else if php_zend_type_core::value_is_positive(string_lim.offset_from(pos) as ::core::ffi::c_long)
            {
                smart_str_appendl(
                    &raw mut out_buf,
                    pos as *mut ::core::ffi::c_char,
                    string_lim.offset_from(pos) as ::core::ffi::c_long as size_t,
                );
            }
            onig_region_free(regs, 0 as ::core::ffi::c_int);
        }
    }
    if php_zend_type_core::ptr_is_present(description.is_null()) {
        _efree(description as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(regs.is_null()) {
        onig_region_free(regs, 1 as ::core::ffi::c_int);
    }
    smart_str_free(&raw mut eval_buf);
    if err <= -(2 as ::core::ffi::c_int) {
        smart_str_free(&raw mut out_buf);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = smart_str_extract(&raw mut out_buf);
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_ereg_replace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    _php_mb_regex_ereg_replace_exec(
        execute_data,
        return_value,
        0 as OnigOptionType,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_eregi_replace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    _php_mb_regex_ereg_replace_exec(
        execute_data,
        return_value,
        ONIG_OPTION_IGNORECASE,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_ereg_replace_callback(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    _php_mb_regex_ereg_replace_exec(
        execute_data,
        return_value,
        0 as OnigOptionType,
        1 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_split(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg_pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arg_pattern_len: size_t = 0;
    let mut re: *mut php_mb_regex_t = ::core::ptr::null_mut::<php_mb_regex_t>();
    let mut regs: *mut OnigRegion = ::core::ptr::null_mut::<OnigRegion>();
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut pos: *mut OnigUChar = ::core::ptr::null_mut::<OnigUChar>();
    let mut chunk_pos: *mut OnigUChar = ::core::ptr::null_mut::<OnigUChar>();
    let mut string_len: size_t = 0;
    let mut err: ::core::ffi::c_int = 0;
    let mut count: zend_ulong = -(1 as ::core::ffi::c_int) as zend_ulong;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut arg_pattern,
        &raw mut arg_pattern_len,
        &raw mut string,
        &raw mut string_len,
        &raw mut count,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_positive(count) {
        count = count.wrapping_sub(1);
    }
    if !php_mb_check_encoding(string, string_len, php_mb_regex_get_mbctype_encoding()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    re = php_mbregex_compile_pattern(
        arg_pattern,
        arg_pattern_len,
        (*mbstring_globals.mb_regex_globals).regex_default_options,
        (*mbstring_globals.mb_regex_globals).regex_default_syntax,
    );
    if php_zend_type_core::ptr_is_absent(re.is_null()) {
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
    pos = string as *mut OnigUChar;
    chunk_pos = pos;
    err = 0 as ::core::ffi::c_int;
    regs = onig_region_new();
    while php_zend_type_core::value_is_nonzero(count)
        && (pos.offset_from(string as *mut OnigUChar) as ::core::ffi::c_long as size_t) < string_len
    {
        let mut beg: size_t = 0;
        let mut end: size_t = 0;
        err = _php_mb_onig_search(
            re,
            string as *mut OnigUChar,
            string.offset(string_len as isize) as *mut OnigUChar,
            pos,
            string.offset(string_len as isize) as *mut OnigUChar,
            regs,
            0 as OnigOptionType,
        );
        if err < 0 as ::core::ffi::c_int {
            break;
        }
        beg = *(*regs).beg.offset(0 as ::core::ffi::c_int as isize) as size_t;
        end = *(*regs).end.offset(0 as ::core::ffi::c_int as isize) as size_t;
        if (pos.offset_from(string as *mut OnigUChar) as ::core::ffi::c_long as size_t) < end {
            if beg < string_len
                && beg
                    >= chunk_pos.offset_from(string as *mut OnigUChar) as ::core::ffi::c_long
                        as size_t
            {
                add_next_index_stringl(
                    return_value,
                    chunk_pos as *mut ::core::ffi::c_char,
                    (string.offset(beg as isize) as *mut OnigUChar).offset_from(chunk_pos)
                        as ::core::ffi::c_long as size_t,
                );
                count = count.wrapping_sub(1);
                pos = (string as *mut OnigUChar).offset(end as isize);
                chunk_pos = pos;
            } else {
                err = -(2 as ::core::ffi::c_int);
                break;
            }
        } else {
            pos = pos.offset(1);
        }
        onig_region_free(regs, 0 as ::core::ffi::c_int);
        if !((executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            continue;
        }
        err = -(2 as ::core::ffi::c_int);
        break;
    }
    onig_region_free(regs, 1 as ::core::ffi::c_int);
    if err <= -(2 as ::core::ffi::c_int) {
        let mut err_str: [OnigUChar; 90] = [0; 90];
        onig_error_code_to_str(&raw mut err_str as *mut OnigUChar, err);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"mbregex search failure in mbsplit(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut err_str as *mut OnigUChar,
        );
        zend_array_destroy((*return_value).value.arr as *mut HashTable);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if string.offset(string_len as isize) as *mut OnigUChar > chunk_pos {
        let mut n: size_t = (string.offset(string_len as isize) as *mut OnigUChar)
            .offset_from(chunk_pos) as ::core::ffi::c_long as size_t;
        add_next_index_stringl(return_value, chunk_pos as *mut ::core::ffi::c_char, n);
    } else {
        add_next_index_stringl(
            return_value,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            0 as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_ereg_match(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg_pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arg_pattern_len: size_t = 0;
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut string_len: size_t = 0;
    let mut re: *mut php_mb_regex_t = ::core::ptr::null_mut::<php_mb_regex_t>();
    let mut syntax: *mut OnigSyntaxType = ::core::ptr::null_mut::<OnigSyntaxType>();
    let mut option: OnigOptionType = 0 as OnigOptionType;
    let mut err: ::core::ffi::c_int = 0;
    let mut mp: *mut OnigMatchParam = ::core::ptr::null_mut::<OnigMatchParam>();
    let mut option_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut option_str_len: size_t = 0 as size_t;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut arg_pattern,
        &raw mut arg_pattern_len,
        &raw mut string,
        &raw mut string_len,
        &raw mut option_str,
        &raw mut option_str_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(option_str.is_null()) {
        if !_php_mb_regex_init_options(option_str, option_str_len, &raw mut option, &raw mut syntax)
        {
            return;
        }
    } else {
        option |= (*mbstring_globals.mb_regex_globals).regex_default_options;
        syntax = (*mbstring_globals.mb_regex_globals).regex_default_syntax;
    }
    if !php_mb_check_encoding(string, string_len, php_mb_regex_get_mbctype_encoding()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    re = php_mbregex_compile_pattern(arg_pattern, arg_pattern_len, option, syntax);
    if php_zend_type_core::ptr_is_absent(re.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    mp = onig_new_match_param();
    onig_initialize_match_param(mp);
    if php_zend_type_core::value_is_positive(mbstring_globals.regex_stack_limit)
        && mbstring_globals.regex_stack_limit < UINT_MAX as zend_long
    {
        onig_set_match_stack_limit_size_of_match_param(
            mp,
            mbstring_globals.regex_stack_limit as ::core::ffi::c_uint,
        );
    }
    if php_zend_type_core::value_is_positive(mbstring_globals.regex_retry_limit)
        && mbstring_globals.regex_retry_limit < UINT_MAX as zend_long
    {
        onig_set_retry_limit_in_match_of_match_param(
            mp,
            mbstring_globals.regex_retry_limit as ::core::ffi::c_uint as ::core::ffi::c_ulong,
        );
    }
    err = onig_match_with_param(
        re as OnigRegex,
        string as *mut OnigUChar,
        string.offset(string_len as isize) as *mut OnigUChar,
        string as *mut OnigUChar,
        ::core::ptr::null_mut::<OnigRegion>(),
        0 as OnigOptionType,
        mp,
    );
    onig_free_match_param(mp);
    if err >= 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    };
}
unsafe extern "C" fn _php_mb_regex_ereg_search_exec(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut mode: ::core::ffi::c_int,
) {
    let mut arg_pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arg_options: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arg_pattern_len: size_t = 0;
    let mut arg_options_len: size_t = 0;
    let mut err: ::core::ffi::c_int = 0;
    let mut n: size_t = 0;
    let mut i: size_t = 0;
    let mut pos: size_t = 0;
    let mut len: size_t = 0;
    let mut beg: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut option: OnigOptionType = 0 as OnigOptionType;
    let mut str: *mut OnigUChar = ::core::ptr::null_mut::<OnigUChar>();
    let mut syntax: *mut OnigSyntaxType = ::core::ptr::null_mut::<OnigSyntaxType>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut arg_pattern,
        &raw mut arg_pattern_len,
        &raw mut arg_options,
        &raw mut arg_options_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(arg_options.is_null()) {
        _php_mb_regex_init_options(
            arg_options,
            arg_options_len,
            &raw mut option,
            &raw mut syntax,
        );
    } else {
        option |= (*mbstring_globals.mb_regex_globals).regex_default_options;
        syntax = (*mbstring_globals.mb_regex_globals).regex_default_syntax;
    }
    if php_zend_type_core::ptr_is_present((*mbstring_globals.mb_regex_globals).search_regs.is_null()) {
        onig_region_free(
            (*mbstring_globals.mb_regex_globals).search_regs,
            1 as ::core::ffi::c_int,
        );
        (*mbstring_globals.mb_regex_globals).search_regs = ::core::ptr::null_mut::<OnigRegion>();
    }
    if php_zend_type_core::ptr_is_present(arg_pattern.is_null()) {
        (*mbstring_globals.mb_regex_globals).search_re =
            php_mbregex_compile_pattern(arg_pattern, arg_pattern_len, option, syntax);
        if php_zend_type_core::ptr_is_absent((*mbstring_globals.mb_regex_globals).search_re.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    pos = (*mbstring_globals.mb_regex_globals).search_pos;
    str = ::core::ptr::null_mut::<OnigUChar>();
    len = 0 as size_t;
    if !(zval_get_type(&raw mut (*mbstring_globals.mb_regex_globals).search_str)
        as ::core::ffi::c_int
        == IS_UNDEF)
        && zval_get_type(&raw mut (*mbstring_globals.mb_regex_globals).search_str)
            as ::core::ffi::c_int
            == IS_STRING
    {
        str = &raw mut (*(*mbstring_globals.mb_regex_globals).search_str.value.str_0).val
            as *mut ::core::ffi::c_char as *mut OnigUChar;
        len = (*(*mbstring_globals.mb_regex_globals).search_str.value.str_0).len;
    }
    if php_zend_type_core::ptr_is_absent((*mbstring_globals.mb_regex_globals).search_re.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"No pattern was provided\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"No string was provided\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*mbstring_globals.mb_regex_globals).search_regs = onig_region_new();
    err = _php_mb_onig_search(
        (*mbstring_globals.mb_regex_globals).search_re,
        str,
        str.offset(len as isize),
        str.offset(pos as isize),
        str.offset(len as isize),
        (*mbstring_globals.mb_regex_globals).search_regs,
        0 as OnigOptionType,
    );
    if err == ONIG_MISMATCH {
        (*mbstring_globals.mb_regex_globals).search_pos = len;
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else if err <= -(2 as ::core::ffi::c_int) {
        let mut err_str: [OnigUChar; 90] = [0; 90];
        onig_error_code_to_str(&raw mut err_str as *mut OnigUChar, err);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"mbregex search failure in mbregex_search(): %s\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut err_str as *mut OnigUChar,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        match mode {
            1 => {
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
                beg = *(*(*mbstring_globals.mb_regex_globals).search_regs)
                    .beg
                    .offset(0 as ::core::ffi::c_int as isize);
                end = *(*(*mbstring_globals.mb_regex_globals).search_regs)
                    .end
                    .offset(0 as ::core::ffi::c_int as isize);
                add_next_index_long(return_value, beg as zend_long);
                add_next_index_long(return_value, (end - beg) as zend_long);
            }
            2 => {
                let mut __arr_0: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_0: *mut zval = return_value;
                (*__z_0).value.arr = __arr_0 as *mut zend_array;
                (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                n = (*(*mbstring_globals.mb_regex_globals).search_regs).num_regs as size_t;
                i = 0 as size_t;
                while i < n {
                    beg = *(*(*mbstring_globals.mb_regex_globals).search_regs)
                        .beg
                        .offset(i as isize);
                    end = *(*(*mbstring_globals.mb_regex_globals).search_regs)
                        .end
                        .offset(i as isize);
                    if beg >= 0 as ::core::ffi::c_int && beg <= end && end as size_t <= len {
                        add_index_stringl(
                            return_value,
                            i as zend_ulong,
                            str.offset(beg as isize) as *mut OnigUChar as *mut ::core::ffi::c_char,
                            (end - beg) as size_t,
                        );
                    } else {
                        add_index_bool(return_value, i as zend_ulong, 0 as ::core::ffi::c_int != 0);
                    }
                    i = i.wrapping_add(1);
                }
                if onig_number_of_names((*mbstring_globals.mb_regex_globals).search_re as OnigRegex)
                    > 0 as ::core::ffi::c_int
                {
                    let mut args: mb_regex_groups_iter_args = mb_regex_groups_iter_args {
                        groups: return_value,
                        search_str: &raw mut (*(*mbstring_globals.mb_regex_globals)
                            .search_str
                            .value
                            .str_0)
                            .val as *mut ::core::ffi::c_char,
                        search_len: (*(*mbstring_globals.mb_regex_globals).search_str.value.str_0)
                            .len,
                        region: (*mbstring_globals.mb_regex_globals).search_regs,
                    };
                    onig_foreach_name(
                        (*mbstring_globals.mb_regex_globals).search_re as OnigRegex,
                        Some(
                            mb_regex_groups_iter
                                as unsafe extern "C" fn(
                                    *const OnigUChar,
                                    *const OnigUChar,
                                    ::core::ffi::c_int,
                                    *mut ::core::ffi::c_int,
                                    *mut php_mb_regex_t,
                                    *mut ::core::ffi::c_void,
                                )
                                    -> ::core::ffi::c_int,
                        ),
                        &raw mut args as *mut ::core::ffi::c_void,
                    );
                }
            }
            _ => {
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
            }
        }
        end = *(*(*mbstring_globals.mb_regex_globals).search_regs)
            .end
            .offset(0 as ::core::ffi::c_int as isize);
        if pos <= end as size_t {
            (*mbstring_globals.mb_regex_globals).search_pos = end as size_t;
        } else {
            (*mbstring_globals.mb_regex_globals).search_pos = pos.wrapping_add(1 as size_t);
        }
    }
    if err < 0 as ::core::ffi::c_int {
        onig_region_free(
            (*mbstring_globals.mb_regex_globals).search_regs,
            1 as ::core::ffi::c_int,
        );
        (*mbstring_globals.mb_regex_globals).search_regs = NULL_0 as *mut OnigRegion;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_ereg_search(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    _php_mb_regex_ereg_search_exec(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_ereg_search_pos(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    _php_mb_regex_ereg_search_exec(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_ereg_search_regs(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    _php_mb_regex_ereg_search_exec(execute_data, return_value, 2 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_ereg_search_init(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut arg_pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arg_options: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut arg_pattern_len: size_t = 0 as size_t;
    let mut arg_options_len: size_t = 0 as size_t;
    let mut syntax: *mut OnigSyntaxType = ::core::ptr::null_mut::<OnigSyntaxType>();
    let mut option: OnigOptionType = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S|s!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut arg_str,
        &raw mut arg_pattern,
        &raw mut arg_pattern_len,
        &raw mut arg_options,
        &raw mut arg_options_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(arg_pattern.is_null()) && php_zend_type_core::value_is_zero(arg_pattern_len) {
        zend_argument_must_not_be_empty_error(2 as uint32_t);
        return;
    }
    if php_zend_type_core::ptr_is_present(arg_options.is_null()) {
        option = 0 as OnigOptionType;
        _php_mb_regex_init_options(
            arg_options,
            arg_options_len,
            &raw mut option,
            &raw mut syntax,
        );
    } else {
        option = (*mbstring_globals.mb_regex_globals).regex_default_options;
        syntax = (*mbstring_globals.mb_regex_globals).regex_default_syntax;
    }
    if php_zend_type_core::ptr_is_present(arg_pattern.is_null()) {
        (*mbstring_globals.mb_regex_globals).search_re =
            php_mbregex_compile_pattern(arg_pattern, arg_pattern_len, option, syntax);
        if php_zend_type_core::ptr_is_absent((*mbstring_globals.mb_regex_globals).search_re.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    if !(zval_get_type(&raw mut (*mbstring_globals.mb_regex_globals).search_str)
        as ::core::ffi::c_int
        == IS_NULL)
    {
        zval_ptr_dtor(&raw mut (*mbstring_globals.mb_regex_globals).search_str);
    }
    let mut __z: *mut zval = &raw mut (*mbstring_globals.mb_regex_globals).search_str;
    let mut __s: *mut zend_string = arg_str;
    (*__z).value.str_0 = __s as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s).gc);
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    }
    if php_mb_check_encoding(
        &raw mut (*arg_str).val as *mut ::core::ffi::c_char,
        (*arg_str).len,
        php_mb_regex_get_mbctype_encoding(),
    ) {
        (*mbstring_globals.mb_regex_globals).search_pos = 0 as size_t;
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
    } else {
        (*mbstring_globals.mb_regex_globals).search_pos = (*arg_str).len;
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    if php_zend_type_core::ptr_is_present((*mbstring_globals.mb_regex_globals).search_regs.is_null()) {
        onig_region_free(
            (*mbstring_globals.mb_regex_globals).search_regs,
            1 as ::core::ffi::c_int,
        );
        (*mbstring_globals.mb_regex_globals).search_regs = ::core::ptr::null_mut::<OnigRegion>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_ereg_search_getregs(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut n: size_t = 0;
    let mut i: size_t = 0;
    let mut len: size_t = 0;
    let mut beg: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut str: *mut OnigUChar = ::core::ptr::null_mut::<OnigUChar>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present((*mbstring_globals.mb_regex_globals).search_regs.is_null())
        && zval_get_type(&raw mut (*mbstring_globals.mb_regex_globals).search_str)
            as ::core::ffi::c_int
            == IS_STRING
    {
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
        str = &raw mut (*(*mbstring_globals.mb_regex_globals).search_str.value.str_0).val
            as *mut ::core::ffi::c_char as *mut OnigUChar;
        len = (*(*mbstring_globals.mb_regex_globals).search_str.value.str_0).len;
        n = (*(*mbstring_globals.mb_regex_globals).search_regs).num_regs as size_t;
        i = 0 as size_t;
        while i < n {
            beg = *(*(*mbstring_globals.mb_regex_globals).search_regs)
                .beg
                .offset(i as isize);
            end = *(*(*mbstring_globals.mb_regex_globals).search_regs)
                .end
                .offset(i as isize);
            if beg >= 0 as ::core::ffi::c_int && beg <= end && end as size_t <= len {
                add_index_stringl(
                    return_value,
                    i as zend_ulong,
                    str.offset(beg as isize) as *mut OnigUChar as *mut ::core::ffi::c_char,
                    (end - beg) as size_t,
                );
            } else {
                add_index_bool(return_value, i as zend_ulong, 0 as ::core::ffi::c_int != 0);
            }
            i = i.wrapping_add(1);
        }
        if onig_number_of_names((*mbstring_globals.mb_regex_globals).search_re as OnigRegex)
            > 0 as ::core::ffi::c_int
        {
            let mut args: mb_regex_groups_iter_args = mb_regex_groups_iter_args {
                groups: return_value,
                search_str: &raw mut (*(*mbstring_globals.mb_regex_globals).search_str.value.str_0)
                    .val as *mut ::core::ffi::c_char,
                search_len: len,
                region: (*mbstring_globals.mb_regex_globals).search_regs,
            };
            onig_foreach_name(
                (*mbstring_globals.mb_regex_globals).search_re as OnigRegex,
                Some(
                    mb_regex_groups_iter
                        as unsafe extern "C" fn(
                            *const OnigUChar,
                            *const OnigUChar,
                            ::core::ffi::c_int,
                            *mut ::core::ffi::c_int,
                            *mut php_mb_regex_t,
                            *mut ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
                &raw mut args as *mut ::core::ffi::c_void,
            );
        }
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_ereg_search_getpos(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*mbstring_globals.mb_regex_globals).search_pos as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_ereg_search_setpos(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut position: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut position,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_negative(position)
        && !(zval_get_type(&raw mut (*mbstring_globals.mb_regex_globals).search_str)
            as ::core::ffi::c_int
            == IS_UNDEF)
        && zval_get_type(&raw mut (*mbstring_globals.mb_regex_globals).search_str)
            as ::core::ffi::c_int
            == IS_STRING
    {
        position = (position as size_t)
            .wrapping_add((*(*mbstring_globals.mb_regex_globals).search_str.value.str_0).len)
            as zend_long as zend_long;
    }
    if php_zend_type_core::value_is_negative(position)
        || !(zval_get_type(&raw mut (*mbstring_globals.mb_regex_globals).search_str)
            as ::core::ffi::c_int
            == IS_UNDEF)
            && zval_get_type(&raw mut (*mbstring_globals.mb_regex_globals).search_str)
                as ::core::ffi::c_int
                == IS_STRING
            && position as size_t
                > (*(*mbstring_globals.mb_regex_globals).search_str.value.str_0).len
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"is out of range\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*mbstring_globals.mb_regex_globals).search_pos = position as size_t;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn _php_mb_regex_set_options(
    mut options: OnigOptionType,
    mut syntax: *mut OnigSyntaxType,
    mut prev_options: *mut OnigOptionType,
    mut prev_syntax: *mut *mut OnigSyntaxType,
) {
    if php_zend_type_core::ptr_is_present(prev_options.is_null()) {
        *prev_options = (*mbstring_globals.mb_regex_globals).regex_default_options;
    }
    if php_zend_type_core::ptr_is_present(prev_syntax.is_null()) {
        *prev_syntax = (*mbstring_globals.mb_regex_globals).regex_default_syntax;
    }
    (*mbstring_globals.mb_regex_globals).regex_default_options = options;
    (*mbstring_globals.mb_regex_globals).regex_default_syntax = syntax;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mb_regex_set_options(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut opt: OnigOptionType = 0;
    let mut prev_opt: OnigOptionType = 0;
    let mut syntax: *mut OnigSyntaxType = ::core::ptr::null_mut::<OnigSyntaxType>();
    let mut prev_syntax: *mut OnigSyntaxType = ::core::ptr::null_mut::<OnigSyntaxType>();
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut string_len: size_t = 0;
    let mut buf: [::core::ffi::c_char; 16] = [0; 16];
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut string,
        &raw mut string_len,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(string.is_null()) {
        opt = 0 as OnigOptionType;
        syntax = ::core::ptr::null_mut::<OnigSyntaxType>();
        if !_php_mb_regex_init_options(string, string_len, &raw mut opt, &raw mut syntax) {
            return;
        }
        _php_mb_regex_set_options(opt, syntax, &raw mut prev_opt, &raw mut prev_syntax);
        opt = prev_opt;
        syntax = prev_syntax;
    } else {
        opt = (*mbstring_globals.mb_regex_globals).regex_default_options;
        syntax = (*mbstring_globals.mb_regex_globals).regex_default_syntax;
    }
    _php_mb_regex_get_option_string(
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
        opt,
        syntax,
    );
    let mut _s: *const ::core::ffi::c_char = &raw mut buf as *mut ::core::ffi::c_char;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
pub const ONIGURUMA_VERSION_MAJOR: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const ONIGURUMA_VERSION_MINOR: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ONIGURUMA_VERSION_TEENY: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ONIG_ENCODING_UNDEF: OnigEncoding = ::core::ptr::null_mut::<OnigEncodingType>();
pub const ONIG_OPTION_IGNORECASE: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
pub const ONIG_OPTION_EXTEND: ::core::ffi::c_uint =
    ONIG_OPTION_IGNORECASE << 1 as ::core::ffi::c_int;
pub const ONIG_OPTION_MULTILINE: ::core::ffi::c_uint =
    ONIG_OPTION_EXTEND << 1 as ::core::ffi::c_int;
pub const ONIG_OPTION_SINGLELINE: ::core::ffi::c_uint =
    ONIG_OPTION_MULTILINE << 1 as ::core::ffi::c_int;
pub const ONIG_OPTION_FIND_LONGEST: ::core::ffi::c_uint =
    ONIG_OPTION_SINGLELINE << 1 as ::core::ffi::c_int;
pub const ONIG_OPTION_FIND_NOT_EMPTY: ::core::ffi::c_uint =
    ONIG_OPTION_FIND_LONGEST << 1 as ::core::ffi::c_int;
pub const ONIG_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ONIG_MISMATCH: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const UINT_MAX: ::core::ffi::c_uint = (__INT_MAX__ as ::core::ffi::c_uint)
    .wrapping_mul(2 as ::core::ffi::c_uint)
    .wrapping_add(1 as ::core::ffi::c_uint);
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;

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

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct php_mb_re_pattern_buffer {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct OnigMatchParamStruct {
    _private: [u8; 0],
}
