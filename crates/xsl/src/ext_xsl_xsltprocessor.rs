// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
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
pub struct _xmlHashTable {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlXPathCompExpr {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xsltCompMatch {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xsltSecurityPrefs {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_dom_ns_magic_token {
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
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn zend_std_read_property(
        object: *mut zend_object,
        member: *mut zend_string,
        type_0: ::core::ffi::c_int,
        cache_slot: *mut *mut ::core::ffi::c_void,
        rv: *mut zval,
    ) -> *mut zval;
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
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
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
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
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
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    static mut executor_globals: zend_executor_globals;
    fn get_active_function_or_method_name() -> *mut zend_string;
    fn zend_is_executing() -> bool;
    fn zend_objects_store_del(object: *mut zend_object);
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn php_xsl_set_object(wrapper: *mut zval, obj: *mut ::core::ffi::c_void);
    fn xsl_free_sheet(intern: *mut xsl_object);
    fn xsl_prop_max_template_depth(object: *mut zend_object) -> *mut zval;
    fn xsl_prop_max_template_vars(object: *mut zend_object) -> *mut zval;
    fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlFreeDoc(cur: xmlDocPtr);
    fn xmlCopyDoc(doc: xmlDocPtr, recursive: ::core::ffi::c_int) -> xmlDocPtr;
    fn xmlDocCopyNode(
        node: xmlNodePtr,
        doc: xmlDocPtr,
        recursive: ::core::ffi::c_int,
    ) -> xmlNodePtr;
    fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
    fn xmlSubstituteEntitiesDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlKeepBlanksDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlPedanticParserDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xmlLineNumbersDefault(val: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn xsltParseStylesheetDoc(doc: xmlDocPtr) -> xsltStylesheetPtr;
    static mut xmlMalloc: xmlMallocFunc;
    static mut xmlFree: xmlFreeFunc;
    fn __xmlDoValidityCheckingDefaultValue() -> *mut ::core::ffi::c_int;
    fn __xmlLoadExtDtdDefaultValue() -> *mut ::core::ffi::c_int;
    fn xsltNewSecurityPrefs() -> xsltSecurityPrefsPtr;
    fn xsltFreeSecurityPrefs(sec: xsltSecurityPrefsPtr);
    fn xsltSetSecurityPrefs(
        sec: xsltSecurityPrefsPtr,
        option: xsltSecurityOption,
        func: xsltSecurityCheck,
    ) -> ::core::ffi::c_int;
    fn xsltSetCtxtSecurityPrefs(
        sec: xsltSecurityPrefsPtr,
        ctxt: xsltTransformContextPtr,
    ) -> ::core::ffi::c_int;
    fn xsltSecurityForbid(
        sec: xsltSecurityPrefsPtr,
        ctxt: xsltTransformContextPtr,
        value: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn php_libxml_increment_node_ptr(
        object: *mut php_libxml_node_object,
        node: xmlNodePtr,
        private_data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_increment_doc_ref(
        object: *mut php_libxml_node_object,
        docp: xmlDocPtr,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_decrement_doc_ref_directly(
        document: *mut php_libxml_ref_obj,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_decrement_doc_ref(
        object: *mut php_libxml_node_object,
    ) -> ::core::ffi::c_uint;
    fn php_libxml_import_node(object: *mut zval) -> xmlNodePtr;
    fn php_libxml_attr_value(attr: *const xmlAttr, free_0: *mut bool) -> *mut xmlChar;
    fn php_dom_create_object(
        obj: xmlNodePtr,
        return_value: *mut zval,
        domobj: *mut dom_object,
    ) -> bool;
    fn php_dom_xpath_callbacks_clean_node_list(registry: *mut php_dom_xpath_callbacks);
    fn php_dom_xpath_callbacks_clean_argument_stack(
        ctxt: xmlXPathParserContextPtr,
        num_args: uint32_t,
    );
    fn php_dom_xpath_callbacks_delayed_lib_registration(
        registry: *const php_dom_xpath_callbacks,
        ctxt: *mut ::core::ffi::c_void,
        register_func: php_dom_xpath_callbacks_register_func_ctx,
    );
    fn php_dom_xpath_callbacks_update_method_handler(
        registry: *mut php_dom_xpath_callbacks,
        ctxt: xmlXPathContextPtr,
        ns: *mut zend_string,
        name: *mut zend_string,
        callable_ht: *const HashTable,
        name_validation: php_dom_xpath_callback_name_validation,
        register_func: php_dom_xpath_callbacks_register_func_ctx,
    ) -> zend_result;
    fn php_dom_xpath_callbacks_update_single_method_handler(
        registry: *mut php_dom_xpath_callbacks,
        ctxt: xmlXPathContextPtr,
        ns: *mut zend_string,
        name: *mut zend_string,
        fcc: *const zend_fcall_info_cache,
        name_validation: php_dom_xpath_callback_name_validation,
        register_func: php_dom_xpath_callbacks_register_func_ctx,
    ) -> zend_result;
    fn php_dom_xpath_callbacks_call_php_ns(
        xpath_callbacks: *mut php_dom_xpath_callbacks,
        ctxt: xmlXPathParserContextPtr,
        num_args: ::core::ffi::c_int,
        evaluation_mode: php_dom_xpath_nodeset_evaluation_mode,
        intern: *mut dom_object,
        proxy_factory: php_dom_xpath_callbacks_proxy_factory,
    ) -> zend_result;
    fn php_dom_xpath_callbacks_call_custom_ns(
        xpath_callbacks: *mut php_dom_xpath_callbacks,
        ctxt: xmlXPathParserContextPtr,
        num_args: ::core::ffi::c_int,
        evaluation_mode: php_dom_xpath_nodeset_evaluation_mode,
        intern: *mut dom_object,
        proxy_factory: php_dom_xpath_callbacks_proxy_factory,
    ) -> zend_result;
    fn xsltXPathGetTransformContext(
        ctxt: xmlXPathParserContextPtr,
    ) -> xsltTransformContextPtr;
    fn xsltRegisterExtFunction(
        ctxt: xsltTransformContextPtr,
        name: *const xmlChar,
        URI: *const xmlChar,
        function: xmlXPathFunction,
    ) -> ::core::ffi::c_int;
    fn xsltNewTransformContext(
        style: xsltStylesheetPtr,
        doc: xmlDocPtr,
    ) -> xsltTransformContextPtr;
    fn xsltFreeTransformContext(ctxt: xsltTransformContextPtr);
    fn xsltApplyStylesheetUser(
        style: xsltStylesheetPtr,
        doc: xmlDocPtr,
        params: *mut *const ::core::ffi::c_char,
        output: *const ::core::ffi::c_char,
        profile: *mut FILE,
        userCtxt: xsltTransformContextPtr,
    ) -> xmlDocPtr;
    static mut xsltGenericError: xmlGenericErrorFunc;
    static mut xsltGenericErrorContext: *mut ::core::ffi::c_void;
    fn xsltSaveResultToFilename(
        URI: *const ::core::ffi::c_char,
        result: xmlDocPtr,
        style: xsltStylesheetPtr,
        compression: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xsltSaveResultToString(
        doc_txt_ptr: *mut *mut xmlChar,
        doc_txt_len: *mut ::core::ffi::c_int,
        result: xmlDocPtr,
        style: xsltStylesheetPtr,
    ) -> ::core::ffi::c_int;
    fn xsltQuoteOneUserParam(
        ctxt: xsltTransformContextPtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> ::core::ffi::c_int;
    static mut php_dom_ns_is_xmlns_magic_token: *const php_dom_ns_magic_token;
    fn php_dom_ns_is_fast(
        nodep: *const xmlNode,
        magic_token: *const php_dom_ns_magic_token,
    ) -> bool;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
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
pub type xmlChar = ::core::ffi::c_uchar;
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
pub struct _xmlNs {
    pub next: *mut _xmlNs,
    pub type_0: xmlNsType,
    pub href: *const xmlChar,
    pub prefix: *const xmlChar,
    pub _private: *mut ::core::ffi::c_void,
    pub context: *mut _xmlDoc,
}
pub type xmlElementType = xmlNsType;
pub type xmlNsType = ::core::ffi::c_uint;
pub const XML_DOCB_DOCUMENT_NODE: xmlNsType = 21;
pub const XML_XINCLUDE_END: xmlNsType = 20;
pub const XML_XINCLUDE_START: xmlNsType = 19;
pub const XML_NAMESPACE_DECL: xmlNsType = 18;
pub const XML_ENTITY_DECL: xmlNsType = 17;
pub const XML_ATTRIBUTE_DECL: xmlNsType = 16;
pub const XML_ELEMENT_DECL: xmlNsType = 15;
pub const XML_DTD_NODE: xmlNsType = 14;
pub const XML_HTML_DOCUMENT_NODE: xmlNsType = 13;
pub const XML_NOTATION_NODE: xmlNsType = 12;
pub const XML_DOCUMENT_FRAG_NODE: xmlNsType = 11;
pub const XML_DOCUMENT_TYPE_NODE: xmlNsType = 10;
pub const XML_DOCUMENT_NODE: xmlNsType = 9;
pub const XML_COMMENT_NODE: xmlNsType = 8;
pub const XML_PI_NODE: xmlNsType = 7;
pub const XML_ENTITY_NODE: xmlNsType = 6;
pub const XML_ENTITY_REF_NODE: xmlNsType = 5;
pub const XML_CDATA_SECTION_NODE: xmlNsType = 4;
pub const XML_TEXT_NODE: xmlNsType = 3;
pub const XML_ATTRIBUTE_NODE: xmlNsType = 2;
pub const XML_ELEMENT_NODE: xmlNsType = 1;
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
pub type xmlDictPtr = *mut xmlDict;
pub type xmlDict = _xmlDict;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlStructuredErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlErrorPtr) -> (),
>;
pub type xmlErrorPtr = *mut xmlError;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type xmlMallocFunc = Option<
    unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
>;
pub type xmlGenericErrorFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, ...) -> (),
>;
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
pub type xmlXPathContextPtr = *mut xmlXPathContext;
pub type xmlXPathContext = _xmlXPathContext;
pub type xmlXPathVariableLookupFunc = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const xmlChar,
        *const xmlChar,
    ) -> xmlXPathObjectPtr,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xsltNumberData {
    pub level: *const xmlChar,
    pub count: *const xmlChar,
    pub from: *const xmlChar,
    pub value: *const xmlChar,
    pub format: *const xmlChar,
    pub has_format: ::core::ffi::c_int,
    pub digitsPerGroup: ::core::ffi::c_int,
    pub groupingCharacter: ::core::ffi::c_int,
    pub groupingCharacterLen: ::core::ffi::c_int,
    pub doc: xmlDocPtr,
    pub node: xmlNodePtr,
    pub countPat: *mut _xsltCompMatch,
    pub fromPat: *mut _xsltCompMatch,
}
pub type xsltNumberData = _xsltNumberData;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xsltRuntimeExtra {
    pub info: *mut ::core::ffi::c_void,
    pub deallocate: xmlFreeFunc,
    pub val: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub ptr: *mut ::core::ffi::c_void,
    pub ival: ::core::ffi::c_int,
}
pub type xsltRuntimeExtra = _xsltRuntimeExtra;
pub type xsltRuntimeExtraPtr = *mut xsltRuntimeExtra;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xsltTemplate {
    pub next: *mut _xsltTemplate,
    pub style: *mut _xsltStylesheet,
    pub match_0: *mut xmlChar,
    pub priority: ::core::ffi::c_float,
    pub name: *const xmlChar,
    pub nameURI: *const xmlChar,
    pub mode: *const xmlChar,
    pub modeURI: *const xmlChar,
    pub content: xmlNodePtr,
    pub elem: xmlNodePtr,
    pub inheritedNsNr: ::core::ffi::c_int,
    pub inheritedNs: *mut xmlNsPtr,
    pub nbCalls: ::core::ffi::c_int,
    pub time: ::core::ffi::c_ulong,
    pub params: *mut ::core::ffi::c_void,
    pub templNr: ::core::ffi::c_int,
    pub templMax: ::core::ffi::c_int,
    pub templCalledTab: *mut xsltTemplatePtr,
    pub templCountTab: *mut ::core::ffi::c_int,
    pub position: ::core::ffi::c_int,
}
pub type xsltTemplatePtr = *mut xsltTemplate;
pub type xsltTemplate = _xsltTemplate;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xsltStylesheet {
    pub parent: *mut _xsltStylesheet,
    pub next: *mut _xsltStylesheet,
    pub imports: *mut _xsltStylesheet,
    pub docList: xsltDocumentPtr,
    pub doc: xmlDocPtr,
    pub stripSpaces: xmlHashTablePtr,
    pub stripAll: ::core::ffi::c_int,
    pub cdataSection: xmlHashTablePtr,
    pub variables: xsltStackElemPtr,
    pub templates: xsltTemplatePtr,
    pub templatesHash: xmlHashTablePtr,
    pub rootMatch: *mut _xsltCompMatch,
    pub keyMatch: *mut _xsltCompMatch,
    pub elemMatch: *mut _xsltCompMatch,
    pub attrMatch: *mut _xsltCompMatch,
    pub parentMatch: *mut _xsltCompMatch,
    pub textMatch: *mut _xsltCompMatch,
    pub piMatch: *mut _xsltCompMatch,
    pub commentMatch: *mut _xsltCompMatch,
    pub nsAliases: xmlHashTablePtr,
    pub attributeSets: xmlHashTablePtr,
    pub nsHash: xmlHashTablePtr,
    pub nsDefs: *mut ::core::ffi::c_void,
    pub keys: *mut ::core::ffi::c_void,
    pub method: *mut xmlChar,
    pub methodURI: *mut xmlChar,
    pub version: *mut xmlChar,
    pub encoding: *mut xmlChar,
    pub omitXmlDeclaration: ::core::ffi::c_int,
    pub decimalFormat: xsltDecimalFormatPtr,
    pub standalone: ::core::ffi::c_int,
    pub doctypePublic: *mut xmlChar,
    pub doctypeSystem: *mut xmlChar,
    pub indent: ::core::ffi::c_int,
    pub mediaType: *mut xmlChar,
    pub preComps: xsltElemPreCompPtr,
    pub warnings: ::core::ffi::c_int,
    pub errors: ::core::ffi::c_int,
    pub exclPrefix: *mut xmlChar,
    pub exclPrefixTab: *mut *mut xmlChar,
    pub exclPrefixNr: ::core::ffi::c_int,
    pub exclPrefixMax: ::core::ffi::c_int,
    pub _private: *mut ::core::ffi::c_void,
    pub extInfos: xmlHashTablePtr,
    pub extrasNr: ::core::ffi::c_int,
    pub includes: xsltDocumentPtr,
    pub dict: xmlDictPtr,
    pub attVTs: *mut ::core::ffi::c_void,
    pub defaultAlias: *const xmlChar,
    pub nopreproc: ::core::ffi::c_int,
    pub internalized: ::core::ffi::c_int,
    pub literal_result: ::core::ffi::c_int,
    pub principal: xsltStylesheetPtr,
    pub forwards_compatible: ::core::ffi::c_int,
    pub namedTemplates: xmlHashTablePtr,
    pub xpathCtxt: xmlXPathContextPtr,
}
pub type xsltStylesheetPtr = *mut xsltStylesheet;
pub type xsltStylesheet = _xsltStylesheet;
pub type xsltDocumentPtr = *mut xsltDocument;
pub type xsltDocument = _xsltDocument;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xsltDocument {
    pub next: *mut _xsltDocument,
    pub main: ::core::ffi::c_int,
    pub doc: xmlDocPtr,
    pub keys: *mut ::core::ffi::c_void,
    pub includes: *mut _xsltDocument,
    pub preproc: ::core::ffi::c_int,
    pub nbKeysComputed: ::core::ffi::c_int,
}
pub type xsltElemPreCompPtr = *mut xsltElemPreComp;
pub type xsltElemPreComp = _xsltElemPreComp;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xsltElemPreComp {
    pub next: xsltElemPreCompPtr,
    pub type_0: xsltStyleType,
    pub func: xsltTransformFunction,
    pub inst: xmlNodePtr,
    pub free: xsltElemPreCompDeallocator,
}
pub type xsltElemPreCompDeallocator = Option<
    unsafe extern "C" fn(xsltElemPreCompPtr) -> (),
>;
pub type xsltTransformFunction = Option<
    unsafe extern "C" fn(
        xsltTransformContextPtr,
        xmlNodePtr,
        xmlNodePtr,
        xsltElemPreCompPtr,
    ) -> (),
>;
pub type xsltTransformContextPtr = *mut xsltTransformContext;
pub type xsltTransformContext = _xsltTransformContext;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xsltTransformContext {
    pub style: xsltStylesheetPtr,
    pub type_0: xsltOutputType,
    pub templ: xsltTemplatePtr,
    pub templNr: ::core::ffi::c_int,
    pub templMax: ::core::ffi::c_int,
    pub templTab: *mut xsltTemplatePtr,
    pub vars: xsltStackElemPtr,
    pub varsNr: ::core::ffi::c_int,
    pub varsMax: ::core::ffi::c_int,
    pub varsTab: *mut xsltStackElemPtr,
    pub varsBase: ::core::ffi::c_int,
    pub extFunctions: xmlHashTablePtr,
    pub extElements: xmlHashTablePtr,
    pub extInfos: xmlHashTablePtr,
    pub mode: *const xmlChar,
    pub modeURI: *const xmlChar,
    pub docList: xsltDocumentPtr,
    pub document: xsltDocumentPtr,
    pub node: xmlNodePtr,
    pub nodeList: xmlNodeSetPtr,
    pub output: xmlDocPtr,
    pub insert: xmlNodePtr,
    pub xpathCtxt: xmlXPathContextPtr,
    pub state: xsltTransformState,
    pub globalVars: xmlHashTablePtr,
    pub inst: xmlNodePtr,
    pub xinclude: ::core::ffi::c_int,
    pub outputFile: *const ::core::ffi::c_char,
    pub profile: ::core::ffi::c_int,
    pub prof: ::core::ffi::c_long,
    pub profNr: ::core::ffi::c_int,
    pub profMax: ::core::ffi::c_int,
    pub profTab: *mut ::core::ffi::c_long,
    pub _private: *mut ::core::ffi::c_void,
    pub extrasNr: ::core::ffi::c_int,
    pub extrasMax: ::core::ffi::c_int,
    pub extras: xsltRuntimeExtraPtr,
    pub styleList: xsltDocumentPtr,
    pub sec: *mut ::core::ffi::c_void,
    pub error: xmlGenericErrorFunc,
    pub errctx: *mut ::core::ffi::c_void,
    pub sortfunc: xsltSortFunc,
    pub tmpRVT: xmlDocPtr,
    pub persistRVT: xmlDocPtr,
    pub ctxtflags: ::core::ffi::c_int,
    pub lasttext: *const xmlChar,
    pub lasttsize: ::core::ffi::c_int,
    pub lasttuse: ::core::ffi::c_int,
    pub debugStatus: ::core::ffi::c_int,
    pub traceCode: *mut ::core::ffi::c_ulong,
    pub parserOptions: ::core::ffi::c_int,
    pub dict: xmlDictPtr,
    pub tmpDoc: xmlDocPtr,
    pub internalized: ::core::ffi::c_int,
    pub nbKeys: ::core::ffi::c_int,
    pub hasTemplKeyPatterns: ::core::ffi::c_int,
    pub currentTemplateRule: xsltTemplatePtr,
    pub initialContextNode: xmlNodePtr,
    pub initialContextDoc: xmlDocPtr,
    pub cache: xsltTransformCachePtr,
    pub contextVariable: *mut ::core::ffi::c_void,
    pub localRVT: xmlDocPtr,
    pub localRVTBase: xmlDocPtr,
    pub keyInitLevel: ::core::ffi::c_int,
    pub depth: ::core::ffi::c_int,
    pub maxTemplateDepth: ::core::ffi::c_int,
    pub maxTemplateVars: ::core::ffi::c_int,
    pub opLimit: ::core::ffi::c_ulong,
    pub opCount: ::core::ffi::c_ulong,
    pub sourceDocDirty: ::core::ffi::c_int,
    pub currentId: ::core::ffi::c_ulong,
    pub newLocale: xsltNewLocaleFunc,
    pub freeLocale: xsltFreeLocaleFunc,
    pub genSortKey: xsltGenSortKeyFunc,
}
pub type xsltGenSortKeyFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> *mut xmlChar,
>;
pub type xsltFreeLocaleFunc = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type xsltNewLocaleFunc = Option<
    unsafe extern "C" fn(*const xmlChar, ::core::ffi::c_int) -> *mut ::core::ffi::c_void,
>;
pub type xsltTransformCachePtr = *mut xsltTransformCache;
pub type xsltTransformCache = _xsltTransformCache;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xsltTransformCache {
    pub RVT: xmlDocPtr,
    pub nbRVT: ::core::ffi::c_int,
    pub stackItems: xsltStackElemPtr,
    pub nbStackItems: ::core::ffi::c_int,
}
pub type xsltStackElemPtr = *mut xsltStackElem;
pub type xsltStackElem = _xsltStackElem;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xsltStackElem {
    pub next: *mut _xsltStackElem,
    pub comp: xsltStylePreCompPtr,
    pub computed: ::core::ffi::c_int,
    pub name: *const xmlChar,
    pub nameURI: *const xmlChar,
    pub select: *const xmlChar,
    pub tree: xmlNodePtr,
    pub value: xmlXPathObjectPtr,
    pub fragment: xmlDocPtr,
    pub level: ::core::ffi::c_int,
    pub context: xsltTransformContextPtr,
    pub flags: ::core::ffi::c_int,
}
pub type xsltStylePreCompPtr = *mut xsltStylePreComp;
pub type xsltStylePreComp = _xsltStylePreComp;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xsltStylePreComp {
    pub next: xsltElemPreCompPtr,
    pub type_0: xsltStyleType,
    pub func: xsltTransformFunction,
    pub inst: xmlNodePtr,
    pub stype: *const xmlChar,
    pub has_stype: ::core::ffi::c_int,
    pub number: ::core::ffi::c_int,
    pub order: *const xmlChar,
    pub has_order: ::core::ffi::c_int,
    pub descending: ::core::ffi::c_int,
    pub lang: *const xmlChar,
    pub has_lang: ::core::ffi::c_int,
    pub case_order: *const xmlChar,
    pub lower_first: ::core::ffi::c_int,
    pub use_0: *const xmlChar,
    pub has_use: ::core::ffi::c_int,
    pub noescape: ::core::ffi::c_int,
    pub name: *const xmlChar,
    pub has_name: ::core::ffi::c_int,
    pub ns: *const xmlChar,
    pub has_ns: ::core::ffi::c_int,
    pub mode: *const xmlChar,
    pub modeURI: *const xmlChar,
    pub test: *const xmlChar,
    pub templ: xsltTemplatePtr,
    pub select: *const xmlChar,
    pub ver11: ::core::ffi::c_int,
    pub filename: *const xmlChar,
    pub has_filename: ::core::ffi::c_int,
    pub numdata: xsltNumberData,
    pub comp: xmlXPathCompExprPtr,
    pub nsList: *mut xmlNsPtr,
    pub nsNr: ::core::ffi::c_int,
}
pub type xsltStyleType = ::core::ffi::c_uint;
pub const XSLT_FUNC_EXTENSION: xsltStyleType = 22;
pub const XSLT_FUNC_WHEN: xsltStyleType = 21;
pub const XSLT_FUNC_VARIABLE: xsltStyleType = 20;
pub const XSLT_FUNC_PARAM: xsltStyleType = 19;
pub const XSLT_FUNC_WITHPARAM: xsltStyleType = 18;
pub const XSLT_FUNC_DOCUMENT: xsltStyleType = 17;
pub const XSLT_FUNC_FOREACH: xsltStyleType = 16;
pub const XSLT_FUNC_IF: xsltStyleType = 15;
pub const XSLT_FUNC_CHOOSE: xsltStyleType = 14;
pub const XSLT_FUNC_APPLYTEMPLATES: xsltStyleType = 13;
pub const XSLT_FUNC_CALLTEMPLATE: xsltStyleType = 12;
pub const XSLT_FUNC_APPLYIMPORTS: xsltStyleType = 11;
pub const XSLT_FUNC_NUMBER: xsltStyleType = 10;
pub const XSLT_FUNC_VALUEOF: xsltStyleType = 9;
pub const XSLT_FUNC_COPYOF: xsltStyleType = 8;
pub const XSLT_FUNC_PI: xsltStyleType = 7;
pub const XSLT_FUNC_COMMENT: xsltStyleType = 6;
pub const XSLT_FUNC_ATTRIBUTE: xsltStyleType = 5;
pub const XSLT_FUNC_ELEMENT: xsltStyleType = 4;
pub const XSLT_FUNC_TEXT: xsltStyleType = 3;
pub const XSLT_FUNC_SORT: xsltStyleType = 2;
pub const XSLT_FUNC_COPY: xsltStyleType = 1;
pub type xsltSortFunc = Option<
    unsafe extern "C" fn(
        xsltTransformContextPtr,
        *mut xmlNodePtr,
        ::core::ffi::c_int,
    ) -> (),
>;
pub type xsltTransformState = ::core::ffi::c_uint;
pub const XSLT_STATE_STOPPED: xsltTransformState = 2;
pub const XSLT_STATE_ERROR: xsltTransformState = 1;
pub const XSLT_STATE_OK: xsltTransformState = 0;
pub type xsltOutputType = ::core::ffi::c_uint;
pub const XSLT_OUTPUT_TEXT: xsltOutputType = 2;
pub const XSLT_OUTPUT_HTML: xsltOutputType = 1;
pub const XSLT_OUTPUT_XML: xsltOutputType = 0;
pub type xsltDecimalFormatPtr = *mut xsltDecimalFormat;
pub type xsltDecimalFormat = _xsltDecimalFormat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xsltDecimalFormat {
    pub next: *mut _xsltDecimalFormat,
    pub name: *mut xmlChar,
    pub digit: *mut xmlChar,
    pub patternSeparator: *mut xmlChar,
    pub minusSign: *mut xmlChar,
    pub infinity: *mut xmlChar,
    pub noNumber: *mut xmlChar,
    pub decimalPoint: *mut xmlChar,
    pub grouping: *mut xmlChar,
    pub percent: *mut xmlChar,
    pub permille: *mut xmlChar,
    pub zeroDigit: *mut xmlChar,
    pub nsUri: *const xmlChar,
}
pub type xsltSecurityPrefs = _xsltSecurityPrefs;
pub type xsltSecurityPrefsPtr = *mut xsltSecurityPrefs;
pub type xsltSecurityOption = ::core::ffi::c_uint;
pub const XSLT_SECPREF_WRITE_NETWORK: xsltSecurityOption = 5;
pub const XSLT_SECPREF_READ_NETWORK: xsltSecurityOption = 4;
pub const XSLT_SECPREF_CREATE_DIRECTORY: xsltSecurityOption = 3;
pub const XSLT_SECPREF_WRITE_FILE: xsltSecurityOption = 2;
pub const XSLT_SECPREF_READ_FILE: xsltSecurityOption = 1;
pub type xsltSecurityCheck = Option<
    unsafe extern "C" fn(
        xsltSecurityPrefsPtr,
        xsltTransformContextPtr,
        *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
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
pub type libxml_doc_props = _libxml_doc_props;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_libxml_cache_tag {
    pub modification_nr: size_t,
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
pub type _php_libxml_class_type = ::core::ffi::c_uint;
pub const PHP_LIBXML_CLASS_MODERN: _php_libxml_class_type = 2;
pub const PHP_LIBXML_CLASS_LEGACY: _php_libxml_class_type = 1;
pub const PHP_LIBXML_CLASS_UNSET: _php_libxml_class_type = 0;
pub type php_libxml_class_type = _php_libxml_class_type;
pub type php_libxml_quirks_mode = ::core::ffi::c_uint;
pub const PHP_LIBXML_LIMITED_QUIRKS: php_libxml_quirks_mode = 2;
pub const PHP_LIBXML_QUIRKS: php_libxml_quirks_mode = 1;
pub const PHP_LIBXML_NO_QUIRKS: php_libxml_quirks_mode = 0;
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
// Hand-written bitfield accessors (round 532, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type php_libxml_ref_obj = _php_libxml_ref_obj;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_node_ptr {
    pub node: xmlNodePtr,
    pub refcount: ::core::ffi::c_uint,
    pub _private: *mut ::core::ffi::c_void,
}
pub type php_libxml_node_ptr = _php_libxml_node_ptr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_libxml_node_object {
    pub node: *mut php_libxml_node_ptr,
    pub document: *mut php_libxml_ref_obj,
    pub std: zend_object,
}
pub type php_libxml_node_object = _php_libxml_node_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _dom_object {
    pub ptr: *mut ::core::ffi::c_void,
    pub document: *mut php_libxml_ref_obj,
    pub prop_handler: *mut HashTable,
    pub std: zend_object,
}
pub type dom_object = _dom_object;
pub type php_dom_register_functions_mode = ::core::ffi::c_uint;
pub const PHP_DOM_REG_FUNC_MODE_SET: php_dom_register_functions_mode = 2;
pub const PHP_DOM_REG_FUNC_MODE_ALL: php_dom_register_functions_mode = 1;
pub const PHP_DOM_REG_FUNC_MODE_NONE: php_dom_register_functions_mode = 0;
pub type php_dom_xpath_nodeset_evaluation_mode = ::core::ffi::c_uint;
pub const PHP_DOM_XPATH_EVALUATE_NODESET_TO_NODESET: php_dom_xpath_nodeset_evaluation_mode = 1;
pub const PHP_DOM_XPATH_EVALUATE_NODESET_TO_STRING: php_dom_xpath_nodeset_evaluation_mode = 0;
pub type php_dom_xpath_callbacks_proxy_factory = Option<
    unsafe extern "C" fn(
        xmlNodePtr,
        *mut zval,
        *mut dom_object,
        xmlXPathParserContextPtr,
    ) -> (),
>;
pub type php_dom_xpath_callbacks_register_func_ctx = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const zend_string,
        *const zend_string,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_xpath_callback_ns {
    pub functions: HashTable,
    pub mode: php_dom_register_functions_mode,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_xpath_callbacks {
    pub php_ns: *mut php_dom_xpath_callback_ns,
    pub namespaces: *mut HashTable,
    pub node_list: *mut HashTable,
}
pub type php_dom_xpath_callback_name_validation = ::core::ffi::c_uint;
pub const PHP_DOM_XPATH_CALLBACK_NAME_VALIDATE_NCNAME: php_dom_xpath_callback_name_validation = 1;
pub const PHP_DOM_XPATH_CALLBACK_NAME_VALIDATE_NULLS: php_dom_xpath_callback_name_validation = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xsl_object {
    pub ptr: *mut ::core::ffi::c_void,
    pub parameter: *mut HashTable,
    pub transform_depth: uint32_t,
    pub hasKeys: bool,
    pub sheet_ref_obj: *mut php_libxml_ref_obj,
    pub securityPrefs: zend_long,
    pub xpath_callbacks: php_dom_xpath_callbacks,
    pub doc: *mut php_libxml_node_object,
    pub profiling: *mut zend_string,
    pub std: zend_object,
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const BP_VAR_R: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK_OR_NULL: ::core::ffi::c_int = 12
    as ::core::ffi::c_int;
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
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_path_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if !zend_parse_arg_str(arg, dest, check_null, arg_num)
        || php_zend_type_core::ptr_is_present((*dest).is_null())
            && zend_str_has_nul_byte(*dest) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
    {
        return 0 as ::core::ffi::c_int != 0;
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
unsafe extern "C" fn zend_parse_arg_array_ht_or_str(
    mut arg: *mut zval,
    mut dest_ht: *mut *mut HashTable,
    mut dest_str: *mut *mut zend_string,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = (*arg).value.arr as *mut HashTable;
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        return zend_parse_arg_str_slow(arg, dest_str, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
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
unsafe extern "C" fn zend_string_safe_alloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_safe_falloc(n, m, l, persistent, false_0 != 0);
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
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_string(mut op: *mut zval) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut ret: *mut zend_string = zend_string_copy(
            (*op).value.str_0 as *mut zend_string,
        ) as *mut zend_string;
        return ret;
    } else {
        return zval_try_get_string_func(op)
    };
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
pub const XSL_SECPREF_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XSL_SECPREF_READ_FILE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XSL_SECPREF_WRITE_FILE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const XSL_SECPREF_CREATE_DIRECTORY: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const XSL_SECPREF_READ_NETWORK: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const XSL_SECPREF_WRITE_NETWORK: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn php_xsl_fetch_object(mut obj: *mut zend_object) -> *mut xsl_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(80 as ::core::ffi::c_ulong as isize)) as *mut xsl_object;
}
pub const XML_DETECT_IDS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XML_COMPLETE_ATTRS: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const XSLT_NAMESPACE: *const xmlChar = b"http://www.w3.org/1999/XSL/Transform\0"
    as *const u8 as *const ::core::ffi::c_char as *const xmlChar;
#[inline]
unsafe extern "C" fn php_libxml_node_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_libxml_node_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-((*(*obj).handlers).offset as isize)) as *mut php_libxml_node_object;
}
#[inline(always)]
unsafe extern "C" fn php_dom_next_in_tree_order(
    mut nodep: *const xmlNode,
    mut basep: *const xmlNode,
) -> xmlNodePtr {
    if (*nodep).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::ptr_is_present((*nodep).children.is_null())
    {
        return (*nodep).children as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present((*nodep).next.is_null()) {
        return (*nodep).next as xmlNodePtr
    } else {
        loop {
            nodep = (*nodep).parent;
            if nodep == basep {
                return ::core::ptr::null_mut::<xmlNode>();
            }
            if php_zend_type_core::ptr_is_absent(nodep.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Current node in traversal is not in the document. Please report this as a bug in php-src.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return ::core::ptr::null_mut::<xmlNode>();
            }
            if php_zend_type_core::ptr_is_present((*nodep).next.is_null()) {
                break;
            }
        }
        return (*nodep).next as xmlNodePtr;
    };
}
unsafe extern "C" fn php_xsl_xslt_apply_params(
    mut ctxt: xsltTransformContextPtr,
    mut params: *mut HashTable,
) -> zend_result {
    let mut string_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = params;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            string_key = (*_p).key as *mut zend_string;
            value = _z;
            let mut result: ::core::ffi::c_int = xsltQuoteOneUserParam(
                ctxt,
                &raw mut (*string_key).val as *mut ::core::ffi::c_char as *const xmlChar,
                &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char
                    as *const xmlChar,
            );
            if result < 0 as ::core::ffi::c_int {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Could not apply parameter \"%s\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*string_key).val as *mut ::core::ffi::c_char,
                );
                return FAILURE;
            }
        }
        _p = _p.offset(1);
    }
    return SUCCESS;
}
unsafe extern "C" fn xsl_proxy_factory(
    mut node: xmlNodePtr,
    mut child: *mut zval,
    mut intern: *mut dom_object,
    mut ctxt: xmlXPathParserContextPtr,
) {
    let mut transform_ctxt: xsltTransformContextPtr = (*(*ctxt).context).extra
        as xsltTransformContextPtr;
    if (*node).doc != (*(*transform_ctxt).document).doc {
        node = xmlDocCopyNode(
            node,
            (*(*intern).document).ptr as xmlDocPtr,
            1 as ::core::ffi::c_int,
        );
    }
    php_dom_create_object(node, child, intern);
}
unsafe extern "C" fn xsl_ext_fetch_intern(
    mut ctxt: xmlXPathParserContextPtr,
) -> *mut xsl_object {
    if !zend_is_executing() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        xsltGenericError
            .expect(
                "non-null function pointer",
            )(
            xsltGenericErrorContext,
            b"xsltExtFunctionTest: Function called from outside of PHP\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<xsl_object>();
    }
    let mut tctxt: xsltTransformContextPtr = xsltXPathGetTransformContext(ctxt);
    if php_zend_type_core::ptr_is_absent(tctxt.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        xsltGenericError
            .expect(
                "non-null function pointer",
            )(
            xsltGenericErrorContext,
            b"xsltExtFunctionTest: failed to get the transformation context\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<xsl_object>();
    }
    let mut intern: *mut xsl_object = (*tctxt)._private as *mut xsl_object;
    if php_zend_type_core::ptr_is_absent(intern.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        xsltGenericError
            .expect(
                "non-null function pointer",
            )(
            xsltGenericErrorContext,
            b"xsltExtFunctionTest: failed to get the internal object\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<xsl_object>();
    }
    return intern;
}
unsafe extern "C" fn xsl_ext_function_php(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: ::core::ffi::c_int,
    mut evaluation_mode: php_dom_xpath_nodeset_evaluation_mode,
) {
    let mut intern: *mut xsl_object = xsl_ext_fetch_intern(ctxt);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        php_dom_xpath_callbacks_clean_argument_stack(ctxt, nargs as uint32_t);
    } else {
        php_dom_xpath_callbacks_call_php_ns(
            &raw mut (*intern).xpath_callbacks,
            ctxt,
            nargs,
            evaluation_mode,
            (*intern).doc as *mut dom_object,
            Some(
                xsl_proxy_factory
                    as unsafe extern "C" fn(
                        xmlNodePtr,
                        *mut zval,
                        *mut dom_object,
                        xmlXPathParserContextPtr,
                    ) -> (),
            ),
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn xsl_ext_function_string_php(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: ::core::ffi::c_int,
) {
    xsl_ext_function_php(ctxt, nargs, PHP_DOM_XPATH_EVALUATE_NODESET_TO_STRING);
}
#[no_mangle]
pub unsafe extern "C" fn xsl_ext_function_object_php(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: ::core::ffi::c_int,
) {
    xsl_ext_function_php(ctxt, nargs, PHP_DOM_XPATH_EVALUATE_NODESET_TO_NODESET);
}
unsafe extern "C" fn xsl_ext_function_trampoline(
    mut ctxt: xmlXPathParserContextPtr,
    mut nargs: ::core::ffi::c_int,
) {
    let mut intern: *mut xsl_object = xsl_ext_fetch_intern(ctxt);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        php_dom_xpath_callbacks_clean_argument_stack(ctxt, nargs as uint32_t);
    } else {
        php_dom_xpath_callbacks_call_custom_ns(
            &raw mut (*intern).xpath_callbacks,
            ctxt,
            nargs,
            PHP_DOM_XPATH_EVALUATE_NODESET_TO_NODESET,
            (*intern).doc as *mut dom_object,
            Some(
                xsl_proxy_factory
                    as unsafe extern "C" fn(
                        xmlNodePtr,
                        *mut zval,
                        *mut dom_object,
                        xmlXPathParserContextPtr,
                    ) -> (),
            ),
        );
    };
}
unsafe extern "C" fn xsl_add_ns_def(mut node: xmlNodePtr) {
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut attr: xmlAttrPtr = (*node).properties as xmlAttrPtr;
        while php_zend_type_core::ptr_is_present(attr.is_null()) {
            if php_dom_ns_is_fast(
                attr as *const xmlNode,
                php_dom_ns_is_xmlns_magic_token,
            ) {
                let mut ns: xmlNsPtr = xmlMalloc
                    .expect(
                        "non-null function pointer",
                    )(::core::mem::size_of::<xmlNs>() as size_t) as xmlNsPtr;
                if php_zend_type_core::ptr_is_absent(ns.is_null()) {
                    return;
                }
                let mut should_free: bool = false;
                let mut attr_value: *mut xmlChar = php_libxml_attr_value(
                    attr as *const xmlAttr,
                    &raw mut should_free,
                );
                memset(
                    ns as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<xmlNs>() as size_t,
                );
                (*ns).type_0 = XML_NAMESPACE_DECL;
                (*ns).href = if php_zend_type_core::value_is_nonzero(should_free as ::core::ffi::c_int) {
                    attr_value
                } else {
                    xmlStrdup(attr_value)
                };
                (*ns).prefix = if !(*(*attr).ns).prefix.is_null() {
                    xmlStrdup((*attr).name)
                } else {
                    ::core::ptr::null_mut::<xmlChar>()
                };
                (*ns).next = (*node).nsDef as *mut _xmlNs;
                (*node).nsDef = ns as *mut xmlNs;
            }
            attr = (*attr).next as xmlAttrPtr;
        }
    }
}
unsafe extern "C" fn xsl_add_ns_defs(mut doc: xmlDocPtr) {
    let mut base: xmlNodePtr = doc as xmlNodePtr;
    let mut node: xmlNodePtr = (*base).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        xsl_add_ns_def(node);
        node = php_dom_next_in_tree_order(
            node as *const xmlNode,
            base as *const xmlNode,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_importStylesheet(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut newdoc: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut sheetp: xsltStylesheetPtr = ::core::ptr::null_mut::<xsltStylesheet>();
    let mut clone_docu: bool = false_0 != 0;
    let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
    let mut cloneDocu: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut clone_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut owner_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut member: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    id = &raw mut (*execute_data).This;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"o\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut docp,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut intern: *mut xsl_object = php_xsl_fetch_object(
        (*id).value.obj as *mut zend_object,
    );
    if (php_zend_type_core::value_is_positive((*intern).transform_depth)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot call XSLTProcessor::importStylesheet() while a transformation is in progress\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    nodep = php_libxml_import_node(docp) as *mut xmlNode;
    if php_zend_type_core::ptr_is_absent(nodep.is_null()) {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be a valid XML node\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*(*docp).value.obj).handlers).clone_obj.is_none() {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be a cloneable node\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    owner_zv.u1.type_info = IS_UNDEF as uint32_t;
    if (*nodep).type_0 as ::core::ffi::c_uint
        != XML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*nodep).type_0 as ::core::ffi::c_uint
            != XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_absent((*nodep).doc.is_null()) {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be part of a document\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        let mut nodeobj: *mut dom_object = ((*docp).value.obj
            as *mut ::core::ffi::c_char)
            .offset(-((*(*(*docp).value.obj).handlers).offset as isize))
            as *mut dom_object;
        php_dom_create_object((*nodep).doc as xmlNodePtr, &raw mut owner_zv, nodeobj);
        docp = &raw mut owner_zv;
    }
    let mut clone: *mut zend_object = (*(*(*docp).value.obj).handlers)
        .clone_obj
        .expect("non-null function pointer")((*docp).value.obj as *mut zend_object);
    zval_ptr_dtor(&raw mut owner_zv);
    if php_zend_type_core::ptr_is_absent(clone.is_null()) {
        return;
    }
    let mut __z: *mut zval = &raw mut clone_zv;
    (*__z).value.obj = clone as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    nodep = php_libxml_import_node(&raw mut clone_zv) as *mut xmlNode;
    if php_zend_type_core::ptr_is_present(nodep.is_null()) {
        newdoc = (*nodep).doc as *mut xmlDoc;
    }
    if php_zend_type_core::ptr_is_absent(newdoc.is_null()) {
        zend_object_release(clone);
        zend_argument_type_error(
            1 as uint32_t,
            b"must be a valid XML node\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut clone_lxml_obj: *mut php_libxml_node_object = php_libxml_node_fetch_object(
        clone_zv.value.obj as *mut zend_object,
    );
    if zend_gc_refcount(&raw mut (*clone).gc) > 1 as uint32_t
        || (*(*clone_lxml_obj).document).refcount > 1 as ::core::ffi::c_uint
    {
        zend_object_release(clone);
        zend_argument_value_error(
            1 as uint32_t,
            b"must not have its clone retained by __clone()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut xml_old_loadsubset_parse: ::core::ffi::c_int = *__xmlLoadExtDtdDefaultValue();
    *__xmlLoadExtDtdDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_validate_parse: ::core::ffi::c_int = *__xmlDoValidityCheckingDefaultValue();
    *__xmlDoValidityCheckingDefaultValue() = 0 as ::core::ffi::c_int;
    let mut xml_old_pedantic_parse: ::core::ffi::c_int = xmlPedanticParserDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_substitute_parse: ::core::ffi::c_int = xmlSubstituteEntitiesDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_linenrs_parse: ::core::ffi::c_int = xmlLineNumbersDefault(
        0 as ::core::ffi::c_int,
    );
    let mut xml_old_blanks_parse: ::core::ffi::c_int = xmlKeepBlanksDefault(
        1 as ::core::ffi::c_int,
    );
    xmlSubstituteEntitiesDefault(1 as ::core::ffi::c_int);
    *__xmlLoadExtDtdDefaultValue() = XML_DETECT_IDS | XML_COMPLETE_ATTRS;
    if (*(*clone_lxml_obj).document).class_type() as ::core::ffi::c_int
        == PHP_LIBXML_CLASS_MODERN as ::core::ffi::c_int
    {
        xsl_add_ns_defs(newdoc as xmlDocPtr);
    }
    sheetp = xsltParseStylesheetDoc(newdoc as xmlDocPtr);
    *__xmlLoadExtDtdDefaultValue() = xml_old_loadsubset_parse;
    *__xmlDoValidityCheckingDefaultValue() = xml_old_validate_parse;
    xmlPedanticParserDefault(xml_old_pedantic_parse);
    xmlSubstituteEntitiesDefault(xml_old_substitute_parse);
    xmlLineNumbersDefault(xml_old_linenrs_parse);
    xmlKeepBlanksDefault(xml_old_blanks_parse);
    if php_zend_type_core::ptr_is_absent(sheetp.is_null()) {
        zend_object_release(clone);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*(*clone_lxml_obj).document).ptr = NULL_0;
    if php_zend_type_core::ptr_is_present((*intern).sheet_ref_obj.is_null()) {
        php_libxml_decrement_doc_ref_directly((*intern).sheet_ref_obj);
    }
    (*intern).sheet_ref_obj = (*clone_lxml_obj).document;
    (*(*intern).sheet_ref_obj).refcount = (*(*intern).sheet_ref_obj)
        .refcount
        .wrapping_add(1);
    zend_object_release(clone);
    member = zend_string_init(
        b"cloneDocument\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"cloneDocument\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    cloneDocu = zend_std_read_property(
        (*id).value.obj as *mut zend_object,
        member,
        BP_VAR_R,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        &raw mut rv,
    ) as *mut zval;
    clone_docu = zend_is_true(cloneDocu);
    zend_string_release_ex(member as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    if !clone_docu {
        nodep = xmlDocGetRootElement((*sheetp).doc as *const xmlDoc) as *mut xmlNode;
        if php_zend_type_core::ptr_is_present(nodep.is_null())
            && {
                nodep = (*nodep).children as *mut xmlNode;
                php_zend_type_core::ptr_is_present(nodep.is_null())
            }
        {
            while php_zend_type_core::ptr_is_present(nodep.is_null()) {
                if (*nodep).type_0 as ::core::ffi::c_uint
                    == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    && xmlStrEqual(
                        (*nodep).name,
                        b"key\0" as *const u8 as *const ::core::ffi::c_char
                            as *const xmlChar,
                    ) != 0 && xmlStrEqual((*(*nodep).ns).href, XSLT_NAMESPACE) != 0
                {
                    (*intern).hasKeys = true_0 != 0;
                    break;
                } else {
                    nodep = (*nodep).next as *mut xmlNode;
                }
            }
        }
    } else {
        (*intern).hasKeys = true_0 != 0;
    }
    xsl_free_sheet(intern);
    php_xsl_set_object(id, sheetp as *mut ::core::ffi::c_void);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn php_xsl_delayed_lib_registration(
    mut ctxt: *mut ::core::ffi::c_void,
    mut ns: *const zend_string,
    mut name: *const zend_string,
) {
    let mut xsl: xsltTransformContextPtr = ctxt as xsltTransformContextPtr;
    xsltRegisterExtFunction(
        xsl,
        &raw const (*name).val as *const ::core::ffi::c_char as *const xmlChar,
        &raw const (*ns).val as *const ::core::ffi::c_char as *const xmlChar,
        Some(
            xsl_ext_function_trampoline
                as unsafe extern "C" fn(
                    xmlXPathParserContextPtr,
                    ::core::ffi::c_int,
                ) -> (),
        ),
    );
}
unsafe extern "C" fn php_xsl_apply_stylesheet(
    mut id: *mut zval,
    mut intern: *mut xsl_object,
    mut style: xsltStylesheetPtr,
    mut docp: *mut zval,
) -> xmlDocPtr {
    let mut max_template_depth: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut max_template_vars: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut secPrefsValue: zend_long = 0;
    let mut current_block: u64;
    let mut newdocp: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut doc: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut ctxt: xsltTransformContextPtr = ::core::ptr::null_mut::<
        xsltTransformContext,
    >();
    let mut object: *mut php_libxml_node_object = ::core::ptr::null_mut::<
        php_libxml_node_object,
    >();
    let mut doXInclude: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut member: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut f: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut secPrefsError: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut secPrefs: xsltSecurityPrefsPtr = ::core::ptr::null_mut::<
        xsltSecurityPrefs,
    >();
    node = php_libxml_import_node(docp);
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        doc = (*node).doc as xmlDocPtr;
    }
    if php_zend_type_core::ptr_is_absent(doc.is_null()) {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be a valid XML node\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<xmlDoc>();
    }
    if php_zend_type_core::ptr_is_absent(style.is_null()) {
        let mut name: *mut zend_string = get_active_function_or_method_name();
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"%s() can only be called after a stylesheet has been imported\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(name as *mut zend_string);
        return ::core::ptr::null_mut::<xmlDoc>();
    }
    (*intern).transform_depth = (*intern).transform_depth.wrapping_add(1);
    if php_zend_type_core::ptr_is_present((*intern).profiling.is_null()) {
        if php_check_open_basedir(
            &raw mut (*(*intern).profiling).val as *mut ::core::ffi::c_char,
        ) != 0
        {
            f = ::core::ptr::null_mut::<FILE>();
        } else {
            f = fopen(
                &raw mut (*(*intern).profiling).val as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
        }
    } else {
        f = ::core::ptr::null_mut::<FILE>();
    }
    (*intern).doc = (if 0 != 0 {
        if ::core::mem::size_of::<php_libxml_node_object>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 16 as usize
        {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 24 as usize
        {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 32 as usize
        {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 40 as usize
        {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 48 as usize
        {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 56 as usize
        {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 64 as usize
        {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 80 as usize
        {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 96 as usize
        {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_libxml_node_object>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_libxml_node_object>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_libxml_node_object>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_libxml_node_object>() as size_t)
    }) as *mut php_libxml_node_object;
    memset(
        (*intern).doc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_libxml_node_object>() as size_t,
    );
    if (*intern).hasKeys {
        doc = xmlCopyDoc(doc, 1 as ::core::ffi::c_int);
    } else {
        object = php_libxml_node_fetch_object((*docp).value.obj as *mut zend_object);
        (*(*intern).doc).document = (*object).document;
    }
    php_libxml_increment_doc_ref((*intern).doc, doc);
    ctxt = xsltNewTransformContext(style, doc);
    (*ctxt)._private = intern as *mut ::core::ffi::c_void;
    if php_zend_type_core::ptr_is_present((*intern).parameter.is_null()) {
        let mut status: zend_result = php_xsl_xslt_apply_params(
            ctxt,
            (*intern).parameter,
        );
        if (status as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && php_zend_type_core::ptr_is_present(executor_globals.exception.is_null())
        {
            current_block = 9711488891597386267;
        } else {
            current_block = 5494826135382683477;
        }
    } else {
        current_block = 5494826135382683477;
    }
    match current_block {
        5494826135382683477 => {
            member = zend_string_init(
                b"doXInclude\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"doXInclude\0" as *const u8 as *const ::core::ffi::c_char),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            doXInclude = zend_std_read_property(
                (*id).value.obj as *mut zend_object,
                member,
                BP_VAR_R,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
                &raw mut rv,
            ) as *mut zval;
            (*ctxt).xinclude = zend_is_true(doXInclude) as ::core::ffi::c_int;
            zend_string_release_ex(
                member as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            max_template_depth = xsl_prop_max_template_depth(
                (*id).value.obj as *mut zend_object,
            );
            (*ctxt).maxTemplateDepth = (*max_template_depth).value.lval
                as ::core::ffi::c_int;
            max_template_vars = xsl_prop_max_template_vars(
                (*id).value.obj as *mut zend_object,
            );
            (*ctxt).maxTemplateVars = (*max_template_vars).value.lval
                as ::core::ffi::c_int;
            secPrefsValue = (*intern).securityPrefs;
            if secPrefsValue != XSL_SECPREF_NONE as zend_long {
                secPrefs = xsltNewSecurityPrefs();
                if php_zend_type_core::flags_any_set(secPrefsValue, XSL_SECPREF_READ_FILE as zend_long) {
                    if 0 as ::core::ffi::c_int
                        != xsltSetSecurityPrefs(
                            secPrefs,
                            XSLT_SECPREF_READ_FILE,
                            Some(
                                xsltSecurityForbid
                                    as unsafe extern "C" fn(
                                        xsltSecurityPrefsPtr,
                                        xsltTransformContextPtr,
                                        *const ::core::ffi::c_char,
                                    ) -> ::core::ffi::c_int,
                            ),
                        )
                    {
                        secPrefsError = 1 as ::core::ffi::c_int;
                    }
                }
                if php_zend_type_core::flags_any_set(secPrefsValue, XSL_SECPREF_WRITE_FILE as zend_long) {
                    if 0 as ::core::ffi::c_int
                        != xsltSetSecurityPrefs(
                            secPrefs,
                            XSLT_SECPREF_WRITE_FILE,
                            Some(
                                xsltSecurityForbid
                                    as unsafe extern "C" fn(
                                        xsltSecurityPrefsPtr,
                                        xsltTransformContextPtr,
                                        *const ::core::ffi::c_char,
                                    ) -> ::core::ffi::c_int,
                            ),
                        )
                    {
                        secPrefsError = 1 as ::core::ffi::c_int;
                    }
                }
                if php_zend_type_core::flags_any_set(secPrefsValue, XSL_SECPREF_CREATE_DIRECTORY as zend_long) {
                    if 0 as ::core::ffi::c_int
                        != xsltSetSecurityPrefs(
                            secPrefs,
                            XSLT_SECPREF_CREATE_DIRECTORY,
                            Some(
                                xsltSecurityForbid
                                    as unsafe extern "C" fn(
                                        xsltSecurityPrefsPtr,
                                        xsltTransformContextPtr,
                                        *const ::core::ffi::c_char,
                                    ) -> ::core::ffi::c_int,
                            ),
                        )
                    {
                        secPrefsError = 1 as ::core::ffi::c_int;
                    }
                }
                if php_zend_type_core::flags_any_set(secPrefsValue, XSL_SECPREF_READ_NETWORK as zend_long) {
                    if 0 as ::core::ffi::c_int
                        != xsltSetSecurityPrefs(
                            secPrefs,
                            XSLT_SECPREF_READ_NETWORK,
                            Some(
                                xsltSecurityForbid
                                    as unsafe extern "C" fn(
                                        xsltSecurityPrefsPtr,
                                        xsltTransformContextPtr,
                                        *const ::core::ffi::c_char,
                                    ) -> ::core::ffi::c_int,
                            ),
                        )
                    {
                        secPrefsError = 1 as ::core::ffi::c_int;
                    }
                }
                if php_zend_type_core::flags_any_set(secPrefsValue, XSL_SECPREF_WRITE_NETWORK as zend_long) {
                    if 0 as ::core::ffi::c_int
                        != xsltSetSecurityPrefs(
                            secPrefs,
                            XSLT_SECPREF_WRITE_NETWORK,
                            Some(
                                xsltSecurityForbid
                                    as unsafe extern "C" fn(
                                        xsltSecurityPrefsPtr,
                                        xsltTransformContextPtr,
                                        *const ::core::ffi::c_char,
                                    ) -> ::core::ffi::c_int,
                            ),
                        )
                    {
                        secPrefsError = 1 as ::core::ffi::c_int;
                    }
                }
                if 0 as ::core::ffi::c_int != xsltSetCtxtSecurityPrefs(secPrefs, ctxt) {
                    secPrefsError = 1 as ::core::ffi::c_int;
                }
            }
            php_dom_xpath_callbacks_delayed_lib_registration(
                &raw mut (*intern).xpath_callbacks,
                ctxt as *mut ::core::ffi::c_void,
                Some(
                    php_xsl_delayed_lib_registration
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *const zend_string,
                            *const zend_string,
                        ) -> (),
                ),
            );
            if secPrefsError == 1 as ::core::ffi::c_int {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Can't set libxslt security properties, not doing transformation for security reasons\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                newdocp = xsltApplyStylesheetUser(
                    style,
                    doc,
                    ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    f,
                    ctxt,
                );
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(f.is_null()) {
        fclose(f);
    }
    xsltFreeTransformContext(ctxt);
    if php_zend_type_core::ptr_is_present(secPrefs.is_null()) {
        xsltFreeSecurityPrefs(secPrefs);
    }
    php_dom_xpath_callbacks_clean_node_list(&raw mut (*intern).xpath_callbacks);
    php_libxml_decrement_doc_ref((*intern).doc);
    _efree((*intern).doc as *mut ::core::ffi::c_void);
    (*intern).doc = ::core::ptr::null_mut::<php_libxml_node_object>();
    (*intern).transform_depth = (*intern).transform_depth.wrapping_sub(1);
    return newdocp;
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_transformToDoc(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut newdocp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut sheetp: xsltStylesheetPtr = ::core::ptr::null_mut::<xsltStylesheet>();
    let mut ret_class: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    let mut intern: *mut xsl_object = ::core::ptr::null_mut::<xsl_object>();
    id = &raw mut (*execute_data).This;
    intern = php_xsl_fetch_object((*id).value.obj as *mut zend_object);
    sheetp = (*intern).ptr as xsltStylesheetPtr;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"o|C!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut docp,
        &raw mut ret_class,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    newdocp = php_xsl_apply_stylesheet(id, intern, sheetp, docp) as *mut xmlDoc;
    if php_zend_type_core::ptr_is_present(newdocp.is_null()) {
        if php_zend_type_core::ptr_is_present(ret_class.is_null()) {
            let mut curclass_name: *mut zend_string = ::core::ptr::null_mut::<
                zend_string,
            >();
            let mut curce: *mut zend_class_entry = ::core::ptr::null_mut::<
                zend_class_entry,
            >();
            let mut interndoc: *mut php_libxml_node_object = ::core::ptr::null_mut::<
                php_libxml_node_object,
            >();
            curce = (*(*docp).value.obj).ce as *mut zend_class_entry;
            curclass_name = (*curce).name;
            while php_zend_type_core::ptr_is_present((*curce).c2rust_unnamed.parent.is_null()) {
                curce = (*curce).c2rust_unnamed.parent as *mut zend_class_entry;
            }
            if !instanceof_function(ret_class, curce) {
                xmlFreeDoc(newdocp as xmlDocPtr);
                zend_argument_type_error(
                    2 as uint32_t,
                    b"must be a class name compatible with %s, %s given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*curclass_name).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*ret_class).name).val as *mut ::core::ffi::c_char,
                );
                return;
            }
            if (object_init_ex(return_value, ret_class) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                xmlFreeDoc(newdocp as xmlDocPtr);
                return;
            }
            interndoc = php_libxml_node_fetch_object(
                (*return_value).value.obj as *mut zend_object,
            );
            php_libxml_increment_doc_ref(interndoc, newdocp as xmlDocPtr);
            php_libxml_increment_node_ptr(
                interndoc,
                newdocp as xmlNodePtr,
                interndoc as *mut ::core::ffi::c_void,
            );
        } else {
            php_dom_create_object(
                newdocp as xmlNodePtr,
                return_value,
                ::core::ptr::null_mut::<dom_object>(),
            );
        }
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_transformToUri(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut newdocp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut sheetp: xsltStylesheetPtr = ::core::ptr::null_mut::<xsltStylesheet>();
    let mut ret: ::core::ffi::c_int = 0;
    let mut uri_len: size_t = 0;
    let mut uri: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut intern: *mut xsl_object = ::core::ptr::null_mut::<xsl_object>();
    id = &raw mut (*execute_data).This;
    intern = php_xsl_fetch_object((*id).value.obj as *mut zend_object);
    sheetp = (*intern).ptr as xsltStylesheetPtr;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"op\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut docp,
        &raw mut uri,
        &raw mut uri_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    newdocp = php_xsl_apply_stylesheet(id, intern, sheetp, docp) as *mut xmlDoc;
    ret = -(1 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(newdocp.is_null()) {
        ret = xsltSaveResultToFilename(
            uri,
            newdocp as xmlDocPtr,
            sheetp,
            0 as ::core::ffi::c_int,
        );
        xmlFreeDoc(newdocp as xmlDocPtr);
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = ret as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_transformToXml(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut docp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut newdocp: *mut xmlDoc = ::core::ptr::null_mut::<xmlDoc>();
    let mut sheetp: xsltStylesheetPtr = ::core::ptr::null_mut::<xsltStylesheet>();
    let mut ret: ::core::ffi::c_int = 0;
    let mut doc_txt_ptr: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut doc_txt_len: ::core::ffi::c_int = 0;
    let mut intern: *mut xsl_object = ::core::ptr::null_mut::<xsl_object>();
    id = &raw mut (*execute_data).This;
    intern = php_xsl_fetch_object((*id).value.obj as *mut zend_object);
    sheetp = (*intern).ptr as xsltStylesheetPtr;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"o\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut docp,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    newdocp = php_xsl_apply_stylesheet(id, intern, sheetp, docp) as *mut xmlDoc;
    ret = -(1 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(newdocp.is_null()) {
        ret = xsltSaveResultToString(
            &raw mut doc_txt_ptr,
            &raw mut doc_txt_len,
            newdocp as xmlDocPtr,
            sheetp,
        );
        if php_zend_type_core::ptr_is_present(doc_txt_ptr.is_null()) && php_zend_type_core::value_is_nonzero(doc_txt_len) {
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                doc_txt_ptr as *mut ::core::ffi::c_char,
                doc_txt_len as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            xmlFree
                .expect(
                    "non-null function pointer",
                )(doc_txt_ptr as *mut ::core::ffi::c_void);
        }
        xmlFreeDoc(newdocp as xmlDocPtr);
    }
    if ret < 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
}
unsafe extern "C" fn xsl_create_parameter_key(
    mut arg_num: uint32_t,
    mut namespace: *const zend_string,
    mut name: *mut zend_string,
) -> *mut zend_string {
    if php_zend_type_core::value_is_zero((*namespace).len) {
        return zend_string_copy(name as *mut zend_string) as *mut zend_string;
    }
    if *(&raw mut (*name).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '{' as i32
    {
        zend_argument_value_error(
            arg_num,
            b"must not use clark notation when argument #1 ($namespace) is not empty\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if *(&raw mut (*name).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != ':' as i32
        && !strchr(&raw mut (*name).val as *mut ::core::ffi::c_char, ':' as i32)
            .is_null()
    {
        zend_argument_value_error(
            arg_num,
            b"must not be a QName when argument #1 ($namespace) is not empty\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut clark_str: *mut zend_string = zend_string_safe_alloc(
        1 as size_t,
        (*name).len,
        (2 as size_t).wrapping_add((*namespace).len),
        false_0 != 0,
    ) as *mut zend_string;
    *(&raw mut (*clark_str).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) = '{' as i32 as ::core::ffi::c_char;
    memcpy(
        (&raw mut (*clark_str).val as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        &raw const (*namespace).val as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*namespace).len,
    );
    *(&raw mut (*clark_str).val as *mut ::core::ffi::c_char)
        .offset((*namespace).len.wrapping_add(1 as size_t) as isize) = '}' as i32
        as ::core::ffi::c_char;
    memcpy(
        (&raw mut (*clark_str).val as *mut ::core::ffi::c_char)
            .offset(2 as ::core::ffi::c_int as isize)
            .offset((*namespace).len as isize) as *mut ::core::ffi::c_void,
        &raw mut (*name).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*name).len.wrapping_add(1 as size_t),
    );
    return clark_str;
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_setParameter(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = &raw mut (*execute_data).This;
    let mut entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut new_string: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut array_value: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut intern: *mut xsl_object = ::core::ptr::null_mut::<xsl_object>();
    let mut namespace: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut string_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut value: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_101: u64;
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
                current_block_101 = 7739940392431776979;
            } else {
                current_block_101 = 5601891728916014340;
            }
        } else {
            current_block_101 = 5601891728916014340;
        }
        match current_block_101 {
            7739940392431776979 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path_str(
                    _arg,
                    &raw mut namespace,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_101 = 7739940392431776979;
                        } else {
                            current_block_101 = 3689906465960840878;
                        }
                    } else {
                        current_block_101 = 3689906465960840878;
                    }
                    match current_block_101 {
                        7739940392431776979 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht_or_str(
                                _arg,
                                &raw mut array_value,
                                &raw mut name,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_101 = 7739940392431776979;
                                    } else {
                                        current_block_101 = 16108440464692313034;
                                    }
                                } else {
                                    current_block_101 = 16108440464692313034;
                                }
                                match current_block_101 {
                                    7739940392431776979 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_path_str(
                                            _arg,
                                            &raw mut value,
                                            1 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_PATH as ::core::ffi::c_int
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    intern = php_xsl_fetch_object((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_present(array_value.is_null()) {
        if php_zend_type_core::ptr_is_present(value.is_null()) {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be null when argument #2 ($name) is an array\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        let mut __ht: *const HashTable = array_value;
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
                string_key = __key;
                entry = _z;
                let mut tmp: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                if php_zend_type_core::ptr_is_absent(string_key.is_null()) {
                    zend_argument_type_error(
                        2 as uint32_t,
                        b"must contain only string keys\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return;
                }
                if zend_str_has_nul_byte(string_key) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_argument_value_error(
                        3 as uint32_t,
                        b"must not contain keys with any null bytes\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return;
                }
                let mut ht_key: *mut zend_string = xsl_create_parameter_key(
                    2 as uint32_t,
                    namespace,
                    string_key,
                );
                if php_zend_type_core::ptr_is_absent(ht_key.is_null()) {
                    return;
                }
                str = zval_try_get_string(entry as *mut zval);
                if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_string_release_ex(ht_key as *mut zend_string, false_0 != 0);
                    return;
                }
                if zend_str_has_nul_byte(str) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_string_release(str as *mut zend_string);
                    zend_string_release_ex(ht_key as *mut zend_string, false_0 != 0);
                    zend_argument_value_error(
                        3 as uint32_t,
                        b"must not contain values with any null bytes\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return;
                }
                let mut __z_3: *mut zval = &raw mut tmp;
                let mut __s: *mut zend_string = str;
                (*__z_3).value.str_0 = __s as *mut zend_string;
                (*__z_3).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                zend_hash_update(
                    (*intern).parameter,
                    ht_key as *mut zend_string,
                    &raw mut tmp,
                );
                zend_string_release_ex(ht_key as *mut zend_string, false_0 != 0);
            }
            _count = _count.wrapping_sub(1);
        }
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        if php_zend_type_core::ptr_is_absent(value.is_null()) {
            zend_argument_value_error(
                3 as uint32_t,
                b"cannot be null when argument #2 ($name) is a string\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        if zend_str_has_nul_byte(name) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_argument_value_error(
                2 as uint32_t,
                b"must not contain any null bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        let mut key: *mut zend_string = xsl_create_parameter_key(
            2 as uint32_t,
            namespace,
            name,
        );
        if php_zend_type_core::ptr_is_absent(key.is_null()) {
            return;
        }
        let mut __z_4: *mut zval = &raw mut new_string;
        let mut __s_0: *mut zend_string = value;
        (*__z_4).value.str_0 = __s_0 as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_4).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_0).gc);
            (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
        }
        zend_hash_update(
            (*intern).parameter,
            key as *mut zend_string,
            &raw mut new_string,
        );
        zend_string_release_ex(key as *mut zend_string, false_0 != 0);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_getParameter(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = &raw mut (*execute_data).This;
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut namespace: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut intern: *mut xsl_object = ::core::ptr::null_mut::<xsl_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"PP\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut namespace,
        &raw mut name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut key: *mut zend_string = xsl_create_parameter_key(
        2 as uint32_t,
        namespace,
        name,
    );
    if php_zend_type_core::ptr_is_absent(key.is_null()) {
        return;
    }
    intern = php_xsl_fetch_object((*id).value.obj as *mut zend_object);
    value = zend_hash_find((*intern).parameter, key as *mut zend_string) as *mut zval;
    zend_string_release_ex(key as *mut zend_string, false_0 != 0);
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = (*value).value.str_0 as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_removeParameter(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = &raw mut (*execute_data).This;
    let mut namespace: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut intern: *mut xsl_object = ::core::ptr::null_mut::<xsl_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"PP\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut namespace,
        &raw mut name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut key: *mut zend_string = xsl_create_parameter_key(
        2 as uint32_t,
        namespace,
        name,
    );
    if php_zend_type_core::ptr_is_absent(key.is_null()) {
        return;
    }
    intern = php_xsl_fetch_object((*id).value.obj as *mut zend_object);
    if zend_hash_del((*intern).parameter, key as *mut zend_string) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    zend_string_release_ex(key as *mut zend_string, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_registerPHPFunctions(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut xsl_object = php_xsl_fetch_object(
        (*execute_data).This.value.obj as *mut zend_object,
    );
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut callable_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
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
    let mut current_block_43: u64;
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
                current_block_43 = 10399321362245223758;
            } else {
                current_block_43 = 224731115979188411;
            }
        } else {
            current_block_43 = 224731115979188411;
        }
        match current_block_43 {
            10399321362245223758 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht_or_str(
                    _arg,
                    &raw mut callable_ht,
                    &raw mut name,
                    1 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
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
        return;
    }
    php_dom_xpath_callbacks_update_method_handler(
        &raw mut (*intern).xpath_callbacks,
        ::core::ptr::null_mut::<xmlXPathContext>(),
        ::core::ptr::null_mut::<zend_string>(),
        name,
        callable_ht,
        PHP_DOM_XPATH_CALLBACK_NAME_VALIDATE_NULLS,
        None,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_registerPHPFunctionNS(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut xsl_object = php_xsl_fetch_object(
        (*execute_data).This.value.obj as *mut zend_object,
    );
    let mut namespace: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_103: u64;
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
                current_block_103 = 11865390570819897086;
            } else {
                current_block_103 = 12147880666119273379;
            }
        } else {
            current_block_103 = 12147880666119273379;
        }
        match current_block_103 {
            11865390570819897086 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path_str(
                    _arg,
                    &raw mut namespace,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_103 = 11865390570819897086;
                        } else {
                            current_block_103 = 14220266465818359136;
                        }
                    } else {
                        current_block_103 = 14220266465818359136;
                    }
                    match current_block_103 {
                        11865390570819897086 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_path_str(
                                _arg,
                                &raw mut name,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_PATH as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_103 = 11865390570819897086;
                                    } else {
                                        current_block_103 = 15514718523126015390;
                                    }
                                } else {
                                    current_block_103 = 15514718523126015390;
                                }
                                match current_block_103 {
                                    11865390570819897086 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_func(
                                            _arg,
                                            &raw mut fci,
                                            &raw mut fcc,
                                            0 as ::core::ffi::c_int != 0,
                                            &raw mut _error,
                                            0 as ::core::ffi::c_int != 0,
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
        return;
    }
    if zend_string_equals_cstr(
        namespace,
        b"http://php.net/xsl\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        zend_release_fcall_info_cache(&raw mut fcc);
        zend_argument_value_error(
            1 as uint32_t,
            b"must not be \"http://php.net/xsl\" because it is reserved by PHP\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_dom_xpath_callbacks_update_single_method_handler(
        &raw mut (*intern).xpath_callbacks,
        ::core::ptr::null_mut::<xmlXPathContext>(),
        namespace,
        name,
        &raw mut fcc,
        PHP_DOM_XPATH_CALLBACK_NAME_VALIDATE_NCNAME,
        None,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        zend_release_fcall_info_cache(&raw mut fcc);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_setProfiling(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = &raw mut (*execute_data).This;
    let mut intern: *mut xsl_object = ::core::ptr::null_mut::<xsl_object>();
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_xsl_fetch_object((*id).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_present((*intern).profiling.is_null()) {
        zend_string_release((*intern).profiling as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(filename.is_null()) {
        (*intern).profiling = zend_string_copy(filename as *mut zend_string)
            as *mut zend_string;
    } else {
        (*intern).profiling = ::core::ptr::null_mut::<zend_string>();
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_setSecurityPrefs(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = &raw mut (*execute_data).This;
    let mut intern: *mut xsl_object = ::core::ptr::null_mut::<xsl_object>();
    let mut securityPrefs: zend_long = 0;
    let mut oldSecurityPrefs: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut securityPrefs,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_xsl_fetch_object((*id).value.obj as *mut zend_object);
    oldSecurityPrefs = (*intern).securityPrefs;
    (*intern).securityPrefs = securityPrefs;
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = oldSecurityPrefs;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_getSecurityPrefs(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut id: *mut zval = &raw mut (*execute_data).This;
    let mut intern: *mut xsl_object = ::core::ptr::null_mut::<xsl_object>();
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
    intern = php_xsl_fetch_object((*id).value.obj as *mut zend_object);
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*intern).securityPrefs;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_XSLTProcessor_hasExsltSupport(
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
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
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
