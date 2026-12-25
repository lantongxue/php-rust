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
pub struct _xmlDict {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlXPathCompExpr {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlHashTable {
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
    static std_object_handlers: zend_object_handlers;
    fn zend_std_cast_object_tostring(
        object: *mut zend_object,
        writeobj: *mut zval,
        type_0: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_std_compare_objects(o1: *mut zval, o2: *mut zval) -> ::core::ffi::c_int;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_class_implements(
        class_entry: *mut zend_class_entry,
        num_interfaces: ::core::ffi::c_int,
        ...
    );
    fn zend_update_class_constants(class_type: *mut zend_class_entry) -> zend_result;
    fn object_properties_init(
        object: *mut zend_object,
        class_type: *mut zend_class_entry,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn zend_wrong_parameters_none_error();
    fn zend_argument_error(
        error_ce: *mut zend_class_entry,
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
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
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn zend_iterator_init(iter: *mut zend_object_iterator);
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
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    static mut zend_known_strings: *mut *mut zend_string;
    static zend_empty_array: HashTable;
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_real_finit_packed(ht: *mut HashTable, fallible: bool) -> zend_result;
    fn zend_hash_add_new(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert_new(
        ht: *mut HashTable,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_lookup(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_new_pair(val1: *const zval, val2: *const zval) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn convert_scalar_to_number(op: *mut zval);
    fn _convert_to_string(op: *mut zval);
    fn convert_to_long(op: *mut zval);
    fn convert_to_double(op: *mut zval);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn php_trim(
        str: *mut zend_string,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
        mode: ::core::ffi::c_int,
    ) -> *mut zend_string;
    fn php_libxml_increment_node_ptr(
        object: *mut php_libxml_node_object,
        node: xmlNodePtr,
        private_data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_increment_doc_ref(
        object: *mut php_libxml_node_object,
        docp: xmlDocPtr,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_import_node(object: *mut zval) -> xmlNodePtr;
    fn php_libxml_register_export(
        ce: *const zend_class_entry,
        export_function: php_libxml_export_node,
    ) -> *mut zval;
    fn php_libxml_node_free_resource(node: xmlNodePtr);
    fn php_libxml_node_decrement_resource(object: *mut php_libxml_node_object);
    fn php_libxml_attr_value(attr: *const xmlAttr, free_0: *mut bool) -> *mut xmlChar;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlStrlen(str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlSplitQName2(name: *const xmlChar, prefix: *mut *mut xmlChar) -> *mut xmlChar;
    fn xmlNewNs(
        node: xmlNodePtr,
        href: *const xmlChar,
        prefix: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlNewProp(
        node: xmlNodePtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlNewNsProp(
        node: xmlNodePtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlCopyDoc(doc: xmlDocPtr, recursive: ::core::ffi::c_int) -> xmlDocPtr;
    fn xmlNewChild(
        parent: xmlNodePtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlDocCopyNode(
        node: xmlNodePtr,
        doc: xmlDocPtr,
        recursive: ::core::ffi::c_int,
    ) -> xmlNodePtr;
    fn xmlNewTextChild(
        parent: xmlNodePtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
    fn xmlIsBlankNode(node: *const xmlNode) -> ::core::ffi::c_int;
    fn xmlUnlinkNode(cur: xmlNodePtr);
    fn xmlSearchNsByHref(
        doc: xmlDocPtr,
        node: xmlNodePtr,
        href: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlGetNsList(doc: *const xmlDoc, node: *const xmlNode) -> *mut xmlNsPtr;
    fn xmlHasNsProp(
        node: *const xmlNode,
        name: *const xmlChar,
        nameSpace: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlNodeListGetString(
        doc: xmlDocPtr,
        list: *const xmlNode,
        inLine: ::core::ffi::c_int,
    ) -> *mut xmlChar;
    fn xmlNodeSetContent(cur: xmlNodePtr, content: *const xmlChar);
    fn xmlSubstituteEntitiesDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlKeepBlanksDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlPedanticParserDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlLineNumbersDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlReadFile(
        URL: *const ::core::ffi::c_char,
        encoding: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> xmlDocPtr;
    fn xmlReadMemory(
        buffer: *const ::core::ffi::c_char,
        size: ::core::ffi::c_int,
        URL: *const ::core::ffi::c_char,
        encoding: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> xmlDocPtr;
    fn xmlEncodeEntitiesReentrant(doc: xmlDocPtr, input: *const xmlChar) -> *mut xmlChar;
    static mut xmlFree: xmlFreeFunc;
    fn __xmlDoValidityCheckingDefaultValue() -> *mut ::core::ffi::c_int;
    fn __xmlLoadExtDtdDefaultValue() -> *mut ::core::ffi::c_int;
    fn xmlXPathRegisterNs(
        ctxt: xmlXPathContextPtr,
        prefix: *const xmlChar,
        ns_uri: *const xmlChar,
    ) -> ::core::ffi::c_int;
    static mut zend_ce_exception: *mut zend_class_entry;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
    static mut zend_ce_countable: *mut zend_class_entry;
    static mut zend_ce_stringable: *mut zend_class_entry;
    fn zend_call_method(
        object: *mut zend_object,
        obj_ce: *mut zend_class_entry,
        fn_proxy: *mut *mut zend_function,
        function_name: *const ::core::ffi::c_char,
        function_name_len: size_t,
        retval: *mut zval,
        param_count: uint32_t,
        arg1: *mut zval,
        arg2: *mut zval,
    ) -> *mut zval;
    static mut spl_ce_RecursiveIterator: *mut zend_class_entry;
    fn xmlXPathFreeObject(obj: xmlXPathObjectPtr);
    fn xmlXPathNewContext(doc: xmlDocPtr) -> xmlXPathContextPtr;
    fn xmlXPathFreeContext(ctxt: xmlXPathContextPtr);
    fn xmlXPathEval(str: *const xmlChar, ctx: xmlXPathContextPtr) -> xmlXPathObjectPtr;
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
pub type zend_module_dep = _zend_module_dep;
pub type zend_function_entry = _zend_function_entry;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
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
pub type xmlChar = ::core::ffi::c_uchar;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_sxe_object {
    pub node: *mut php_libxml_node_ptr,
    pub document: *mut php_libxml_ref_obj,
    pub properties: *mut HashTable,
    pub xpath: xmlXPathContextPtr,
    pub iter: C2RustUnnamed_15,
    pub tmp: zval,
    pub fptr_count: *mut zend_function,
    pub zo: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub name: *mut zend_string,
    pub nsprefix: *mut zend_string,
    pub isprefix: ::core::ffi::c_int,
    pub type_0: SXE_ITER,
    pub data: zval,
}
pub type SXE_ITER = ::core::ffi::c_uint;
pub const SXE_ITER_ATTRLIST: SXE_ITER = 3;
pub const SXE_ITER_CHILD: SXE_ITER = 2;
pub const SXE_ITER_ELEMENT: SXE_ITER = 1;
pub const SXE_ITER_NONE: SXE_ITER = 0;
pub type xmlXPathContextPtr = *mut xmlXPathContext;
pub type xmlXPathContext = _xmlXPathContext;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlXPathContext {
    pub doc: xmlDocPtr,
    pub node: xmlNodePtr,
    pub nb_variables_unused: ::core::ffi::c_int,
    pub max_variables_unused: ::core::ffi::c_int,
    pub varHash: xmlHashTablePtr,
    pub nb_types: ::core::ffi::c_int,
    pub max_types: ::core::ffi::c_int,
    pub types: xmlXPathTypePtr,
    pub nb_funcs_unused: ::core::ffi::c_int,
    pub max_funcs_unused: ::core::ffi::c_int,
    pub funcHash: xmlHashTablePtr,
    pub nb_axis: ::core::ffi::c_int,
    pub max_axis: ::core::ffi::c_int,
    pub axis: xmlXPathAxisPtr,
    pub namespaces: *mut xmlNsPtr,
    pub nsNr: ::core::ffi::c_int,
    pub user: *mut ::core::ffi::c_void,
    pub contextSize: ::core::ffi::c_int,
    pub proximityPosition: ::core::ffi::c_int,
    pub xptr: ::core::ffi::c_int,
    pub here: xmlNodePtr,
    pub origin: xmlNodePtr,
    pub nsHash: xmlHashTablePtr,
    pub varLookupFunc: xmlXPathVariableLookupFunc,
    pub varLookupData: *mut ::core::ffi::c_void,
    pub extra: *mut ::core::ffi::c_void,
    pub function: *const xmlChar,
    pub functionURI: *const xmlChar,
    pub funcLookupFunc: xmlXPathFuncLookupFunc,
    pub funcLookupData: *mut ::core::ffi::c_void,
    pub tmpNsList: *mut xmlNsPtr,
    pub tmpNsNr: ::core::ffi::c_int,
    pub userData: *mut ::core::ffi::c_void,
    pub error: xmlStructuredErrorFunc,
    pub lastError: xmlError,
    pub debugNode: xmlNodePtr,
    pub dict: xmlDictPtr,
    pub flags: ::core::ffi::c_int,
    pub cache: *mut ::core::ffi::c_void,
    pub opLimit: ::core::ffi::c_ulong,
    pub opCount: ::core::ffi::c_ulong,
    pub depth: ::core::ffi::c_int,
}
pub type xmlDictPtr = *mut xmlDict;
pub type xmlDict = _xmlDict;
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
pub type xmlStructuredErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlErrorPtr) -> (),
>;
pub type xmlErrorPtr = *mut xmlError;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlXPathFuncLookupFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
    ) -> xmlXPathFunction,
>;
pub type xmlXPathFunction = Option<
    unsafe extern "C" fn(xmlXPathParserContextPtr, ::core::ffi::c_int) -> (),
>;
pub type xmlXPathParserContextPtr = *mut xmlXPathParserContext;
pub type xmlXPathParserContext = _xmlXPathParserContext;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlXPathParserContext {
    pub cur: *const xmlChar,
    pub base: *const xmlChar,
    pub error: ::core::ffi::c_int,
    pub context: xmlXPathContextPtr,
    pub value: xmlXPathObjectPtr,
    pub valueNr: ::core::ffi::c_int,
    pub valueMax: ::core::ffi::c_int,
    pub valueTab: *mut xmlXPathObjectPtr,
    pub comp: xmlXPathCompExprPtr,
    pub xptr: ::core::ffi::c_int,
    pub ancestor: xmlNodePtr,
    pub valueFrame: ::core::ffi::c_int,
}
pub type xmlXPathCompExprPtr = *mut xmlXPathCompExpr;
pub type xmlXPathCompExpr = _xmlXPathCompExpr;
pub type xmlXPathObjectPtr = *mut xmlXPathObject;
pub type xmlXPathObject = _xmlXPathObject;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlXPathObject {
    pub type_0: xmlXPathObjectType,
    pub nodesetval: xmlNodeSetPtr,
    pub boolval: ::core::ffi::c_int,
    pub floatval: ::core::ffi::c_double,
    pub stringval: *mut xmlChar,
    pub user: *mut ::core::ffi::c_void,
    pub index: ::core::ffi::c_int,
    pub user2: *mut ::core::ffi::c_void,
    pub index2: ::core::ffi::c_int,
}
pub type xmlNodeSetPtr = *mut xmlNodeSet;
pub type xmlNodeSet = _xmlNodeSet;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNodeSet {
    pub nodeNr: ::core::ffi::c_int,
    pub nodeMax: ::core::ffi::c_int,
    pub nodeTab: *mut xmlNodePtr,
}
pub type xmlXPathObjectType = ::core::ffi::c_uint;
pub const XPATH_XSLT_TREE: xmlXPathObjectType = 9;
pub const XPATH_USERS: xmlXPathObjectType = 8;
pub const XPATH_LOCATIONSET: xmlXPathObjectType = 7;
pub const XPATH_RANGE: xmlXPathObjectType = 6;
pub const XPATH_POINT: xmlXPathObjectType = 5;
pub const XPATH_STRING: xmlXPathObjectType = 4;
pub const XPATH_NUMBER: xmlXPathObjectType = 3;
pub const XPATH_BOOLEAN: xmlXPathObjectType = 2;
pub const XPATH_NODESET: xmlXPathObjectType = 1;
pub const XPATH_UNDEFINED: xmlXPathObjectType = 0;
pub type xmlXPathVariableLookupFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
    ) -> xmlXPathObjectPtr,
>;
pub type xmlHashTablePtr = *mut xmlHashTable;
pub type xmlHashTable = _xmlHashTable;
pub type xmlXPathAxisPtr = *mut xmlXPathAxis;
pub type xmlXPathAxis = _xmlXPathAxis;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlXPathAxis {
    pub name: *const xmlChar,
    pub func: xmlXPathAxisFunc,
}
pub type xmlXPathAxisFunc = Option<
    unsafe extern "C" fn(
        xmlXPathParserContextPtr,
        xmlXPathObjectPtr,
    ) -> xmlXPathObjectPtr,
>;
pub type xmlXPathTypePtr = *mut xmlXPathType;
pub type xmlXPathType = _xmlXPathType;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlXPathType {
    pub name: *const xmlChar,
    pub func: xmlXPathConvertFunc,
}
pub type xmlXPathConvertFunc = Option<
    unsafe extern "C" fn(xmlXPathObjectPtr, ::core::ffi::c_int) -> ::core::ffi::c_int,
>;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type php_libxml_ref_obj = _php_libxml_ref_obj;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_ref_obj {
    pub ptr: *mut ::core::ffi::c_void,
    pub doc_props: *mut libxml_doc_props,
    pub cache_tag: php_libxml_cache_tag,
    pub private_data: *mut php_libxml_private_data_header,
    pub handlers: *const php_libxml_document_handlers,
    pub refcount: ::core::ffi::c_uint,
    pub class_type_quirks_mode: [u8; 2],
    pub c2rust_padding: [u8; 2],
}
// Hand-written bitfield accessors (round 493): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_libxml_ref_obj {
    pub fn class_type(&self) -> php_libxml_class_type {
        ((u16::from_le_bytes(self.class_type_quirks_mode) >> 0) & 255) as php_libxml_class_type
    }
    pub fn set_class_type(&mut self, value: php_libxml_class_type) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.class_type_quirks_mode);
        bits = (bits & !(255 << 0)) | ((value & 255) << 0);
        self.class_type_quirks_mode = bits.to_le_bytes();
    }
    pub fn quirks_mode(&self) -> php_libxml_quirks_mode {
        ((u16::from_le_bytes(self.class_type_quirks_mode) >> 8) & 255) as php_libxml_quirks_mode
    }
    pub fn set_quirks_mode(&mut self, value: php_libxml_quirks_mode) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.class_type_quirks_mode);
        bits = (bits & !(255 << 8)) | ((value & 255) << 8);
        self.class_type_quirks_mode = bits.to_le_bytes();
    }
}
pub type php_libxml_quirks_mode = ::core::ffi::c_uint;
pub const PHP_LIBXML_LIMITED_QUIRKS: php_libxml_quirks_mode = 2;
pub const PHP_LIBXML_QUIRKS: php_libxml_quirks_mode = 1;
pub const PHP_LIBXML_NO_QUIRKS: php_libxml_quirks_mode = 0;
pub type php_libxml_class_type = _php_libxml_class_type;
pub type _php_libxml_class_type = ::core::ffi::c_uint;
pub const PHP_LIBXML_CLASS_MODERN: _php_libxml_class_type = 2;
pub const PHP_LIBXML_CLASS_LEGACY: _php_libxml_class_type = 1;
pub const PHP_LIBXML_CLASS_UNSET: _php_libxml_class_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_document_handlers {
    pub dump_node_to_str: Option<
        unsafe extern "C" fn(
            xmlDocPtr,
            xmlNodePtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> *mut zend_string,
    >,
    pub dump_doc_to_str: Option<
        unsafe extern "C" fn(
            xmlDocPtr,
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
        ) -> *mut zend_string,
    >,
    pub dump_node_to_file: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            xmlDocPtr,
            xmlNodePtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> zend_long,
    >,
    pub dump_doc_to_file: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            xmlDocPtr,
            bool,
            *const ::core::ffi::c_char,
        ) -> zend_long,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_private_data_header {
    pub dtor: Option<unsafe extern "C" fn(*mut php_libxml_private_data_header) -> ()>,
    pub ns_hook: Option<
        unsafe extern "C" fn(*mut php_libxml_private_data_header, xmlNodePtr) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_cache_tag {
    pub modification_nr: size_t,
}
pub type libxml_doc_props = _libxml_doc_props;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _libxml_doc_props {
    pub classmap: *mut HashTable,
    pub formatoutput: bool,
    pub validateonparse: bool,
    pub resolveexternals: bool,
    pub preservewhitespace: bool,
    pub substituteentities: bool,
    pub stricterror: bool,
    pub recover: bool,
}
pub type php_libxml_node_ptr = _php_libxml_node_ptr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_node_ptr {
    pub node: xmlNodePtr,
    pub refcount: ::core::ffi::c_uint,
    pub _private: *mut ::core::ffi::c_void,
}
pub type php_libxml_node_object = _php_libxml_node_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_node_object {
    pub node: *mut php_libxml_node_ptr,
    pub document: *mut php_libxml_ref_obj,
    pub std: zend_object,
}
pub type php_libxml_export_node = Option<
    unsafe extern "C" fn(*mut zval) -> *mut ::core::ffi::c_void,
>;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlAttr = _xmlAttr;
pub type sxe_access_mode = ::core::ffi::c_uint;
pub const SXE_ACCESS_ATTRIBS: sxe_access_mode = 1;
pub const SXE_ACCESS_ELEMENTS: sxe_access_mode = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_sxe_iterator {
    pub intern: zend_object_iterator,
    pub sxe: *mut php_sxe_object,
}
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const _IS_BOOL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const _IS_NUMBER: ::core::ffi::c_int = 19;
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
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 29 as ::core::ffi::c_int;
pub const BP_VAR_W: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BP_VAR_RW: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const BP_VAR_IS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MODULE_DEP_REQUIRED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
unsafe extern "C" fn ZVAL_FSTRINGL(
    mut z: *mut zval,
    mut s: *const ::core::ffi::c_char,
    mut l: size_t,
) -> bool {
    let mut str: *mut zend_string = zend_string_finit(s, l, false_0 != 0, true_0 != 0)
        as *mut zend_string;
    if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut __z: *mut zval = z;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return false_0 != 0;
    }
    let mut __z_0: *mut zval = z;
    let mut __s_0: *mut zend_string = str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    return true_0 != 0;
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
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_safe_falloc(
        len,
        1 as size_t,
        0 as size_t,
        persistent,
        fallible,
    );
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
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
unsafe extern "C" fn zend_string_finit_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut fallible: bool,
) -> *mut zend_string {
    if len > 1 as size_t {
        return zend_string_finit(str, len, 0 as ::core::ffi::c_int != 0, fallible)
    } else if php_zend_type_core::value_is_zero(len) {
        return zend_empty_string
    } else {
        return zend_one_char_string[*str as zend_uchar as usize]
    };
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
unsafe extern "C" fn zend_hash_exists(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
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
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
pub const ZEND_UNCOMPARABLE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
#[no_mangle]
pub static mut ce_SimpleXMLIterator: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
#[no_mangle]
pub static mut ce_SimpleXMLElement: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
#[no_mangle]
pub unsafe extern "C" fn sxe_get_element_class_entry() -> *mut zend_class_entry {
    return ce_SimpleXMLElement;
}
unsafe extern "C" fn sxe_unlink_node(mut node: xmlNodePtr) {
    xmlUnlinkNode(node);
    if php_zend_type_core::ptr_is_absent((*node)._private.is_null()) {
        php_libxml_node_free_resource(node);
    }
}
unsafe extern "C" fn node_as_zval(
    mut sxe: *mut php_sxe_object,
    mut node: xmlNodePtr,
    mut value: *mut zval,
    mut itertype: SXE_ITER,
    mut name: *mut zend_string,
    mut nsprefix: *mut zend_string,
    mut isprefix: ::core::ffi::c_int,
) {
    let mut subnode: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    subnode = php_sxe_object_new(
        (*sxe).zo.ce as *mut zend_class_entry,
        (*sxe).fptr_count,
    );
    (*subnode).document = (*sxe).document;
    (*(*subnode).document).refcount = (*(*subnode).document).refcount.wrapping_add(1);
    (*subnode).iter.type_0 = itertype;
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        (*subnode).iter.name = zend_string_copy(name as *mut zend_string)
            as *mut zend_string;
    }
    if php_zend_type_core::ptr_is_present(nsprefix.is_null())
        && *(&raw mut (*nsprefix).val as *mut ::core::ffi::c_char) as ::core::ffi::c_int
            != 0
    {
        (*subnode).iter.nsprefix = zend_string_copy(nsprefix as *mut zend_string)
            as *mut zend_string;
        (*subnode).iter.isprefix = isprefix;
    }
    php_libxml_increment_node_ptr(subnode as *mut php_libxml_node_object, node, NULL_0);
    let mut __z: *mut zval = value;
    (*__z).value.obj = &raw mut (*subnode).zo as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
}
unsafe extern "C" fn node_as_zval_str(
    mut sxe: *mut php_sxe_object,
    mut node: xmlNodePtr,
    mut value: *mut zval,
    mut itertype: SXE_ITER,
    mut name: *const xmlChar,
    mut nsprefix: *const xmlChar,
    mut isprefix: ::core::ffi::c_int,
) {
    let mut name_str: *mut zend_string = zend_string_init(
        name as *const ::core::ffi::c_char,
        strlen(name as *const ::core::ffi::c_char),
        false_0 != 0,
    ) as *mut zend_string;
    let mut ns_str: *mut zend_string = if php_zend_type_core::ptr_is_present(nsprefix.is_null()) {
        zend_string_init(
            nsprefix as *const ::core::ffi::c_char,
            strlen(nsprefix as *const ::core::ffi::c_char),
            false_0 != 0,
        ) as *mut zend_string
    } else {
        ::core::ptr::null_mut::<zend_string>()
    };
    node_as_zval(sxe, node, value, itertype, name_str, ns_str, isprefix);
    zend_string_release_ex(name_str as *mut zend_string, false_0 != 0);
    if php_zend_type_core::ptr_is_present(ns_str.is_null()) {
        zend_string_release_ex(ns_str as *mut zend_string, false_0 != 0);
    }
}
unsafe extern "C" fn php_sxe_get_first_node_non_destructive(
    mut sxe: *mut php_sxe_object,
    mut node: xmlNodePtr,
) -> xmlNodePtr {
    if php_zend_type_core::ptr_is_present(sxe.is_null())
        && (*sxe).iter.type_0 as ::core::ffi::c_uint
            != SXE_ITER_NONE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return php_sxe_reset_iterator_no_clear_iter_data(sxe, false_0)
    } else {
        return node
    };
}
#[inline]
unsafe extern "C" fn match_ns(
    mut node: xmlNodePtr,
    mut name: *const zend_string,
    mut prefix: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(name.is_null()) && (php_zend_type_core::ptr_is_absent((*node).ns.is_null()) || (*(*node).ns).prefix.is_null()) {
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*node).ns.is_null())
        && xmlStrEqual(
            (if php_zend_type_core::value_is_nonzero(prefix) { (*(*node).ns).prefix } else { (*(*node).ns).href }),
            (if php_zend_type_core::ptr_is_present(name.is_null()) {
                &raw const (*name).val as *const ::core::ffi::c_char as *mut xmlChar
            } else {
                ::core::ptr::null_mut::<xmlChar>()
            }),
        ) != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn sxe_get_element_by_offset(
    mut sxe: *mut php_sxe_object,
    mut offset: zend_long,
    mut node: xmlNodePtr,
    mut cnt: *mut zend_long,
) -> xmlNodePtr {
    let mut nodendx: zend_long = 0 as zend_long;
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_NONE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::value_is_zero(offset) {
            if php_zend_type_core::ptr_is_present(cnt.is_null()) {
                *cnt = 0 as zend_long;
            }
            return node;
        } else {
            return ::core::ptr::null_mut::<xmlNode>()
        }
    }
    while php_zend_type_core::ptr_is_present(node.is_null()) && (php_zend_type_core::value_is_negative(offset) || nodendx <= offset) {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && match_ns(node, (*sxe).iter.nsprefix, (*sxe).iter.isprefix) != 0
        {
            if (*sxe).iter.type_0 as ::core::ffi::c_uint
                == SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*sxe).iter.type_0 as ::core::ffi::c_uint
                    == SXE_ITER_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
                    && xmlStrEqual(
                        (*node).name,
                        &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                            as *mut xmlChar,
                    ) != 0
            {
                if nodendx == offset {
                    break;
                }
                nodendx += 1;
            }
        }
        node = (*node).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(cnt.is_null()) {
        *cnt = nodendx;
    }
    return node;
}
unsafe extern "C" fn sxe_find_element_by_name(
    mut sxe: *mut php_sxe_object,
    mut node: xmlNodePtr,
    mut name: *const zend_string,
) -> xmlNodePtr {
    let mut raw_name: *const xmlChar = &raw const (*name).val
        as *const ::core::ffi::c_char as *mut xmlChar;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && match_ns(node, (*sxe).iter.nsprefix, (*sxe).iter.isprefix) != 0
        {
            if xmlStrEqual((*node).name, raw_name) != 0 {
                return node;
            }
        }
        node = (*node).next as xmlNodePtr;
    }
    return ::core::ptr::null_mut::<xmlNode>();
}
unsafe extern "C" fn sxe_get_element_by_name(
    mut sxe: *mut php_sxe_object,
    mut node: xmlNodePtr,
    mut name: *mut ::core::ffi::c_char,
    mut type_0: *mut SXE_ITER,
) -> xmlNodePtr {
    let mut orgtype: ::core::ffi::c_int = 0;
    let mut orgnode: xmlNodePtr = node;
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        != SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        orgtype = (*sxe).iter.type_0 as ::core::ffi::c_int;
        if (*sxe).iter.type_0 as ::core::ffi::c_uint
            == SXE_ITER_NONE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*sxe).iter.type_0 = SXE_ITER_CHILD;
        }
        node = php_sxe_get_first_node_non_destructive(sxe, node);
        (*sxe).iter.type_0 = orgtype as SXE_ITER;
    }
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        orgnode = sxe_find_element_by_name(sxe, node, (*sxe).iter.name);
        if php_zend_type_core::ptr_is_absent(orgnode.is_null()) {
            return ::core::ptr::null_mut::<xmlNode>();
        }
        node = (*orgnode).children as xmlNodePtr;
    }
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && match_ns(node, (*sxe).iter.nsprefix, (*sxe).iter.isprefix) != 0
        {
            if xmlStrEqual((*node).name, name as *mut xmlChar) != 0 {
                *type_0 = SXE_ITER_ELEMENT;
                return orgnode;
            }
        }
        node = (*node).next as xmlNodePtr;
    }
    return ::core::ptr::null_mut::<xmlNode>();
}
unsafe extern "C" fn sxe_prop_dim_read(
    mut object: *mut zend_object,
    mut member: *mut zval,
    mut access_mode: sxe_access_mode,
    mut type_0: ::core::ffi::c_int,
    mut rv: *mut zval,
) -> *mut zval {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut tmp_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut nodendx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut test: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    sxe = php_sxe_fetch_object(object);
    let mut current_block_23: u64;
    if php_zend_type_core::ptr_is_absent(member.is_null()) {
        if (*sxe).iter.type_0 as ::core::ffi::c_uint
            == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot create unnamed attribute\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return &raw mut executor_globals.uninitialized_zval;
        }
        current_block_23 = 7842051104268766466;
    } else {
        if (zval_get_type(member) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            member = &raw mut (*(*member).value.ref_0).val as *mut zval;
        }
        if zval_get_type(member) as ::core::ffi::c_int == IS_LONG {
            if (*sxe).iter.type_0 as ::core::ffi::c_uint
                != SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                current_block_23 = 7842051104268766466;
            } else {
                current_block_23 = 8236137900636309791;
            }
        } else {
            if zval_get_type(member) as ::core::ffi::c_int != IS_STRING {
                let mut str: *mut zend_string = zval_try_get_string_func(
                    member as *mut zval,
                );
                if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    return &raw mut executor_globals.uninitialized_zval;
                }
                let mut __z: *mut zval = &raw mut tmp_zv;
                let mut __s: *mut zend_string = str;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                member = &raw mut tmp_zv;
            }
            name = (*member).value.str_0 as *mut zend_string;
            current_block_23 = 15125582407903384992;
        }
    }
    match current_block_23 {
        7842051104268766466 => {
            access_mode = SXE_ACCESS_ELEMENTS;
            current_block_23 = 8236137900636309791;
        }
        _ => {}
    }
    match current_block_23 {
        8236137900636309791 => {
            name = ::core::ptr::null_mut::<zend_string>();
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        access_mode = SXE_ACCESS_ATTRIBS;
        node = php_sxe_get_first_node_non_destructive(sxe, node);
        attr = node as xmlAttrPtr;
        test = ((*sxe).iter.name != NULL_0 as *mut zend_string) as ::core::ffi::c_int;
    } else if (*sxe).iter.type_0 as ::core::ffi::c_uint
        != SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        node = php_sxe_get_first_node_non_destructive(sxe, node);
        attr = (if php_zend_type_core::ptr_is_present(node.is_null()) {
            (*node).properties
        } else {
            ::core::ptr::null_mut::<_xmlAttr>()
        }) as xmlAttrPtr;
        test = 0 as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_absent(member.is_null()) && php_zend_type_core::ptr_is_present(node.is_null()) && php_zend_type_core::ptr_is_present((*node).parent.is_null())
            && (*(*node).parent).type_0 as ::core::ffi::c_uint
                == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot create unnamed attribute\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return &raw mut executor_globals.uninitialized_zval;
        }
    }
    (*rv).u1.type_info = IS_NULL as uint32_t;
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        if access_mode as ::core::ffi::c_uint
            == SXE_ACCESS_ATTRIBS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if zval_get_type(member) as ::core::ffi::c_int != IS_LONG
                || (*sxe).iter.type_0 as ::core::ffi::c_uint
                    == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if zval_get_type(member) as ::core::ffi::c_int == IS_LONG {
                    while php_zend_type_core::ptr_is_present(attr.is_null()) && nodendx as zend_long <= (*member).value.lval
                    {
                        if (php_zend_type_core::value_is_zero(test)
                            || xmlStrEqual(
                                (*attr).name,
                                &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                                    as *mut xmlChar,
                            ) != 0)
                            && match_ns(
                                attr as xmlNodePtr,
                                (*sxe).iter.nsprefix,
                                (*sxe).iter.isprefix,
                            ) != 0
                        {
                            if nodendx as zend_long == (*member).value.lval {
                                node_as_zval(
                                    sxe,
                                    attr as xmlNodePtr,
                                    rv,
                                    SXE_ITER_NONE,
                                    ::core::ptr::null_mut::<zend_string>(),
                                    (*sxe).iter.nsprefix,
                                    (*sxe).iter.isprefix,
                                );
                                break;
                            } else {
                                nodendx += 1;
                            }
                        }
                        attr = (*attr).next as xmlAttrPtr;
                    }
                } else {
                    while php_zend_type_core::ptr_is_present(attr.is_null()) {
                        if (php_zend_type_core::value_is_zero(test)
                            || xmlStrEqual(
                                (*attr).name,
                                &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                                    as *mut xmlChar,
                            ) != 0)
                            && xmlStrEqual(
                                (*attr).name,
                                &raw mut (*name).val as *mut ::core::ffi::c_char
                                    as *mut xmlChar,
                            ) != 0
                            && match_ns(
                                attr as xmlNodePtr,
                                (*sxe).iter.nsprefix,
                                (*sxe).iter.isprefix,
                            ) != 0
                        {
                            node_as_zval(
                                sxe,
                                attr as xmlNodePtr,
                                rv,
                                SXE_ITER_NONE,
                                ::core::ptr::null_mut::<zend_string>(),
                                (*sxe).iter.nsprefix,
                                (*sxe).iter.isprefix,
                            );
                            break;
                        } else {
                            attr = (*attr).next as xmlAttrPtr;
                        }
                    }
                }
            }
        } else {
            if php_zend_type_core::ptr_is_absent((*sxe).node.is_null()) {
                php_libxml_increment_node_ptr(
                    sxe as *mut php_libxml_node_object,
                    node,
                    NULL_0,
                );
            }
            if php_zend_type_core::ptr_is_absent(member.is_null()) || zval_get_type(member) as ::core::ffi::c_int == IS_LONG
            {
                let mut cnt: zend_long = 0 as zend_long;
                let mut appendable: bool = true_0 != 0;
                let mut mynode: xmlNodePtr = node;
                if (*sxe).iter.type_0 as ::core::ffi::c_uint
                    == SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    node = php_sxe_get_first_node_non_destructive(sxe, node);
                }
                if (*sxe).iter.type_0 as ::core::ffi::c_uint
                    == SXE_ITER_NONE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if php_zend_type_core::ptr_is_present(member.is_null()) && php_zend_type_core::value_is_nonzero((*member).value.lval) {
                        node = ::core::ptr::null_mut::<xmlNode>();
                        appendable = false_0 != 0;
                    }
                } else if php_zend_type_core::ptr_is_present(member.is_null()) {
                    node = sxe_get_element_by_offset(
                        sxe,
                        (*member).value.lval,
                        node,
                        &raw mut cnt,
                    );
                } else {
                    node = ::core::ptr::null_mut::<xmlNode>();
                }
                if php_zend_type_core::ptr_is_present(node.is_null()) {
                    node_as_zval(
                        sxe,
                        node,
                        rv,
                        SXE_ITER_NONE,
                        ::core::ptr::null_mut::<zend_string>(),
                        (*sxe).iter.nsprefix,
                        (*sxe).iter.isprefix,
                    );
                } else if type_0 == BP_VAR_W || type_0 == BP_VAR_RW {
                    if php_zend_type_core::ptr_is_present(member.is_null())
                        && (php_zend_type_core::value_is_negative((*member).value.lval)
                            || cnt < (*member).value.lval)
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Cannot add element %s number %ld when only %ld such elements exist\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*mynode).name,
                            (*member).value.lval,
                            cnt,
                        );
                    }
                    if php_zend_type_core::value_is_nonzero(appendable as ::core::ffi::c_int)
                        && (php_zend_type_core::ptr_is_absent(member.is_null()) || php_zend_type_core::value_is_nonnegative((*member).value.lval))
                    {
                        node = xmlNewTextChild(
                            (*mynode).parent as xmlNodePtr,
                            (*mynode).ns as xmlNsPtr,
                            (*mynode).name,
                            ::core::ptr::null::<xmlChar>(),
                        );
                        node_as_zval(
                            sxe,
                            node,
                            rv,
                            SXE_ITER_NONE,
                            ::core::ptr::null_mut::<zend_string>(),
                            (*sxe).iter.nsprefix,
                            (*sxe).iter.isprefix,
                        );
                    }
                }
            } else if type_0 != BP_VAR_IS
                || !sxe_find_element_by_name(sxe, (*node).children as xmlNodePtr, name)
                    .is_null()
            {
                node_as_zval(
                    sxe,
                    node,
                    rv,
                    SXE_ITER_ELEMENT,
                    name,
                    (*sxe).iter.nsprefix,
                    (*sxe).iter.isprefix,
                );
            }
        }
    }
    if member == &raw mut tmp_zv {
        zval_ptr_dtor_str(&raw mut tmp_zv);
    }
    return rv;
}
unsafe extern "C" fn sxe_property_read(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
    mut rv: *mut zval,
) -> *mut zval {
    let mut member: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut member;
    let mut __s: *mut zend_string = name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    return sxe_prop_dim_read(object, &raw mut member, SXE_ACCESS_ELEMENTS, type_0, rv);
}
unsafe extern "C" fn sxe_dimension_read(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut type_0: ::core::ffi::c_int,
    mut rv: *mut zval,
) -> *mut zval {
    return sxe_prop_dim_read(object, offset, SXE_ACCESS_ATTRIBS, type_0, rv);
}
unsafe extern "C" fn change_node_zval(
    mut node: xmlNodePtr,
    mut value: *mut zend_string,
) {
    let mut buffer: *mut xmlChar = xmlEncodeEntitiesReentrant(
        (*node).doc as xmlDocPtr,
        &raw mut (*value).val as *mut ::core::ffi::c_char as *mut xmlChar,
    );
    if php_zend_type_core::ptr_is_present(buffer.is_null()) {
        xmlNodeSetContent(node, buffer);
        xmlFree.expect("non-null function pointer")(buffer as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn sxe_prop_dim_write(
    mut object: *mut zend_object,
    mut member: *mut zval,
    mut value: *mut zval,
    mut access_mode: sxe_access_mode,
    mut pnewnode: *mut xmlNodePtr,
) -> *mut zval {
    let mut current_block: u64;
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut newnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut mynode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut tempnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut is_attr: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut nodendx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut test: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cnt: zend_long = 0 as zend_long;
    let mut tmp_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut trim_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut value_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    sxe = php_sxe_fetch_object(object);
    let mut current_block_30: u64;
    if php_zend_type_core::ptr_is_absent(member.is_null()) {
        if (*sxe).iter.type_0 as ::core::ffi::c_uint
            == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot append to an attribute list\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return &raw mut executor_globals.error_zval;
        }
        current_block_30 = 1749766547355696898;
    } else {
        if (zval_get_type(member) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            member = &raw mut (*(*member).value.ref_0).val as *mut zval;
        }
        if zval_get_type(member) as ::core::ffi::c_int == IS_LONG {
            if (*sxe).iter.type_0 as ::core::ffi::c_uint
                != SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                current_block_30 = 1749766547355696898;
            } else {
                current_block_30 = 9853141518545631134;
            }
        } else {
            if zval_get_type(member) as ::core::ffi::c_int != IS_STRING {
                trim_str = zval_try_get_string_func(member as *mut zval);
                if php_zend_type_core::ptr_is_absent(trim_str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    return &raw mut executor_globals.error_zval;
                }
                let mut __z: *mut zval = &raw mut tmp_zv;
                let mut __s: *mut zend_string = php_trim(
                    trim_str,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    0 as size_t,
                    3 as ::core::ffi::c_int,
                );
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                zend_string_release_ex(
                    trim_str as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                member = &raw mut tmp_zv;
            }
            if (*(*member).value.str_0).len == 0 {
                zend_value_error(
                    b"Cannot create %s with an empty name\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if access_mode as ::core::ffi::c_uint
                        == SXE_ACCESS_ATTRIBS as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        b"attribute\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"element\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                if member == &raw mut tmp_zv {
                    zval_ptr_dtor_str(&raw mut tmp_zv);
                }
                return &raw mut executor_globals.error_zval;
            }
            current_block_30 = 9853141518545631134;
        }
    }
    match current_block_30 {
        1749766547355696898 => {
            access_mode = SXE_ACCESS_ELEMENTS;
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        access_mode = SXE_ACCESS_ATTRIBS;
        attr = php_sxe_get_first_node_non_destructive(sxe, node) as xmlAttrPtr;
        test = ((*sxe).iter.name != NULL_0 as *mut zend_string) as ::core::ffi::c_int;
    } else if (*sxe).iter.type_0 as ::core::ffi::c_uint
        != SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        mynode = node;
        node = php_sxe_get_first_node_non_destructive(sxe, node);
        attr = (if php_zend_type_core::ptr_is_present(node.is_null()) {
            (*node).properties
        } else {
            ::core::ptr::null_mut::<_xmlAttr>()
        }) as xmlAttrPtr;
        test = 0 as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_absent(member.is_null()) && php_zend_type_core::ptr_is_present(node.is_null()) && php_zend_type_core::ptr_is_present((*node).parent.is_null())
            && (*(*node).parent).type_0 as ::core::ffi::c_uint
                == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            zend_value_error(
                b"Cannot append to an attribute list\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return &raw mut executor_globals.error_zval;
        }
        if access_mode as ::core::ffi::c_uint
            == SXE_ACCESS_ATTRIBS as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::ptr_is_absent(node.is_null())
            && (*sxe).iter.type_0 as ::core::ffi::c_uint
                == SXE_ITER_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            node = xmlNewChild(
                mynode,
                (*mynode).ns as xmlNsPtr,
                &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                    as *mut xmlChar,
                ::core::ptr::null::<xmlChar>(),
            );
            attr = (*node).properties as xmlAttrPtr;
        }
    }
    mynode = node;
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        let mut current_block_69: u64;
        match zval_get_type(value) as ::core::ffi::c_int {
            IS_LONG | IS_FALSE | IS_TRUE | IS_DOUBLE | IS_NULL | IS_STRING => {
                value_str = zval_get_string(value as *mut zval);
                current_block_69 = 4216521074440650966;
            }
            IS_OBJECT => {
                if (*(*value).value.obj).ce == ce_SimpleXMLElement {
                    let mut zval_copy: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut rv: zend_result = sxe_object_cast_ex(
                        (*value).value.obj as *mut zend_object,
                        &raw mut zval_copy,
                        IS_STRING,
                    );
                    ({
                        let mut __x: zend_result = rv as zend_result;
                    });
                    value_str = zval_copy.value.str_0 as *mut zend_string;
                    current_block_69 = 4216521074440650966;
                } else {
                    current_block_69 = 11495180054361021;
                }
            }
            _ => {
                current_block_69 = 11495180054361021;
            }
        }
        match current_block_69 {
            4216521074440650966 => {}
            _ => {
                if member == &raw mut tmp_zv {
                    zval_ptr_dtor_str(&raw mut tmp_zv);
                }
                zend_type_error(
                    b"It's not possible to assign a complex type to %s, %s given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    if access_mode as ::core::ffi::c_uint
                        == SXE_ACCESS_ATTRIBS as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        b"attributes\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"properties\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    zend_zval_value_name(value),
                );
                return &raw mut executor_globals.error_zval;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        php_libxml_invalidate_node_list_cache_from_doc((*node).doc as xmlDocPtr);
        if access_mode as ::core::ffi::c_uint
            == SXE_ACCESS_ATTRIBS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if zval_get_type(member) as ::core::ffi::c_int == IS_LONG {
                while php_zend_type_core::ptr_is_present(attr.is_null()) && nodendx as zend_long <= (*member).value.lval {
                    if (php_zend_type_core::value_is_zero(test)
                        || xmlStrEqual(
                            (*attr).name,
                            &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                                as *mut xmlChar,
                        ) != 0)
                        && match_ns(
                            attr as xmlNodePtr,
                            (*sxe).iter.nsprefix,
                            (*sxe).iter.isprefix,
                        ) != 0
                    {
                        if nodendx as zend_long == (*member).value.lval {
                            is_attr = 1 as ::core::ffi::c_int;
                            counter += 1;
                            break;
                        } else {
                            nodendx += 1;
                        }
                    }
                    attr = (*attr).next as xmlAttrPtr;
                }
            } else {
                while php_zend_type_core::ptr_is_present(attr.is_null()) {
                    if (php_zend_type_core::value_is_zero(test)
                        || xmlStrEqual(
                            (*attr).name,
                            &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                                as *mut xmlChar,
                        ) != 0)
                        && xmlStrEqual(
                            (*attr).name,
                            &raw mut (*(*member).value.str_0).val
                                as *mut ::core::ffi::c_char as *mut xmlChar,
                        ) != 0
                        && match_ns(
                            attr as xmlNodePtr,
                            (*sxe).iter.nsprefix,
                            (*sxe).iter.isprefix,
                        ) != 0
                    {
                        is_attr = 1 as ::core::ffi::c_int;
                        counter += 1;
                        break;
                    } else {
                        attr = (*attr).next as xmlAttrPtr;
                    }
                }
            }
            current_block = 900943123863005455;
        } else if php_zend_type_core::ptr_is_absent(member.is_null())
            || zval_get_type(member) as ::core::ffi::c_int == IS_LONG
        {
            if (*node).type_0 as ::core::ffi::c_uint
                == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Cannot create duplicate attribute\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                value = &raw mut executor_globals.error_zval;
                current_block = 13043983697957787696;
            } else if (*sxe).iter.type_0 as ::core::ffi::c_uint
                == SXE_ITER_NONE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if php_zend_type_core::ptr_is_present(member.is_null()) && php_zend_type_core::value_is_nonzero((*member).value.lval) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Cannot add element %s number %ld when only 0 such elements exist\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*mynode).name,
                        (*member).value.lval,
                    );
                    value = &raw mut executor_globals.error_zval;
                    current_block = 13043983697957787696;
                } else {
                    newnode = node;
                    counter += 1;
                    current_block = 900943123863005455;
                }
            } else {
                if php_zend_type_core::ptr_is_present(member.is_null()) {
                    newnode = sxe_get_element_by_offset(
                        sxe,
                        (*member).value.lval,
                        node,
                        &raw mut cnt,
                    );
                    if php_zend_type_core::ptr_is_present(newnode.is_null()) {
                        counter += 1;
                    }
                }
                current_block = 900943123863005455;
            }
        } else {
            node = (*node).children as xmlNodePtr;
            while php_zend_type_core::ptr_is_present(node.is_null()) {
                if !((*node).type_0 as ::core::ffi::c_uint
                    == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
                {
                    if xmlStrEqual(
                        (*node).name,
                        &raw mut (*(*member).value.str_0).val as *mut ::core::ffi::c_char
                            as *mut xmlChar,
                    ) != 0
                        && match_ns(node, (*sxe).iter.nsprefix, (*sxe).iter.isprefix)
                            != 0
                    {
                        newnode = node;
                        counter += 1;
                    }
                }
                node = (*node).next as xmlNodePtr;
            }
            current_block = 900943123863005455;
        }
        match current_block {
            13043983697957787696 => {}
            _ => {
                if counter == 1 as ::core::ffi::c_int {
                    if php_zend_type_core::value_is_nonzero(is_attr) {
                        newnode = attr as xmlNodePtr;
                    }
                    if php_zend_type_core::ptr_is_present(value_str.is_null()) {
                        loop {
                            tempnode = (*newnode).children as xmlNodePtr;
                            if php_zend_type_core::ptr_is_absent(tempnode.is_null()) {
                                break;
                            }
                            sxe_unlink_node(tempnode);
                        }
                        change_node_zval(newnode, value_str);
                    }
                } else if counter > 1 as ::core::ffi::c_int {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Cannot assign to an array of nodes (duplicate subnodes or attr detected)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    value = &raw mut executor_globals.error_zval;
                } else if access_mode as ::core::ffi::c_uint
                    == SXE_ACCESS_ELEMENTS as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if php_zend_type_core::ptr_is_absent(node.is_null()) {
                        if php_zend_type_core::ptr_is_absent(member.is_null())
                            || zval_get_type(member) as ::core::ffi::c_int == IS_LONG
                        {
                            newnode = xmlNewTextChild(
                                (*mynode).parent as xmlNodePtr,
                                (*mynode).ns as xmlNsPtr,
                                (*mynode).name,
                                if php_zend_type_core::ptr_is_present(value_str.is_null()) {
                                    &raw mut (*value_str).val as *mut ::core::ffi::c_char
                                        as *mut xmlChar
                                } else {
                                    ::core::ptr::null_mut::<xmlChar>()
                                },
                            );
                        } else {
                            newnode = xmlNewTextChild(
                                mynode,
                                ::core::ptr::null_mut::<xmlNs>(),
                                &raw mut (*(*member).value.str_0).val
                                    as *mut ::core::ffi::c_char as *mut xmlChar,
                                if php_zend_type_core::ptr_is_present(value_str.is_null()) {
                                    &raw mut (*value_str).val as *mut ::core::ffi::c_char
                                        as *mut xmlChar
                                } else {
                                    ::core::ptr::null_mut::<xmlChar>()
                                },
                            );
                        }
                    } else if php_zend_type_core::ptr_is_absent(member.is_null())
                        || zval_get_type(member) as ::core::ffi::c_int == IS_LONG
                    {
                        if php_zend_type_core::ptr_is_present(member.is_null())
                            && (php_zend_type_core::value_is_negative((*member).value.lval)
                                || cnt < (*member).value.lval)
                        {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Cannot add element %s number %ld when only %ld such elements exist\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*mynode).name,
                                (*member).value.lval,
                                cnt,
                            );
                        }
                        if php_zend_type_core::ptr_is_present(member.is_null()) && php_zend_type_core::value_is_negative((*member).value.lval) {
                            value = &raw mut executor_globals.error_zval;
                        } else {
                            newnode = xmlNewTextChild(
                                (*mynode).parent as xmlNodePtr,
                                (*mynode).ns as xmlNsPtr,
                                (*mynode).name,
                                if php_zend_type_core::ptr_is_present(value_str.is_null()) {
                                    &raw mut (*value_str).val as *mut ::core::ffi::c_char
                                        as *mut xmlChar
                                } else {
                                    ::core::ptr::null_mut::<xmlChar>()
                                },
                            );
                        }
                    }
                } else if zval_get_type(member) as ::core::ffi::c_int == IS_LONG {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Cannot change attribute number %ld when only %d attributes exist\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*member).value.lval,
                        nodendx,
                    );
                } else {
                    newnode = xmlNewProp(
                        node,
                        &raw mut (*(*member).value.str_0).val as *mut ::core::ffi::c_char
                            as *mut xmlChar,
                        if php_zend_type_core::ptr_is_present(value_str.is_null()) {
                            &raw mut (*value_str).val as *mut ::core::ffi::c_char
                                as *mut xmlChar
                        } else {
                            ::core::ptr::null_mut::<xmlChar>()
                        },
                    ) as xmlNodePtr;
                }
            }
        }
    }
    if member == &raw mut tmp_zv {
        zval_ptr_dtor_str(&raw mut tmp_zv);
    }
    if php_zend_type_core::ptr_is_present(pnewnode.is_null()) {
        *pnewnode = newnode;
    }
    if php_zend_type_core::ptr_is_present(value_str.is_null()) {
        zend_string_release(value_str as *mut zend_string);
    }
    return value;
}
unsafe extern "C" fn sxe_property_write(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut value: *mut zval,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut member: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut member;
    let mut __s: *mut zend_string = name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let mut retval: *mut zval = sxe_prop_dim_write(
        object,
        &raw mut member,
        value,
        SXE_ACCESS_ELEMENTS,
        ::core::ptr::null_mut::<xmlNodePtr>(),
    );
    return if retval == &raw mut executor_globals.error_zval {
        &raw mut executor_globals.uninitialized_zval
    } else {
        retval
    };
}
unsafe extern "C" fn sxe_dimension_write(
    mut object: *mut zend_object,
    mut offset: *mut zval,
    mut value: *mut zval,
) {
    sxe_prop_dim_write(
        object,
        offset,
        value,
        SXE_ACCESS_ATTRIBS,
        ::core::ptr::null_mut::<xmlNodePtr>(),
    );
}
unsafe extern "C" fn sxe_property_get_adr(
    mut object: *mut zend_object,
    mut zname: *mut zend_string,
    mut fetch_type: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut type_0: SXE_ITER = SXE_ITER_NONE;
    let mut member: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if php_zend_type_core::ptr_is_present(cache_slot.is_null()) {
        let ref mut fresh0 = *cache_slot.offset(2 as ::core::ffi::c_int as isize);
        *fresh0 = NULL_0;
        let ref mut fresh1 = *cache_slot.offset(1 as ::core::ffi::c_int as isize);
        *fresh1 = *fresh0;
        let ref mut fresh2 = *cache_slot.offset(0 as ::core::ffi::c_int as isize);
        *fresh2 = *fresh1;
    }
    sxe = php_sxe_fetch_object(object);
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return &raw mut executor_globals.error_zval;
    }
    name = &raw mut (*zname).val as *mut ::core::ffi::c_char;
    node = sxe_get_element_by_name(sxe, node, name, &raw mut type_0);
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        return ::core::ptr::null_mut::<zval>();
    }
    let mut __z: *mut zval = &raw mut member;
    let mut __s: *mut zend_string = zname;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    if sxe_prop_dim_write(
        object,
        &raw mut member,
        ::core::ptr::null_mut::<zval>(),
        SXE_ACCESS_ELEMENTS,
        &raw mut node,
    ) == &raw mut executor_globals.error_zval
    {
        return &raw mut executor_globals.error_zval;
    }
    type_0 = SXE_ITER_NONE;
    node_as_zval(
        sxe,
        node,
        &raw mut ret,
        type_0,
        ::core::ptr::null_mut::<zend_string>(),
        (*sxe).iter.nsprefix,
        (*sxe).iter.isprefix,
    );
    if !(zval_get_type(&raw mut (*sxe).tmp) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*sxe).tmp);
    }
    let mut _z1: *mut zval = &raw mut (*sxe).tmp;
    let mut _z2: *const zval = &raw mut ret;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    return &raw mut (*sxe).tmp;
}
unsafe extern "C" fn sxe_prop_dim_exists(
    mut object: *mut zend_object,
    mut member: *mut zval,
    mut check_empty: ::core::ffi::c_int,
    mut access_mode: sxe_access_mode,
) -> ::core::ffi::c_int {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut exists: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut test: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tmp_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if zval_get_type(member) as ::core::ffi::c_int != IS_STRING
        && zval_get_type(member) as ::core::ffi::c_int != IS_LONG
    {
        let mut str: *mut zend_string = zval_try_get_string_func(member as *mut zval);
        if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return 0 as ::core::ffi::c_int;
        }
        let mut __z: *mut zval = &raw mut tmp_zv;
        let mut __s: *mut zend_string = str;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        member = &raw mut tmp_zv;
    }
    sxe = php_sxe_fetch_object(object);
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if zval_get_type(member) as ::core::ffi::c_int == IS_LONG {
        if (*sxe).iter.type_0 as ::core::ffi::c_uint
            != SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            access_mode = SXE_ACCESS_ELEMENTS;
            if (*sxe).iter.type_0 as ::core::ffi::c_uint
                == SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                node = php_sxe_get_first_node_non_destructive(sxe, node);
            }
        }
    }
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        access_mode = SXE_ACCESS_ATTRIBS;
        node = php_sxe_get_first_node_non_destructive(sxe, node);
        attr = node as xmlAttrPtr;
        test = ((*sxe).iter.name != NULL_0 as *mut zend_string) as ::core::ffi::c_int;
    } else if (*sxe).iter.type_0 as ::core::ffi::c_uint
        != SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        node = php_sxe_get_first_node_non_destructive(sxe, node);
        attr = (if php_zend_type_core::ptr_is_present(node.is_null()) {
            (*node).properties
        } else {
            ::core::ptr::null_mut::<_xmlAttr>()
        }) as xmlAttrPtr;
        test = 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        if access_mode as ::core::ffi::c_uint
            == SXE_ACCESS_ATTRIBS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if zval_get_type(member) as ::core::ffi::c_int == IS_LONG {
                let mut nodendx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                while php_zend_type_core::ptr_is_present(attr.is_null()) && nodendx as zend_long <= (*member).value.lval {
                    if (php_zend_type_core::value_is_zero(test)
                        || xmlStrEqual(
                            (*attr).name,
                            &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                                as *mut xmlChar,
                        ) != 0)
                        && match_ns(
                            attr as xmlNodePtr,
                            (*sxe).iter.nsprefix,
                            (*sxe).iter.isprefix,
                        ) != 0
                    {
                        if nodendx as zend_long == (*member).value.lval {
                            exists = 1 as ::core::ffi::c_int;
                            break;
                        } else {
                            nodendx += 1;
                        }
                    }
                    attr = (*attr).next as xmlAttrPtr;
                }
            } else {
                while php_zend_type_core::ptr_is_present(attr.is_null()) {
                    if (php_zend_type_core::value_is_zero(test)
                        || xmlStrEqual(
                            (*attr).name,
                            &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                                as *mut xmlChar,
                        ) != 0)
                        && xmlStrEqual(
                            (*attr).name,
                            &raw mut (*(*member).value.str_0).val
                                as *mut ::core::ffi::c_char as *mut xmlChar,
                        ) != 0
                        && match_ns(
                            attr as xmlNodePtr,
                            (*sxe).iter.nsprefix,
                            (*sxe).iter.isprefix,
                        ) != 0
                    {
                        exists = 1 as ::core::ffi::c_int;
                        break;
                    } else {
                        attr = (*attr).next as xmlAttrPtr;
                    }
                }
            }
            if php_zend_type_core::value_is_nonzero(exists) && check_empty == 1 as ::core::ffi::c_int
                && (php_zend_type_core::ptr_is_absent((*attr).children.is_null()) || (*(*attr).children).content.is_null()
                    || *(*(*attr).children)
                        .content
                        .offset(0 as ::core::ffi::c_int as isize) == 0
                    || xmlStrEqual(
                        (*(*attr).children).content,
                        b"0\0" as *const u8 as *const ::core::ffi::c_char
                            as *const xmlChar,
                    ) != 0)
            {
                exists = 0 as ::core::ffi::c_int;
            }
        } else {
            if zval_get_type(member) as ::core::ffi::c_int == IS_LONG {
                if (*sxe).iter.type_0 as ::core::ffi::c_uint
                    == SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    node = php_sxe_get_first_node_non_destructive(sxe, node);
                }
                node = sxe_get_element_by_offset(
                    sxe,
                    (*member).value.lval,
                    node,
                    ::core::ptr::null_mut::<zend_long>(),
                );
            } else {
                node = sxe_find_element_by_name(
                    sxe,
                    (*node).children as xmlNodePtr,
                    (*member).value.str_0,
                );
            }
            if php_zend_type_core::ptr_is_present(node.is_null()) {
                exists = 1 as ::core::ffi::c_int;
                if check_empty == 1 as ::core::ffi::c_int
                    && (php_zend_type_core::ptr_is_absent((*node).children.is_null())
                        || (*(*node).children).type_0 as ::core::ffi::c_uint
                            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                            && (*(*node).children).next.is_null()
                            && ((*(*node).children).content.is_null()
                                || *(*(*node).children)
                                    .content
                                    .offset(0 as ::core::ffi::c_int as isize) == 0
                                || xmlStrEqual(
                                    (*(*node).children).content,
                                    b"0\0" as *const u8 as *const ::core::ffi::c_char
                                        as *const xmlChar,
                                ) != 0))
                {
                    exists = 0 as ::core::ffi::c_int;
                }
            }
        }
    }
    if member == &raw mut tmp_zv {
        zval_ptr_dtor_str(&raw mut tmp_zv);
    }
    return exists;
}
unsafe extern "C" fn sxe_property_exists(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut check_empty: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut member: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut member;
    let mut __s: *mut zend_string = name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    return sxe_prop_dim_exists(
        object,
        &raw mut member,
        check_empty,
        SXE_ACCESS_ELEMENTS,
    );
}
unsafe extern "C" fn sxe_dimension_exists(
    mut object: *mut zend_object,
    mut member: *mut zval,
    mut check_empty: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return sxe_prop_dim_exists(object, member, check_empty, SXE_ACCESS_ATTRIBS);
}
unsafe extern "C" fn sxe_prop_dim_delete(
    mut object: *mut zend_object,
    mut member: *mut zval,
    mut access_mode: sxe_access_mode,
) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut nnext: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut anext: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut tmp_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut test: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if zval_get_type(member) as ::core::ffi::c_int != IS_STRING
        && zval_get_type(member) as ::core::ffi::c_int != IS_LONG
    {
        let mut str: *mut zend_string = zval_try_get_string_func(member as *mut zval);
        if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return;
        }
        let mut __z: *mut zval = &raw mut tmp_zv;
        let mut __s: *mut zend_string = str;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        member = &raw mut tmp_zv;
    }
    sxe = php_sxe_fetch_object(object);
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if zval_get_type(member) as ::core::ffi::c_int == IS_LONG {
        if (*sxe).iter.type_0 as ::core::ffi::c_uint
            != SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            access_mode = SXE_ACCESS_ELEMENTS;
            if (*sxe).iter.type_0 as ::core::ffi::c_uint
                == SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                node = php_sxe_get_first_node_non_destructive(sxe, node);
            }
        }
    }
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        access_mode = SXE_ACCESS_ATTRIBS;
        node = php_sxe_get_first_node_non_destructive(sxe, node);
        attr = node as xmlAttrPtr;
        test = ((*sxe).iter.name != NULL_0 as *mut zend_string) as ::core::ffi::c_int;
    } else if (*sxe).iter.type_0 as ::core::ffi::c_uint
        != SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        node = php_sxe_get_first_node_non_destructive(sxe, node);
        attr = (if php_zend_type_core::ptr_is_present(node.is_null()) {
            (*node).properties
        } else {
            ::core::ptr::null_mut::<_xmlAttr>()
        }) as xmlAttrPtr;
        test = 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        php_libxml_invalidate_node_list_cache_from_doc((*node).doc as xmlDocPtr);
        if access_mode as ::core::ffi::c_uint
            == SXE_ACCESS_ATTRIBS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if zval_get_type(member) as ::core::ffi::c_int == IS_LONG {
                let mut nodendx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                while php_zend_type_core::ptr_is_present(attr.is_null()) && nodendx as zend_long <= (*member).value.lval {
                    if (php_zend_type_core::value_is_zero(test)
                        || xmlStrEqual(
                            (*attr).name,
                            &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                                as *mut xmlChar,
                        ) != 0)
                        && match_ns(
                            attr as xmlNodePtr,
                            (*sxe).iter.nsprefix,
                            (*sxe).iter.isprefix,
                        ) != 0
                    {
                        if nodendx as zend_long == (*member).value.lval {
                            sxe_unlink_node(attr as xmlNodePtr);
                            break;
                        } else {
                            nodendx += 1;
                        }
                    }
                    attr = (*attr).next as xmlAttrPtr;
                }
            } else {
                while php_zend_type_core::ptr_is_present(attr.is_null()) {
                    anext = (*attr).next as xmlAttrPtr;
                    if (php_zend_type_core::value_is_zero(test)
                        || xmlStrEqual(
                            (*attr).name,
                            &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                                as *mut xmlChar,
                        ) != 0)
                        && xmlStrEqual(
                            (*attr).name,
                            &raw mut (*(*member).value.str_0).val
                                as *mut ::core::ffi::c_char as *mut xmlChar,
                        ) != 0
                        && match_ns(
                            attr as xmlNodePtr,
                            (*sxe).iter.nsprefix,
                            (*sxe).iter.isprefix,
                        ) != 0
                    {
                        sxe_unlink_node(attr as xmlNodePtr);
                        break;
                    } else {
                        attr = anext;
                    }
                }
            }
        } else if zval_get_type(member) as ::core::ffi::c_int == IS_LONG {
            if (*sxe).iter.type_0 as ::core::ffi::c_uint
                == SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                node = php_sxe_get_first_node_non_destructive(sxe, node);
            }
            node = sxe_get_element_by_offset(
                sxe,
                (*member).value.lval,
                node,
                ::core::ptr::null_mut::<zend_long>(),
            );
            if php_zend_type_core::ptr_is_present(node.is_null()) {
                sxe_unlink_node(node);
            }
        } else {
            node = (*node).children as xmlNodePtr;
            while php_zend_type_core::ptr_is_present(node.is_null()) {
                nnext = (*node).next as xmlNodePtr;
                if !((*node).type_0 as ::core::ffi::c_uint
                    == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint)
                {
                    if xmlStrEqual(
                        (*node).name,
                        &raw mut (*(*member).value.str_0).val as *mut ::core::ffi::c_char
                            as *mut xmlChar,
                    ) != 0
                        && match_ns(node, (*sxe).iter.nsprefix, (*sxe).iter.isprefix)
                            != 0
                    {
                        sxe_unlink_node(node);
                    }
                }
                node = nnext;
            }
        }
    }
    if member == &raw mut tmp_zv {
        zval_ptr_dtor_str(&raw mut tmp_zv);
    }
}
unsafe extern "C" fn sxe_property_delete(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) {
    let mut member: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut member;
    let mut __s: *mut zend_string = name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    sxe_prop_dim_delete(object, &raw mut member, SXE_ACCESS_ELEMENTS);
}
unsafe extern "C" fn sxe_dimension_delete(
    mut object: *mut zend_object,
    mut offset: *mut zval,
) {
    sxe_prop_dim_delete(object, offset, SXE_ACCESS_ATTRIBS);
}
#[inline]
unsafe extern "C" fn sxe_xmlNodeListGetString(
    mut doc: xmlDocPtr,
    mut list: xmlNodePtr,
    mut inLine: ::core::ffi::c_int,
) -> *mut zend_string {
    let mut tmp: *mut xmlChar = xmlNodeListGetString(
        doc,
        list as *const xmlNode,
        inLine,
    );
    let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
        res = zend_string_finit(
            tmp as *mut ::core::ffi::c_char,
            strlen(tmp as *mut ::core::ffi::c_char),
            false_0 != 0,
            true_0 != 0,
        ) as *mut zend_string;
        xmlFree.expect("non-null function pointer")(tmp as *mut ::core::ffi::c_void);
    } else {
        res = zend_empty_string as *mut zend_string;
    }
    return res;
}
unsafe extern "C" fn get_base_node_value(
    mut sxe_ref: *mut php_sxe_object,
    mut node: xmlNodePtr,
    mut value: *mut zval,
    mut nsprefix: *mut zend_string,
    mut isprefix: ::core::ffi::c_int,
) -> bool {
    let mut subnode: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    if php_zend_type_core::ptr_is_present((*node).children.is_null())
        && (*(*node).children).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && xmlIsBlankNode((*node).children) == 0
    {
        let mut str: *mut zend_string = sxe_xmlNodeListGetString(
            (*node).doc as xmlDocPtr,
            (*node).children as xmlNodePtr,
            1 as ::core::ffi::c_int,
        );
        if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return false_0 != 0;
        }
        let mut __z: *mut zval = value;
        let mut __s: *mut zend_string = str;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    } else {
        subnode = php_sxe_object_new(
            (*sxe_ref).zo.ce as *mut zend_class_entry,
            (*sxe_ref).fptr_count,
        );
        (*subnode).document = (*sxe_ref).document;
        (*(*subnode).document).refcount = (*(*subnode).document)
            .refcount
            .wrapping_add(1);
        if php_zend_type_core::ptr_is_present(nsprefix.is_null())
            && *(&raw mut (*nsprefix).val as *mut ::core::ffi::c_char)
                as ::core::ffi::c_int != 0
        {
            (*subnode).iter.nsprefix = zend_string_copy(nsprefix as *mut zend_string)
                as *mut zend_string;
            (*subnode).iter.isprefix = isprefix;
        }
        php_libxml_increment_node_ptr(
            subnode as *mut php_libxml_node_object,
            node,
            NULL_0,
        );
        let mut __z_0: *mut zval = value;
        (*__z_0).value.obj = &raw mut (*subnode).zo as *mut zend_object;
        (*__z_0).u1.type_info = IS_OBJECT_EX as uint32_t;
    }
    return true_0 != 0;
}
unsafe extern "C" fn sxe_properties_add(
    mut rv: *mut HashTable,
    mut name: *mut ::core::ffi::c_char,
    mut namelen: ::core::ffi::c_int,
    mut value: *mut zval,
) {
    let mut key: *mut zend_string = zend_string_init(
        name,
        namelen as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut data_ptr: *mut zval = zend_hash_lookup(rv, key as *mut zend_string)
        as *mut zval;
    if !(zval_get_type(data_ptr) as ::core::ffi::c_int == IS_NULL) {
        if zval_get_type(data_ptr) as ::core::ffi::c_int == IS_ARRAY {
            zend_hash_next_index_insert_new(
                (*data_ptr).value.arr as *mut HashTable,
                value as *mut zval,
            );
        } else {
            let mut __arr: *mut zend_array = zend_new_pair(data_ptr, value)
                as *mut zend_array;
            let mut __z: *mut zval = data_ptr;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        }
    } else {
        let mut _z1: *mut zval = data_ptr;
        let mut _z2: *const zval = value;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    }
    zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
}
unsafe extern "C" fn sxe_prop_is_empty(
    mut object: *mut zend_object,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut test: ::core::ffi::c_int = 0;
    let mut is_empty: ::core::ffi::c_int = 0;
    let mut use_iter: bool = false_0 != 0;
    sxe = php_sxe_fetch_object(object);
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return 1 as ::core::ffi::c_int;
    }
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        node = php_sxe_get_first_node_non_destructive(sxe, node);
    }
    if php_zend_type_core::ptr_is_present(node.is_null())
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_ENTITY_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        attr = (*node).properties as xmlAttrPtr;
        test = (php_zend_type_core::ptr_is_present((*sxe).iter.name.is_null())
            && (*sxe).iter.type_0 as ::core::ffi::c_uint
                == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int;
        while php_zend_type_core::ptr_is_present(attr.is_null()) {
            if (php_zend_type_core::value_is_zero(test)
                || xmlStrEqual(
                    (*attr).name,
                    &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                        as *mut xmlChar,
                ) != 0)
                && match_ns(
                    attr as xmlNodePtr,
                    (*sxe).iter.nsprefix,
                    (*sxe).iter.isprefix,
                ) != 0
            {
                return 0 as ::core::ffi::c_int;
            }
            attr = (*attr).next as xmlAttrPtr;
        }
    }
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    node = php_sxe_get_first_node_non_destructive(sxe, node);
    is_empty = 1 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(node.is_null())
        && (*sxe).iter.type_0 as ::core::ffi::c_uint
            != SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return 0 as ::core::ffi::c_int
        } else if (*sxe).iter.type_0 as ::core::ffi::c_uint
            != SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if (*sxe).iter.type_0 as ::core::ffi::c_uint
                == SXE_ITER_NONE as ::core::ffi::c_int as ::core::ffi::c_uint
                || php_zend_type_core::ptr_is_absent((*node).children.is_null()) || php_zend_type_core::ptr_is_absent((*node).parent.is_null())
                || !(*(*node).children).next.is_null()
                || !(*(*node).children).children.is_null()
                || (*(*node).parent).children == (*(*node).parent).last
            {
                node = (*node).children as xmlNodePtr;
            } else {
                node = php_sxe_reset_iterator_no_clear_iter_data(
                    sxe,
                    0 as ::core::ffi::c_int,
                );
                use_iter = true_0 != 0;
            }
        }
        while php_zend_type_core::ptr_is_present(node.is_null()) {
            if php_zend_type_core::ptr_is_present((*node).children.is_null()) || php_zend_type_core::ptr_is_present((*node).prev.is_null())
                || php_zend_type_core::ptr_is_present((*node).next.is_null())
            {
                if (*node).type_0 as ::core::ffi::c_uint
                    == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    current_block = 342537090007496988;
                } else {
                    current_block = 12381812505308290051;
                }
            } else if (*node).type_0 as ::core::ffi::c_uint
                == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut cur: *const xmlChar = (*node).content;
                if php_zend_type_core::value_is_nonzero(*cur as ::core::ffi::c_int) {
                    is_empty = 0 as ::core::ffi::c_int;
                    break;
                } else {
                    current_block = 342537090007496988;
                }
            } else {
                current_block = 12381812505308290051;
            }
            match current_block {
                12381812505308290051 => {
                    if !((*node).type_0 as ::core::ffi::c_uint
                        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                        && match_ns(node, (*sxe).iter.nsprefix, (*sxe).iter.isprefix)
                            == 0)
                    {
                        if php_zend_type_core::ptr_is_present((*node).name.is_null()) {
                            is_empty = 0 as ::core::ffi::c_int;
                            break;
                        }
                    }
                }
                _ => {}
            }
            if use_iter {
                node = php_sxe_iterator_fetch(
                    sxe,
                    (*node).next as xmlNodePtr,
                    0 as ::core::ffi::c_int,
                );
            } else {
                node = (*node).next as xmlNodePtr;
            }
        }
    }
    return is_empty;
}
unsafe extern "C" fn sxe_get_prop_hash(
    mut object: *mut zend_object,
    mut is_debug: ::core::ffi::c_int,
) -> *mut HashTable {
    let mut current_block: u64;
    let mut value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zattr: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut rv: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut namelen: ::core::ffi::c_int = 0;
    let mut test: ::core::ffi::c_int = 0;
    let mut use_iter: bool = false_0 != 0;
    sxe = php_sxe_fetch_object(object);
    if php_zend_type_core::value_is_nonzero(is_debug) {
        rv = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
                _zend_new_array_0()
            } else {
                _zend_new_array(0 as uint32_t)
            }
        } else {
            _zend_new_array(0 as uint32_t)
        };
    } else if php_zend_type_core::ptr_is_present((*sxe).properties.is_null()) {
        zend_hash_clean((*sxe).properties);
        rv = (*sxe).properties;
    } else {
        rv = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
                _zend_new_array_0()
            } else {
                _zend_new_array(0 as uint32_t)
            }
        } else {
            _zend_new_array(0 as uint32_t)
        };
        (*sxe).properties = rv;
    }
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return rv;
    }
    if php_zend_type_core::value_is_nonzero(is_debug)
        || (*sxe).iter.type_0 as ::core::ffi::c_uint
            != SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*sxe).iter.type_0 as ::core::ffi::c_uint
            == SXE_ITER_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            node = php_sxe_get_first_node_non_destructive(sxe, node);
        }
        if php_zend_type_core::ptr_is_present(node.is_null())
            && (*node).type_0 as ::core::ffi::c_uint
                != XML_ENTITY_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            attr = (*node).properties as xmlAttrPtr;
            zattr.u1.type_info = IS_UNDEF as uint32_t;
            test = (php_zend_type_core::ptr_is_present((*sxe).iter.name.is_null())
                && (*sxe).iter.type_0 as ::core::ffi::c_uint
                    == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int;
            loop {
                if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                    current_block = 10150597327160359210;
                    break;
                }
                if (php_zend_type_core::value_is_zero(test)
                    || xmlStrEqual(
                        (*attr).name,
                        &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                            as *mut xmlChar,
                    ) != 0)
                    && match_ns(
                        attr as xmlNodePtr,
                        (*sxe).iter.nsprefix,
                        (*sxe).iter.isprefix,
                    ) != 0
                {
                    let mut str: *mut zend_string = sxe_xmlNodeListGetString(
                        (*(*sxe).document).ptr as xmlDocPtr,
                        (*attr).children as xmlNodePtr,
                        1 as ::core::ffi::c_int,
                    );
                    if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        current_block = 15853600605489509777;
                        break;
                    }
                    let mut __z: *mut zval = &raw mut value;
                    let mut __s: *mut zend_string = str;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                    {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
                    namelen = xmlStrlen((*attr).name);
                    if zval_get_type(&raw mut zattr) as ::core::ffi::c_int == IS_UNDEF {
                        let mut __arr: *mut zend_array = if 0 != 0 {
                            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                                _zend_new_array_0() as *mut zend_array
                            } else {
                                _zend_new_array(0 as uint32_t) as *mut zend_array
                            }
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        };
                        let mut __z_0: *mut zval = &raw mut zattr;
                        (*__z_0).value.arr = __arr as *mut zend_array;
                        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                        sxe_properties_add(
                            rv,
                            b"@attributes\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            &raw mut zattr,
                        );
                    }
                    add_assoc_zval_ex(
                        &raw mut zattr,
                        (*attr).name as *mut ::core::ffi::c_char,
                        namelen as size_t,
                        &raw mut value,
                    );
                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                            as ::core::ffi::c_uint) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 15853600605489509777;
                        break;
                    }
                }
                attr = (*attr).next as xmlAttrPtr;
            }
        } else {
            current_block = 10150597327160359210;
        }
    } else {
        current_block = 10150597327160359210;
    }
    match current_block {
        10150597327160359210 => {
            if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
                node = (*(*sxe).node).node;
            } else {
                node = ::core::ptr::null_mut::<xmlNode>();
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"SimpleXMLElement is not properly initialized\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            node = php_sxe_get_first_node_non_destructive(sxe, node);
            if php_zend_type_core::ptr_is_present(node.is_null())
                && (*sxe).iter.type_0 as ::core::ffi::c_uint
                    != SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if (*node).type_0 as ::core::ffi::c_uint
                    == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    let mut str_0: *mut zend_string = sxe_xmlNodeListGetString(
                        (*node).doc as xmlDocPtr,
                        (*node).children as xmlNodePtr,
                        1 as ::core::ffi::c_int,
                    );
                    if php_zend_type_core::ptr_is_absent(str_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block = 15853600605489509777;
                    } else {
                        let mut __z_1: *mut zval = &raw mut value;
                        let mut __s_0: *mut zend_string = str_0;
                        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
                        (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags(
                            (*__s_0).gc.u.type_info,
                        ), IS_STR_INTERNED as uint32_t)
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                        zend_hash_next_index_insert(rv, &raw mut value);
                        node = ::core::ptr::null_mut::<xmlNode>();
                        current_block = 129780949503461575;
                    }
                } else {
                    if (*sxe).iter.type_0 as ::core::ffi::c_uint
                        != SXE_ITER_CHILD as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        if (*sxe).iter.type_0 as ::core::ffi::c_uint
                            == SXE_ITER_NONE as ::core::ffi::c_int as ::core::ffi::c_uint
                            || php_zend_type_core::ptr_is_absent((*node).children.is_null()) || php_zend_type_core::ptr_is_absent((*node).parent.is_null())
                            || php_zend_type_core::ptr_is_absent((*node).next.is_null())
                            || !(*(*node).children).next.is_null()
                            || !(*(*node).children).children.is_null()
                            || (*(*node).parent).children == (*(*node).parent).last
                        {
                            node = (*node).children as xmlNodePtr;
                        } else {
                            node = php_sxe_reset_iterator_no_clear_iter_data(
                                sxe,
                                0 as ::core::ffi::c_int,
                            );
                            use_iter = true_0 != 0;
                        }
                    }
                    current_block = 129780949503461575;
                }
                match current_block {
                    15853600605489509777 => {}
                    _ => {
                        loop {
                            if php_zend_type_core::ptr_is_absent(node.is_null()) {
                                current_block = 9521147444787763968;
                                break;
                            }
                            if php_zend_type_core::ptr_is_present((*node).children.is_null()) || php_zend_type_core::ptr_is_present((*node).prev.is_null())
                                || php_zend_type_core::ptr_is_present((*node).next.is_null())
                                || xmlIsBlankNode(node as *const xmlNode) != 0
                            {
                                if (*node).type_0 as ::core::ffi::c_uint
                                    == XML_TEXT_NODE as ::core::ffi::c_int
                                        as ::core::ffi::c_uint
                                {
                                    current_block = 1479704878056681762;
                                } else {
                                    current_block = 15237655884915618618;
                                }
                            } else if (*node).type_0 as ::core::ffi::c_uint
                                == XML_TEXT_NODE as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                            {
                                let mut cur: *const xmlChar = (*node).content;
                                if php_zend_type_core::value_is_nonzero(*cur as ::core::ffi::c_int) {
                                    let mut str_1: *mut zend_string = sxe_xmlNodeListGetString(
                                        (*node).doc as xmlDocPtr,
                                        node,
                                        1 as ::core::ffi::c_int,
                                    );
                                    if php_zend_type_core::ptr_is_absent(str_1.is_null()) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block = 15853600605489509777;
                                        break;
                                    }
                                    let mut __z_2: *mut zval = &raw mut value;
                                    let mut __s_1: *mut zend_string = str_1;
                                    (*__z_2).value.str_0 = __s_1 as *mut zend_string;
                                    (*__z_2).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags(
                                        (*__s_1).gc.u.type_info,
                                    ), IS_STR_INTERNED as uint32_t)
                                    {
                                        IS_INTERNED_STRING_EX
                                    } else {
                                        IS_STRING_EX
                                    }) as uint32_t;
                                    zend_hash_next_index_insert(rv, &raw mut value);
                                    if (executor_globals.delayed_oom.state
                                        as ::core::ffi::c_uint
                                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block = 15853600605489509777;
                                        break;
                                    }
                                    current_block = 1479704878056681762;
                                } else {
                                    current_block = 1479704878056681762;
                                }
                            } else {
                                current_block = 15237655884915618618;
                            }
                            match current_block {
                                15237655884915618618 => {
                                    if !((*node).type_0 as ::core::ffi::c_uint
                                        == XML_ELEMENT_NODE as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                        && match_ns(
                                            node,
                                            (*sxe).iter.nsprefix,
                                            (*sxe).iter.isprefix,
                                        ) == 0)
                                    {
                                        name = (*node).name as *mut ::core::ffi::c_char;
                                        if php_zend_type_core::ptr_is_present(name.is_null()) {
                                            namelen = xmlStrlen((*node).name);
                                            if !get_base_node_value(
                                                sxe,
                                                node,
                                                &raw mut value,
                                                (*sxe).iter.nsprefix,
                                                (*sxe).iter.isprefix,
                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                            {
                                                current_block = 15853600605489509777;
                                                break;
                                            }
                                            if use_iter {
                                                zend_hash_next_index_insert(rv, &raw mut value);
                                            } else {
                                                sxe_properties_add(rv, name, namelen, &raw mut value);
                                            }
                                            if (executor_globals.delayed_oom.state
                                                as ::core::ffi::c_uint
                                                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                                    as ::core::ffi::c_uint) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block = 15853600605489509777;
                                                break;
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            }
                            if ((*node).type_0 as ::core::ffi::c_uint
                                == XML_ENTITY_DECL as ::core::ffi::c_int
                                    as ::core::ffi::c_uint) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block = 9521147444787763968;
                                break;
                            }
                            if use_iter {
                                node = php_sxe_iterator_fetch(
                                    sxe,
                                    (*node).next as xmlNodePtr,
                                    0 as ::core::ffi::c_int,
                                );
                            } else {
                                node = (*node).next as xmlNodePtr;
                            }
                        }
                    }
                }
            } else {
                current_block = 9521147444787763968;
            }
            match current_block {
                15853600605489509777 => {}
                _ => return rv,
            }
        }
        _ => {}
    }
    zend_hash_clean(rv);
    return rv;
}
unsafe extern "C" fn sxe_get_gc(
    mut object: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    sxe = php_sxe_fetch_object(object);
    *table = &raw mut (*sxe).tmp;
    *n = 1 as ::core::ffi::c_int;
    return (*sxe).properties;
}
unsafe extern "C" fn sxe_get_properties(mut object: *mut zend_object) -> *mut HashTable {
    return sxe_get_prop_hash(object, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement___debugInfo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut __arr: *mut zend_array = sxe_get_prop_hash(
        (*execute_data).This.value.obj as *mut zend_object,
        1 as ::core::ffi::c_int,
    ) as *mut zend_array;
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
}
unsafe extern "C" fn sxe_objects_compare(
    mut object1: *mut zval,
    mut object2: *mut zval,
) -> ::core::ffi::c_int {
    let mut sxe1: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut sxe2: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    if zval_get_type(object1) as ::core::ffi::c_int != IS_OBJECT
        || zval_get_type(object2) as ::core::ffi::c_int != IS_OBJECT
        || (*(*(*object1).value.obj).handlers).compare
            != (*(*(*object2).value.obj).handlers).compare
    {
        return zend_std_compare_objects(object1 as *mut zval, object2 as *mut zval);
    }
    sxe1 = php_sxe_fetch_object((*object1).value.obj as *mut zend_object);
    sxe2 = php_sxe_fetch_object((*object2).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_present((*sxe1).node.is_null()) && php_zend_type_core::ptr_is_present((*sxe2).node.is_null()) {
        if (*sxe1).node == (*sxe2).node {
            return 0 as ::core::ffi::c_int;
        }
        return ZEND_UNCOMPARABLE;
    }
    if php_zend_type_core::ptr_is_absent((*sxe1).node.is_null()) && php_zend_type_core::ptr_is_absent((*sxe2).node.is_null()) {
        if php_zend_type_core::ptr_is_present((*sxe1).document.is_null()) && php_zend_type_core::ptr_is_present((*sxe2).document.is_null())
            && (*(*sxe1).document).ptr == (*(*sxe2).document).ptr
        {
            return 0 as ::core::ffi::c_int;
        }
        return ZEND_UNCOMPARABLE;
    }
    return ZEND_UNCOMPARABLE;
}
unsafe extern "C" fn sxe_get_object_type_name(
    mut type_0: xmlXPathObjectType,
) -> *const ::core::ffi::c_char {
    match type_0 as ::core::ffi::c_uint {
        2 => return b"bool\0" as *const u8 as *const ::core::ffi::c_char,
        3 => return b"number\0" as *const u8 as *const ::core::ffi::c_char,
        4 => return b"string\0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"undefined\0" as *const u8 as *const ::core::ffi::c_char,
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_xpath(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut query_len: size_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut nsnbr: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ns: *mut xmlNsPtr = ::core::ptr::null_mut::<xmlNsPtr>();
    let mut retval: xmlXPathObjectPtr = ::core::ptr::null_mut::<xmlXPathObject>();
    let mut result: xmlNodeSetPtr = ::core::ptr::null_mut::<xmlNodeSet>();
    let mut nodeptr: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut query,
        &raw mut query_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    sxe = php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        nodeptr = (*(*sxe).node).node;
    } else {
        nodeptr = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    nodeptr = php_sxe_get_first_node_non_destructive(sxe, nodeptr);
    if php_zend_type_core::ptr_is_absent(nodeptr.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_absent((*sxe).xpath.is_null()) {
        (*sxe).xpath = xmlXPathNewContext((*(*sxe).document).ptr as xmlDocPtr);
    }
    (*(*sxe).xpath).node = nodeptr;
    ns = xmlGetNsList(
        (*(*sxe).document).ptr as xmlDocPtr as *const xmlDoc,
        nodeptr as *const xmlNode,
    );
    if php_zend_type_core::ptr_is_present(ns.is_null()) {
        while !(*ns.offset(nsnbr as isize)).is_null() {
            nsnbr += 1;
        }
    }
    (*(*sxe).xpath).namespaces = ns;
    (*(*sxe).xpath).nsNr = nsnbr;
    retval = xmlXPathEval(query as *mut xmlChar, (*sxe).xpath);
    if php_zend_type_core::ptr_is_present(ns.is_null()) {
        xmlFree.expect("non-null function pointer")(ns as *mut ::core::ffi::c_void);
        (*(*sxe).xpath).namespaces = ::core::ptr::null_mut::<xmlNsPtr>();
        (*(*sxe).xpath).nsNr = 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent(retval.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if ((*retval).type_0 as ::core::ffi::c_uint
        != XPATH_NODESET as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"XPath expression must return a node set, %s returned\0" as *const u8
                as *const ::core::ffi::c_char,
            sxe_get_object_type_name((*retval).type_0),
        );
        xmlXPathFreeObject(retval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    result = (*retval).nodesetval;
    if php_zend_type_core::ptr_is_present(result.is_null()) {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if (*result).nodeNr as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array((*result).nodeNr as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array((*result).nodeNr as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = return_value;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        if zend_hash_real_finit_packed(
            (*return_value).value.arr as *mut HashTable,
            true_0 != 0,
        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
        {
            current_block = 4022810667698781040;
        } else {
            i = 0 as ::core::ffi::c_int;
            loop {
                if !(i < (*result).nodeNr) {
                    current_block = 14298507163138330979;
                    break;
                }
                nodeptr = *(*result).nodeTab.offset(i as isize);
                if (*nodeptr).type_0 as ::core::ffi::c_uint
                    == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    || (*nodeptr).type_0 as ::core::ffi::c_uint
                        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    || (*nodeptr).type_0 as ::core::ffi::c_uint
                        == XML_ATTRIBUTE_NODE as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    || (*nodeptr).type_0 as ::core::ffi::c_uint
                        == XML_PI_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    || (*nodeptr).type_0 as ::core::ffi::c_uint
                        == XML_COMMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if (*nodeptr).type_0 as ::core::ffi::c_uint
                        == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        node_as_zval(
                            sxe,
                            (*nodeptr).parent as xmlNodePtr,
                            &raw mut value,
                            SXE_ITER_NONE,
                            ::core::ptr::null_mut::<zend_string>(),
                            ::core::ptr::null_mut::<zend_string>(),
                            0 as ::core::ffi::c_int,
                        );
                    } else if (*nodeptr).type_0 as ::core::ffi::c_uint
                        == XML_ATTRIBUTE_NODE as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        node_as_zval_str(
                            sxe,
                            (*nodeptr).parent as xmlNodePtr,
                            &raw mut value,
                            SXE_ITER_ATTRLIST,
                            (*nodeptr).name,
                            if php_zend_type_core::ptr_is_present((*nodeptr).ns.is_null()) {
                                (*(*nodeptr).ns).href as *mut xmlChar
                            } else {
                                ::core::ptr::null_mut::<xmlChar>()
                            },
                            0 as ::core::ffi::c_int,
                        );
                    } else {
                        node_as_zval(
                            sxe,
                            nodeptr,
                            &raw mut value,
                            SXE_ITER_NONE,
                            ::core::ptr::null_mut::<zend_string>(),
                            ::core::ptr::null_mut::<zend_string>(),
                            0 as ::core::ffi::c_int,
                        );
                    }
                    add_next_index_zval(return_value, &raw mut value);
                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                            as ::core::ffi::c_uint) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 4022810667698781040;
                        break;
                    }
                }
                i += 1;
            }
        }
        match current_block {
            14298507163138330979 => {}
            _ => {
                xmlXPathFreeObject(retval);
                zval_ptr_dtor(return_value as *mut zval);
                (*return_value).u1.type_info = IS_NULL as uint32_t;
                return;
            }
        }
    } else {
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.arr = &raw const zend_empty_array as *mut zend_array
            as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY as uint32_t;
    }
    xmlXPathFreeObject(retval);
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_registerXPathNamespace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut prefix_len: size_t = 0;
    let mut ns_uri_len: size_t = 0;
    let mut prefix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ns_uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut prefix,
        &raw mut prefix_len,
        &raw mut ns_uri,
        &raw mut ns_uri_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    sxe = php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*sxe).document.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*sxe).xpath.is_null()) {
        (*sxe).xpath = xmlXPathNewContext((*(*sxe).document).ptr as xmlDocPtr);
    }
    if xmlXPathRegisterNs((*sxe).xpath, prefix as *mut xmlChar, ns_uri as *mut xmlChar)
        != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_asXML(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|p!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut filename_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    sxe = php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    node = php_sxe_get_first_node_non_destructive(sxe, node);
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut doc: xmlDocPtr = (*(*sxe).document).ptr as xmlDocPtr;
    if php_zend_type_core::ptr_is_present(filename.is_null()) {
        let mut bytes: zend_long = 0;
        if php_zend_type_core::ptr_is_present((*node).parent.is_null())
            && XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                == (*(*node).parent).type_0 as ::core::ffi::c_uint
        {
            bytes = (*(*(*sxe).document).handlers)
                .dump_doc_to_file
                .expect(
                    "non-null function pointer",
                )(
                filename,
                doc,
                false_0 != 0,
                (*doc).encoding as *const ::core::ffi::c_char,
            );
        } else {
            bytes = (*(*(*sxe).document).handlers)
                .dump_node_to_file
                .expect(
                    "non-null function pointer",
                )(
                filename,
                doc,
                node,
                false_0 != 0,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
        }
        if bytes == -(1 as ::core::ffi::c_int) as zend_long {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
    }
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present((*node).parent.is_null())
        && XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            == (*(*node).parent).type_0 as ::core::ffi::c_uint
    {
        result = (*(*(*sxe).document).handlers)
            .dump_doc_to_str
            .expect(
                "non-null function pointer",
            )(
            doc,
            0 as ::core::ffi::c_int,
            (*doc).encoding as *const ::core::ffi::c_char,
        );
    } else {
        result = (*(*(*sxe).document).handlers)
            .dump_node_to_str
            .expect(
                "non-null function pointer",
            )(doc, node, false_0 != 0, (*doc).encoding as *const ::core::ffi::c_char);
    }
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = result;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        return;
    };
}
#[inline]
unsafe extern "C" fn sxe_add_namespace_name_raw(
    mut return_value: *mut zval,
    mut prefix: *const ::core::ffi::c_char,
    mut href: *const ::core::ffi::c_char,
) {
    let mut key: *mut zend_string = zend_string_init(
        prefix,
        strlen(prefix),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if !zend_hash_exists((*return_value).value.arr, key as *mut zend_string) {
        let mut _s: *const ::core::ffi::c_char = href;
        let mut __z: *mut zval = &raw mut zv;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        zend_hash_add_new(
            (*return_value).value.arr as *mut HashTable,
            key as *mut zend_string,
            &raw mut zv,
        );
    }
    zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
}
#[inline]
unsafe extern "C" fn sxe_add_namespace_name(
    mut return_value: *mut zval,
    mut ns: xmlNsPtr,
) {
    let mut prefix: *mut ::core::ffi::c_char = (if php_zend_type_core::ptr_is_present((*ns).prefix.is_null()) {
        (*ns).prefix as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    }) as *mut ::core::ffi::c_char;
    sxe_add_namespace_name_raw(
        return_value,
        prefix,
        (*ns).href as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn sxe_add_namespaces(
    mut sxe: *mut php_sxe_object,
    mut node: xmlNodePtr,
    mut recursive: bool,
    mut return_value: *mut zval,
) {
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_present((*node).ns.is_null()) {
        sxe_add_namespace_name(return_value, (*node).ns as xmlNsPtr);
    }
    attr = (*node).properties as xmlAttrPtr;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if php_zend_type_core::ptr_is_present((*attr).ns.is_null()) {
            sxe_add_namespace_name(return_value, (*attr).ns as xmlNsPtr);
        }
        attr = (*attr).next as xmlAttrPtr;
    }
    if recursive {
        node = (*node).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(node.is_null()) {
            if (*node).type_0 as ::core::ffi::c_uint
                == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                sxe_add_namespaces(sxe, node, recursive, return_value);
            }
            node = (*node).next as xmlNodePtr;
        }
    }
}
#[inline]
unsafe extern "C" fn sxe_object_free_iterxpath(mut sxe: *mut php_sxe_object) {
    if !(zval_get_type(&raw mut (*sxe).iter.data) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*sxe).iter.data);
        (*sxe).iter.data.u1.type_info = IS_UNDEF as uint32_t;
    }
    if php_zend_type_core::ptr_is_present((*sxe).iter.name.is_null()) {
        zend_string_release((*sxe).iter.name as *mut zend_string);
        (*sxe).iter.name = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present((*sxe).iter.nsprefix.is_null()) {
        zend_string_release((*sxe).iter.nsprefix as *mut zend_string);
        (*sxe).iter.nsprefix = ::core::ptr::null_mut::<zend_string>();
    }
    if !(zval_get_type(&raw mut (*sxe).tmp) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*sxe).tmp);
        (*sxe).tmp.u1.type_info = IS_UNDEF as uint32_t;
    }
    php_libxml_node_decrement_resource(sxe as *mut php_libxml_node_object);
    if php_zend_type_core::ptr_is_present((*sxe).xpath.is_null()) {
        xmlXPathFreeContext((*sxe).xpath);
        (*sxe).xpath = ::core::ptr::null_mut::<xmlXPathContext>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_getNamespaces(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut recursive: bool = 0 as ::core::ffi::c_int != 0;
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut recursive,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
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
    sxe = php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    node = php_sxe_get_first_node_non_destructive(sxe, node);
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            sxe_add_namespaces(sxe, node, recursive, return_value);
        } else if (*node).type_0 as ::core::ffi::c_uint
            == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::ptr_is_present((*node).ns.is_null())
        {
            sxe_add_namespace_name(return_value, (*node).ns as xmlNsPtr);
        }
    }
}
unsafe extern "C" fn sxe_add_registered_namespaces(
    mut sxe: *mut php_sxe_object,
    mut node: xmlNodePtr,
    mut recursive: bool,
    mut include_xmlns_attributes: bool,
    mut return_value: *mut zval,
) {
    let mut ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        ns = (*node).nsDef as xmlNsPtr;
        while php_zend_type_core::ptr_is_present(ns.is_null()) {
            sxe_add_namespace_name(return_value, ns);
            ns = (*ns).next as xmlNsPtr;
        }
        if include_xmlns_attributes {
            let mut attr: *const xmlAttr = (*node).properties;
            while php_zend_type_core::ptr_is_present(attr.is_null()) {
                if php_zend_type_core::ptr_is_present((*attr).ns.is_null())
                    && xmlStrEqual(
                        (*(*attr).ns).href,
                        b"http://www.w3.org/2000/xmlns/\0" as *const u8
                            as *const ::core::ffi::c_char as *const xmlChar,
                    ) != 0
                {
                    let mut prefix: *const ::core::ffi::c_char = if !(*(*attr).ns)
                        .prefix
                        .is_null()
                    {
                        (*attr).name as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    };
                    let mut should_free: bool = false;
                    let mut href: *mut xmlChar = php_libxml_attr_value(
                        attr,
                        &raw mut should_free,
                    );
                    sxe_add_namespace_name_raw(
                        return_value,
                        prefix,
                        href as *const ::core::ffi::c_char,
                    );
                    if should_free {
                        xmlFree
                            .expect(
                                "non-null function pointer",
                            )(href as *mut ::core::ffi::c_void);
                    }
                }
                attr = (*attr).next;
            }
        }
        if recursive {
            node = (*node).children as xmlNodePtr;
            while php_zend_type_core::ptr_is_present(node.is_null()) {
                sxe_add_registered_namespaces(
                    sxe,
                    node,
                    recursive,
                    include_xmlns_attributes,
                    return_value,
                );
                node = (*node).next as xmlNodePtr;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_getDocNamespaces(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut recursive: bool = 0 as ::core::ffi::c_int != 0;
    let mut from_root: bool = 1 as ::core::ffi::c_int != 0;
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|bb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut recursive,
        &raw mut from_root,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    sxe = php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if from_root {
        if php_zend_type_core::ptr_is_absent((*sxe).document.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"SimpleXMLElement is not properly initialized\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        node = xmlDocGetRootElement(
            (*(*sxe).document).ptr as xmlDocPtr as *const xmlDoc,
        );
    } else if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut include_xmlns_attributes: bool = (*(*sxe).document).class_type()
        as ::core::ffi::c_int == PHP_LIBXML_CLASS_MODERN as ::core::ffi::c_int;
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
    sxe_add_registered_namespaces(
        sxe,
        node,
        recursive,
        include_xmlns_attributes,
        return_value,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_children(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut nsprefix: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut isprefix: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|S!b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut nsprefix,
        &raw mut isprefix,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    sxe = php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    node = php_sxe_get_first_node_non_destructive(sxe, node);
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return;
    }
    node_as_zval(
        sxe,
        node,
        return_value,
        SXE_ITER_CHILD,
        ::core::ptr::null_mut::<zend_string>(),
        nsprefix,
        isprefix as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_getName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut namelen: ::core::ffi::c_int = 0;
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    sxe = php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    node = php_sxe_get_first_node_non_destructive(sxe, node);
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        namelen = xmlStrlen((*node).name);
        let mut str: *mut zend_string = zend_string_finit_fast(
            (*node).name as *const ::core::ffi::c_char,
            namelen as size_t,
            true_0 != 0,
        ) as *mut zend_string;
        if php_zend_type_core::ptr_is_absent(str.is_null()) {
            return;
        }
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = str;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        return;
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_attributes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut nsprefix: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut isprefix: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|S!b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut nsprefix,
        &raw mut isprefix,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    sxe = php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    node = php_sxe_get_first_node_non_destructive(sxe, node);
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        return;
    }
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    node_as_zval(
        sxe,
        node,
        return_value,
        SXE_ITER_ATTRLIST,
        ::core::ptr::null_mut::<zend_string>(),
        nsprefix,
        isprefix as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_addChild(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut qname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut nsuri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut qname_len: size_t = 0;
    let mut value_len: size_t = 0 as size_t;
    let mut nsuri_len: size_t = 0 as size_t;
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut newnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut localname: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut prefix: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut free_localname: bool = false_0 != 0;
    let mut retprefix: *const xmlChar = ::core::ptr::null::<xmlChar>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|s!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut qname,
        &raw mut qname_len,
        &raw mut value,
        &raw mut value_len,
        &raw mut nsuri,
        &raw mut nsuri_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(qname_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    sxe = php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot add element to attributes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    node = php_sxe_get_first_node_non_destructive(sxe, node);
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot add child. Parent is not a permanent member of the XML tree\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    php_libxml_invalidate_node_list_cache_from_doc((*node).doc as xmlDocPtr);
    localname = xmlSplitQName2(qname as *mut xmlChar, &raw mut prefix);
    if php_zend_type_core::ptr_is_absent(localname.is_null()) {
        localname = qname as *mut xmlChar;
    } else {
        free_localname = true_0 != 0;
    }
    newnode = xmlNewChild(
        node,
        ::core::ptr::null_mut::<xmlNs>(),
        localname,
        value as *mut xmlChar,
    );
    if php_zend_type_core::ptr_is_present(nsuri.is_null()) {
        if php_zend_type_core::value_is_zero(nsuri_len) {
            (*newnode).ns = ::core::ptr::null_mut::<xmlNs>();
            nsptr = xmlNewNs(newnode, nsuri as *mut xmlChar, prefix);
        } else {
            nsptr = xmlSearchNsByHref(
                (*node).doc as xmlDocPtr,
                node,
                nsuri as *mut xmlChar,
            );
            if php_zend_type_core::ptr_is_absent(nsptr.is_null()) {
                nsptr = xmlNewNs(newnode, nsuri as *mut xmlChar, prefix);
            }
            (*newnode).ns = nsptr as *mut xmlNs;
        }
    }
    if (php_zend_type_core::ptr_is_present(prefix.is_null()) || php_zend_type_core::ptr_is_present(nsuri.is_null())) && php_zend_type_core::ptr_is_present((*newnode).ns.is_null()) {
        retprefix = (*(*newnode).ns).prefix;
    }
    node_as_zval_str(
        sxe,
        newnode,
        return_value,
        SXE_ITER_NONE,
        localname,
        retprefix,
        1 as ::core::ffi::c_int,
    );
    if free_localname {
        xmlFree
            .expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(prefix.is_null()) {
        xmlFree.expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_addAttribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut qname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut nsuri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut qname_len: size_t = 0;
    let mut value_len: size_t = 0 as size_t;
    let mut nsuri_len: size_t = 0 as size_t;
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attrp: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut localname: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut prefix: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut qname,
        &raw mut qname_len,
        &raw mut value,
        &raw mut value_len,
        &raw mut nsuri,
        &raw mut nsuri_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(qname_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    sxe = php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    node = php_sxe_get_first_node_non_destructive(sxe, node);
    if php_zend_type_core::ptr_is_present(node.is_null())
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        node = (*node).parent as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_absent(node.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to locate parent Element\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    localname = xmlSplitQName2(qname as *mut xmlChar, &raw mut prefix);
    let mut free_localname: bool = php_zend_type_core::ptr_is_present(localname.is_null());
    if !free_localname {
        if php_zend_type_core::value_is_positive(nsuri_len) {
            if php_zend_type_core::ptr_is_present(prefix.is_null()) {
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(prefix as *mut ::core::ffi::c_void);
            }
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Attribute requires prefix for namespace\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        localname = qname as *mut xmlChar;
    }
    attrp = xmlHasNsProp(node as *const xmlNode, localname, nsuri as *mut xmlChar);
    if php_zend_type_core::ptr_is_present(attrp.is_null())
        && (*attrp).type_0 as ::core::ffi::c_uint
            != XML_ATTRIBUTE_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Attribute already exists\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        if php_zend_type_core::ptr_is_present(nsuri.is_null()) {
            nsptr = xmlSearchNsByHref(
                (*node).doc as xmlDocPtr,
                node,
                nsuri as *mut xmlChar,
            );
            if php_zend_type_core::ptr_is_absent(nsptr.is_null()) {
                nsptr = xmlNewNs(node, nsuri as *mut xmlChar, prefix);
            }
        }
        attrp = xmlNewNsProp(node, nsptr, localname, value as *mut xmlChar);
    }
    if free_localname {
        xmlFree
            .expect("non-null function pointer")(localname as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(prefix.is_null()) {
        xmlFree.expect("non-null function pointer")(prefix as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn cast_object(
    mut object: *mut zval,
    mut type_0: ::core::ffi::c_int,
    mut contents: *mut ::core::ffi::c_char,
) -> zend_result {
    if php_zend_type_core::ptr_is_present(contents.is_null()) {
        if !ZVAL_FSTRINGL(object, contents, strlen(contents)) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    } else {
        (*object).u1.type_info = IS_NULL as uint32_t;
    }
    match type_0 {
        IS_STRING => {
            if zval_get_type(object) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(object as *mut zval);
            }
        }
        IS_LONG => {
            convert_to_long(object as *mut zval);
        }
        IS_DOUBLE => {
            convert_to_double(object as *mut zval);
        }
        _IS_NUMBER => {
            convert_scalar_to_number(object as *mut zval);
        }
        _ => return FAILURE,
    }
    return SUCCESS;
}
unsafe extern "C" fn sxe_object_cast_ex(
    mut readobj: *mut zend_object,
    mut writeobj: *mut zval,
    mut type_0: ::core::ffi::c_int,
) -> zend_result {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut contents: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut free_contents: bool = true_0 != 0;
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut rv: zend_result = SUCCESS;
    sxe = php_sxe_fetch_object(readobj);
    if type_0 == _IS_BOOL {
        node = php_sxe_get_first_node_non_destructive(
            sxe,
            ::core::ptr::null_mut::<xmlNode>(),
        );
        if php_zend_type_core::ptr_is_present(node.is_null()) {
            (*writeobj).u1.type_info = IS_TRUE as uint32_t;
        } else {
            (*writeobj).u1.type_info = (if sxe_prop_is_empty(readobj) == 0 {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
        }
        return SUCCESS;
    }
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        != SXE_ITER_NONE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        node = php_sxe_get_first_node_non_destructive(
            sxe,
            ::core::ptr::null_mut::<xmlNode>(),
        );
        if php_zend_type_core::ptr_is_present(node.is_null()) {
            contents = xmlNodeListGetString(
                (*(*sxe).document).ptr as xmlDocPtr,
                (*node).children,
                1 as ::core::ffi::c_int,
            );
        }
    } else {
        if php_zend_type_core::ptr_is_absent((*sxe).node.is_null()) {
            if php_zend_type_core::ptr_is_present((*sxe).document.is_null()) {
                php_libxml_increment_node_ptr(
                    sxe as *mut php_libxml_node_object,
                    xmlDocGetRootElement(
                        (*(*sxe).document).ptr as xmlDocPtr as *const xmlDoc,
                    ),
                    NULL_0,
                );
            }
        }
        if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
            if !(*(*(*sxe).node).node).children.is_null() {
                contents = xmlNodeListGetString(
                    (*(*sxe).document).ptr as xmlDocPtr,
                    (*(*(*sxe).node).node).children,
                    1 as ::core::ffi::c_int,
                );
            } else if (*(*(*sxe).node).node).type_0 as ::core::ffi::c_uint
                == XML_COMMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*(*(*sxe).node).node).type_0 as ::core::ffi::c_uint
                    == XML_PI_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                contents = (*(*(*sxe).node).node).content;
                free_contents = false_0 != 0;
            }
        }
    }
    rv = cast_object(writeobj, type_0, contents as *mut ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(contents.is_null()) && php_zend_type_core::value_is_nonzero(free_contents as ::core::ffi::c_int) {
        xmlFree
            .expect("non-null function pointer")(contents as *mut ::core::ffi::c_void);
    }
    return rv;
}
unsafe extern "C" fn sxe_object_cast(
    mut readobj: *mut zend_object,
    mut writeobj: *mut zval,
    mut type_0: ::core::ffi::c_int,
) -> zend_result {
    if type_0 == IS_STRING
        && zend_std_cast_object_tostring(readobj, writeobj as *mut zval, IS_STRING)
            as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    return sxe_object_cast_ex(readobj, writeobj, type_0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement___toString(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    if sxe_object_cast_ex(
        (*execute_data).This.value.obj as *mut zend_object,
        return_value,
        IS_STRING,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        zval_ptr_dtor(return_value as *mut zval);
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
}
unsafe extern "C" fn php_sxe_count_elements_helper(
    mut sxe: *mut php_sxe_object,
) -> zend_long {
    let mut count: zend_long = 0 as zend_long;
    let mut node: xmlNodePtr = php_sxe_reset_iterator_no_clear_iter_data(
        sxe,
        0 as ::core::ffi::c_int,
    );
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        count += 1;
        node = php_sxe_iterator_fetch(
            sxe,
            (*node).next as xmlNodePtr,
            0 as ::core::ffi::c_int,
        );
    }
    return count;
}
unsafe extern "C" fn sxe_count_elements(
    mut object: *mut zend_object,
    mut count: *mut zend_long,
) -> zend_result {
    let mut intern: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    intern = php_sxe_fetch_object(object);
    if php_zend_type_core::ptr_is_present((*intern).fptr_count.is_null()) {
        let mut rv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        zend_call_method_with_0_params(
            object,
            (*intern).zo.ce as *mut zend_class_entry,
            &raw mut (*intern).fptr_count,
            b"count\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut rv,
        );
        if !(zval_get_type(&raw mut rv) as ::core::ffi::c_int == IS_UNDEF) {
            *count = zval_get_long(&raw mut rv);
            zval_ptr_dtor(&raw mut rv);
            return SUCCESS;
        }
        return FAILURE;
    }
    *count = php_sxe_count_elements_helper(intern);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = php_sxe_fetch_object(
        (*execute_data).This.value.obj as *mut zend_object,
    );
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = php_sxe_count_elements_helper(sxe);
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_rewind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    php_sxe_rewind_iterator(
        php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_valid(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = php_sxe_fetch_object(
        (*execute_data).This.value.obj as *mut zend_object,
    );
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    (*return_value).u1.type_info = (if !(zval_get_type(&raw mut (*sxe).iter.data)
        as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_current(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = php_sxe_fetch_object(
        (*execute_data).This.value.obj as *mut zend_object,
    );
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    if zval_get_type(&raw mut (*sxe).iter.data) as ::core::ffi::c_int == IS_UNDEF {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Iterator not initialized or already consumed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut _z3: *mut zval = &raw mut (*sxe).iter.data;
    if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
        if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
            if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                zval_addref_p(_z3 as *mut zval);
            }
        } else {
            zval_addref_p(_z3 as *mut zval);
        }
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = _z3;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_key(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut curnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut sxe: *mut php_sxe_object = php_sxe_fetch_object(
        (*execute_data).This.value.obj as *mut zend_object,
    );
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    if zval_get_type(&raw mut (*sxe).iter.data) as ::core::ffi::c_int == IS_UNDEF {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Iterator not initialized or already consumed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    intern = php_sxe_fetch_object((*sxe).iter.data.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) || php_zend_type_core::ptr_is_absent((*intern).node.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Iterator not initialized or already consumed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    curnode = (*(*intern).node).node;
    ZVAL_FSTRINGL(
        return_value,
        (*curnode).name as *const ::core::ffi::c_char,
        xmlStrlen((*curnode).name) as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_next(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    php_sxe_move_forward_iterator(
        php_sxe_fetch_object((*execute_data).This.value.obj as *mut zend_object),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_hasChildren(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = php_sxe_fetch_object(
        (*execute_data).This.value.obj as *mut zend_object,
    );
    let mut child: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    if zval_get_type(&raw mut (*sxe).iter.data) as ::core::ffi::c_int == IS_UNDEF
        || (*sxe).iter.type_0 as ::core::ffi::c_uint
            == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    child = php_sxe_fetch_object((*sxe).iter.data.value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_present((*child).node.is_null()) && !(*(*child).node).node.is_null() {
        node = (*(*child).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        node = (*node).children as xmlNodePtr;
    }
    while php_zend_type_core::ptr_is_present(node.is_null())
        && (*node).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        node = (*node).next as xmlNodePtr;
    }
    (*return_value).u1.type_info = (if if php_zend_type_core::ptr_is_present(node.is_null()) {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement_getChildren(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = php_sxe_fetch_object(
        (*execute_data).This.value.obj as *mut zend_object,
    );
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    if zval_get_type(&raw mut (*sxe).iter.data) as ::core::ffi::c_int == IS_UNDEF
        || (*sxe).iter.type_0 as ::core::ffi::c_uint
            == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    let mut _z3: *mut zval = &raw mut (*sxe).iter.data;
    if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
        if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
            if php_zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                zval_addref_p(_z3 as *mut zval);
            }
        } else {
            zval_addref_p(_z3 as *mut zval);
        }
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = _z3;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
}
static mut sxe_object_handlers: zend_object_handlers = _zend_object_handlers {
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
unsafe extern "C" fn sxe_object_clone(mut object: *mut zend_object) -> *mut zend_object {
    let mut sxe: *mut php_sxe_object = php_sxe_fetch_object(object);
    let mut clone: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut is_root_element: bool = php_zend_type_core::ptr_is_present((*sxe).node.is_null())
        && !(*(*sxe).node).node.is_null() && !(*(*(*sxe).node).node).parent.is_null()
        && ((*(*(*(*sxe).node).node).parent).type_0 as ::core::ffi::c_uint
            == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*(*(*(*sxe).node).node).parent).type_0 as ::core::ffi::c_uint
                == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint);
    clone = php_sxe_object_new((*sxe).zo.ce as *mut zend_class_entry, (*sxe).fptr_count);
    if is_root_element {
        docp = xmlCopyDoc((*(*sxe).document).ptr as xmlDocPtr, 1 as ::core::ffi::c_int);
        php_libxml_increment_doc_ref(clone as *mut php_libxml_node_object, docp);
    } else {
        (*clone).document = (*sxe).document;
        if php_zend_type_core::ptr_is_present((*clone).document.is_null()) {
            (*(*clone).document).refcount = (*(*clone).document)
                .refcount
                .wrapping_add(1);
            docp = (*(*clone).document).ptr as xmlDocPtr;
        }
    }
    (*clone).iter.isprefix = (*sxe).iter.isprefix;
    if php_zend_type_core::ptr_is_present((*sxe).iter.name.is_null()) {
        (*clone).iter.name = zend_string_copy((*sxe).iter.name as *mut zend_string)
            as *mut zend_string;
    }
    if php_zend_type_core::ptr_is_present((*sxe).iter.nsprefix.is_null()) {
        (*clone).iter.nsprefix = zend_string_copy(
            (*sxe).iter.nsprefix as *mut zend_string,
        ) as *mut zend_string;
    }
    (*clone).iter.type_0 = (*sxe).iter.type_0;
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) {
        if is_root_element {
            nodep = xmlDocGetRootElement(docp as *const xmlDoc);
        } else {
            nodep = xmlDocCopyNode((*(*sxe).node).node, docp, 1 as ::core::ffi::c_int);
        }
    }
    php_libxml_increment_node_ptr(clone as *mut php_libxml_node_object, nodep, NULL_0);
    return &raw mut (*clone).zo;
}
unsafe extern "C" fn sxe_object_free_storage(mut object: *mut zend_object) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    sxe = php_sxe_fetch_object(object);
    zend_object_std_dtor(&raw mut (*sxe).zo);
    sxe_object_free_iterxpath(sxe);
    if php_zend_type_core::ptr_is_present((*sxe).properties.is_null()) {
        zend_array_release((*sxe).properties as *mut zend_array);
    }
}
unsafe extern "C" fn php_sxe_find_fptr_count(
    mut ce: *mut zend_class_entry,
) -> *mut zend_function {
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
        let mut fptr_count: *mut zend_function = zend_hash_find_ptr(
            &raw mut (*ce).function_table,
            *zend_known_strings.offset(ZEND_STR_COUNT as ::core::ffi::c_int as isize),
        ) as *mut zend_function;
        if (*fptr_count).common.scope != ce_SimpleXMLElement {
            return fptr_count;
        }
    }
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn php_sxe_object_new(
    mut ce: *mut zend_class_entry,
    mut fptr_count: *mut zend_function,
) -> *mut php_sxe_object {
    let mut intern: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    intern = zend_object_alloc(::core::mem::size_of::<php_sxe_object>() as size_t, ce)
        as *mut php_sxe_object;
    (*intern).iter.type_0 = SXE_ITER_NONE;
    (*intern).iter.nsprefix = ::core::ptr::null_mut::<zend_string>();
    (*intern).iter.name = ::core::ptr::null_mut::<zend_string>();
    (*intern).fptr_count = fptr_count;
    zend_object_std_init(&raw mut (*intern).zo, ce);
    object_properties_init(&raw mut (*intern).zo, ce);
    return intern;
}
#[no_mangle]
pub unsafe extern "C" fn sxe_object_new(
    mut ce: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    intern = php_sxe_object_new(ce, php_sxe_find_fptr_count(ce));
    return &raw mut (*intern).zo;
}
#[no_mangle]
pub unsafe extern "C" fn zif_simplexml_load_file(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut ns: *mut zend_string = zend_empty_string as *mut zend_string;
    let mut options: zend_long = 0 as zend_long;
    let mut ce: *mut zend_class_entry = ce_SimpleXMLElement;
    let mut fptr_count: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut isprefix: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p|C!lSb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut filename_len,
        &raw mut ce,
        &raw mut options,
        &raw mut ns,
        &raw mut isprefix,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if ((options > 2147483647 as ::core::ffi::c_int as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
        || (options
            < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_argument_value_error(
            3 as uint32_t,
            b"is too large\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(ce.is_null())
        && (zend_update_class_constants(ce) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        return;
    }
    let mut xml_old_loadsubset_read_file: ::core::ffi::c_int = *__xmlLoadExtDtdDefaultValue();
    *__xmlLoadExtDtdDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_validate_read_file: ::core::ffi::c_int = *__xmlDoValidityCheckingDefaultValue();
    *__xmlDoValidityCheckingDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_pedantic_read_file: ::core::ffi::c_int = xmlPedanticParserDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_substitute_read_file: ::core::ffi::c_int = xmlSubstituteEntitiesDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_linenrs_read_file: ::core::ffi::c_int = xmlLineNumbersDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_blanks_read_file: ::core::ffi::c_int = xmlKeepBlanksDefault(
        1 as ::core::ffi::c_int,
    );
    docp = xmlReadFile(
        filename,
        ::core::ptr::null::<::core::ffi::c_char>(),
        options as ::core::ffi::c_int,
    );
    *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_read_file;
    *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_read_file;
    xmlPedanticParserDefault(xml_old_pedantic_read_file);
    xmlSubstituteEntitiesDefault(xml_old_substitute_read_file);
    xmlLineNumbersDefault(xml_old_linenrs_read_file);
    xmlKeepBlanksDefault(xml_old_blanks_read_file);
    if php_zend_type_core::ptr_is_absent(docp.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent(ce.is_null()) {
        ce = ce_SimpleXMLElement;
        fptr_count = ::core::ptr::null_mut::<zend_function>();
    } else {
        fptr_count = php_sxe_find_fptr_count(ce);
    }
    sxe = php_sxe_object_new(ce, fptr_count);
    (*sxe).iter.nsprefix = (if php_zend_type_core::value_is_nonzero((*ns).len) {
        zend_string_copy(ns as *mut zend_string)
    } else {
        ::core::ptr::null_mut::<zend_string>()
    }) as *mut zend_string;
    (*sxe).iter.isprefix = isprefix as ::core::ffi::c_int;
    php_libxml_increment_doc_ref(sxe as *mut php_libxml_node_object, docp);
    php_libxml_increment_node_ptr(
        sxe as *mut php_libxml_node_object,
        xmlDocGetRootElement(docp as *const xmlDoc),
        NULL_0,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.obj = &raw mut (*sxe).zo as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_simplexml_load_string(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut data_len: size_t = 0;
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut ns: *mut zend_string = zend_empty_string as *mut zend_string;
    let mut options: zend_long = 0 as zend_long;
    let mut ce: *mut zend_class_entry = ce_SimpleXMLElement;
    let mut fptr_count: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut isprefix: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|C!lSb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut data,
        &raw mut data_len,
        &raw mut ce,
        &raw mut options,
        &raw mut ns,
        &raw mut isprefix,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if (data_len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if ((*ns).len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_argument_value_error(
            4 as uint32_t,
            b"is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if ((options > 2147483647 as ::core::ffi::c_int as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
        || (options
            < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_argument_value_error(
            3 as uint32_t,
            b"is too large\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(ce.is_null())
        && (zend_update_class_constants(ce) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        return;
    }
    let mut xml_old_loadsubset_read_memory: ::core::ffi::c_int = *__xmlLoadExtDtdDefaultValue();
    *__xmlLoadExtDtdDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_validate_read_memory: ::core::ffi::c_int = *__xmlDoValidityCheckingDefaultValue();
    *__xmlDoValidityCheckingDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_pedantic_read_memory: ::core::ffi::c_int = xmlPedanticParserDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_substitute_read_memory: ::core::ffi::c_int = xmlSubstituteEntitiesDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_linenrs_read_memory: ::core::ffi::c_int = xmlLineNumbersDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_blanks_read_memory: ::core::ffi::c_int = xmlKeepBlanksDefault(
        1 as ::core::ffi::c_int,
    );
    docp = xmlReadMemory(
        data,
        data_len as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        options as ::core::ffi::c_int,
    );
    *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_read_memory;
    *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_read_memory;
    xmlPedanticParserDefault(xml_old_pedantic_read_memory);
    xmlSubstituteEntitiesDefault(xml_old_substitute_read_memory);
    xmlLineNumbersDefault(xml_old_linenrs_read_memory);
    xmlKeepBlanksDefault(xml_old_blanks_read_memory);
    if php_zend_type_core::ptr_is_absent(docp.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent(ce.is_null()) {
        ce = ce_SimpleXMLElement;
        fptr_count = ::core::ptr::null_mut::<zend_function>();
    } else {
        fptr_count = php_sxe_find_fptr_count(ce);
    }
    sxe = php_sxe_object_new(ce, fptr_count);
    (*sxe).iter.nsprefix = (if php_zend_type_core::value_is_nonzero((*ns).len) {
        zend_string_copy(ns as *mut zend_string)
    } else {
        ::core::ptr::null_mut::<zend_string>()
    }) as *mut zend_string;
    (*sxe).iter.isprefix = isprefix as ::core::ffi::c_int;
    php_libxml_increment_doc_ref(sxe as *mut php_libxml_node_object, docp);
    php_libxml_increment_node_ptr(
        sxe as *mut php_libxml_node_object,
        xmlDocGetRootElement(docp as *const xmlDoc),
        NULL_0,
    );
    let mut __z: *mut zval = return_value;
    (*__z).value.obj = &raw mut (*sxe).zo as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_SimpleXMLElement___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = php_sxe_fetch_object(
        (*execute_data).This.value.obj as *mut zend_object,
    );
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ns: *mut zend_string = zend_empty_string as *mut zend_string;
    let mut data_len: size_t = 0;
    let mut docp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut options: zend_long = 0 as zend_long;
    let mut is_url: bool = 0 as ::core::ffi::c_int != 0;
    let mut isprefix: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|lbSb\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut data,
        &raw mut data_len,
        &raw mut options,
        &raw mut is_url,
        &raw mut ns,
        &raw mut isprefix,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if (data_len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_argument_error(
            zend_ce_exception,
            1 as uint32_t,
            b"is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if ((*ns).len > 2147483647 as ::core::ffi::c_int as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_argument_error(
            zend_ce_exception,
            4 as uint32_t,
            b"is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if ((options > 2147483647 as ::core::ffi::c_int as zend_long) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
        || (options
            < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                as zend_long) as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_argument_error(
            zend_ce_exception,
            2 as uint32_t,
            b"is invalid\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut xml_old_loadsubset_read_file_or_memory: ::core::ffi::c_int = *__xmlLoadExtDtdDefaultValue();
    *__xmlLoadExtDtdDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_validate_read_file_or_memory: ::core::ffi::c_int = *__xmlDoValidityCheckingDefaultValue();
    *__xmlDoValidityCheckingDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_pedantic_read_file_or_memory: ::core::ffi::c_int = xmlPedanticParserDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_substitute_read_file_or_memory: ::core::ffi::c_int = xmlSubstituteEntitiesDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_linenrs_read_file_or_memory: ::core::ffi::c_int = xmlLineNumbersDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_blanks_read_file_or_memory: ::core::ffi::c_int = xmlKeepBlanksDefault(
        1 as ::core::ffi::c_int,
    );
    docp = if php_zend_type_core::value_is_nonzero(is_url as ::core::ffi::c_int) {
        xmlReadFile(
            data,
            ::core::ptr::null::<::core::ffi::c_char>(),
            options as ::core::ffi::c_int,
        )
    } else {
        xmlReadMemory(
            data,
            data_len as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            options as ::core::ffi::c_int,
        )
    };
    *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_read_file_or_memory;
    *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_read_file_or_memory;
    xmlPedanticParserDefault(xml_old_pedantic_read_file_or_memory);
    xmlSubstituteEntitiesDefault(xml_old_substitute_read_file_or_memory);
    xmlLineNumbersDefault(xml_old_linenrs_read_file_or_memory);
    xmlKeepBlanksDefault(xml_old_blanks_read_file_or_memory);
    if php_zend_type_core::ptr_is_absent(docp.is_null()) {
        zend_throw_exception(
            zend_ce_exception,
            b"String could not be parsed as XML\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return;
    }
    sxe_object_free_iterxpath(sxe);
    (*sxe).iter.nsprefix = (if php_zend_type_core::value_is_nonzero((*ns).len) {
        zend_string_copy(ns as *mut zend_string)
    } else {
        ::core::ptr::null_mut::<zend_string>()
    }) as *mut zend_string;
    (*sxe).iter.isprefix = isprefix as ::core::ffi::c_int;
    php_libxml_increment_doc_ref(sxe as *mut php_libxml_node_object, docp);
    php_libxml_increment_node_ptr(
        sxe as *mut php_libxml_node_object,
        xmlDocGetRootElement(docp as *const xmlDoc),
        NULL_0,
    );
}
static mut php_sxe_iterator_funcs: zend_object_iterator_funcs = unsafe {
    _zend_object_iterator_funcs {
        dtor: Some(
            php_sxe_iterator_dtor
                as unsafe extern "C" fn(*mut zend_object_iterator) -> (),
        ),
        valid: Some(
            php_sxe_iterator_valid
                as unsafe extern "C" fn(*mut zend_object_iterator) -> zend_result,
        ),
        get_current_data: Some(
            php_sxe_iterator_current_data
                as unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
        ),
        get_current_key: Some(
            php_sxe_iterator_current_key
                as unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
        ),
        move_forward: Some(
            php_sxe_iterator_move_forward
                as unsafe extern "C" fn(*mut zend_object_iterator) -> (),
        ),
        rewind: Some(
            php_sxe_iterator_rewind
                as unsafe extern "C" fn(*mut zend_object_iterator) -> (),
        ),
        invalidate_current: None,
        get_gc: None,
    }
};
unsafe extern "C" fn php_sxe_iterator_fetch(
    mut sxe: *mut php_sxe_object,
    mut node: xmlNodePtr,
    mut use_data: ::core::ffi::c_int,
) -> xmlNodePtr {
    let mut prefix: *mut zend_string = (*sxe).iter.nsprefix;
    let mut isprefix: ::core::ffi::c_int = (*sxe).iter.isprefix;
    if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ATTRLIST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present((*sxe).iter.name.is_null()) {
            while php_zend_type_core::ptr_is_present(node.is_null()) {
                if (*node).type_0 as ::core::ffi::c_uint
                    == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if xmlStrEqual(
                        (*node).name,
                        &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                            as *mut xmlChar,
                    ) != 0 && match_ns(node, prefix, isprefix) != 0
                    {
                        break;
                    }
                }
                node = (*node).next as xmlNodePtr;
            }
        } else {
            while php_zend_type_core::ptr_is_present(node.is_null()) {
                if (*node).type_0 as ::core::ffi::c_uint
                    == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if match_ns(node, prefix, isprefix) != 0 {
                        break;
                    }
                }
                node = (*node).next as xmlNodePtr;
            }
        }
    } else if (*sxe).iter.type_0 as ::core::ffi::c_uint
        == SXE_ITER_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present((*sxe).iter.name.is_null())
    {
        while php_zend_type_core::ptr_is_present(node.is_null()) {
            if (*node).type_0 as ::core::ffi::c_uint
                == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if xmlStrEqual(
                    (*node).name,
                    &raw mut (*(*sxe).iter.name).val as *mut ::core::ffi::c_char
                        as *mut xmlChar,
                ) != 0 && match_ns(node, prefix, isprefix) != 0
                {
                    break;
                }
            }
            node = (*node).next as xmlNodePtr;
        }
    } else {
        while php_zend_type_core::ptr_is_present(node.is_null()) {
            if (*node).type_0 as ::core::ffi::c_uint
                == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if match_ns(node, prefix, isprefix) != 0 {
                    break;
                }
            }
            node = (*node).next as xmlNodePtr;
        }
    }
    if php_zend_type_core::ptr_is_present(node.is_null()) && php_zend_type_core::value_is_nonzero(use_data) {
        node_as_zval(
            sxe,
            node,
            &raw mut (*sxe).iter.data,
            SXE_ITER_NONE,
            ::core::ptr::null_mut::<zend_string>(),
            prefix,
            isprefix,
        );
    }
    return node;
}
unsafe extern "C" fn php_sxe_reset_iterator_no_clear_iter_data(
    mut sxe: *mut php_sxe_object,
    mut use_data: ::core::ffi::c_int,
) -> xmlNodePtr {
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        match (*sxe).iter.type_0 as ::core::ffi::c_uint {
            1 | 2 | 0 => {
                node = (*node).children as xmlNodePtr;
            }
            3 => {
                node = (*node).properties as xmlNodePtr;
            }
            _ => {}
        }
        php_zend_type_core::value_is_nonzero(use_data);
        return php_sxe_iterator_fetch(sxe, node, use_data);
    }
    return ::core::ptr::null_mut::<xmlNode>();
}
unsafe extern "C" fn php_sxe_reset_iterator(mut sxe: *mut php_sxe_object) -> xmlNodePtr {
    if !(zval_get_type(&raw mut (*sxe).iter.data) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*sxe).iter.data);
        (*sxe).iter.data.u1.type_info = IS_UNDEF as uint32_t;
    }
    return php_sxe_reset_iterator_no_clear_iter_data(sxe, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn php_sxe_get_iterator(
    mut ce: *mut zend_class_entry,
    mut object: *mut zval,
    mut by_ref: ::core::ffi::c_int,
) -> *mut zend_object_iterator {
    let mut iterator: *mut php_sxe_iterator = ::core::ptr::null_mut::<
        php_sxe_iterator,
    >();
    if php_zend_type_core::value_is_nonzero(by_ref) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"An iterator cannot be used with foreach by reference\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_object_iterator>();
    }
    iterator = (if 0 != 0 {
        if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_sxe_iterator>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_sxe_iterator>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_sxe_iterator>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_sxe_iterator>() as size_t)
    }) as *mut php_sxe_iterator;
    zend_iterator_init(&raw mut (*iterator).intern);
    let mut __z: *mut zval = &raw mut (*iterator).intern.data;
    let mut __o: *mut zend_object = (*object).value.obj as *mut zend_object;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    (*iterator).intern.funcs = &raw const php_sxe_iterator_funcs;
    (*iterator).sxe = php_sxe_fetch_object((*object).value.obj as *mut zend_object);
    return iterator as *mut zend_object_iterator;
}
unsafe extern "C" fn php_sxe_iterator_dtor(mut iter: *mut zend_object_iterator) {
    let mut iterator: *mut php_sxe_iterator = iter as *mut php_sxe_iterator;
    if !(zval_get_type(&raw mut (*iterator).intern.data) as ::core::ffi::c_int
        == IS_UNDEF)
    {
        zval_ptr_dtor(&raw mut (*iterator).intern.data);
    }
}
unsafe extern "C" fn php_sxe_iterator_valid(
    mut iter: *mut zend_object_iterator,
) -> zend_result {
    let mut iterator: *mut php_sxe_iterator = iter as *mut php_sxe_iterator;
    return (if zval_get_type(&raw mut (*(*iterator).sxe).iter.data) as ::core::ffi::c_int
        == IS_UNDEF
    {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    }) as zend_result;
}
unsafe extern "C" fn php_sxe_iterator_current_data(
    mut iter: *mut zend_object_iterator,
) -> *mut zval {
    let mut iterator: *mut php_sxe_iterator = iter as *mut php_sxe_iterator;
    let mut data: *mut zval = &raw mut (*(*iterator).sxe).iter.data;
    if zval_get_type(data) as ::core::ffi::c_int == IS_UNDEF {
        return ::core::ptr::null_mut::<zval>();
    }
    return data;
}
unsafe extern "C" fn php_sxe_iterator_current_key(
    mut iter: *mut zend_object_iterator,
    mut key: *mut zval,
) {
    let mut iterator: *mut php_sxe_iterator = iter as *mut php_sxe_iterator;
    let mut curobj: *mut zval = &raw mut (*(*iterator).sxe).iter.data;
    if zval_get_type(curobj) as ::core::ffi::c_int == IS_UNDEF {
        (*key).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut intern: *mut php_sxe_object = php_sxe_fetch_object(
        (*curobj).value.obj as *mut zend_object,
    );
    let mut curnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(intern.is_null()) && php_zend_type_core::ptr_is_present((*intern).node.is_null()) {
        curnode = (*(*intern).node).node;
    }
    if php_zend_type_core::ptr_is_present(curnode.is_null()) {
        let mut __z: *mut zval = key;
        let mut __s: *mut zend_string = zend_string_init(
            (*curnode).name as *mut ::core::ffi::c_char,
            xmlStrlen((*curnode).name) as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*key).u1.type_info = IS_NULL as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_sxe_move_forward_iterator(mut sxe: *mut php_sxe_object) {
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut intern: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    if !(zval_get_type(&raw mut (*sxe).iter.data) as ::core::ffi::c_int == IS_UNDEF) {
        intern = php_sxe_fetch_object((*sxe).iter.data.value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_present((*intern).node.is_null()) && !(*(*intern).node).node.is_null() {
            node = (*(*intern).node).node;
        } else {
            node = ::core::ptr::null_mut::<xmlNode>();
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"SimpleXMLElement is not properly initialized\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        zval_ptr_dtor(&raw mut (*sxe).iter.data);
        (*sxe).iter.data.u1.type_info = IS_UNDEF as uint32_t;
    }
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        php_sxe_iterator_fetch(sxe, (*node).next as xmlNodePtr, 1 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn php_sxe_iterator_move_forward(mut iter: *mut zend_object_iterator) {
    let mut iterator: *mut php_sxe_iterator = iter as *mut php_sxe_iterator;
    php_sxe_move_forward_iterator((*iterator).sxe);
}
#[no_mangle]
pub unsafe extern "C" fn php_sxe_rewind_iterator(mut sxe: *mut php_sxe_object) {
    php_sxe_reset_iterator(sxe);
}
unsafe extern "C" fn php_sxe_iterator_rewind(mut iter: *mut zend_object_iterator) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut iterator: *mut php_sxe_iterator = iter as *mut php_sxe_iterator;
    sxe = (*iterator).sxe;
    php_sxe_reset_iterator(sxe);
}
#[no_mangle]
pub unsafe extern "C" fn simplexml_export_node(
    mut object: *mut zval,
) -> *mut ::core::ffi::c_void {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    sxe = php_sxe_fetch_object((*object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_present((*sxe).node.is_null()) && !(*(*sxe).node).node.is_null() {
        node = (*(*sxe).node).node;
    } else {
        node = ::core::ptr::null_mut::<xmlNode>();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"SimpleXMLElement is not properly initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return php_sxe_get_first_node_non_destructive(sxe, node) as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn zif_simplexml_import_dom(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut sxe: *mut php_sxe_object = ::core::ptr::null_mut::<php_sxe_object>();
    let mut node: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut object: *mut php_libxml_node_object = ::core::ptr::null_mut::<
        php_libxml_node_object,
    >();
    let mut nodep: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut ce: *mut zend_class_entry = ce_SimpleXMLElement;
    let mut fptr_count: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"o|C!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut node,
        &raw mut ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(ce.is_null())
        && (zend_update_class_constants(ce) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
    {
        return;
    }
    nodep = php_libxml_import_node(node);
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be a valid XML node\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_absent((*nodep).doc.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Imported Node must have associated Document\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*nodep).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        nodep = xmlDocGetRootElement(nodep as xmlDocPtr as *const xmlDoc);
    }
    if php_zend_type_core::ptr_is_present(nodep.is_null())
        && (*nodep).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_absent(ce.is_null()) {
            ce = ce_SimpleXMLElement;
            fptr_count = ::core::ptr::null_mut::<zend_function>();
        } else {
            fptr_count = php_sxe_find_fptr_count(ce);
        }
        object = php_libxml_node_fetch_object((*node).value.obj as *mut zend_object);
        sxe = php_sxe_object_new(ce, fptr_count);
        (*sxe).document = (*object).document;
        php_libxml_increment_doc_ref(
            sxe as *mut php_libxml_node_object,
            (*nodep).doc as xmlDocPtr,
        );
        php_libxml_increment_node_ptr(sxe as *mut php_libxml_node_object, nodep, NULL_0);
        let mut __z: *mut zval = return_value;
        (*__z).value.obj = &raw mut (*sxe).zo as *mut zend_object;
        (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        return;
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid Nodetype to import\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_NULL as uint32_t;
    };
}
static mut simplexml_deps: [zend_module_dep; 3] = [
    _zend_module_dep {
        name: b"libxml\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_REQUIRED as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: b"spl\0" as *const u8 as *const ::core::ffi::c_char,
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
pub static mut simplexml_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: &raw const simplexml_deps as *const _zend_module_dep,
        name: b"SimpleXML\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_simplexml
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_simplexml
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: None,
        info_func: Some(
            zm_info_simplexml as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_SIMPLEXML_VERSION.as_ptr(),
        globals_size: 0 as size_t,
        globals_ptr: NULL_0,
        globals_ctor: None,
        globals_dtor: None,
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
#[no_mangle]
pub unsafe extern "C" fn zm_startup_simplexml(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    ce_SimpleXMLElement = register_class_SimpleXMLElement(
        zend_ce_stringable,
        zend_ce_countable,
        spl_ce_RecursiveIterator,
    );
    (*ce_SimpleXMLElement).c2rust_unnamed_0.create_object = Some(
        sxe_object_new as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*ce_SimpleXMLElement).default_object_handlers = &raw mut sxe_object_handlers;
    (*ce_SimpleXMLElement).get_iterator = Some(
        php_sxe_get_iterator
            as unsafe extern "C" fn(
                *mut zend_class_entry,
                *mut zval,
                ::core::ffi::c_int,
            ) -> *mut zend_object_iterator,
    )
        as Option<
            unsafe extern "C" fn(
                *mut zend_class_entry,
                *mut zval,
                ::core::ffi::c_int,
            ) -> *mut zend_object_iterator,
        >;
    memcpy(
        &raw mut sxe_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    sxe_object_handlers.offset = 96 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    sxe_object_handlers.free_obj = Some(
        sxe_object_free_storage as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    sxe_object_handlers.clone_obj = Some(
        sxe_object_clone as unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
    ) as zend_object_clone_obj_t;
    sxe_object_handlers.read_property = Some(
        sxe_property_read
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
                *mut zval,
            ) -> *mut zval,
    ) as zend_object_read_property_t;
    sxe_object_handlers.write_property = Some(
        sxe_property_write
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                *mut zval,
                *mut *mut ::core::ffi::c_void,
            ) -> *mut zval,
    ) as zend_object_write_property_t;
    sxe_object_handlers.read_dimension = Some(
        sxe_dimension_read
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zval,
                ::core::ffi::c_int,
                *mut zval,
            ) -> *mut zval,
    ) as zend_object_read_dimension_t;
    sxe_object_handlers.write_dimension = Some(
        sxe_dimension_write
            as unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
    ) as zend_object_write_dimension_t;
    sxe_object_handlers.get_property_ptr_ptr = Some(
        sxe_property_get_adr
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
            ) -> *mut zval,
    ) as zend_object_get_property_ptr_ptr_t;
    sxe_object_handlers.has_property = Some(
        sxe_property_exists
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
    ) as zend_object_has_property_t;
    sxe_object_handlers.unset_property = Some(
        sxe_property_delete
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                *mut *mut ::core::ffi::c_void,
            ) -> (),
    ) as zend_object_unset_property_t;
    sxe_object_handlers.has_dimension = Some(
        sxe_dimension_exists
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zval,
                ::core::ffi::c_int,
            ) -> ::core::ffi::c_int,
    ) as zend_object_has_dimension_t;
    sxe_object_handlers.unset_dimension = Some(
        sxe_dimension_delete as unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
    ) as zend_object_unset_dimension_t;
    sxe_object_handlers.get_properties = Some(
        sxe_get_properties as unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
    ) as zend_object_get_properties_t;
    sxe_object_handlers.compare = Some(
        sxe_objects_compare
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    sxe_object_handlers.cast_object = Some(
        sxe_object_cast
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zval,
                ::core::ffi::c_int,
            ) -> zend_result,
    ) as zend_object_cast_t;
    sxe_object_handlers.count_elements = Some(
        sxe_count_elements
            as unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result,
    ) as zend_object_count_elements_t;
    sxe_object_handlers.get_closure = None;
    sxe_object_handlers.get_gc = Some(
        sxe_get_gc
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut *mut zval,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_gc_t;
    ce_SimpleXMLIterator = register_class_SimpleXMLIterator(ce_SimpleXMLElement);
    php_libxml_register_export(
        ce_SimpleXMLElement,
        Some(
            simplexml_export_node
                as unsafe extern "C" fn(*mut zval) -> *mut ::core::ffi::c_void,
        ),
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_simplexml(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    ce_SimpleXMLElement = ::core::ptr::null_mut::<zend_class_entry>();
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_simplexml(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"SimpleXML support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Schema support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
}
#[inline]
unsafe extern "C" fn php_libxml_node_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_libxml_node_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-((*(*obj).handlers).offset as isize)) as *mut php_libxml_node_object;
}
#[inline(always)]
unsafe extern "C" fn php_libxml_invalidate_cache_tag(
    mut cache_tag: *mut php_libxml_cache_tag,
) {
    (*cache_tag).modification_nr = (*cache_tag).modification_nr.wrapping_add(1);
}
#[inline(always)]
unsafe extern "C" fn php_libxml_invalidate_node_list_cache(
    mut doc_ptr: *mut php_libxml_ref_obj,
) {
    if php_zend_type_core::ptr_is_present(doc_ptr.is_null()) {
        php_libxml_invalidate_cache_tag(&raw mut (*doc_ptr).cache_tag);
    }
}
#[inline(always)]
unsafe extern "C" fn php_libxml_invalidate_node_list_cache_from_doc(
    mut docp: xmlDocPtr,
) {
    if php_zend_type_core::ptr_is_present(docp.is_null()) && php_zend_type_core::ptr_is_present((*docp)._private.is_null()) {
        let mut node_private: *mut php_libxml_node_ptr = (*docp)._private
            as *mut php_libxml_node_ptr;
        let mut object_private: *mut php_libxml_node_object = (*node_private)._private
            as *mut php_libxml_node_object;
        if php_zend_type_core::ptr_is_present(object_private.is_null()) {
            php_libxml_invalidate_node_list_cache((*object_private).document);
        }
    }
}
pub const PHP_SIMPLEXML_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
#[inline]
unsafe extern "C" fn php_sxe_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_sxe_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(96 as ::core::ffi::c_ulong as isize)) as *mut php_sxe_object;
}
static mut arginfo_simplexml_load_file: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_simplexml_load_string: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_simplexml_import_dom: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_SimpleXMLElement_xpath: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SimpleXMLElement_registerXPathNamespace: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_SimpleXMLElement_asXML: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SimpleXMLElement_getNamespaces: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_SimpleXMLElement_getDocNamespaces: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_SimpleXMLElement_children: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_SimpleXMLElement___construct: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_class_SimpleXMLElement_addChild: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_SimpleXMLElement_addAttribute: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_SimpleXMLElement_getName: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SimpleXMLElement___toString: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SimpleXMLElement___debugInfo: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SimpleXMLElement_count: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SimpleXMLElement_rewind: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SimpleXMLElement_valid: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SimpleXMLElement_current: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_SimpleXMLElement_getChildren: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
pub static mut ext_functions: [zend_function_entry; 4] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut class_SimpleXMLElement_methods: [zend_function_entry; 23] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 23];
unsafe extern "C" fn register_class_SimpleXMLElement(
    mut class_entry_Stringable: *mut zend_class_entry,
    mut class_entry_Countable: *mut zend_class_entry,
    mut class_entry_RecursiveIterator: *mut zend_class_entry,
) -> *mut zend_class_entry {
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
        b"SimpleXMLElement\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SimpleXMLElement\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_SimpleXMLElement_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_NOT_SERIALIZABLE as uint32_t,
    );
    zend_class_implements(
        class_entry,
        3 as ::core::ffi::c_int,
        class_entry_Stringable,
        class_entry_Countable,
        class_entry_RecursiveIterator,
    );
    return class_entry;
}
unsafe extern "C" fn register_class_SimpleXMLIterator(
    mut class_entry_SimpleXMLElement: *mut zend_class_entry,
) -> *mut zend_class_entry {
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
        b"SimpleXMLIterator\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"SimpleXMLIterator\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry_SimpleXMLElement,
        0 as uint32_t,
    );
    return class_entry;
}
#[inline(always)]
unsafe extern "C" fn zend_call_method_with_0_params(
    mut object: *mut zend_object,
    mut obj_ce: *mut zend_class_entry,
    mut fn_proxy: *mut *mut zend_function,
    mut function_name: *const ::core::ffi::c_char,
    mut retval: *mut zval,
) -> *mut zval {
    return zend_call_method(
        object,
        obj_ce,
        fn_proxy,
        function_name,
        strlen(function_name),
        retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
        ::core::ptr::null_mut::<zval>(),
    );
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
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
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
unsafe extern "C" fn run_static_initializers() {
    class_SimpleXMLElement_methods = [
        _zend_function_entry {
            fname: b"xpath\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_xpath
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_xpath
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
            fname: b"registerXPathNamespace\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_registerXPathNamespace
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_registerXPathNamespace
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
            fname: b"asXML\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_asXML
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_asXML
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
            fname: b"saveXML\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_asXML
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_asXML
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
            fname: b"getNamespaces\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_getNamespaces
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_getNamespaces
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
            fname: b"getDocNamespaces\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_getDocNamespaces
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_getDocNamespaces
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
            fname: b"children\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_children
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_children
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
            fname: b"attributes\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_attributes
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_children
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
                zim_SimpleXMLElement___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"addChild\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_addChild
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_addChild
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"addAttribute\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_addAttribute
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_addAttribute
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_getName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_getName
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
            fname: b"__toString\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement___toString
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement___toString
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
            fname: b"__debugInfo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement___debugInfo
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement___debugInfo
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
            fname: b"count\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_count
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_count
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
            fname: b"rewind\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_rewind
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_rewind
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
            fname: b"valid\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_valid
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_valid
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
            fname: b"current\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_current
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_current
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
            fname: b"key\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_key
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_getName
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
            fname: b"next\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_next
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_rewind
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
            fname: b"hasChildren\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_hasChildren
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_valid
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
            fname: b"getChildren\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_SimpleXMLElement_getChildren
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_SimpleXMLElement_getChildren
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
    arginfo_class_SimpleXMLElement_getChildren = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"SimpleXMLElement\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SimpleXMLElement_valid = [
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SimpleXMLElement_rewind = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SimpleXMLElement_getName = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SimpleXMLElement_current = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"SimpleXMLElement\0" as *const u8 as *const ::core::ffi::c_char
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SimpleXMLElement_count = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_SimpleXMLElement___debugInfo = [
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
    arginfo_class_SimpleXMLElement___toString = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
    arginfo_class_SimpleXMLElement_addAttribute = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"qualifiedName\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"namespace\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SimpleXMLElement_addChild = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SimpleXMLElement\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"qualifiedName\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"namespace\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SimpleXMLElement___construct = [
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
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"dataIsURL\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"namespaceOrPrefix\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"isPrefix\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SimpleXMLElement_children = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"SimpleXMLElement\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"namespaceOrPrefix\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"isPrefix\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SimpleXMLElement_getDocNamespaces = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"recursive\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"fromRoot\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"true\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_SimpleXMLElement_getNamespaces = [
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"recursive\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SimpleXMLElement_asXML = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SimpleXMLElement_registerXPathNamespace = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"prefix\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"namespace\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_SimpleXMLElement_xpath = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 1 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"expression\0" as *const u8 as *const ::core::ffi::c_char,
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
    ext_functions = [
        _zend_function_entry {
            fname: b"simplexml_load_file\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_simplexml_load_file
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_simplexml_load_file
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"simplexml_load_string\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_simplexml_load_string
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_simplexml_load_string
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"simplexml_import_dom\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_simplexml_import_dom
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_simplexml_import_dom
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
    arginfo_simplexml_import_dom = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SimpleXMLElement\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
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
            name: b"node\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"class_name\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"SimpleXMLElement::class\0" as *const u8
                as *const ::core::ffi::c_char,
        },
    ];
    arginfo_simplexml_load_string = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SimpleXMLElement\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
            name: b"class_name\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"SimpleXMLElement::class\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"namespace_or_prefix\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"is_prefix\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_simplexml_load_file = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SimpleXMLElement\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"class_name\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"SimpleXMLElement::class\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"namespace_or_prefix\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"is_prefix\0" as *const u8 as *const ::core::ffi::c_char,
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
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
