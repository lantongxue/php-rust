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
pub struct _zend_encoding {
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
pub struct _xmlDict {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlHashTable {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlStartTag {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlBuf {
    _private: [u8; 0],
}
#[repr(C)]
pub struct UConverter {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlAutomataState {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlAutomata {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlValidState {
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    static std_object_handlers: zend_object_handlers;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_objects_not_comparable(o1: *mut zval, o2: *mut zval) -> ::core::ffi::c_int;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_parse_parameters_ex(
        flags: ::core::ffi::c_int,
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_zval_type_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn zend_is_callable(
        callable: *mut zval,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
    ) -> bool;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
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
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    );
    fn zend_try_assign_typed_ref_arr(
        ref_0: *mut zend_reference,
        arr: *mut zend_array,
    ) -> zend_result;
    fn zend_argument_type_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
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
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn zend_hash_find_ptr_lc(
        ht: *const HashTable,
        key: *mut zend_string,
    ) -> *mut ::core::ffi::c_void;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer;
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    fn convert_to_long(op: *mut zval);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn _try_convert_to_string(op: *mut zval) -> bool;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_str_toupper(str: *mut ::core::ffi::c_char, length: size_t);
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_register_string_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        strval: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn php_next_utf8_char(
        str: *const ::core::ffi::c_uchar,
        str_len: size_t,
        cursor: *mut size_t,
        status: *mut zend_result,
    ) -> ::core::ffi::c_uint;
    fn xmlDictSetLimit(dict: xmlDictPtr, limit: size_t) -> size_t;
    fn php_XML_ParserCreate_MM(
        _: *const XML_Char,
        _: *const XML_Memory_Handling_Suite,
        _: *const XML_Char,
    ) -> XML_Parser;
    fn php_XML_SetUserData(_: XML_Parser, _: *mut ::core::ffi::c_void);
    fn XML_GetUserData(_: XML_Parser) -> *mut ::core::ffi::c_void;
    fn php_XML_SetElementHandler(
        _: XML_Parser,
        _: XML_StartElementHandler,
        _: XML_EndElementHandler,
    );
    fn php_XML_SetCharacterDataHandler(_: XML_Parser, _: XML_CharacterDataHandler);
    fn php_XML_SetProcessingInstructionHandler(
        _: XML_Parser,
        _: XML_ProcessingInstructionHandler,
    );
    fn php_XML_SetDefaultHandler(_: XML_Parser, _: XML_DefaultHandler);
    fn php_XML_SetUnparsedEntityDeclHandler(
        _: XML_Parser,
        _: XML_UnparsedEntityDeclHandler,
    );
    fn php_XML_SetNotationDeclHandler(_: XML_Parser, _: XML_NotationDeclHandler);
    fn php_XML_SetExternalEntityRefHandler(
        _: XML_Parser,
        _: XML_ExternalEntityRefHandler,
    );
    fn php_XML_SetStartNamespaceDeclHandler(
        _: XML_Parser,
        _: XML_StartNamespaceDeclHandler,
    );
    fn php_XML_SetEndNamespaceDeclHandler(_: XML_Parser, _: XML_EndNamespaceDeclHandler);
    fn php_XML_Parse(
        _: XML_Parser,
        _: *const XML_Char,
        data_len: ::core::ffi::c_int,
        is_final: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn php_XML_GetErrorCode(_: XML_Parser) -> ::core::ffi::c_int;
    fn php_XML_ErrorString(_: ::core::ffi::c_int) -> *const XML_Char;
    fn php_XML_GetCurrentLineNumber(_: XML_Parser) -> ::core::ffi::c_int;
    fn php_XML_GetCurrentColumnNumber(_: XML_Parser) -> ::core::ffi::c_int;
    fn php_XML_GetCurrentByteIndex(_: XML_Parser) -> ::core::ffi::c_long;
    fn php_XML_ParserFree(_: XML_Parser);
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_context {
    pub declarables: zend_declarables,
    pub current_namespace: *mut zend_string,
    pub in_namespace: bool,
    pub has_bracketed_namespaces: bool,
    pub imports: *mut HashTable,
    pub imports_function: *mut HashTable,
    pub imports_const: *mut HashTable,
    pub seen_symbols: HashTable,
}
pub type zend_file_context = _zend_file_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oparray_context {
    pub prev: *mut _zend_oparray_context,
    pub op_array: *mut zend_op_array,
    pub opcodes_size: uint32_t,
    pub vars_size: ::core::ffi::c_int,
    pub literals_size: ::core::ffi::c_int,
    pub fast_call_var: uint32_t,
    pub try_catch_offset: uint32_t,
    pub current_brk_cont: ::core::ffi::c_int,
    pub last_brk_cont: ::core::ffi::c_int,
    pub brk_cont_array: *mut zend_brk_cont_element,
    pub labels: *mut HashTable,
    pub active_property_info_name: *mut zend_string,
    pub active_property_hook_kind: zend_property_hook_kind,
    pub in_jmp_frameless_branch: bool,
    pub has_assigned_to_http_response_header: bool,
}
pub type zend_oparray_context = _zend_oparray_context;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_compiler_globals {
    pub loop_var_stack: zend_stack,
    pub active_class_entry: *mut zend_class_entry,
    pub compiled_filename: *mut zend_string,
    pub zend_lineno: ::core::ffi::c_int,
    pub active_op_array: *mut zend_op_array,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub auto_globals: *mut HashTable,
    pub parse_error: uint8_t,
    pub in_compilation: bool,
    pub short_tags: bool,
    pub unclean_shutdown: bool,
    pub ini_parser_unbuffered_errors: bool,
    pub open_files: zend_llist,
    pub ini_parser_param: *mut _zend_ini_parser_param,
    pub skip_shebang: bool,
    pub increment_lineno: bool,
    pub variable_width_locale: bool,
    pub ascii_compatible_locale: bool,
    pub doc_comment: *mut zend_string,
    pub extra_fn_flags: uint32_t,
    pub compiler_options: uint32_t,
    pub context: zend_oparray_context,
    pub file_context: zend_file_context,
    pub arena: *mut zend_arena,
    pub interned_strings: HashTable,
    pub script_encoding_list: *mut *const zend_encoding,
    pub script_encoding_list_size: size_t,
    pub multibyte: bool,
    pub detect_unicode: bool,
    pub encoding_declared: bool,
    pub interned_strings_fallible: bool,
    pub ast: *mut zend_ast,
    pub ast_arena: *mut zend_arena,
    pub delayed_oplines_stack: zend_stack,
    pub memoized_exprs: *mut HashTable,
    pub memoize_mode: zend_memoize_mode,
    pub map_ptr_real_base: *mut ::core::ffi::c_void,
    pub map_ptr_base: *mut ::core::ffi::c_void,
    pub map_ptr_size: size_t,
    pub map_ptr_last: size_t,
    pub delayed_variance_obligations: *mut HashTable,
    pub delayed_autoloads: *mut HashTable,
    pub unlinked_uses: *mut HashTable,
    pub current_linking_class: *mut zend_class_entry,
    pub rtd_key_counter: uint32_t,
    pub internal_run_time_cache: *mut ::core::ffi::c_void,
    pub internal_run_time_cache_size: uint32_t,
    pub short_circuiting_opnums: zend_stack,
}
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
pub type zend_encoding = _zend_encoding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_parser_param {
    pub ini_parser_cb: zend_ini_parser_cb_t,
    pub arg: *mut ::core::ffi::c_void,
}
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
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
pub type zend_module_dep = _zend_module_dep;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
pub type zend_function_entry = _zend_function_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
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
pub type zend_attribute = _zend_attribute;
pub type zend_xml_globals = _zend_xml_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_xml_globals {
    pub default_encoding: *mut XML_Char,
}
pub type XML_Char = xmlChar;
pub type xmlChar = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XML_Memory_Handling_Suite {
    pub malloc_fcn: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    pub realloc_fcn: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub free_fcn: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
}
pub const PHP_XML_OPTION_PARSE_HUGE: php_xml_option = 5;
pub const PHP_XML_OPTION_SKIP_WHITE: php_xml_option = 4;
pub const PHP_XML_OPTION_SKIP_TAGSTART: php_xml_option = 3;
pub const PHP_XML_OPTION_TARGET_ENCODING: php_xml_option = 2;
pub const PHP_XML_OPTION_CASE_FOLDING: php_xml_option = 1;
pub const XML_ERROR_EXTERNAL_ENTITY_HANDLING: XML_Error = 21;
pub const XML_ERROR_UNCLOSED_CDATA_SECTION: XML_Error = 20;
pub const XML_ERROR_INCORRECT_ENCODING: XML_Error = 19;
pub const XML_ERROR_UNKNOWN_ENCODING: XML_Error = 18;
pub const XML_ERROR_MISPLACED_XML_PI: XML_Error = 17;
pub const XML_ERROR_ATTRIBUTE_EXTERNAL_ENTITY_REF: XML_Error = 16;
pub const XML_ERROR_BINARY_ENTITY_REF: XML_Error = 15;
pub const XML_ERROR_BAD_CHAR_REF: XML_Error = 14;
pub const XML_ERROR_ASYNC_ENTITY: XML_Error = 13;
pub const XML_ERROR_RECURSIVE_ENTITY_REF: XML_Error = 12;
pub const XML_ERROR_UNDEFINED_ENTITY: XML_Error = 11;
pub const XML_ERROR_PARAM_ENTITY_REF: XML_Error = 10;
pub const XML_ERROR_JUNK_AFTER_DOC_ELEMENT: XML_Error = 9;
pub const XML_ERROR_DUPLICATE_ATTRIBUTE: XML_Error = 8;
pub const XML_ERROR_TAG_MISMATCH: XML_Error = 7;
pub const XML_ERROR_PARTIAL_CHAR: XML_Error = 6;
pub const XML_ERROR_UNCLOSED_TOKEN: XML_Error = 5;
pub const XML_ERROR_INVALID_TOKEN: XML_Error = 4;
pub const XML_ERROR_NO_ELEMENTS: XML_Error = 3;
pub const XML_ERROR_SYNTAX: XML_Error = 2;
pub const XML_ERROR_NO_MEMORY: XML_Error = 1;
pub const XML_ERROR_NONE: XML_Error = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xml_parser {
    pub parser: XML_Parser,
    pub target_encoding: *mut XML_Char,
    pub index: zval,
    pub object: *mut zend_object,
    pub startElementHandler: zend_fcall_info_cache,
    pub endElementHandler: zend_fcall_info_cache,
    pub characterDataHandler: zend_fcall_info_cache,
    pub processingInstructionHandler: zend_fcall_info_cache,
    pub defaultHandler: zend_fcall_info_cache,
    pub unparsedEntityDeclHandler: zend_fcall_info_cache,
    pub notationDeclHandler: zend_fcall_info_cache,
    pub externalEntityRefHandler: zend_fcall_info_cache,
    pub startNamespaceDeclHandler: zend_fcall_info_cache,
    pub endNamespaceDeclHandler: zend_fcall_info_cache,
    pub data: zval,
    pub info: zval,
    pub level: ::core::ffi::c_int,
    pub toffset: ::core::ffi::c_int,
    pub curtag: ::core::ffi::c_int,
    pub ctag_index: zend_long,
    pub ltags: *mut *mut zend_string,
    pub lastwasopen: bool,
    pub skipwhite: bool,
    pub isparsing: bool,
    pub parsehuge: bool,
    pub case_folding: bool,
    pub baseURI: *mut XML_Char,
    pub std: zend_object,
}
pub type XML_Parser = *mut XML_Parser_Struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XML_Parser_Struct {
    pub use_namespace: ::core::ffi::c_int,
    pub _ns_separator: *mut xmlChar,
    pub user: *mut ::core::ffi::c_void,
    pub parser: xmlParserCtxtPtr,
    pub h_start_element: XML_StartElementHandler,
    pub h_end_element: XML_EndElementHandler,
    pub h_cdata: XML_CharacterDataHandler,
    pub h_pi: XML_ProcessingInstructionHandler,
    pub h_comment: XML_CommentHandler,
    pub h_default: XML_DefaultHandler,
    pub h_unparsed_entity_decl: XML_UnparsedEntityDeclHandler,
    pub h_notation_decl: XML_NotationDeclHandler,
    pub h_external_entity_ref: XML_ExternalEntityRefHandler,
    pub h_start_ns: XML_StartNamespaceDeclHandler,
    pub h_end_ns: XML_EndNamespaceDeclHandler,
}
pub type XML_EndNamespaceDeclHandler = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const XML_Char) -> (),
>;
pub type XML_StartNamespaceDeclHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        *const XML_Char,
    ) -> (),
>;
pub type XML_ExternalEntityRefHandler = Option<
    unsafe extern "C" fn(
        XML_Parser,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
    ) -> ::core::ffi::c_int,
>;
pub type XML_NotationDeclHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
    ) -> (),
>;
pub type XML_UnparsedEntityDeclHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
        *const XML_Char,
    ) -> (),
>;
pub type XML_DefaultHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type XML_CommentHandler = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const XML_Char) -> (),
>;
pub type XML_ProcessingInstructionHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        *const XML_Char,
    ) -> (),
>;
pub type XML_CharacterDataHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type XML_EndElementHandler = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const XML_Char) -> (),
>;
pub type XML_StartElementHandler = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const XML_Char,
        *mut *const XML_Char,
    ) -> (),
>;
pub type xmlParserCtxtPtr = *mut xmlParserCtxt;
pub type xmlParserCtxt = _xmlParserCtxt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserCtxt {
    pub sax: *mut _xmlSAXHandler,
    pub userData: *mut ::core::ffi::c_void,
    pub myDoc: xmlDocPtr,
    pub wellFormed: ::core::ffi::c_int,
    pub replaceEntities: ::core::ffi::c_int,
    pub version: *const xmlChar,
    pub encoding: *const xmlChar,
    pub standalone: ::core::ffi::c_int,
    pub html: ::core::ffi::c_int,
    pub input: xmlParserInputPtr,
    pub inputNr: ::core::ffi::c_int,
    pub inputMax: ::core::ffi::c_int,
    pub inputTab: *mut xmlParserInputPtr,
    pub node: xmlNodePtr,
    pub nodeNr: ::core::ffi::c_int,
    pub nodeMax: ::core::ffi::c_int,
    pub nodeTab: *mut xmlNodePtr,
    pub record_info: ::core::ffi::c_int,
    pub node_seq: xmlParserNodeInfoSeq,
    pub errNo: ::core::ffi::c_int,
    pub hasExternalSubset: ::core::ffi::c_int,
    pub hasPErefs: ::core::ffi::c_int,
    pub external: ::core::ffi::c_int,
    pub valid: ::core::ffi::c_int,
    pub validate: ::core::ffi::c_int,
    pub vctxt: xmlValidCtxt,
    pub instate: xmlParserInputState,
    pub token: ::core::ffi::c_int,
    pub directory: *mut ::core::ffi::c_char,
    pub name: *const xmlChar,
    pub nameNr: ::core::ffi::c_int,
    pub nameMax: ::core::ffi::c_int,
    pub nameTab: *mut *const xmlChar,
    pub nbChars: ::core::ffi::c_long,
    pub checkIndex: ::core::ffi::c_long,
    pub keepBlanks: ::core::ffi::c_int,
    pub disableSAX: ::core::ffi::c_int,
    pub inSubset: ::core::ffi::c_int,
    pub intSubName: *const xmlChar,
    pub extSubURI: *mut xmlChar,
    pub extSubSystem: *mut xmlChar,
    pub space: *mut ::core::ffi::c_int,
    pub spaceNr: ::core::ffi::c_int,
    pub spaceMax: ::core::ffi::c_int,
    pub spaceTab: *mut ::core::ffi::c_int,
    pub depth: ::core::ffi::c_int,
    pub entity: xmlParserInputPtr,
    pub charset: ::core::ffi::c_int,
    pub nodelen: ::core::ffi::c_int,
    pub nodemem: ::core::ffi::c_int,
    pub pedantic: ::core::ffi::c_int,
    pub _private: *mut ::core::ffi::c_void,
    pub loadsubset: ::core::ffi::c_int,
    pub linenumbers: ::core::ffi::c_int,
    pub catalogs: *mut ::core::ffi::c_void,
    pub recovery: ::core::ffi::c_int,
    pub progressive: ::core::ffi::c_int,
    pub dict: xmlDictPtr,
    pub atts: *mut *const xmlChar,
    pub maxatts: ::core::ffi::c_int,
    pub docdict: ::core::ffi::c_int,
    pub str_xml: *const xmlChar,
    pub str_xmlns: *const xmlChar,
    pub str_xml_ns: *const xmlChar,
    pub sax2: ::core::ffi::c_int,
    pub nsNr: ::core::ffi::c_int,
    pub nsMax: ::core::ffi::c_int,
    pub nsTab: *mut *const xmlChar,
    pub attallocs: *mut ::core::ffi::c_int,
    pub pushTab: *mut xmlStartTag,
    pub attsDefault: xmlHashTablePtr,
    pub attsSpecial: xmlHashTablePtr,
    pub nsWellFormed: ::core::ffi::c_int,
    pub options: ::core::ffi::c_int,
    pub dictNames: ::core::ffi::c_int,
    pub freeElemsNr: ::core::ffi::c_int,
    pub freeElems: xmlNodePtr,
    pub freeAttrsNr: ::core::ffi::c_int,
    pub freeAttrs: xmlAttrPtr,
    pub lastError: xmlError,
    pub parseMode: xmlParserMode,
    pub nbentities: ::core::ffi::c_ulong,
    pub sizeentities: ::core::ffi::c_ulong,
    pub nodeInfo: *mut xmlParserNodeInfo,
    pub nodeInfoNr: ::core::ffi::c_int,
    pub nodeInfoMax: ::core::ffi::c_int,
    pub nodeInfoTab: *mut xmlParserNodeInfo,
    pub input_id: ::core::ffi::c_int,
    pub sizeentcopy: ::core::ffi::c_ulong,
}
pub type xmlParserNodeInfo = _xmlParserNodeInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserNodeInfo {
    pub node: *const _xmlNode,
    pub begin_pos: ::core::ffi::c_ulong,
    pub begin_line: ::core::ffi::c_ulong,
    pub end_pos: ::core::ffi::c_ulong,
    pub end_line: ::core::ffi::c_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNode {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub ns: *mut xmlNs,
    pub content: *mut xmlChar,
    pub properties: *mut _xmlAttr,
    pub nsDef: *mut xmlNs,
    pub psvi: *mut ::core::ffi::c_void,
    pub line: ::core::ffi::c_ushort,
    pub extra: ::core::ffi::c_ushort,
}
pub type xmlNs = _xmlNs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNs {
    pub next: *mut _xmlNs,
    pub type_0: xmlNsType,
    pub href: *const xmlChar,
    pub prefix: *const xmlChar,
    pub _private: *mut ::core::ffi::c_void,
    pub context: *mut _xmlDoc,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlDoc {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *mut ::core::ffi::c_char,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub compression: ::core::ffi::c_int,
    pub standalone: ::core::ffi::c_int,
    pub intSubset: *mut _xmlDtd,
    pub extSubset: *mut _xmlDtd,
    pub oldNs: *mut _xmlNs,
    pub version: *const xmlChar,
    pub encoding: *const xmlChar,
    pub ids: *mut ::core::ffi::c_void,
    pub refs: *mut ::core::ffi::c_void,
    pub URL: *const xmlChar,
    pub charset: ::core::ffi::c_int,
    pub dict: *mut _xmlDict,
    pub psvi: *mut ::core::ffi::c_void,
    pub parseFlags: ::core::ffi::c_int,
    pub properties: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlDtd {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlDoc,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub notations: *mut ::core::ffi::c_void,
    pub elements: *mut ::core::ffi::c_void,
    pub attributes: *mut ::core::ffi::c_void,
    pub entities: *mut ::core::ffi::c_void,
    pub ExternalID: *const xmlChar,
    pub SystemID: *const xmlChar,
    pub pentities: *mut ::core::ffi::c_void,
}
pub type xmlElementType = ::core::ffi::c_uint;
pub const XML_DOCB_DOCUMENT_NODE: xmlElementType = 21;
pub const XML_XINCLUDE_END: xmlElementType = 20;
pub const XML_XINCLUDE_START: xmlElementType = 19;
pub const XML_NAMESPACE_DECL: xmlElementType = 18;
pub const XML_ENTITY_DECL: xmlElementType = 17;
pub const XML_ATTRIBUTE_DECL: xmlElementType = 16;
pub const XML_ELEMENT_DECL: xmlElementType = 15;
pub const XML_DTD_NODE: xmlElementType = 14;
pub const XML_HTML_DOCUMENT_NODE: xmlElementType = 13;
pub const XML_NOTATION_NODE: xmlElementType = 12;
pub const XML_DOCUMENT_FRAG_NODE: xmlElementType = 11;
pub const XML_DOCUMENT_TYPE_NODE: xmlElementType = 10;
pub const XML_DOCUMENT_NODE: xmlElementType = 9;
pub const XML_COMMENT_NODE: xmlElementType = 8;
pub const XML_PI_NODE: xmlElementType = 7;
pub const XML_ENTITY_NODE: xmlElementType = 6;
pub const XML_ENTITY_REF_NODE: xmlElementType = 5;
pub const XML_CDATA_SECTION_NODE: xmlElementType = 4;
pub const XML_TEXT_NODE: xmlElementType = 3;
pub const XML_ATTRIBUTE_NODE: xmlElementType = 2;
pub const XML_ELEMENT_NODE: xmlElementType = 1;
pub type xmlNsType = xmlElementType;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlAttr {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlAttr,
    pub prev: *mut _xmlAttr,
    pub doc: *mut _xmlDoc,
    pub ns: *mut xmlNs,
    pub atype: xmlAttributeType,
    pub psvi: *mut ::core::ffi::c_void,
}
pub type xmlAttributeType = ::core::ffi::c_uint;
pub const XML_ATTRIBUTE_NOTATION: xmlAttributeType = 10;
pub const XML_ATTRIBUTE_ENUMERATION: xmlAttributeType = 9;
pub const XML_ATTRIBUTE_NMTOKENS: xmlAttributeType = 8;
pub const XML_ATTRIBUTE_NMTOKEN: xmlAttributeType = 7;
pub const XML_ATTRIBUTE_ENTITIES: xmlAttributeType = 6;
pub const XML_ATTRIBUTE_ENTITY: xmlAttributeType = 5;
pub const XML_ATTRIBUTE_IDREFS: xmlAttributeType = 4;
pub const XML_ATTRIBUTE_IDREF: xmlAttributeType = 3;
pub const XML_ATTRIBUTE_ID: xmlAttributeType = 2;
pub const XML_ATTRIBUTE_CDATA: xmlAttributeType = 1;
pub type xmlParserMode = ::core::ffi::c_uint;
pub const XML_PARSE_READER: xmlParserMode = 5;
pub const XML_PARSE_PUSH_SAX: xmlParserMode = 4;
pub const XML_PARSE_PUSH_DOM: xmlParserMode = 3;
pub const XML_PARSE_SAX: xmlParserMode = 2;
pub const XML_PARSE_DOM: xmlParserMode = 1;
pub const XML_PARSE_UNKNOWN: xmlParserMode = 0;
pub type xmlError = _xmlError;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlError {
    pub domain: ::core::ffi::c_int,
    pub code: ::core::ffi::c_int,
    pub message: *mut ::core::ffi::c_char,
    pub level: xmlErrorLevel,
    pub file: *mut ::core::ffi::c_char,
    pub line: ::core::ffi::c_int,
    pub str1: *mut ::core::ffi::c_char,
    pub str2: *mut ::core::ffi::c_char,
    pub str3: *mut ::core::ffi::c_char,
    pub int1: ::core::ffi::c_int,
    pub int2: ::core::ffi::c_int,
    pub ctxt: *mut ::core::ffi::c_void,
    pub node: *mut ::core::ffi::c_void,
}
pub type xmlErrorLevel = ::core::ffi::c_uint;
pub const XML_ERR_FATAL: xmlErrorLevel = 3;
pub const XML_ERR_ERROR: xmlErrorLevel = 2;
pub const XML_ERR_WARNING: xmlErrorLevel = 1;
pub const XML_ERR_NONE: xmlErrorLevel = 0;
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlAttr = _xmlAttr;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlHashTablePtr = *mut xmlHashTable;
pub type xmlHashTable = _xmlHashTable;
pub type xmlStartTag = _xmlStartTag;
pub type xmlDictPtr = *mut xmlDict;
pub type xmlDict = _xmlDict;
pub type xmlParserInputPtr = *mut xmlParserInput;
pub type xmlParserInput = _xmlParserInput;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserInput {
    pub buf: xmlParserInputBufferPtr,
    pub filename: *const ::core::ffi::c_char,
    pub directory: *const ::core::ffi::c_char,
    pub base: *const xmlChar,
    pub cur: *const xmlChar,
    pub end: *const xmlChar,
    pub length: ::core::ffi::c_int,
    pub line: ::core::ffi::c_int,
    pub col: ::core::ffi::c_int,
    pub consumed: ::core::ffi::c_ulong,
    pub free: xmlParserInputDeallocate,
    pub encoding: *const xmlChar,
    pub version: *const xmlChar,
    pub standalone: ::core::ffi::c_int,
    pub id: ::core::ffi::c_int,
    pub parentConsumed: ::core::ffi::c_ulong,
    pub entity: xmlEntityPtr,
}
pub type xmlEntityPtr = *mut xmlEntity;
pub type xmlEntity = _xmlEntity;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlEntity {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlDtd,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub orig: *mut xmlChar,
    pub content: *mut xmlChar,
    pub length: ::core::ffi::c_int,
    pub etype: xmlEntityType,
    pub ExternalID: *const xmlChar,
    pub SystemID: *const xmlChar,
    pub nexte: *mut _xmlEntity,
    pub URI: *const xmlChar,
    pub owner: ::core::ffi::c_int,
    pub checked: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
    pub expandedSize: ::core::ffi::c_ulong,
}
pub type xmlEntityType = ::core::ffi::c_uint;
pub const XML_INTERNAL_PREDEFINED_ENTITY: xmlEntityType = 6;
pub const XML_EXTERNAL_PARAMETER_ENTITY: xmlEntityType = 5;
pub const XML_INTERNAL_PARAMETER_ENTITY: xmlEntityType = 4;
pub const XML_EXTERNAL_GENERAL_UNPARSED_ENTITY: xmlEntityType = 3;
pub const XML_EXTERNAL_GENERAL_PARSED_ENTITY: xmlEntityType = 2;
pub const XML_INTERNAL_GENERAL_ENTITY: xmlEntityType = 1;
pub type xmlParserInputDeallocate = Option<unsafe extern "C" fn(*mut xmlChar) -> ()>;
pub type xmlParserInputBufferPtr = *mut xmlParserInputBuffer;
pub type xmlParserInputBuffer = _xmlParserInputBuffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserInputBuffer {
    pub context: *mut ::core::ffi::c_void,
    pub readcallback: xmlInputReadCallback,
    pub closecallback: xmlInputCloseCallback,
    pub encoder: xmlCharEncodingHandlerPtr,
    pub buffer: xmlBufPtr,
    pub raw: xmlBufPtr,
    pub compressed: ::core::ffi::c_int,
    pub error: ::core::ffi::c_int,
    pub rawconsumed: ::core::ffi::c_ulong,
}
pub type xmlBufPtr = *mut xmlBuf;
pub type xmlBuf = _xmlBuf;
pub type xmlCharEncodingHandlerPtr = *mut xmlCharEncodingHandler;
pub type xmlCharEncodingHandler = _xmlCharEncodingHandler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlCharEncodingHandler {
    pub name: *mut ::core::ffi::c_char,
    pub input: xmlCharEncodingInputFunc,
    pub output: xmlCharEncodingOutputFunc,
    pub iconv_in: iconv_t,
    pub iconv_out: iconv_t,
    pub uconv_in: *mut uconv_t,
    pub uconv_out: *mut uconv_t,
}
pub type uconv_t = _uconv_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _uconv_t {
    pub uconv: *mut UConverter,
    pub utf8: *mut UConverter,
    pub pivot_buf: [UChar; 1024],
    pub pivot_source: *mut UChar,
    pub pivot_target: *mut UChar,
}
pub type UChar = uint16_t;
pub type iconv_t = *mut ::core::ffi::c_void;
pub type xmlCharEncodingOutputFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
        *const ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type xmlCharEncodingInputFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
        *const ::core::ffi::c_uchar,
        *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type xmlInputCloseCallback = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type xmlInputReadCallback = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type xmlParserInputState = ::core::ffi::c_int;
pub const XML_PARSER_PUBLIC_LITERAL: xmlParserInputState = 16;
pub const XML_PARSER_IGNORE: xmlParserInputState = 15;
pub const XML_PARSER_EPILOG: xmlParserInputState = 14;
pub const XML_PARSER_SYSTEM_LITERAL: xmlParserInputState = 13;
pub const XML_PARSER_ATTRIBUTE_VALUE: xmlParserInputState = 12;
pub const XML_PARSER_ENTITY_VALUE: xmlParserInputState = 11;
pub const XML_PARSER_ENTITY_DECL: xmlParserInputState = 10;
pub const XML_PARSER_END_TAG: xmlParserInputState = 9;
pub const XML_PARSER_CDATA_SECTION: xmlParserInputState = 8;
pub const XML_PARSER_CONTENT: xmlParserInputState = 7;
pub const XML_PARSER_START_TAG: xmlParserInputState = 6;
pub const XML_PARSER_COMMENT: xmlParserInputState = 5;
pub const XML_PARSER_PROLOG: xmlParserInputState = 4;
pub const XML_PARSER_DTD: xmlParserInputState = 3;
pub const XML_PARSER_PI: xmlParserInputState = 2;
pub const XML_PARSER_MISC: xmlParserInputState = 1;
pub const XML_PARSER_START: xmlParserInputState = 0;
pub const XML_PARSER_EOF: xmlParserInputState = -1;
pub type xmlValidCtxt = _xmlValidCtxt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlValidCtxt {
    pub userData: *mut ::core::ffi::c_void,
    pub error: xmlValidityErrorFunc,
    pub warning: xmlValidityWarningFunc,
    pub node: xmlNodePtr,
    pub nodeNr: ::core::ffi::c_int,
    pub nodeMax: ::core::ffi::c_int,
    pub nodeTab: *mut xmlNodePtr,
    pub finishDtd: ::core::ffi::c_uint,
    pub doc: xmlDocPtr,
    pub valid: ::core::ffi::c_int,
    pub vstate: *mut xmlValidState,
    pub vstateNr: ::core::ffi::c_int,
    pub vstateMax: ::core::ffi::c_int,
    pub vstateTab: *mut xmlValidState,
    pub am: xmlAutomataPtr,
    pub state: xmlAutomataStatePtr,
}
pub type xmlAutomataStatePtr = *mut xmlAutomataState;
pub type xmlAutomataState = _xmlAutomataState;
pub type xmlAutomataPtr = *mut xmlAutomata;
pub type xmlAutomata = _xmlAutomata;
pub type xmlValidState = _xmlValidState;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlValidityWarningFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type xmlValidityErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type xmlParserNodeInfoSeq = _xmlParserNodeInfoSeq;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlParserNodeInfoSeq {
    pub maximum: ::core::ffi::c_ulong,
    pub length: ::core::ffi::c_ulong,
    pub buffer: *mut xmlParserNodeInfo,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlSAXHandler {
    pub internalSubset: internalSubsetSAXFunc,
    pub isStandalone: isStandaloneSAXFunc,
    pub hasInternalSubset: hasInternalSubsetSAXFunc,
    pub hasExternalSubset: hasExternalSubsetSAXFunc,
    pub resolveEntity: resolveEntitySAXFunc,
    pub getEntity: getEntitySAXFunc,
    pub entityDecl: entityDeclSAXFunc,
    pub notationDecl: notationDeclSAXFunc,
    pub attributeDecl: attributeDeclSAXFunc,
    pub elementDecl: elementDeclSAXFunc,
    pub unparsedEntityDecl: unparsedEntityDeclSAXFunc,
    pub setDocumentLocator: setDocumentLocatorSAXFunc,
    pub startDocument: startDocumentSAXFunc,
    pub endDocument: endDocumentSAXFunc,
    pub startElement: startElementSAXFunc,
    pub endElement: endElementSAXFunc,
    pub reference: referenceSAXFunc,
    pub characters: charactersSAXFunc,
    pub ignorableWhitespace: ignorableWhitespaceSAXFunc,
    pub processingInstruction: processingInstructionSAXFunc,
    pub comment: commentSAXFunc,
    pub warning: warningSAXFunc,
    pub error: errorSAXFunc,
    pub fatalError: fatalErrorSAXFunc,
    pub getParameterEntity: getParameterEntitySAXFunc,
    pub cdataBlock: cdataBlockSAXFunc,
    pub externalSubset: externalSubsetSAXFunc,
    pub initialized: ::core::ffi::c_uint,
    pub _private: *mut ::core::ffi::c_void,
    pub startElementNs: startElementNsSAX2Func,
    pub endElementNs: endElementNsSAX2Func,
    pub serror: xmlStructuredErrorFunc,
}
pub type xmlStructuredErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlErrorPtr) -> (),
>;
pub type xmlErrorPtr = *mut xmlError;
pub type endElementNsSAX2Func = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type startElementNsSAX2Func = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
        ::core::ffi::c_int,
        *mut *const xmlChar,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut *const xmlChar,
    ) -> (),
>;
pub type externalSubsetSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type cdataBlockSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type getParameterEntitySAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
>;
pub type fatalErrorSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type errorSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type warningSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
pub type commentSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
>;
pub type processingInstructionSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar, *const xmlChar) -> (),
>;
pub type ignorableWhitespaceSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type charactersSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type referenceSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
>;
pub type endElementSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> (),
>;
pub type startElementSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *mut *const xmlChar,
    ) -> (),
>;
pub type endDocumentSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type startDocumentSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type setDocumentLocatorSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlSAXLocatorPtr) -> (),
>;
pub type xmlSAXLocatorPtr = *mut xmlSAXLocator;
pub type xmlSAXLocator = _xmlSAXLocator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlSAXLocator {
    pub getPublicId: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *const xmlChar,
    >,
    pub getSystemId: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *const xmlChar,
    >,
    pub getLineNumber: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
    >,
    pub getColumnNumber: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
    >,
}
pub type unparsedEntityDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type elementDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
        xmlElementContentPtr,
    ) -> (),
>;
pub type xmlElementContentPtr = *mut xmlElementContent;
pub type xmlElementContent = _xmlElementContent;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlElementContent {
    pub type_0: xmlElementContentType,
    pub ocur: xmlElementContentOccur,
    pub name: *const xmlChar,
    pub c1: *mut _xmlElementContent,
    pub c2: *mut _xmlElementContent,
    pub parent: *mut _xmlElementContent,
    pub prefix: *const xmlChar,
}
pub type xmlElementContentOccur = ::core::ffi::c_uint;
pub const XML_ELEMENT_CONTENT_PLUS: xmlElementContentOccur = 4;
pub const XML_ELEMENT_CONTENT_MULT: xmlElementContentOccur = 3;
pub const XML_ELEMENT_CONTENT_OPT: xmlElementContentOccur = 2;
pub const XML_ELEMENT_CONTENT_ONCE: xmlElementContentOccur = 1;
pub type xmlElementContentType = ::core::ffi::c_uint;
pub const XML_ELEMENT_CONTENT_OR: xmlElementContentType = 4;
pub const XML_ELEMENT_CONTENT_SEQ: xmlElementContentType = 3;
pub const XML_ELEMENT_CONTENT_ELEMENT: xmlElementContentType = 2;
pub const XML_ELEMENT_CONTENT_PCDATA: xmlElementContentType = 1;
pub type attributeDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *const xmlChar,
        xmlEnumerationPtr,
    ) -> (),
>;
pub type xmlEnumerationPtr = *mut xmlEnumeration;
pub type xmlEnumeration = _xmlEnumeration;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlEnumeration {
    pub next: *mut _xmlEnumeration,
    pub name: *const xmlChar,
}
pub type notationDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
pub type entityDeclSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        ::core::ffi::c_int,
        *const xmlChar,
        *const xmlChar,
        *mut xmlChar,
    ) -> (),
>;
pub type getEntitySAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> xmlEntityPtr,
>;
pub type resolveEntitySAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
    ) -> xmlParserInputPtr,
>;
pub type hasExternalSubsetSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type hasInternalSubsetSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type isStandaloneSAXFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type internalSubsetSAXFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
        *const xmlChar,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xml_encoding {
    pub name: *mut XML_Char,
    pub decoding_function: Option<
        unsafe extern "C" fn(::core::ffi::c_ushort) -> ::core::ffi::c_char,
    >,
    pub encoding_function: Option<
        unsafe extern "C" fn(::core::ffi::c_uchar) -> ::core::ffi::c_ushort,
    >,
}
pub const XML_PARSE_HUGE: C2RustUnnamed_15 = 524288;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const XML_PARSE_BIG_LINES: C2RustUnnamed_15 = 4194304;
pub const XML_PARSE_IGNORE_ENC: C2RustUnnamed_15 = 2097152;
pub const XML_PARSE_OLDSAX: C2RustUnnamed_15 = 1048576;
pub const XML_PARSE_NOBASEFIX: C2RustUnnamed_15 = 262144;
pub const XML_PARSE_OLD10: C2RustUnnamed_15 = 131072;
pub const XML_PARSE_COMPACT: C2RustUnnamed_15 = 65536;
pub const XML_PARSE_NOXINCNODE: C2RustUnnamed_15 = 32768;
pub const XML_PARSE_NOCDATA: C2RustUnnamed_15 = 16384;
pub const XML_PARSE_NSCLEAN: C2RustUnnamed_15 = 8192;
pub const XML_PARSE_NODICT: C2RustUnnamed_15 = 4096;
pub const XML_PARSE_NONET: C2RustUnnamed_15 = 2048;
pub const XML_PARSE_XINCLUDE: C2RustUnnamed_15 = 1024;
pub const XML_PARSE_SAX1: C2RustUnnamed_15 = 512;
pub const XML_PARSE_NOBLANKS: C2RustUnnamed_15 = 256;
pub const XML_PARSE_PEDANTIC: C2RustUnnamed_15 = 128;
pub const XML_PARSE_NOWARNING: C2RustUnnamed_15 = 64;
pub const XML_PARSE_NOERROR: C2RustUnnamed_15 = 32;
pub const XML_PARSE_DTDVALID: C2RustUnnamed_15 = 16;
pub const XML_PARSE_DTDATTR: C2RustUnnamed_15 = 8;
pub const XML_PARSE_DTDLOAD: C2RustUnnamed_15 = 4;
pub const XML_PARSE_NOENT: C2RustUnnamed_15 = 2;
pub const XML_PARSE_RECOVER: C2RustUnnamed_15 = 1;
pub type XML_Error = ::core::ffi::c_uint;
pub const XML_ERROR_CANT_CHANGE_FEATURE_ONCE_PARSING: XML_Error = 26;
pub const XML_ERROR_FEATURE_REQUIRES_XML_DTD: XML_Error = 25;
pub const XML_ERROR_ENTITY_DECLARED_IN_PE: XML_Error = 24;
pub const XML_ERROR_UNEXPECTED_STATE: XML_Error = 23;
pub const XML_ERROR_NOT_STANDALONE: XML_Error = 22;
pub type php_xml_option = ::core::ffi::c_uint;
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_NO_DYNAMIC_PROPERTIES: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 29 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MODULE_DEP_REQUIRED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
unsafe extern "C" fn add_assoc_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_assoc_str_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
#[inline(always)]
unsafe extern "C" fn zend_fcc_addref(mut fcc: *mut zend_fcall_info_cache) {
    if ((*fcc).function_handler == &raw mut executor_globals.trampoline)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut copy: *mut zend_function = (if 0 != 0 {
            if ::core::mem::size_of::<zend_function>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_function>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<zend_function>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_function>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_function>() as size_t)
        }) as *mut zend_function;
        memcpy(
            copy as *mut ::core::ffi::c_void,
            (*fcc).function_handler as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_function>() as size_t,
        );
        (*(*fcc).function_handler).common.function_name = ::core::ptr::null_mut::<
            zend_string,
        >();
        (*fcc).function_handler = copy;
    }
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_gc_addref(&raw mut (*(*fcc).object).gc);
    }
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_gc_addref(&raw mut (*(*fcc).closure).gc);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_fcc_dup(
    mut dest: *mut zend_fcall_info_cache,
    mut src: *const zend_fcall_info_cache,
) {
    memcpy(
        dest as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_fcall_info_cache>() as size_t,
    );
    zend_fcc_addref(dest);
}
#[inline(always)]
unsafe extern "C" fn zend_fcc_dtor(mut fcc: *mut zend_fcall_info_cache) {
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_object_release((*fcc).object);
    }
    zend_release_fcall_info_cache(fcc);
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_object_release((*fcc).closure);
    }
    *fcc = empty_fcall_info_cache;
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_add_fcc(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut fcc: *mut zend_fcall_info_cache,
) {
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_get_gc_buffer_add_obj(gc_buffer, (*fcc).object as *mut zend_object);
    }
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_get_gc_buffer_add_obj(gc_buffer, (*fcc).closure as *mut zend_object);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_fcc(
    mut fcc: *const zend_fcall_info_cache,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
    mut named_params: *mut HashTable,
) {
    let mut func: *mut zend_function = (*fcc).function_handler;
    if ((*func).common.fn_flags
        & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        func = (if 0 != 0 {
            if ::core::mem::size_of::<zend_function>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_function>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<zend_function>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_function>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_function>() as size_t)
        }) as *mut zend_function;
        memcpy(
            func as *mut ::core::ffi::c_void,
            (*fcc).function_handler as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_function>() as size_t,
        );
        zend_string_addref((*func).op_array.function_name as *mut zend_string);
    }
    zend_call_known_function(
        func,
        (*fcc).object,
        (*fcc).called_scope,
        retval_ptr,
        param_count,
        params,
        named_params,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init_size(
    mut zv: *mut zval,
    mut size: uint32_t,
) -> *mut zval {
    let mut arr: *mut zend_array = if 0 != 0 {
        if size <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(size) as *mut zend_array
        }
    } else {
        _zend_new_array(size) as *mut zend_array
    };
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut ref_0: *mut zend_reference = (*zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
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
    (*s).gc.u.type_info
        &= !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
            as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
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
unsafe extern "C" fn zend_string_ftruncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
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
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        len.wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_truncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_ftruncate(s, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_frealloc(
    mut s: *mut zend_string,
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t {
            ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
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
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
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
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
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
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null())
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = n.wrapping_mul(m).wrapping_add(l);
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_safe_falloc(n, m, l, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null())
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if n.wrapping_mul(m).wrapping_add(l) < (*s).len {
            n.wrapping_mul(m).wrapping_add(l)
        } else {
            (*s).len
        })
            .wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_realloc(
    mut s: *mut zend_string,
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_safe_frealloc(s, n, m, l, persistent, false_0 != 0);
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_symtable_update(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_update(ht, idx, pData)
    } else {
        return zend_hash_update(ht, key, pData)
    };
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
unsafe extern "C" fn zend_hash_index_find_deref(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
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
unsafe extern "C" fn zend_get_gc_buffer_add_zval(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut zv: *mut zval,
) {
    if php_zend_type_core::value_is_nonzero((*zv).u1.v.type_flags as ::core::ffi::c_int) {
        if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            zend_get_gc_buffer_grow(gc_buffer);
        }
        let mut _z1: *mut zval = (*gc_buffer).cur;
        let mut _z2: *const zval = zv;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_add_obj(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut obj: *mut zend_object,
) {
    if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_get_gc_buffer_grow(gc_buffer);
    }
    let mut __z: *mut zval = (*gc_buffer).cur;
    (*__z).value.obj = obj;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_use(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) {
    *table = (*gc_buffer).start;
    *n = (*gc_buffer).cur.offset_from((*gc_buffer).start) as ::core::ffi::c_long
        as ::core::ffi::c_int;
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
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    return _try_convert_to_string(op);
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
unsafe extern "C" fn zend_object_alloc(
    mut obj_size: size_t,
    mut ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    let mut obj: *mut ::core::ffi::c_void = if 0 != 0 {
        if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 8 as size_t {
            _emalloc_8()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 16 as size_t
        {
            _emalloc_16()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 24 as size_t
        {
            _emalloc_24()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 32 as size_t
        {
            _emalloc_32()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 40 as size_t
        {
            _emalloc_40()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 48 as size_t
        {
            _emalloc_48()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 56 as size_t
        {
            _emalloc_56()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 64 as size_t
        {
            _emalloc_64()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 80 as size_t
        {
            _emalloc_80()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 96 as size_t
        {
            _emalloc_96()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 112 as size_t
        {
            _emalloc_112()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 128 as size_t
        {
            _emalloc_128()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 160 as size_t
        {
            _emalloc_160()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 192 as size_t
        {
            _emalloc_192()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 224 as size_t
        {
            _emalloc_224()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 256 as size_t
        {
            _emalloc_256()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 320 as size_t
        {
            _emalloc_320()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 384 as size_t
        {
            _emalloc_384()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 448 as size_t
        {
            _emalloc_448()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 512 as size_t
        {
            _emalloc_512()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 640 as size_t
        {
            _emalloc_640()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 768 as size_t
        {
            _emalloc_768()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 896 as size_t
        {
            _emalloc_896()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(obj_size.wrapping_add(zend_object_properties_size(ce)))
        } else {
            _emalloc_huge(obj_size.wrapping_add(zend_object_properties_size(ce)))
        }
    } else {
        _emalloc(obj_size.wrapping_add(zend_object_properties_size(ce)))
    };
    memset(
        obj,
        0 as ::core::ffi::c_int,
        obj_size.wrapping_sub(::core::mem::size_of::<zend_object>() as size_t),
    );
    return obj;
}
pub const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_add_function_attribute(
    mut func: *mut zend_function,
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
        0 as uint32_t,
        0 as uint32_t,
    );
}
#[no_mangle]
pub static mut xml_globals: zend_xml_globals = _zend_xml_globals {
    default_encoding: ::core::ptr::null::<XML_Char>() as *mut XML_Char,
};
pub const XML_MAXLEVEL: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
static mut xml_parser_ce: *mut zend_class_entry = ::core::ptr::null::<zend_class_entry>()
    as *mut zend_class_entry;
static mut xml_parser_object_handlers: zend_object_handlers = _zend_object_handlers {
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
static mut xml_deps: [zend_module_dep; 2] = [
    _zend_module_dep {
        name: b"libxml\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_REQUIRED as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: 0 as ::core::ffi::c_uchar,
    },
];
#[no_mangle]
pub static mut xml_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: &raw const xml_deps as *const _zend_module_dep,
        name: b"xml\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_xml
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: None,
        request_startup_func: None,
        request_shutdown_func: None,
        info_func: Some(
            zm_info_xml as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_XML_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_xml_globals>() as size_t,
        globals_ptr: &raw const xml_globals as *mut zend_xml_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_xml_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_ctor_xml as unsafe extern "C" fn(*mut zend_xml_globals) -> (),
            ),
        ),
        globals_dtor: None,
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
static mut xml_encodings: [xml_encoding; 4] = unsafe {
    [
        xml_encoding {
            name: b"ISO-8859-1\0" as *const u8 as *const ::core::ffi::c_char
                as *mut XML_Char,
            decoding_function: Some(
                xml_decode_iso_8859_1
                    as unsafe extern "C" fn(::core::ffi::c_ushort) -> ::core::ffi::c_char,
            ),
            encoding_function: Some(
                xml_encode_iso_8859_1
                    as unsafe extern "C" fn(
                        ::core::ffi::c_uchar,
                    ) -> ::core::ffi::c_ushort,
            ),
        },
        xml_encoding {
            name: b"US-ASCII\0" as *const u8 as *const ::core::ffi::c_char
                as *mut XML_Char,
            decoding_function: Some(
                xml_decode_us_ascii
                    as unsafe extern "C" fn(::core::ffi::c_ushort) -> ::core::ffi::c_char,
            ),
            encoding_function: Some(
                xml_encode_us_ascii
                    as unsafe extern "C" fn(
                        ::core::ffi::c_uchar,
                    ) -> ::core::ffi::c_ushort,
            ),
        },
        xml_encoding {
            name: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char as *mut XML_Char,
            decoding_function: None,
            encoding_function: None,
        },
        xml_encoding {
            name: NULL_0 as *mut XML_Char,
            decoding_function: None,
            encoding_function: None,
        },
    ]
};
static mut php_xml_mem_hdlrs: XML_Memory_Handling_Suite = XML_Memory_Handling_Suite {
    malloc_fcn: None,
    realloc_fcn: None,
    free_fcn: None,
};
pub unsafe extern "C" fn zm_globals_ctor_xml(mut xml_globals_0: *mut zend_xml_globals) {
    (*xml_globals_0).default_encoding = b"UTF-8\0" as *const u8
        as *const ::core::ffi::c_char as *mut XML_Char;
}
unsafe extern "C" fn php_xml_malloc_wrapper(mut sz: size_t) -> *mut ::core::ffi::c_void {
    return if 0 != 0 {
        if sz <= 8 as size_t {
            _emalloc_8()
        } else if sz <= 16 as size_t {
            _emalloc_16()
        } else if sz <= 24 as size_t {
            _emalloc_24()
        } else if sz <= 32 as size_t {
            _emalloc_32()
        } else if sz <= 40 as size_t {
            _emalloc_40()
        } else if sz <= 48 as size_t {
            _emalloc_48()
        } else if sz <= 56 as size_t {
            _emalloc_56()
        } else if sz <= 64 as size_t {
            _emalloc_64()
        } else if sz <= 80 as size_t {
            _emalloc_80()
        } else if sz <= 96 as size_t {
            _emalloc_96()
        } else if sz <= 112 as size_t {
            _emalloc_112()
        } else if sz <= 128 as size_t {
            _emalloc_128()
        } else if sz <= 160 as size_t {
            _emalloc_160()
        } else if sz <= 192 as size_t {
            _emalloc_192()
        } else if sz <= 224 as size_t {
            _emalloc_224()
        } else if sz <= 256 as size_t {
            _emalloc_256()
        } else if sz <= 320 as size_t {
            _emalloc_320()
        } else if sz <= 384 as size_t {
            _emalloc_384()
        } else if sz <= 448 as size_t {
            _emalloc_448()
        } else if sz <= 512 as size_t {
            _emalloc_512()
        } else if sz <= 640 as size_t {
            _emalloc_640()
        } else if sz <= 768 as size_t {
            _emalloc_768()
        } else if sz <= 896 as size_t {
            _emalloc_896()
        } else if sz <= 1024 as size_t {
            _emalloc_1024()
        } else if sz <= 1280 as size_t {
            _emalloc_1280()
        } else if sz <= 1536 as size_t {
            _emalloc_1536()
        } else if sz <= 1792 as size_t {
            _emalloc_1792()
        } else if sz <= 2048 as size_t {
            _emalloc_2048()
        } else if sz <= 2560 as size_t {
            _emalloc_2560()
        } else if sz <= 3072 as size_t {
            _emalloc_3072()
        } else if sz <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(sz)
        } else {
            _emalloc_huge(sz)
        }
    } else {
        _emalloc(sz)
    };
}
unsafe extern "C" fn php_xml_realloc_wrapper(
    mut ptr: *mut ::core::ffi::c_void,
    mut sz: size_t,
) -> *mut ::core::ffi::c_void {
    return _erealloc(ptr, sz);
}
unsafe extern "C" fn php_xml_free_wrapper(mut ptr: *mut ::core::ffi::c_void) {
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        _efree(ptr);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_xml(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    xml_parser_ce = register_class_XMLParser();
    (*xml_parser_ce).c2rust_unnamed_0.create_object = Some(
        xml_parser_create_object
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*xml_parser_ce).default_object_handlers = &raw mut xml_parser_object_handlers;
    memcpy(
        &raw mut xml_parser_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    xml_parser_object_handlers.offset = 520 as ::core::ffi::c_ulong
        as ::core::ffi::c_int;
    xml_parser_object_handlers.free_obj = Some(
        xml_parser_free_obj as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    xml_parser_object_handlers.get_gc = Some(
        xml_parser_get_gc
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut *mut zval,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_gc_t;
    xml_parser_object_handlers.get_constructor = Some(
        xml_parser_get_constructor
            as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
    ) as zend_object_get_constructor_t;
    xml_parser_object_handlers.clone_obj = None;
    xml_parser_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    register_xml_symbols(module_number);
    php_xml_mem_hdlrs.malloc_fcn = Some(
        php_xml_malloc_wrapper
            as unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
    ) as Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>;
    php_xml_mem_hdlrs.realloc_fcn = Some(
        php_xml_realloc_wrapper
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                size_t,
            ) -> *mut ::core::ffi::c_void,
    )
        as Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                size_t,
            ) -> *mut ::core::ffi::c_void,
        >;
    php_xml_mem_hdlrs.free_fcn = Some(
        php_xml_free_wrapper as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
    ) as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_xml(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"XML Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"active\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"XML Namespace Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"active\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"libxml2 Version\0" as *const u8 as *const ::core::ffi::c_char,
        LIBXML_DOTTED_VERSION.as_ptr(),
    );
    php_info_print_table_end();
}
unsafe extern "C" fn xml_parse_helper(
    mut parser: *mut xml_parser,
    mut data: *const ::core::ffi::c_char,
    mut data_len: size_t,
    mut is_final: bool,
) -> ::core::ffi::c_int {
    if (*parser).parsehuge {
        (*(*(*parser).parser).parser).options |= XML_PARSE_HUGE as ::core::ffi::c_int;
        xmlDictSetLimit((*(*(*parser).parser).parser).dict, 0 as size_t);
    } else {
        (*(*(*parser).parser).parser).options &= !(XML_PARSE_HUGE as ::core::ffi::c_int);
        xmlDictSetLimit(
            (*(*(*parser).parser).parser).dict,
            XML_MAX_DICTIONARY_LIMIT as size_t,
        );
    }
    (*parser).isparsing = 1 as ::core::ffi::c_int != 0;
    let mut ret: ::core::ffi::c_int = php_XML_Parse(
        (*parser).parser,
        data as *const XML_Char,
        data_len as ::core::ffi::c_int,
        is_final as ::core::ffi::c_int,
    );
    (*parser).isparsing = 0 as ::core::ffi::c_int != 0;
    return ret;
}
unsafe extern "C" fn xml_xmlchar_zval(
    mut s: *const XML_Char,
    mut len: ::core::ffi::c_int,
    mut encoding: *const XML_Char,
    mut ret: *mut zval,
) {
    if php_zend_type_core::ptr_is_absent(s.is_null()) {
        (*ret).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if len == 0 as ::core::ffi::c_int {
        len = xml_xmlcharlen(s);
    }
    let mut __z: *mut zval = ret;
    let mut __s: *mut zend_string = xml_utf8_decode(s, len as size_t, encoding);
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
#[inline]
unsafe extern "C" fn xml_parser_from_obj(mut obj: *mut zend_object) -> *mut xml_parser {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(520 as ::core::ffi::c_ulong as isize)) as *mut xml_parser;
}
unsafe extern "C" fn xml_parser_create_object(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut xml_parser = zend_object_alloc(
        ::core::mem::size_of::<xml_parser>() as size_t,
        class_type,
    ) as *mut xml_parser;
    zend_object_std_init(&raw mut (*intern).std, class_type);
    object_properties_init(&raw mut (*intern).std, class_type);
    return &raw mut (*intern).std;
}
unsafe extern "C" fn xml_parser_free_ltags(mut parser: *mut xml_parser) {
    if php_zend_type_core::ptr_is_present((*parser).ltags.is_null()) {
        let mut inx: ::core::ffi::c_int = 0;
        inx = 0 as ::core::ffi::c_int;
        while inx < (*parser).level && inx < XML_MAXLEVEL {
            if !(*(*parser).ltags.offset(inx as isize)).is_null() {
                zend_string_release_ex(
                    *(*parser).ltags.offset(inx as isize) as *mut zend_string,
                    false_0 != 0,
                );
            }
            inx += 1;
        }
        _efree((*parser).ltags as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn xml_parser_free_obj(mut object: *mut zend_object) {
    let mut parser: *mut xml_parser = xml_parser_from_obj(object);
    zval_ptr_dtor(&raw mut (*parser).info);
    zval_ptr_dtor(&raw mut (*parser).data);
    if php_zend_type_core::ptr_is_present((*parser).parser.is_null()) {
        php_XML_ParserFree((*parser).parser);
    }
    xml_parser_free_ltags(parser);
    if php_zend_type_core::ptr_is_present((*parser).startElementHandler.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*parser).startElementHandler);
        (*parser).startElementHandler.function_handler = ::core::ptr::null_mut::<
            zend_function,
        >();
    }
    if php_zend_type_core::ptr_is_present((*parser).endElementHandler.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*parser).endElementHandler);
        (*parser).endElementHandler.function_handler = ::core::ptr::null_mut::<
            zend_function,
        >();
    }
    if php_zend_type_core::ptr_is_present((*parser).characterDataHandler.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*parser).characterDataHandler);
        (*parser).characterDataHandler.function_handler = ::core::ptr::null_mut::<
            zend_function,
        >();
    }
    if php_zend_type_core::ptr_is_present((*parser).processingInstructionHandler.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*parser).processingInstructionHandler);
        (*parser).processingInstructionHandler.function_handler = ::core::ptr::null_mut::<
            zend_function,
        >();
    }
    if php_zend_type_core::ptr_is_present((*parser).defaultHandler.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*parser).defaultHandler);
        (*parser).defaultHandler.function_handler = ::core::ptr::null_mut::<
            zend_function,
        >();
    }
    if php_zend_type_core::ptr_is_present((*parser).unparsedEntityDeclHandler.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*parser).unparsedEntityDeclHandler);
        (*parser).unparsedEntityDeclHandler.function_handler = ::core::ptr::null_mut::<
            zend_function,
        >();
    }
    if php_zend_type_core::ptr_is_present((*parser).notationDeclHandler.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*parser).notationDeclHandler);
        (*parser).notationDeclHandler.function_handler = ::core::ptr::null_mut::<
            zend_function,
        >();
    }
    if php_zend_type_core::ptr_is_present((*parser).externalEntityRefHandler.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*parser).externalEntityRefHandler);
        (*parser).externalEntityRefHandler.function_handler = ::core::ptr::null_mut::<
            zend_function,
        >();
    }
    if php_zend_type_core::ptr_is_present((*parser).startNamespaceDeclHandler.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*parser).startNamespaceDeclHandler);
        (*parser).startNamespaceDeclHandler.function_handler = ::core::ptr::null_mut::<
            zend_function,
        >();
    }
    if php_zend_type_core::ptr_is_present((*parser).endNamespaceDeclHandler.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*parser).endNamespaceDeclHandler);
        (*parser).endNamespaceDeclHandler.function_handler = ::core::ptr::null_mut::<
            zend_function,
        >();
    }
    if php_zend_type_core::ptr_is_present((*parser).baseURI.is_null()) {
        _efree((*parser).baseURI as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*parser).object.is_null()) {
        zend_object_release((*parser).object);
    }
    zend_object_std_dtor(&raw mut (*parser).std);
}
unsafe extern "C" fn xml_parser_get_gc(
    mut object: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut parser: *mut xml_parser = xml_parser_from_obj(object);
    let mut gc_buffer: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
    if php_zend_type_core::ptr_is_present((*parser).object.is_null()) {
        zend_get_gc_buffer_add_obj(gc_buffer, (*parser).object as *mut zend_object);
    }
    if php_zend_type_core::ptr_is_present((*parser).startElementHandler.function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(gc_buffer, &raw mut (*parser).startElementHandler);
    }
    if php_zend_type_core::ptr_is_present((*parser).endElementHandler.function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(gc_buffer, &raw mut (*parser).endElementHandler);
    }
    if php_zend_type_core::ptr_is_present((*parser).characterDataHandler.function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(gc_buffer, &raw mut (*parser).characterDataHandler);
    }
    if php_zend_type_core::ptr_is_present((*parser).processingInstructionHandler.function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(
            gc_buffer,
            &raw mut (*parser).processingInstructionHandler,
        );
    }
    if php_zend_type_core::ptr_is_present((*parser).defaultHandler.function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(gc_buffer, &raw mut (*parser).defaultHandler);
    }
    if php_zend_type_core::ptr_is_present((*parser).unparsedEntityDeclHandler.function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(
            gc_buffer,
            &raw mut (*parser).unparsedEntityDeclHandler,
        );
    }
    if php_zend_type_core::ptr_is_present((*parser).notationDeclHandler.function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(gc_buffer, &raw mut (*parser).notationDeclHandler);
    }
    if php_zend_type_core::ptr_is_present((*parser).externalEntityRefHandler.function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(
            gc_buffer,
            &raw mut (*parser).externalEntityRefHandler,
        );
    }
    if php_zend_type_core::ptr_is_present((*parser).startNamespaceDeclHandler.function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(
            gc_buffer,
            &raw mut (*parser).startNamespaceDeclHandler,
        );
    }
    if php_zend_type_core::ptr_is_present((*parser).endNamespaceDeclHandler.function_handler.is_null()) {
        zend_get_gc_buffer_add_fcc(
            gc_buffer,
            &raw mut (*parser).endNamespaceDeclHandler,
        );
    }
    zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*parser).data);
    zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*parser).info);
    zend_get_gc_buffer_use(gc_buffer, table as *mut *mut zval, n);
    return zend_std_get_properties(object);
}
unsafe extern "C" fn xml_parser_get_constructor(
    mut object: *mut zend_object,
) -> *mut zend_function {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot directly construct XMLParser, use xml_parser_create() or xml_parser_create_ns() instead\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn xml_set_handler(
    parser_handler: *mut zend_fcall_info_cache,
    fn_0: *const zend_fcall_info_cache,
) {
    if php_zend_type_core::ptr_is_present((*parser_handler).function_handler.is_null()) {
        zend_fcc_dtor(parser_handler);
        (*parser_handler).function_handler = ::core::ptr::null_mut::<zend_function>();
    }
    if php_zend_type_core::ptr_is_present((*fn_0).function_handler.is_null()) {
        zend_fcc_dup(parser_handler, fn_0);
    }
}
#[inline]
unsafe extern "C" fn xml_encode_iso_8859_1(
    mut c: ::core::ffi::c_uchar,
) -> ::core::ffi::c_ushort {
    return c as ::core::ffi::c_ushort;
}
#[inline]
unsafe extern "C" fn xml_decode_iso_8859_1(
    mut c: ::core::ffi::c_ushort,
) -> ::core::ffi::c_char {
    return (if c as ::core::ffi::c_int > 0xff as ::core::ffi::c_int {
        '?' as i32
    } else {
        c as ::core::ffi::c_int
    }) as ::core::ffi::c_char;
}
#[inline]
unsafe extern "C" fn xml_encode_us_ascii(
    mut c: ::core::ffi::c_uchar,
) -> ::core::ffi::c_ushort {
    return c as ::core::ffi::c_ushort;
}
#[inline]
unsafe extern "C" fn xml_decode_us_ascii(
    mut c: ::core::ffi::c_ushort,
) -> ::core::ffi::c_char {
    return (if c as ::core::ffi::c_int > 0x7f as ::core::ffi::c_int {
        '?' as i32
    } else {
        c as ::core::ffi::c_int
    }) as ::core::ffi::c_char;
}
unsafe extern "C" fn xml_get_encoding(mut name: *const XML_Char) -> *const xml_encoding {
    let mut enc: *const xml_encoding = (&raw const xml_encodings as *const xml_encoding)
        .offset(0 as ::core::ffi::c_int as isize) as *const xml_encoding;
    while php_zend_type_core::ptr_is_present(enc.is_null()) && php_zend_type_core::ptr_is_present((*enc).name.is_null()) {
        if strcasecmp(
            name as *mut ::core::ffi::c_char,
            (*enc).name as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return enc;
        }
        enc = enc.offset(1);
    }
    return ::core::ptr::null::<xml_encoding>();
}
unsafe extern "C" fn xml_utf8_decode(
    mut s: *const XML_Char,
    mut len: size_t,
    mut encoding: *const XML_Char,
) -> *mut zend_string {
    let mut pos: size_t = 0 as size_t;
    let mut c: ::core::ffi::c_uint = 0;
    let mut decoder: Option<
        unsafe extern "C" fn(::core::ffi::c_ushort) -> ::core::ffi::c_char,
    > = None;
    let mut enc: *const xml_encoding = xml_get_encoding(encoding);
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(enc.is_null()) {
        decoder = (*enc).decoding_function;
    }
    if decoder.is_none() {
        str = zend_string_init(
            s as *mut ::core::ffi::c_char,
            len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        return str;
    }
    str = zend_string_alloc(len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*str).len = 0 as size_t;
    while pos < len {
        let mut status: zend_result = FAILURE;
        c = php_next_utf8_char(
            s as *const ::core::ffi::c_uchar,
            len,
            &raw mut pos,
            &raw mut status,
        );
        if status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            || c > 0xff as ::core::ffi::c_uint
        {
            c = '?' as i32 as ::core::ffi::c_uint;
        }
        let fresh4 = (*str).len;
        (*str).len = (*str).len.wrapping_add(1);
        *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(fresh4 as isize) = decoder
            .expect("non-null function pointer")(c as ::core::ffi::c_ushort);
    }
    *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize) = '\0'
        as i32 as ::core::ffi::c_char;
    if (*str).len < len {
        str = zend_string_truncate(
            str as *mut zend_string,
            (*str).len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    return str;
}
unsafe extern "C" fn xml_xmlcharlen(mut s: *const XML_Char) -> ::core::ffi::c_int {
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while *s != 0 {
        len += 1;
        s = s.offset(1);
    }
    return len;
}
unsafe extern "C" fn xml_add_to_info(
    mut parser: *mut xml_parser,
    mut name: *mut zend_string,
) {
    let mut element: *mut zval = ::core::ptr::null_mut::<zval>();
    if zval_get_type(&raw mut (*parser).info) as ::core::ffi::c_int == IS_UNDEF
        || (zval_get_type(&raw mut (*(*parser).info.value.ref_0).val)
            as ::core::ffi::c_int != 7 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        return;
    }
    let mut __zv: *mut zval = &raw mut (*(*parser).info.value.ref_0).val;
    let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
    if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
        let mut __z: *mut zval = __zv;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        zend_gc_try_delref(&raw mut (*_arr).gc);
    }
    let mut arr: *mut zend_array = (*(*parser).info.value.ref_0).val.value.arr
        as *mut zend_array;
    element = zend_hash_find(arr, name as *mut zend_string) as *mut zval;
    if php_zend_type_core::ptr_is_absent(element.is_null()) {
        let mut values: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __arr_0: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = &raw mut values;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        element = zend_hash_update(
            arr as *mut HashTable,
            name as *mut zend_string,
            &raw mut values,
        ) as *mut zval;
    }
    add_next_index_long(element, (*parser).curtag as zend_long);
    (*parser).curtag += 1;
}
unsafe extern "C" fn xml_decode_tag(
    mut parser: *mut xml_parser,
    mut tag: *const XML_Char,
) -> *mut zend_string {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    str = xml_utf8_decode(tag, xml_xmlcharlen(tag) as size_t, (*parser).target_encoding);
    if (*parser).case_folding {
        zend_str_toupper(&raw mut (*str).val as *mut ::core::ffi::c_char, (*str).len);
    }
    return str;
}
unsafe extern "C" fn xml_stripped_tag(
    mut tag_name: *mut zend_string,
    mut offset: ::core::ffi::c_int,
) -> *mut zend_string {
    if offset == 0 as ::core::ffi::c_int {
        return zend_string_copy(tag_name as *mut zend_string) as *mut zend_string
    } else if offset as size_t >= (*tag_name).len {
        return zend_empty_string as *mut zend_string
    } else {
        return zend_string_init(
            (&raw mut (*tag_name).val as *mut ::core::ffi::c_char)
                .offset(offset as isize),
            (*tag_name).len.wrapping_sub(offset as size_t),
            false_0 != 0,
        ) as *mut zend_string
    };
}
unsafe extern "C" fn xml_get_separated_data(mut parser: *mut xml_parser) -> *mut zval {
    if (zval_get_type(&raw mut (*(*parser).data.value.ref_0).val) as ::core::ffi::c_int
        == 7 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut __zv: *mut zval = &raw mut (*(*parser).data.value.ref_0).val;
        let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
        if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
            let mut __z: *mut zval = __zv;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            zend_gc_try_delref(&raw mut (*_arr).gc);
        }
        return &raw mut (*(*parser).data.value.ref_0).val;
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn xml_get_ctag(mut parser: *mut xml_parser) -> *mut zval {
    let mut data: *mut zval = xml_get_separated_data(parser);
    if php_zend_type_core::ptr_is_present(data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut zv: *mut zval = zend_hash_index_find_deref(
            (*data).value.arr,
            (*parser).ctag_index as zend_ulong,
        ) as *mut zval;
        if (php_zend_type_core::ptr_is_present(zv.is_null())
            && zval_get_type(zv) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            let mut __zv: *mut zval = zv;
            let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
            if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
                let mut __z: *mut zval = __zv;
                (*__z).value.arr = __arr as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                zend_gc_try_delref(&raw mut (*_arr).gc);
            }
            return zv;
        }
    }
    return ::core::ptr::null_mut::<zval>();
}
#[inline(always)]
unsafe extern "C" fn xml_handler_aborted() -> bool {
    return php_zend_type_core::ptr_is_present(executor_globals.exception.is_null())
        || (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0;
}
#[no_mangle]
pub unsafe extern "C" fn xml_startElementHandler(
    mut userData: *mut ::core::ffi::c_void,
    mut name: *const XML_Char,
    mut attributes: *mut *const XML_Char,
) {
    let mut parser: *mut xml_parser = userData as *mut xml_parser;
    let mut attrs: *mut *const ::core::ffi::c_char = attributes
        as *mut *const ::core::ffi::c_char;
    let mut att: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tag_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        return;
    }
    if xml_handler_aborted() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    (*parser).level += 1;
    tag_name = xml_decode_tag(parser, name);
    if php_zend_type_core::ptr_is_present((*parser).startElementHandler.function_handler.is_null()) {
        let mut args: [zval; 3] = [_zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        }; 3];
        let mut _z1: *mut zval = (&raw mut args as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2: *const zval = &raw mut (*parser).index;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        let mut __z: *mut zval = (&raw mut args as *mut zval)
            .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s: *mut zend_string = xml_stripped_tag(tag_name, (*parser).toffset);
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = (&raw mut args as *mut zval)
            .offset(2 as ::core::ffi::c_int as isize) as *mut zval;
        (*__z_0).value.arr = __arr as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        while php_zend_type_core::ptr_is_present(attributes.is_null()) && php_zend_type_core::ptr_is_present((*attributes).is_null()) {
            let mut tmp: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            att = xml_decode_tag(
                parser,
                *attributes.offset(0 as ::core::ffi::c_int as isize),
            );
            val = xml_utf8_decode(
                *attributes.offset(1 as ::core::ffi::c_int as isize),
                strlen(
                    *attributes.offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                ),
                (*parser).target_encoding,
            );
            let mut __z_1: *mut zval = &raw mut tmp;
            let mut __s_0: *mut zend_string = val;
            (*__z_1).value.str_0 = __s_0 as *mut zend_string;
            (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
            zend_symtable_update(
                args[2 as ::core::ffi::c_int as usize].value.arr as *mut HashTable,
                att as *mut zend_string,
                &raw mut tmp,
            );
            attributes = attributes.offset(2 as ::core::ffi::c_int as isize);
            zend_string_release_ex(
                att as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_string_release_ex(tag_name as *mut zend_string, false_0 != 0);
                zval_ptr_dtor(
                    (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
                        as *mut zval,
                );
                zval_ptr_dtor(
                    (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
                        as *mut zval,
                );
                zval_ptr_dtor(
                    (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
                        as *mut zval,
                );
                return;
            }
        }
        zend_call_known_fcc(
            &raw mut (*parser).startElementHandler,
            ::core::ptr::null_mut::<zval>(),
            3 as uint32_t,
            &raw mut args as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
        zval_ptr_dtor(
            (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
        zval_ptr_dtor_str(
            (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
        zval_ptr_dtor(
            (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
    }
    if !(zval_get_type(&raw mut (*parser).data) as ::core::ffi::c_int == IS_UNDEF)
        && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())
    {
        if (*parser).level <= XML_MAXLEVEL {
            let mut tag: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut atr: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut atcnt: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut __arr_0: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_2: *mut zval = &raw mut tag;
            (*__z_2).value.arr = __arr_0 as *mut zend_array;
            (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
            let mut __arr_1: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_3: *mut zval = &raw mut atr;
            (*__z_3).value.arr = __arr_1 as *mut zend_array;
            (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
            let mut stripped_tag: *mut zend_string = xml_stripped_tag(
                tag_name,
                (*parser).toffset,
            );
            xml_add_to_info(parser, stripped_tag);
            add_assoc_str(
                &raw mut tag,
                b"tag\0" as *const u8 as *const ::core::ffi::c_char,
                stripped_tag,
            );
            add_assoc_string(
                &raw mut tag,
                b"type\0" as *const u8 as *const ::core::ffi::c_char,
                b"open\0" as *const u8 as *const ::core::ffi::c_char,
            );
            add_assoc_long(
                &raw mut tag,
                b"level\0" as *const u8 as *const ::core::ffi::c_char,
                (*parser).level as zend_long,
            );
            let ref mut fresh5 = *(*parser)
                .ltags
                .offset(((*parser).level - 1 as ::core::ffi::c_int) as isize);
            *fresh5 = zend_string_copy(tag_name as *mut zend_string) as *mut zend_string;
            (*parser).lastwasopen = 1 as ::core::ffi::c_int != 0;
            attributes = attrs as *mut *const XML_Char;
            while php_zend_type_core::ptr_is_present(attributes.is_null()) && php_zend_type_core::ptr_is_present((*attributes).is_null()) {
                let mut tmp_0: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                att = xml_decode_tag(
                    parser,
                    *attributes.offset(0 as ::core::ffi::c_int as isize),
                );
                val = xml_utf8_decode(
                    *attributes.offset(1 as ::core::ffi::c_int as isize),
                    strlen(
                        *attributes.offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_char,
                    ),
                    (*parser).target_encoding,
                );
                let mut __z_4: *mut zval = &raw mut tmp_0;
                let mut __s_1: *mut zend_string = val;
                (*__z_4).value.str_0 = __s_1 as *mut zend_string;
                (*__z_4).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                zend_symtable_update(
                    atr.value.arr as *mut HashTable,
                    att as *mut zend_string,
                    &raw mut tmp_0,
                );
                atcnt += 1;
                attributes = attributes.offset(2 as ::core::ffi::c_int as isize);
                zend_string_release_ex(
                    att as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    zend_string_release_ex(tag_name as *mut zend_string, false_0 != 0);
                    zval_ptr_dtor(&raw mut tag);
                    zval_ptr_dtor(&raw mut atr);
                    return;
                }
            }
            if php_zend_type_core::value_is_nonzero(atcnt) {
                zend_hash_str_add(
                    tag.value.arr as *mut HashTable,
                    b"attributes\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    &raw mut atr,
                );
            } else {
                zval_ptr_dtor(&raw mut atr);
            }
            let mut data: *mut zval = xml_get_separated_data(parser);
            if php_zend_type_core::ptr_is_present(data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                let mut arr: *mut zend_array = (*data).value.arr as *mut zend_array;
                if !zend_hash_next_index_insert(arr as *mut HashTable, &raw mut tag)
                    .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    (*parser).ctag_index = (*arr).nNextFreeElement - 1 as zend_long;
                } else {
                    zval_ptr_dtor(&raw mut tag);
                }
            } else {
                zval_ptr_dtor(&raw mut tag);
            }
        } else if (*parser).level == XML_MAXLEVEL + 1 as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Maximum depth exceeded - Results truncated\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    zend_string_release_ex(tag_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn xml_endElementHandler(
    mut userData: *mut ::core::ffi::c_void,
    mut name: *const XML_Char,
) {
    let mut parser: *mut xml_parser = userData as *mut xml_parser;
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        return;
    }
    if xml_handler_aborted() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    let mut tag_name: *mut zend_string = xml_decode_tag(parser, name);
    if php_zend_type_core::ptr_is_present((*parser).endElementHandler.function_handler.is_null()) {
        let mut args: [zval; 2] = [_zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        }; 2];
        let mut _z1: *mut zval = (&raw mut args as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2: *const zval = &raw mut (*parser).index;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        let mut __z: *mut zval = (&raw mut args as *mut zval)
            .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
        let mut __s: *mut zend_string = xml_stripped_tag(tag_name, (*parser).toffset);
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        zend_call_known_fcc(
            &raw mut (*parser).endElementHandler,
            ::core::ptr::null_mut::<zval>(),
            2 as uint32_t,
            &raw mut args as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
        zval_ptr_dtor(
            (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
        zval_ptr_dtor_str(
            (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
    }
    if (*parser).level <= 0 as ::core::ffi::c_int {
        zend_string_release_ex(tag_name as *mut zend_string, false_0 != 0);
        return;
    }
    if !(zval_get_type(&raw mut (*parser).data) as ::core::ffi::c_int == IS_UNDEF)
        && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())
    {
        let mut tag: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        if (*parser).lastwasopen {
            let mut zv: *mut zval = xml_get_ctag(parser);
            if php_zend_type_core::ptr_is_present(zv.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                add_assoc_string(
                    zv,
                    b"type\0" as *const u8 as *const ::core::ffi::c_char,
                    b"complete\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        } else {
            let mut stripped_tag: *mut zend_string = xml_stripped_tag(
                tag_name,
                (*parser).toffset,
            );
            xml_add_to_info(parser, stripped_tag);
            let mut data: *mut zval = xml_get_separated_data(parser);
            if php_zend_type_core::ptr_is_present(data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                let mut __arr: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_0: *mut zval = &raw mut tag;
                (*__z_0).value.arr = __arr as *mut zend_array;
                (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                add_assoc_str(
                    &raw mut tag,
                    b"tag\0" as *const u8 as *const ::core::ffi::c_char,
                    stripped_tag,
                );
                add_assoc_string(
                    &raw mut tag,
                    b"type\0" as *const u8 as *const ::core::ffi::c_char,
                    b"close\0" as *const u8 as *const ::core::ffi::c_char,
                );
                add_assoc_long(
                    &raw mut tag,
                    b"level\0" as *const u8 as *const ::core::ffi::c_char,
                    (*parser).level as zend_long,
                );
                zend_hash_next_index_insert(
                    (*data).value.arr as *mut HashTable,
                    &raw mut tag,
                );
            } else {
                zend_string_release_ex(stripped_tag as *mut zend_string, false_0 != 0);
            }
        }
        (*parser).lastwasopen = 0 as ::core::ffi::c_int != 0;
    }
    zend_string_release_ex(tag_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::ptr_is_present((*parser).ltags.is_null()) && (*parser).level <= XML_MAXLEVEL {
        let mut str: *mut *mut zend_string = (*parser)
            .ltags
            .offset(((*parser).level - 1 as ::core::ffi::c_int) as isize)
            as *mut *mut zend_string;
        if php_zend_type_core::ptr_is_present((*str).is_null()) {
            zend_string_release_ex(*str, false_0 != 0);
            *str = ::core::ptr::null_mut::<zend_string>();
        }
    }
    (*parser).level -= 1;
}
#[no_mangle]
pub unsafe extern "C" fn xml_characterDataHandler(
    mut userData: *mut ::core::ffi::c_void,
    mut s: *const XML_Char,
    mut len: ::core::ffi::c_int,
) {
    let mut parser: *mut xml_parser = userData as *mut xml_parser;
    if php_zend_type_core::ptr_is_absent(parser.is_null()) {
        return;
    }
    if xml_handler_aborted() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    if php_zend_type_core::ptr_is_present((*parser).characterDataHandler.function_handler.is_null()) {
        let mut args: [zval; 2] = [_zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        }; 2];
        let mut _z1: *mut zval = (&raw mut args as *mut zval)
            .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
        let mut _z2: *const zval = &raw mut (*parser).index;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        xml_xmlchar_zval(
            s,
            len,
            (*parser).target_encoding,
            (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
        zend_call_known_fcc(
            &raw mut (*parser).characterDataHandler,
            ::core::ptr::null_mut::<zval>(),
            2 as uint32_t,
            &raw mut args as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        );
        zval_ptr_dtor(
            (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
        zval_ptr_dtor_str(
            (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
                as *mut zval,
        );
    }
    if zval_get_type(&raw mut (*parser).data) as ::core::ffi::c_int == IS_UNDEF
        || php_zend_type_core::ptr_is_present(executor_globals.exception.is_null())
    {
        return;
    }
    let mut doprint: bool = 0 as ::core::ffi::c_int != 0;
    let mut decoded_value: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    decoded_value = xml_utf8_decode(s, len as size_t, (*parser).target_encoding);
    if (*parser).skipwhite {
        let mut i: size_t = 0 as size_t;
        while i < (*decoded_value).len {
            match *(&raw mut (*decoded_value).val as *mut ::core::ffi::c_char)
                .offset(i as isize) as ::core::ffi::c_int
            {
                32 | 9 | 10 => {}
                _ => {
                    doprint = 1 as ::core::ffi::c_int != 0;
                    if doprint {
                        break;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
    if (*parser).lastwasopen {
        let mut ctag: *mut zval = xml_get_ctag(parser);
        if php_zend_type_core::ptr_is_absent(ctag.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_string_release_ex(decoded_value as *mut zend_string, false_0 != 0);
            return;
        }
        let mut myval: *mut zval = ::core::ptr::null_mut::<zval>();
        myval = zend_hash_find(
            (*ctag).value.arr,
            *zend_known_strings.offset(ZEND_STR_VALUE as ::core::ffi::c_int as isize),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(myval.is_null()) && zval_get_type(myval) as ::core::ffi::c_int == IS_STRING {
            (*myval).value.str_0 = zend_string_safe_realloc(
                (*myval).value.str_0 as *mut zend_string,
                1 as size_t,
                (*(*myval).value.str_0).len,
                (*decoded_value).len,
                false_0 != 0,
            ) as *mut zend_string;
            strncpy(
                (&raw mut (*(*myval).value.str_0).val as *mut ::core::ffi::c_char)
                    .offset((*(*myval).value.str_0).len as isize)
                    .offset(-((*decoded_value).len as isize)),
                &raw mut (*decoded_value).val as *mut ::core::ffi::c_char,
                (*decoded_value).len.wrapping_add(1 as size_t),
            );
            zend_string_release_ex(decoded_value as *mut zend_string, false_0 != 0);
        } else if doprint as ::core::ffi::c_int != 0 || !(*parser).skipwhite {
            add_assoc_str(
                ctag,
                b"value\0" as *const u8 as *const ::core::ffi::c_char,
                decoded_value,
            );
        } else {
            zend_string_release_ex(decoded_value as *mut zend_string, false_0 != 0);
        }
    } else {
        let mut tag: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut curtag: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut mytype: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut myval_0: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut data: *mut zval = xml_get_separated_data(parser);
        if php_zend_type_core::ptr_is_absent(data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_string_release_ex(decoded_value as *mut zend_string, false_0 != 0);
            return;
        }
        let mut __ht: *const HashTable = (*data).value.arr;
        let mut _idx: uint32_t = (*__ht).nNumUsed;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        while php_zend_type_core::value_is_positive(_idx) {
            _z = (_z as *mut ::core::ffi::c_char).offset(-(_size as isize)) as *mut zval;
            if (php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                _idx = _idx.wrapping_sub(1);
            } else {
                curtag = _z;
                if (zval_get_type(curtag) as ::core::ffi::c_int
                    == 7 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                    && {
                        mytype = zend_hash_str_find(
                            (*curtag).value.arr,
                            b"type\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        php_zend_type_core::ptr_is_present(mytype.is_null())
                    }
                {
                    if (zval_get_type(mytype) as ::core::ffi::c_int
                        == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                        && zend_string_equals_cstr(
                            (*mytype).value.str_0,
                            b"cdata\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 6]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as ::core::ffi::c_int != 0
                    {
                        let mut __zv: *mut zval = curtag;
                        let mut _arr: *mut zend_array = (*__zv).value.arr
                            as *mut zend_array;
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
                        myval_0 = zend_hash_find(
                            (*curtag).value.arr,
                            *zend_known_strings
                                .offset(ZEND_STR_VALUE as ::core::ffi::c_int as isize),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_present(myval_0.is_null()) {
                            (*myval_0).value.str_0 = zend_string_safe_realloc(
                                (*myval_0).value.str_0 as *mut zend_string,
                                1 as size_t,
                                (*(*myval_0).value.str_0).len,
                                (*decoded_value).len,
                                false_0 != 0,
                            ) as *mut zend_string;
                            strncpy(
                                (&raw mut (*(*myval_0).value.str_0).val
                                    as *mut ::core::ffi::c_char)
                                    .offset((*(*myval_0).value.str_0).len as isize)
                                    .offset(-((*decoded_value).len as isize)),
                                &raw mut (*decoded_value).val as *mut ::core::ffi::c_char,
                                (*decoded_value).len.wrapping_add(1 as size_t),
                            );
                            zend_string_release_ex(
                                decoded_value as *mut zend_string,
                                false_0 != 0,
                            );
                            return;
                        }
                    }
                }
                break;
            }
        }
        if (*parser).level <= XML_MAXLEVEL && (*parser).level > 0 as ::core::ffi::c_int
            && (doprint as ::core::ffi::c_int != 0 || !(*parser).skipwhite)
        {
            let mut __arr_0: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_0: *mut zval = &raw mut tag;
            (*__z_0).value.arr = __arr_0 as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            let mut stripped_tag: *mut zend_string = xml_stripped_tag(
                *(*parser)
                    .ltags
                    .offset(((*parser).level - 1 as ::core::ffi::c_int) as isize),
                (*parser).toffset,
            );
            xml_add_to_info(parser, stripped_tag);
            add_assoc_str(
                &raw mut tag,
                b"tag\0" as *const u8 as *const ::core::ffi::c_char,
                stripped_tag,
            );
            add_assoc_str(
                &raw mut tag,
                b"value\0" as *const u8 as *const ::core::ffi::c_char,
                decoded_value,
            );
            add_assoc_string(
                &raw mut tag,
                b"type\0" as *const u8 as *const ::core::ffi::c_char,
                b"cdata\0" as *const u8 as *const ::core::ffi::c_char,
            );
            add_assoc_long(
                &raw mut tag,
                b"level\0" as *const u8 as *const ::core::ffi::c_char,
                (*parser).level as zend_long,
            );
            zend_hash_next_index_insert(
                (*data).value.arr as *mut HashTable,
                &raw mut tag,
            );
        } else if (*parser).level == XML_MAXLEVEL + 1 as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Maximum depth exceeded - Results truncated\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            zend_string_release_ex(decoded_value as *mut zend_string, false_0 != 0);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xml_processingInstructionHandler(
    mut userData: *mut ::core::ffi::c_void,
    mut target: *const XML_Char,
    mut data: *const XML_Char,
) {
    let mut parser: *mut xml_parser = userData as *mut xml_parser;
    if php_zend_type_core::ptr_is_absent(parser.is_null())
        || php_zend_type_core::ptr_is_absent((*parser).processingInstructionHandler.function_handler.is_null())
    {
        return;
    }
    let mut args: [zval; 3] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 3];
    let mut _z1: *mut zval = (&raw mut args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut _z2: *const zval = &raw mut (*parser).index;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    xml_xmlchar_zval(
        target,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        data,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zend_call_known_fcc(
        &raw mut (*parser).processingInstructionHandler,
        ::core::ptr::null_mut::<zval>(),
        3 as uint32_t,
        &raw mut args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xml_defaultHandler(
    mut userData: *mut ::core::ffi::c_void,
    mut s: *const XML_Char,
    mut len: ::core::ffi::c_int,
) {
    let mut parser: *mut xml_parser = userData as *mut xml_parser;
    if php_zend_type_core::ptr_is_absent(parser.is_null()) || php_zend_type_core::ptr_is_absent((*parser).defaultHandler.function_handler.is_null()) {
        return;
    }
    let mut args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut _z1: *mut zval = (&raw mut args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut _z2: *const zval = &raw mut (*parser).index;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    xml_xmlchar_zval(
        s,
        len,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zend_call_known_fcc(
        &raw mut (*parser).defaultHandler,
        ::core::ptr::null_mut::<zval>(),
        2 as uint32_t,
        &raw mut args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xml_unparsedEntityDeclHandler(
    mut userData: *mut ::core::ffi::c_void,
    mut entityName: *const XML_Char,
    mut base: *const XML_Char,
    mut systemId: *const XML_Char,
    mut publicId: *const XML_Char,
    mut notationName: *const XML_Char,
) {
    let mut parser: *mut xml_parser = userData as *mut xml_parser;
    if php_zend_type_core::ptr_is_absent(parser.is_null()) || php_zend_type_core::ptr_is_absent((*parser).unparsedEntityDeclHandler.function_handler.is_null())
    {
        return;
    }
    let mut args: [zval; 6] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 6];
    let mut _z1: *mut zval = (&raw mut args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut _z2: *const zval = &raw mut (*parser).index;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    xml_xmlchar_zval(
        entityName,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        base,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        systemId,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(3 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        publicId,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(4 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        notationName,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(5 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zend_call_known_fcc(
        &raw mut (*parser).unparsedEntityDeclHandler,
        ::core::ptr::null_mut::<zval>(),
        6 as uint32_t,
        &raw mut args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(3 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(4 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(5 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xml_notationDeclHandler(
    mut userData: *mut ::core::ffi::c_void,
    mut notationName: *const XML_Char,
    mut base: *const XML_Char,
    mut systemId: *const XML_Char,
    mut publicId: *const XML_Char,
) {
    let mut parser: *mut xml_parser = userData as *mut xml_parser;
    if php_zend_type_core::ptr_is_absent(parser.is_null()) || php_zend_type_core::ptr_is_absent((*parser).notationDeclHandler.function_handler.is_null()) {
        return;
    }
    let mut args: [zval; 5] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 5];
    let mut _z1: *mut zval = (&raw mut args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut _z2: *const zval = &raw mut (*parser).index;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    xml_xmlchar_zval(
        notationName,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        base,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        systemId,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(3 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        publicId,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(4 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zend_call_known_fcc(
        &raw mut (*parser).notationDeclHandler,
        ::core::ptr::null_mut::<zval>(),
        5 as uint32_t,
        &raw mut args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(3 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(4 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xml_externalEntityRefHandler(
    mut userData: XML_Parser,
    mut openEntityNames: *const XML_Char,
    mut base: *const XML_Char,
    mut systemId: *const XML_Char,
    mut publicId: *const XML_Char,
) -> ::core::ffi::c_int {
    let mut parser: *mut xml_parser = XML_GetUserData(userData) as *mut xml_parser;
    if php_zend_type_core::ptr_is_absent(parser.is_null()) || php_zend_type_core::ptr_is_absent((*parser).externalEntityRefHandler.function_handler.is_null())
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut args: [zval; 5] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 5];
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = (&raw mut args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut _z2: *const zval = &raw mut (*parser).index;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    xml_xmlchar_zval(
        openEntityNames,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        base,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        systemId,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(3 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        publicId,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(4 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zend_call_known_fcc(
        &raw mut (*parser).externalEntityRefHandler,
        &raw mut retval,
        5 as uint32_t,
        &raw mut args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(3 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(4 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    if !(zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF) {
        convert_to_long(&raw mut retval);
        ret = retval.value.lval as ::core::ffi::c_int;
    } else {
        ret = 0 as ::core::ffi::c_int;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn xml_startNamespaceDeclHandler(
    mut userData: *mut ::core::ffi::c_void,
    mut prefix: *const XML_Char,
    mut uri: *const XML_Char,
) {
    let mut parser: *mut xml_parser = userData as *mut xml_parser;
    if php_zend_type_core::ptr_is_absent(parser.is_null()) || php_zend_type_core::ptr_is_absent((*parser).startNamespaceDeclHandler.function_handler.is_null())
    {
        return;
    }
    let mut args: [zval; 3] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 3];
    let mut _z1: *mut zval = (&raw mut args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut _z2: *const zval = &raw mut (*parser).index;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    xml_xmlchar_zval(
        prefix,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    xml_xmlchar_zval(
        uri,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zend_call_known_fcc(
        &raw mut (*parser).startNamespaceDeclHandler,
        ::core::ptr::null_mut::<zval>(),
        3 as uint32_t,
        &raw mut args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(2 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xml_endNamespaceDeclHandler(
    mut userData: *mut ::core::ffi::c_void,
    mut prefix: *const XML_Char,
) {
    let mut parser: *mut xml_parser = userData as *mut xml_parser;
    if php_zend_type_core::ptr_is_absent(parser.is_null()) || php_zend_type_core::ptr_is_absent((*parser).endNamespaceDeclHandler.function_handler.is_null()) {
        return;
    }
    let mut args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut _z1: *mut zval = (&raw mut args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut _z2: *const zval = &raw mut (*parser).index;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    xml_xmlchar_zval(
        prefix,
        0 as ::core::ffi::c_int,
        (*parser).target_encoding,
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zend_call_known_fcc(
        &raw mut (*parser).endNamespaceDeclHandler,
        ::core::ptr::null_mut::<zval>(),
        2 as uint32_t,
        &raw mut args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zval_ptr_dtor(
        (&raw mut args as *mut zval).offset(0 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    zval_ptr_dtor_str(
        (&raw mut args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
}
unsafe extern "C" fn php_xml_parser_create_impl(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut ns_support: ::core::ffi::c_int,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut auto_detect: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut encoding_param: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ns_param: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ns_param_len: size_t = 0 as size_t;
    let mut encoding: *mut XML_Char = ::core::ptr::null_mut::<XML_Char>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        (if php_zend_type_core::value_is_nonzero(ns_support) {
            b"|S!s\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"|S!\0" as *const u8 as *const ::core::ffi::c_char
        }),
        &raw mut encoding_param,
        &raw mut ns_param,
        &raw mut ns_param_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(encoding_param.is_null()) {
        if php_zend_type_core::value_is_zero((*encoding_param).len) {
            encoding = xml_globals.default_encoding;
            auto_detect = 1 as ::core::ffi::c_int;
        } else if (*encoding_param).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*encoding_param).val as *mut ::core::ffi::c_char,
                (*encoding_param).len,
                b"ISO-8859-1\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            encoding = b"ISO-8859-1\0" as *const u8 as *const ::core::ffi::c_char
                as *mut XML_Char;
        } else if (*encoding_param).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*encoding_param).val as *mut ::core::ffi::c_char,
                (*encoding_param).len,
                b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            encoding = b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut XML_Char;
        } else if (*encoding_param).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*encoding_param).val as *mut ::core::ffi::c_char,
                (*encoding_param).len,
                b"US-ASCII\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            encoding = b"US-ASCII\0" as *const u8 as *const ::core::ffi::c_char
                as *mut XML_Char;
        } else {
            zend_argument_value_error(
                1 as uint32_t,
                b"is not a supported source encoding\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    } else {
        encoding = xml_globals.default_encoding;
    }
    if php_zend_type_core::value_is_nonzero(ns_support) && php_zend_type_core::ptr_is_absent(ns_param.is_null()) {
        ns_param = b":\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    object_init_ex(return_value, xml_parser_ce);
    parser = xml_parser_from_obj((*return_value).value.obj as *mut zend_object);
    (*parser).parser = php_XML_ParserCreate_MM(
        if php_zend_type_core::value_is_nonzero(auto_detect) { ::core::ptr::null_mut::<XML_Char>() } else { encoding },
        &raw mut php_xml_mem_hdlrs,
        ns_param as *mut XML_Char,
    );
    (*parser).target_encoding = encoding;
    (*parser).case_folding = 1 as ::core::ffi::c_int != 0;
    (*parser).isparsing = 0 as ::core::ffi::c_int != 0;
    (*parser).parsehuge = false_0 != 0;
    php_XML_SetUserData((*parser).parser, parser as *mut ::core::ffi::c_void);
    let mut _z1: *mut zval = &raw mut (*parser).index;
    let mut _z2: *const zval = return_value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_parser_create(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_xml_parser_create_impl(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_parser_create_ns(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_xml_parser_create_impl(execute_data, return_value, 1 as ::core::ffi::c_int);
}
unsafe extern "C" fn php_xml_check_string_method_arg(
    mut arg_num: ::core::ffi::c_uint,
    mut object: *mut zend_object,
    mut method_name: *mut zend_string,
    parser_handler_fcc: *mut zend_fcall_info_cache,
) -> bool {
    if php_zend_type_core::value_is_zero((*method_name).len) {
        return true_0 != 0;
    }
    if php_zend_type_core::ptr_is_absent(object.is_null()) {
        zend_argument_value_error(
            arg_num as uint32_t,
            b"an object must be set via xml_set_object() to be able to lookup method\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    let mut ce: *mut zend_class_entry = (*object).ce as *mut zend_class_entry;
    let mut method_ptr: *mut zend_function = zend_hash_find_ptr_lc(
        &raw mut (*ce).function_table,
        method_name as *mut zend_string,
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_absent(method_ptr.is_null()) {
        if php_zend_type_core::value_is_nonzero(arg_num) {
            zend_argument_value_error(
                arg_num as uint32_t,
                b"method %s::%s() does not exist\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*method_name).val as *mut ::core::ffi::c_char,
            );
        }
        return false_0 != 0;
    }
    (*parser_handler_fcc).function_handler = method_ptr;
    (*parser_handler_fcc).calling_scope = ::core::ptr::null_mut::<zend_class_entry>();
    (*parser_handler_fcc).called_scope = ce;
    (*parser_handler_fcc).object = object;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_set_object(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mythis: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut new_this: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oo\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
        &raw mut mythis,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
    new_this = (*mythis).value.obj as *mut zend_object;
    if php_zend_type_core::ptr_is_present((*parser).object.is_null()) {
        if php_zend_type_core::ptr_is_present((*parser).startElementHandler.function_handler.is_null())
            && (*parser).startElementHandler.object == (*parser).object
            && php_zend_type_core::ptr_is_absent((*parser).startElementHandler.calling_scope.is_null())
        {
            let mut method_name: *mut zend_string = zend_string_copy(
                (*(*parser).startElementHandler.function_handler).common.function_name
                    as *mut zend_string,
            ) as *mut zend_string;
            zend_fcc_dtor(&raw mut (*parser).startElementHandler);
            let mut status: bool = php_xml_check_string_method_arg(
                0 as ::core::ffi::c_uint,
                new_this,
                method_name,
                &raw mut (*parser).startElementHandler,
            );
            if status as ::core::ffi::c_int == false_0 {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"cannot safely swap to object of class %s as method \"%s\" does not exist, which was set via xml_set_element_handler()\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*new_this).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*method_name).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(method_name as *mut zend_string);
                return;
            }
            zend_string_release(method_name as *mut zend_string);
            zend_fcc_addref(&raw mut (*parser).startElementHandler);
        }
        if php_zend_type_core::ptr_is_present((*parser).endElementHandler.function_handler.is_null())
            && (*parser).endElementHandler.object == (*parser).object
            && php_zend_type_core::ptr_is_absent((*parser).endElementHandler.calling_scope.is_null())
        {
            let mut method_name_0: *mut zend_string = zend_string_copy(
                (*(*parser).endElementHandler.function_handler).common.function_name
                    as *mut zend_string,
            ) as *mut zend_string;
            zend_fcc_dtor(&raw mut (*parser).endElementHandler);
            let mut status_0: bool = php_xml_check_string_method_arg(
                0 as ::core::ffi::c_uint,
                new_this,
                method_name_0,
                &raw mut (*parser).endElementHandler,
            );
            if status_0 as ::core::ffi::c_int == false_0 {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"cannot safely swap to object of class %s as method \"%s\" does not exist, which was set via xml_set_element_handler()\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*new_this).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*method_name_0).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(method_name_0 as *mut zend_string);
                return;
            }
            zend_string_release(method_name_0 as *mut zend_string);
            zend_fcc_addref(&raw mut (*parser).endElementHandler);
        }
        if php_zend_type_core::ptr_is_present((*parser).characterDataHandler.function_handler.is_null())
            && (*parser).characterDataHandler.object == (*parser).object
            && php_zend_type_core::ptr_is_absent((*parser).characterDataHandler.calling_scope.is_null())
        {
            let mut method_name_1: *mut zend_string = zend_string_copy(
                (*(*parser).characterDataHandler.function_handler).common.function_name
                    as *mut zend_string,
            ) as *mut zend_string;
            zend_fcc_dtor(&raw mut (*parser).characterDataHandler);
            let mut status_1: bool = php_xml_check_string_method_arg(
                0 as ::core::ffi::c_uint,
                new_this,
                method_name_1,
                &raw mut (*parser).characterDataHandler,
            );
            if status_1 as ::core::ffi::c_int == false_0 {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"cannot safely swap to object of class %s as method \"%s\" does not exist, which was set via xml_set_character_data_handler()\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*new_this).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*method_name_1).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(method_name_1 as *mut zend_string);
                return;
            }
            zend_string_release(method_name_1 as *mut zend_string);
            zend_fcc_addref(&raw mut (*parser).characterDataHandler);
        }
        if php_zend_type_core::ptr_is_present((*parser).processingInstructionHandler.function_handler.is_null())
            && (*parser).processingInstructionHandler.object == (*parser).object
            && php_zend_type_core::ptr_is_absent((*parser).processingInstructionHandler.calling_scope.is_null())
        {
            let mut method_name_2: *mut zend_string = zend_string_copy(
                (*(*parser).processingInstructionHandler.function_handler)
                    .common
                    .function_name as *mut zend_string,
            ) as *mut zend_string;
            zend_fcc_dtor(&raw mut (*parser).processingInstructionHandler);
            let mut status_2: bool = php_xml_check_string_method_arg(
                0 as ::core::ffi::c_uint,
                new_this,
                method_name_2,
                &raw mut (*parser).processingInstructionHandler,
            );
            if status_2 as ::core::ffi::c_int == false_0 {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"cannot safely swap to object of class %s as method \"%s\" does not exist, which was set via xml_set_processing_instruction_handler()\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*new_this).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*method_name_2).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(method_name_2 as *mut zend_string);
                return;
            }
            zend_string_release(method_name_2 as *mut zend_string);
            zend_fcc_addref(&raw mut (*parser).processingInstructionHandler);
        }
        if php_zend_type_core::ptr_is_present((*parser).defaultHandler.function_handler.is_null())
            && (*parser).defaultHandler.object == (*parser).object
            && php_zend_type_core::ptr_is_absent((*parser).defaultHandler.calling_scope.is_null())
        {
            let mut method_name_3: *mut zend_string = zend_string_copy(
                (*(*parser).defaultHandler.function_handler).common.function_name
                    as *mut zend_string,
            ) as *mut zend_string;
            zend_fcc_dtor(&raw mut (*parser).defaultHandler);
            let mut status_3: bool = php_xml_check_string_method_arg(
                0 as ::core::ffi::c_uint,
                new_this,
                method_name_3,
                &raw mut (*parser).defaultHandler,
            );
            if status_3 as ::core::ffi::c_int == false_0 {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"cannot safely swap to object of class %s as method \"%s\" does not exist, which was set via xml_set_default_handler()\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*new_this).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*method_name_3).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(method_name_3 as *mut zend_string);
                return;
            }
            zend_string_release(method_name_3 as *mut zend_string);
            zend_fcc_addref(&raw mut (*parser).defaultHandler);
        }
        if php_zend_type_core::ptr_is_present((*parser).unparsedEntityDeclHandler.function_handler.is_null())
            && (*parser).unparsedEntityDeclHandler.object == (*parser).object
            && php_zend_type_core::ptr_is_absent((*parser).unparsedEntityDeclHandler.calling_scope.is_null())
        {
            let mut method_name_4: *mut zend_string = zend_string_copy(
                (*(*parser).unparsedEntityDeclHandler.function_handler)
                    .common
                    .function_name as *mut zend_string,
            ) as *mut zend_string;
            zend_fcc_dtor(&raw mut (*parser).unparsedEntityDeclHandler);
            let mut status_4: bool = php_xml_check_string_method_arg(
                0 as ::core::ffi::c_uint,
                new_this,
                method_name_4,
                &raw mut (*parser).unparsedEntityDeclHandler,
            );
            if status_4 as ::core::ffi::c_int == false_0 {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"cannot safely swap to object of class %s as method \"%s\" does not exist, which was set via xml_set_unparsed_entity_decl_handler()\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*new_this).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*method_name_4).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(method_name_4 as *mut zend_string);
                return;
            }
            zend_string_release(method_name_4 as *mut zend_string);
            zend_fcc_addref(&raw mut (*parser).unparsedEntityDeclHandler);
        }
        if php_zend_type_core::ptr_is_present((*parser).notationDeclHandler.function_handler.is_null())
            && (*parser).notationDeclHandler.object == (*parser).object
            && php_zend_type_core::ptr_is_absent((*parser).notationDeclHandler.calling_scope.is_null())
        {
            let mut method_name_5: *mut zend_string = zend_string_copy(
                (*(*parser).notationDeclHandler.function_handler).common.function_name
                    as *mut zend_string,
            ) as *mut zend_string;
            zend_fcc_dtor(&raw mut (*parser).notationDeclHandler);
            let mut status_5: bool = php_xml_check_string_method_arg(
                0 as ::core::ffi::c_uint,
                new_this,
                method_name_5,
                &raw mut (*parser).notationDeclHandler,
            );
            if status_5 as ::core::ffi::c_int == false_0 {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"cannot safely swap to object of class %s as method \"%s\" does not exist, which was set via xml_set_notation_decl_handler()\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*new_this).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*method_name_5).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(method_name_5 as *mut zend_string);
                return;
            }
            zend_string_release(method_name_5 as *mut zend_string);
            zend_fcc_addref(&raw mut (*parser).notationDeclHandler);
        }
        if php_zend_type_core::ptr_is_present((*parser).externalEntityRefHandler.function_handler.is_null())
            && (*parser).externalEntityRefHandler.object == (*parser).object
            && php_zend_type_core::ptr_is_absent((*parser).externalEntityRefHandler.calling_scope.is_null())
        {
            let mut method_name_6: *mut zend_string = zend_string_copy(
                (*(*parser).externalEntityRefHandler.function_handler)
                    .common
                    .function_name as *mut zend_string,
            ) as *mut zend_string;
            zend_fcc_dtor(&raw mut (*parser).externalEntityRefHandler);
            let mut status_6: bool = php_xml_check_string_method_arg(
                0 as ::core::ffi::c_uint,
                new_this,
                method_name_6,
                &raw mut (*parser).externalEntityRefHandler,
            );
            if status_6 as ::core::ffi::c_int == false_0 {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"cannot safely swap to object of class %s as method \"%s\" does not exist, which was set via xml_set_external_entity_ref_handler()\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*new_this).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*method_name_6).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(method_name_6 as *mut zend_string);
                return;
            }
            zend_string_release(method_name_6 as *mut zend_string);
            zend_fcc_addref(&raw mut (*parser).externalEntityRefHandler);
        }
        if php_zend_type_core::ptr_is_present((*parser).startNamespaceDeclHandler.function_handler.is_null())
            && (*parser).startNamespaceDeclHandler.object == (*parser).object
            && php_zend_type_core::ptr_is_absent((*parser).startNamespaceDeclHandler.calling_scope.is_null())
        {
            let mut method_name_7: *mut zend_string = zend_string_copy(
                (*(*parser).startNamespaceDeclHandler.function_handler)
                    .common
                    .function_name as *mut zend_string,
            ) as *mut zend_string;
            zend_fcc_dtor(&raw mut (*parser).startNamespaceDeclHandler);
            let mut status_7: bool = php_xml_check_string_method_arg(
                0 as ::core::ffi::c_uint,
                new_this,
                method_name_7,
                &raw mut (*parser).startNamespaceDeclHandler,
            );
            if status_7 as ::core::ffi::c_int == false_0 {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"cannot safely swap to object of class %s as method \"%s\" does not exist, which was set via xml_set_start_namespace_decl_handler()\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*new_this).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*method_name_7).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(method_name_7 as *mut zend_string);
                return;
            }
            zend_string_release(method_name_7 as *mut zend_string);
            zend_fcc_addref(&raw mut (*parser).startNamespaceDeclHandler);
        }
        if php_zend_type_core::ptr_is_present((*parser).endNamespaceDeclHandler.function_handler.is_null())
            && (*parser).endNamespaceDeclHandler.object == (*parser).object
            && php_zend_type_core::ptr_is_absent((*parser).endNamespaceDeclHandler.calling_scope.is_null())
        {
            let mut method_name_8: *mut zend_string = zend_string_copy(
                (*(*parser).endNamespaceDeclHandler.function_handler)
                    .common
                    .function_name as *mut zend_string,
            ) as *mut zend_string;
            zend_fcc_dtor(&raw mut (*parser).endNamespaceDeclHandler);
            let mut status_8: bool = php_xml_check_string_method_arg(
                0 as ::core::ffi::c_uint,
                new_this,
                method_name_8,
                &raw mut (*parser).endNamespaceDeclHandler,
            );
            if status_8 as ::core::ffi::c_int == false_0 {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"cannot safely swap to object of class %s as method \"%s\" does not exist, which was set via xml_set_end_namespace_decl_handler()\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*(*new_this).ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*method_name_8).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(method_name_8 as *mut zend_string);
                return;
            }
            zend_string_release(method_name_8 as *mut zend_string);
            zend_fcc_addref(&raw mut (*parser).endNamespaceDeclHandler);
        }
        zend_object_release((*parser).object);
    }
    (*parser).object = new_this;
    zend_gc_addref(&raw mut (*(*parser).object).gc);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_set_element_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut start_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut start_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut end_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut end_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut start_method_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut end_method_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters_ex(
        ZEND_PARSE_PARAMS_QUIET,
        (*execute_data).This.u2.num_args,
        b"OF!F!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
        &raw mut start_fci,
        &raw mut start_fcc,
        &raw mut end_fci,
        &raw mut end_fcc,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
    } else {
        zend_release_fcall_info_cache(&raw mut start_fcc);
        zend_release_fcall_info_cache(&raw mut end_fcc);
        if zend_parse_parameters_ex(
            ZEND_PARSE_PARAMS_QUIET,
            (*execute_data).This.u2.num_args,
            b"OF!S\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut pind,
            xml_parser_ce,
            &raw mut start_fci,
            &raw mut start_fcc,
            &raw mut end_method_name,
        ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
        {
            parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"Passing non-callable strings is deprecated since 8.4\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                zend_release_fcall_info_cache(&raw mut start_fcc);
                zend_release_fcall_info_cache(&raw mut end_fcc);
                return;
            }
            let mut status: bool = php_xml_check_string_method_arg(
                3 as ::core::ffi::c_uint,
                (*parser).object,
                end_method_name,
                &raw mut end_fcc,
            );
            if status as ::core::ffi::c_int == false_0 {
                zend_release_fcall_info_cache(&raw mut start_fcc);
                zend_release_fcall_info_cache(&raw mut end_fcc);
                return;
            }
        } else if zend_parse_parameters_ex(
            ZEND_PARSE_PARAMS_QUIET,
            (*execute_data).This.u2.num_args,
            b"OS!F!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut pind,
            xml_parser_ce,
            &raw mut start_method_name,
            &raw mut end_fci,
            &raw mut end_fcc,
        ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
        {
            parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"Passing non-callable strings is deprecated since 8.4\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                zend_release_fcall_info_cache(&raw mut start_fcc);
                zend_release_fcall_info_cache(&raw mut end_fcc);
                return;
            }
            let mut status_0: bool = php_xml_check_string_method_arg(
                2 as ::core::ffi::c_uint,
                (*parser).object,
                start_method_name,
                &raw mut start_fcc,
            );
            if status_0 as ::core::ffi::c_int == false_0 {
                zend_release_fcall_info_cache(&raw mut start_fcc);
                zend_release_fcall_info_cache(&raw mut end_fcc);
                return;
            }
        } else if zend_parse_parameters_ex(
            ZEND_PARSE_PARAMS_QUIET,
            (*execute_data).This.u2.num_args,
            b"OS!S\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut pind,
            xml_parser_ce,
            &raw mut start_method_name,
            &raw mut end_method_name,
        ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
        {
            zend_release_fcall_info_cache(&raw mut start_fcc);
            zend_release_fcall_info_cache(&raw mut end_fcc);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"Passing non-callable strings is deprecated since 8.4\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                return;
            }
            parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
            let mut status_1: bool = php_xml_check_string_method_arg(
                2 as ::core::ffi::c_uint,
                (*parser).object,
                start_method_name,
                &raw mut start_fcc,
            );
            if status_1 as ::core::ffi::c_int == false_0 {
                return;
            }
            status_1 = php_xml_check_string_method_arg(
                3 as ::core::ffi::c_uint,
                (*parser).object,
                end_method_name,
                &raw mut end_fcc,
            );
            if status_1 as ::core::ffi::c_int == false_0 {
                return;
            }
        } else {
            let mut dummy_start: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut dummy_end: *mut zval = ::core::ptr::null_mut::<zval>();
            zend_release_fcall_info_cache(&raw mut start_fcc);
            zend_release_fcall_info_cache(&raw mut end_fcc);
            if zend_parse_parameters(
                (*execute_data).This.u2.num_args,
                b"Ozz\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut pind,
                xml_parser_ce,
                &raw mut dummy_start,
                &raw mut dummy_end,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return
            } else {
                match zval_get_type(dummy_start) as ::core::ffi::c_int {
                    IS_NULL | IS_STRING => {}
                    _ => {
                        if !zend_is_callable(
                            dummy_start,
                            0 as uint32_t,
                            ::core::ptr::null_mut::<*mut zend_string>(),
                        ) {
                            zend_argument_type_error(
                                2 as uint32_t,
                                b"must be of type callable|string|null\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            return;
                        }
                    }
                }
                zend_argument_type_error(
                    3 as uint32_t,
                    b"must be of type callable|string|null\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
        }
    }
    if (*parser).isparsing {
        zend_release_fcall_info_cache(&raw mut start_fcc);
        zend_release_fcall_info_cache(&raw mut end_fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot change handlers while parsing\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    xml_set_handler(&raw mut (*parser).startElementHandler, &raw mut start_fcc);
    xml_set_handler(&raw mut (*parser).endElementHandler, &raw mut end_fcc);
    php_XML_SetElementHandler(
        (*parser).parser,
        Some(
            xml_startElementHandler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const XML_Char,
                    *mut *const XML_Char,
                ) -> (),
        ),
        Some(
            xml_endElementHandler
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const XML_Char) -> (),
        ),
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn php_xml_set_handler_parse_callable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    parser: *mut *mut xml_parser,
    parser_handler_fcc: *mut zend_fcall_info_cache,
) {
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut handler_fci: zend_fcall_info = _zend_fcall_info {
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
    let mut handler_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut method_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters_ex(
        ZEND_PARSE_PARAMS_QUIET,
        (*execute_data).This.u2.num_args,
        b"OF!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
        &raw mut handler_fci,
        &raw mut handler_fcc,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        *parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
        if !(php_zend_type_core::value_is_nonzero(handler_fci.size)) {
            return;
        }
        memcpy(
            parser_handler_fcc as *mut ::core::ffi::c_void,
            &raw mut handler_fcc as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_fcall_info_cache>() as size_t,
        );
    } else if zend_parse_parameters_ex(
        ZEND_PARSE_PARAMS_QUIET,
        (*execute_data).This.u2.num_args,
        b"OS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
        &raw mut method_name,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        *parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_DEPRECATED,
            b"Passing non-callable strings is deprecated since 8.4\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return;
        }
        let mut status: bool = php_xml_check_string_method_arg(
            2 as ::core::ffi::c_uint,
            (**parser).object,
            method_name,
            parser_handler_fcc,
        );
        if status as ::core::ffi::c_int == false_0 {
            return;
        }
    } else {
        let mut dummy: *mut zval = ::core::ptr::null_mut::<zval>();
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"Oz\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut pind,
            xml_parser_ce,
            &raw mut dummy,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        zend_argument_type_error(
            2 as uint32_t,
            b"must be of type callable|string|null\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_set_character_data_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut handler_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    php_xml_set_handler_parse_callable(
        execute_data,
        return_value,
        &raw mut parser,
        &raw mut handler_fcc,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    if (*parser).isparsing {
        zend_release_fcall_info_cache(&raw mut handler_fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot change handlers while parsing\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    xml_set_handler(&raw mut (*parser).characterDataHandler, &raw mut handler_fcc);
    php_XML_SetCharacterDataHandler(
        (*parser).parser,
        Some(
            xml_characterDataHandler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const XML_Char,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_set_processing_instruction_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut handler_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    php_xml_set_handler_parse_callable(
        execute_data,
        return_value,
        &raw mut parser,
        &raw mut handler_fcc,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    if (*parser).isparsing {
        zend_release_fcall_info_cache(&raw mut handler_fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot change handlers while parsing\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    xml_set_handler(
        &raw mut (*parser).processingInstructionHandler,
        &raw mut handler_fcc,
    );
    php_XML_SetProcessingInstructionHandler(
        (*parser).parser,
        Some(
            xml_processingInstructionHandler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const XML_Char,
                    *const XML_Char,
                ) -> (),
        ),
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_set_default_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut handler_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    php_xml_set_handler_parse_callable(
        execute_data,
        return_value,
        &raw mut parser,
        &raw mut handler_fcc,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    if (*parser).isparsing {
        zend_release_fcall_info_cache(&raw mut handler_fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot change handlers while parsing\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    xml_set_handler(&raw mut (*parser).defaultHandler, &raw mut handler_fcc);
    php_XML_SetDefaultHandler(
        (*parser).parser,
        Some(
            xml_defaultHandler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const XML_Char,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_set_unparsed_entity_decl_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut handler_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    php_xml_set_handler_parse_callable(
        execute_data,
        return_value,
        &raw mut parser,
        &raw mut handler_fcc,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    if (*parser).isparsing {
        zend_release_fcall_info_cache(&raw mut handler_fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot change handlers while parsing\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    xml_set_handler(&raw mut (*parser).unparsedEntityDeclHandler, &raw mut handler_fcc);
    php_XML_SetUnparsedEntityDeclHandler(
        (*parser).parser,
        Some(
            xml_unparsedEntityDeclHandler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const XML_Char,
                    *const XML_Char,
                    *const XML_Char,
                    *const XML_Char,
                    *const XML_Char,
                ) -> (),
        ),
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_set_notation_decl_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut handler_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    php_xml_set_handler_parse_callable(
        execute_data,
        return_value,
        &raw mut parser,
        &raw mut handler_fcc,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    if (*parser).isparsing {
        zend_release_fcall_info_cache(&raw mut handler_fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot change handlers while parsing\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    xml_set_handler(&raw mut (*parser).notationDeclHandler, &raw mut handler_fcc);
    php_XML_SetNotationDeclHandler(
        (*parser).parser,
        Some(
            xml_notationDeclHandler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const XML_Char,
                    *const XML_Char,
                    *const XML_Char,
                    *const XML_Char,
                ) -> (),
        ),
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_set_external_entity_ref_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut handler_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    php_xml_set_handler_parse_callable(
        execute_data,
        return_value,
        &raw mut parser,
        &raw mut handler_fcc,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    if (*parser).isparsing {
        zend_release_fcall_info_cache(&raw mut handler_fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot change handlers while parsing\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    xml_set_handler(&raw mut (*parser).externalEntityRefHandler, &raw mut handler_fcc);
    php_XML_SetExternalEntityRefHandler(
        (*parser).parser,
        Some(
            xml_externalEntityRefHandler
                as unsafe extern "C" fn(
                    XML_Parser,
                    *const XML_Char,
                    *const XML_Char,
                    *const XML_Char,
                    *const XML_Char,
                ) -> ::core::ffi::c_int,
        ),
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_set_start_namespace_decl_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut handler_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    php_xml_set_handler_parse_callable(
        execute_data,
        return_value,
        &raw mut parser,
        &raw mut handler_fcc,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    if (*parser).isparsing {
        zend_release_fcall_info_cache(&raw mut handler_fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot change handlers while parsing\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    xml_set_handler(&raw mut (*parser).startNamespaceDeclHandler, &raw mut handler_fcc);
    php_XML_SetStartNamespaceDeclHandler(
        (*parser).parser,
        Some(
            xml_startNamespaceDeclHandler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const XML_Char,
                    *const XML_Char,
                ) -> (),
        ),
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_set_end_namespace_decl_handler(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut handler_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    php_xml_set_handler_parse_callable(
        execute_data,
        return_value,
        &raw mut parser,
        &raw mut handler_fcc,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    if (*parser).isparsing {
        zend_release_fcall_info_cache(&raw mut handler_fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot change handlers while parsing\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    xml_set_handler(&raw mut (*parser).endNamespaceDeclHandler, &raw mut handler_fcc);
    php_XML_SetEndNamespaceDeclHandler(
        (*parser).parser,
        Some(
            xml_endNamespaceDeclHandler
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const XML_Char) -> (),
        ),
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_parse(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut data_len: size_t = 0;
    let mut isFinal: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Os|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
        &raw mut data,
        &raw mut data_len,
        &raw mut isFinal,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
    if (*parser).isparsing {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Parser must not be called recursively\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = xml_parse_helper(parser, data, data_len, isFinal) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_parse_into_struct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut xdata: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut info: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut data_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Osz|z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
        &raw mut data,
        &raw mut data_len,
        &raw mut xdata,
        &raw mut info,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
    if (*parser).isparsing {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Parser must not be called recursively\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(info.is_null()) {
        if zend_try_array_init(info).is_null() {
            return;
        }
    }
    if zend_try_array_init(xdata).is_null() {
        return;
    }
    zval_ptr_dtor(&raw mut (*parser).data);
    let mut _z1: *mut zval = &raw mut (*parser).data;
    let mut _z2: *const zval = xdata;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    if php_zend_type_core::ptr_is_present(info.is_null()) {
        zval_ptr_dtor(&raw mut (*parser).info);
        let mut _z1_0: *mut zval = &raw mut (*parser).info;
        let mut _z2_0: *const zval = info;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    }
    xml_parser_free_ltags(parser);
    (*parser).level = 0 as ::core::ffi::c_int;
    (*parser).ltags = _ecalloc(
        255 as size_t,
        ::core::mem::size_of::<*mut zend_string>() as size_t,
    ) as *mut *mut zend_string;
    php_XML_SetElementHandler(
        (*parser).parser,
        Some(
            xml_startElementHandler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const XML_Char,
                    *mut *const XML_Char,
                ) -> (),
        ),
        Some(
            xml_endElementHandler
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const XML_Char) -> (),
        ),
    );
    php_XML_SetCharacterDataHandler(
        (*parser).parser,
        Some(
            xml_characterDataHandler
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const XML_Char,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = xml_parse_helper(
        parser,
        data,
        data_len,
        1 as ::core::ffi::c_int != 0,
    ) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_get_error_code(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = php_XML_GetErrorCode((*parser).parser) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_error_string(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut code: zend_long = 0;
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut code,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    str = php_XML_ErrorString(code as ::core::ffi::c_int) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(str.is_null()) {
        let mut _s: *const ::core::ffi::c_char = str;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_get_current_line_number(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = php_XML_GetCurrentLineNumber((*parser).parser) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_get_current_column_number(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = php_XML_GetCurrentColumnNumber((*parser).parser) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_get_current_byte_index(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = php_XML_GetCurrentByteIndex((*parser).parser) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_parser_free(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
    if php_zend_type_core::value_is_one((*parser).isparsing as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Parser cannot be freed while it is parsing\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_parser_set_option(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut opt: zend_long = 0;
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Olz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
        &raw mut opt,
        &raw mut value,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if zval_get_type(value) as ::core::ffi::c_int != IS_FALSE
        && zval_get_type(value) as ::core::ffi::c_int != IS_TRUE
        && zval_get_type(value) as ::core::ffi::c_int != IS_LONG
        && zval_get_type(value) as ::core::ffi::c_int != IS_STRING
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Argument #3 ($value) must be of type string|int|bool, %s given\0"
                as *const u8 as *const ::core::ffi::c_char,
            zend_zval_type_name(value),
        );
    }
    parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
    match opt {
        1 => {
            (*parser).case_folding = zend_is_true(value);
        }
        4 => {
            (*parser).skipwhite = zend_is_true(value);
        }
        5 => {
            if (*parser).isparsing as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Cannot change option XML_OPTION_PARSE_HUGE while parsing\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            (*parser).parsehuge = zend_is_true(value);
        }
        3 => {
            let mut value_long: zend_long = zval_get_long(value);
            if php_zend_type_core::value_is_negative(value_long) || value_long > INT_MAX as zend_long {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Argument #3 ($value) must be between 0 and %d for option XML_OPTION_SKIP_TAGSTART\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    INT_MAX,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            (*parser).toffset = value_long as ::core::ffi::c_int;
        }
        2 => {
            let mut enc: *const xml_encoding = ::core::ptr::null::<xml_encoding>();
            if !try_convert_to_string(value as *mut zval) {
                return;
            }
            enc = xml_get_encoding(
                &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char
                    as *mut XML_Char,
            );
            if php_zend_type_core::ptr_is_absent(enc.is_null()) {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"is not a supported target encoding\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            (*parser).target_encoding = (*enc).name;
        }
        _ => {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be a XML_OPTION_* constant\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xml_parser_get_option(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut parser: *mut xml_parser = ::core::ptr::null_mut::<xml_parser>();
    let mut pind: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut opt: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pind,
        xml_parser_ce,
        &raw mut opt,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    parser = xml_parser_from_obj((*pind).value.obj as *mut zend_object);
    match opt {
        1 => {
            (*return_value).u1.type_info = (if (*parser).case_folding
                as ::core::ffi::c_int != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        3 => {
            let mut __z: *mut zval = return_value;
            (*__z).value.lval = (*parser).toffset as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        4 => {
            (*return_value).u1.type_info = (if (*parser).skipwhite as ::core::ffi::c_int
                != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        5 => {
            (*return_value).u1.type_info = (if (*parser).parsehuge as ::core::ffi::c_int
                != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        2 => {
            let mut _s: *const ::core::ffi::c_char = (*parser).target_encoding
                as *mut ::core::ffi::c_char;
            let mut __z_0: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            return;
        }
        _ => {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be a XML_OPTION_* constant\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    };
}
pub const LIBXML_DOTTED_VERSION: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"2.9.14\0")
};
pub const XML_MAX_DICTIONARY_LIMIT: ::core::ffi::c_int = 10000000 as ::core::ffi::c_int;
pub const PHP_XML_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
static mut arginfo_xml_parser_create: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_xml_parser_create_ns: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_xml_set_object: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_xml_set_element_handler: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_xml_set_character_data_handler: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_xml_parse: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_xml_parse_into_struct: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_xml_get_error_code: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_xml_error_string: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_xml_parser_free: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_xml_parser_set_option: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_xml_parser_get_option: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
pub static mut ext_functions: [zend_function_entry; 23] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 23];
unsafe extern "C" fn register_xml_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"XML_ERROR_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_NONE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_NO_MEMORY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_NO_MEMORY as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_SYNTAX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_SYNTAX as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_NO_ELEMENTS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_NO_ELEMENTS as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_INVALID_TOKEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_INVALID_TOKEN as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_UNCLOSED_TOKEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_UNCLOSED_TOKEN as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_PARTIAL_CHAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_PARTIAL_CHAR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_TAG_MISMATCH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_TAG_MISMATCH as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_DUPLICATE_ATTRIBUTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_DUPLICATE_ATTRIBUTE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_JUNK_AFTER_DOC_ELEMENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_JUNK_AFTER_DOC_ELEMENT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_PARAM_ENTITY_REF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_PARAM_ENTITY_REF as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_UNDEFINED_ENTITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_UNDEFINED_ENTITY as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_RECURSIVE_ENTITY_REF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_RECURSIVE_ENTITY_REF as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_ASYNC_ENTITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_ASYNC_ENTITY as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_BAD_CHAR_REF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_BAD_CHAR_REF as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_BINARY_ENTITY_REF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_BINARY_ENTITY_REF as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_ATTRIBUTE_EXTERNAL_ENTITY_REF\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 40]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_ATTRIBUTE_EXTERNAL_ENTITY_REF as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_MISPLACED_XML_PI\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_MISPLACED_XML_PI as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_UNKNOWN_ENCODING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_UNKNOWN_ENCODING as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_INCORRECT_ENCODING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_INCORRECT_ENCODING as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_UNCLOSED_CDATA_SECTION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_UNCLOSED_CDATA_SECTION as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_ERROR_EXTERNAL_ENTITY_HANDLING\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as size_t)
            .wrapping_sub(1 as size_t),
        XML_ERROR_EXTERNAL_ENTITY_HANDLING as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_OPTION_CASE_FOLDING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_XML_OPTION_CASE_FOLDING as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_OPTION_TARGET_ENCODING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_XML_OPTION_TARGET_ENCODING as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_OPTION_SKIP_TAGSTART\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_XML_OPTION_SKIP_TAGSTART as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_OPTION_SKIP_WHITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_XML_OPTION_SKIP_WHITE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"XML_OPTION_PARSE_HUGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_XML_OPTION_PARSE_HUGE as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"XML_SAX_IMPL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"libxml\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    let mut attribute_Deprecated_func_xml_set_object_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"xml_set_object\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_xml_set_object_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_4 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh0 = (*(&raw mut (*attribute_Deprecated_func_xml_set_object_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh0 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_xml_set_object_0_arg1_str: *mut zend_string = zend_string_init(
        b"provide a proper method callable to xml_set_*_handler() functions\0"
            as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"provide a proper method callable to xml_set_*_handler() functions\0"
                as *const u8 as *const ::core::ffi::c_char,
        ),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut __z_0: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_xml_set_object_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_0: *mut zend_string = attribute_Deprecated_func_xml_set_object_0_arg1_str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh1 = (*(&raw mut (*attribute_Deprecated_func_xml_set_object_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh1 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_xml_parser_free_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"xml_parser_free\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z_1: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_xml_parser_free_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_1: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_5 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh2 = (*(&raw mut (*attribute_Deprecated_func_xml_parser_free_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh2 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_xml_parser_free_0_arg1_str: *mut zend_string = zend_string_init(
        b"as it has no effect since PHP 8.0\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"as it has no effect since PHP 8.0\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut __z_2: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_xml_parser_free_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_2: *mut zend_string = attribute_Deprecated_func_xml_parser_free_0_arg1_str;
    (*__z_2).value.str_0 = __s_2 as *mut zend_string;
    (*__z_2).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh3 = (*(&raw mut (*attribute_Deprecated_func_xml_parser_free_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh3 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
}
unsafe extern "C" fn register_class_XMLParser() -> *mut zend_class_entry {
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
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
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
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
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
                arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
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
        b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE)
            as uint32_t,
    );
    return class_entry;
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    ext_functions = [
        _zend_function_entry {
            fname: b"xml_parser_create\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_parser_create
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_parser_create
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_parser_create_ns\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_parser_create_ns
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_parser_create_ns
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_set_object\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_set_object
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_set_object
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_set_element_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_set_element_handler
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_set_element_handler
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_set_character_data_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_set_character_data_handler
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_set_character_data_handler
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_set_processing_instruction_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_set_processing_instruction_handler
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_set_character_data_handler
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_set_default_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_set_default_handler
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_set_character_data_handler
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_set_unparsed_entity_decl_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_set_unparsed_entity_decl_handler
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_set_character_data_handler
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_set_notation_decl_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_set_notation_decl_handler
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_set_character_data_handler
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_set_external_entity_ref_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_set_external_entity_ref_handler
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_set_character_data_handler
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_set_start_namespace_decl_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_set_start_namespace_decl_handler
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_set_character_data_handler
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_set_end_namespace_decl_handler\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_set_end_namespace_decl_handler
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_set_character_data_handler
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_parse\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_parse
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_parse as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_parse_into_struct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_parse_into_struct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_parse_into_struct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_get_error_code\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_get_error_code
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_get_error_code
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_error_string\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_error_string
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_error_string
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_get_current_line_number\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_get_current_line_number
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_get_error_code
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_get_current_column_number\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_get_current_column_number
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_get_error_code
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_get_current_byte_index\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_get_current_byte_index
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_get_error_code
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_parser_free\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_parser_free
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_parser_free
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_parser_set_option\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_parser_set_option
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_parser_set_option
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"xml_parser_get_option\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_xml_parser_get_option
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_xml_parser_get_option
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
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
    arginfo_xml_parser_get_option = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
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
            name: b"parser\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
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
            name: b"option\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_xml_parser_set_option = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"parser\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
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
            name: b"option\0" as *const u8 as *const ::core::ffi::c_char,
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
    ];
    arginfo_xml_parser_free = [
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
            name: b"parser\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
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
    arginfo_xml_get_error_code = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"parser\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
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
    arginfo_xml_error_string = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"error_code\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_xml_parse_into_struct = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
            name: b"parser\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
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
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"values\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"index\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    arginfo_xml_parse = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"parser\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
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
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"is_final\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"false\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_xml_set_character_data_handler = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
            name: b"parser\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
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
            name: b"handler\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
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
    ];
    arginfo_xml_set_element_handler = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
            name: b"parser\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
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
            name: b"start_handler\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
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
            name: b"end_handler\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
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
    ];
    arginfo_xml_set_object = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
            name: b"parser\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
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
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 8 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 8 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 8 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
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
    arginfo_xml_parser_create_ns = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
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
            name: b"encoding\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"separator\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\":\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_xml_parser_create = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"XMLParser\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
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
            name: b"encoding\0" as *const u8 as *const ::core::ffi::c_char,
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
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
