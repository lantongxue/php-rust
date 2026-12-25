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
pub struct UConverter {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _xmlDict {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _tlinfo {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _ttinfo {
    _private: [u8; 0],
}
extern "C" {
    fn strftime(
        __s: *mut ::core::ffi::c_char,
        __maxsize: size_t,
        __format: *const ::core::ffi::c_char,
        __tp: *const tm,
    ) -> size_t;
    fn localtime_r(__timer: *const time_t, __tp: *mut tm) -> *mut tm;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn labs(__x: ::core::ffi::c_long) -> ::core::ffi::c_long;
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
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    static mut zend_standard_class_def: *mut zend_class_entry;
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
    fn zend_update_property(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: *mut zval,
    );
    fn zend_unset_property(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
    );
    fn zend_read_property(
        scope: *mut zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        silent: bool,
        rv: *mut zval,
    ) -> *mut zval;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn array_set_zval_key(
        ht: *mut HashTable,
        key: *mut zval,
        value: *mut zval,
    ) -> zend_result;
    fn _call_user_function_impl(
        object: *mut zval,
        function_name: *mut zval,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_gcvt(
        value: ::core::ffi::c_double,
        ndigit: ::core::ffi::c_int,
        dec_point: ::core::ffi::c_char,
        exponent: ::core::ffi::c_char,
        buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn concat_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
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
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_binary_strncasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
        length: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_fetch_class(
        class_name: *mut zend_string,
        fetch_type: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_objects_store_del(object: *mut zend_object);
    static mut zend_empty_string: *mut zend_string;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_fupdate(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_get_current_data_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> *mut zval;
    fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut HashPosition);
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn php_get_nan() -> ::core::ffi::c_double;
    fn php_get_inf() -> ::core::ffi::c_double;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn php_base64_encode_ex(
        _: *const ::core::ffi::c_uchar,
        _: size_t,
        flags: zend_long,
    ) -> *mut zend_string;
    fn php_base64_decode_ex(
        _: *const ::core::ffi::c_uchar,
        _: size_t,
        _: bool,
    ) -> *mut zend_string;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlStrlen(str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlCheckUTF8(utf: *const ::core::ffi::c_uchar) -> ::core::ffi::c_int;
    fn xmlBufferCreate() -> xmlBufferPtr;
    fn xmlBufferCreateStatic(
        mem: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> xmlBufferPtr;
    fn xmlBufferFree(buf: xmlBufferPtr);
    fn xmlBufferContent(buf: *const xmlBuffer) -> *const xmlChar;
    fn xmlNewNs(
        node: xmlNodePtr,
        href: *const xmlChar,
        prefix: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlFreeDoc(cur: xmlDocPtr);
    fn xmlNewDocNode(
        doc: xmlDocPtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        content: *const xmlChar,
    ) -> xmlNodePtr;
    fn xmlNewText(content: *const xmlChar) -> xmlNodePtr;
    fn xmlNewTextLen(content: *const xmlChar, len: ::core::ffi::c_int) -> xmlNodePtr;
    fn xmlCopyNode(node: xmlNodePtr, recursive: ::core::ffi::c_int) -> xmlNodePtr;
    fn xmlDocCopyNode(
        node: xmlNodePtr,
        doc: xmlDocPtr,
        recursive: ::core::ffi::c_int,
    ) -> xmlNodePtr;
    fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
    fn xmlNodeSetName(cur: xmlNodePtr, name: *const xmlChar);
    fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
    fn xmlUnlinkNode(cur: xmlNodePtr);
    fn xmlFreeNode(cur: xmlNodePtr);
    fn xmlSearchNs(
        doc: xmlDocPtr,
        node: xmlNodePtr,
        nameSpace: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlSearchNsByHref(
        doc: xmlDocPtr,
        node: xmlNodePtr,
        href: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlSetNs(node: xmlNodePtr, ns: xmlNsPtr);
    fn xmlSetProp(
        node: xmlNodePtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlSetNsProp(
        node: xmlNodePtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlNodeSetContent(cur: xmlNodePtr, content: *const xmlChar);
    fn xmlNodeSetContentLen(
        cur: xmlNodePtr,
        content: *const xmlChar,
        len: ::core::ffi::c_int,
    );
    fn xmlNodeDump(
        buf: xmlBufferPtr,
        doc: xmlDocPtr,
        cur: xmlNodePtr,
        level: ::core::ffi::c_int,
        format: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlCharEncOutFunc(
        handler: *mut xmlCharEncodingHandler,
        out: xmlBufferPtr,
        in_0: xmlBufferPtr,
    ) -> ::core::ffi::c_int;
    fn xmlCharEncInFunc(
        handler: *mut xmlCharEncodingHandler,
        out: xmlBufferPtr,
        in_0: xmlBufferPtr,
    ) -> ::core::ffi::c_int;
    fn xmlEncodeSpecialChars(doc: *const xmlDoc, input: *const xmlChar) -> *mut xmlChar;
    static mut xmlFree: xmlFreeFunc;
    fn get_encoder_from_prefix(
        sdl: sdlPtr,
        data: xmlNodePtr,
        type_0: *const xmlChar,
    ) -> encodePtr;
    fn get_encoder(
        sdl: sdlPtr,
        ns: *const ::core::ffi::c_char,
        type_0: *const ::core::ffi::c_char,
    ) -> encodePtr;
    fn get_encoder_ex(
        sdl: sdlPtr,
        nscat: *const ::core::ffi::c_char,
        len: size_t,
    ) -> encodePtr;
    static mut soap_globals: zend_soap_globals;
    static mut soap_var_class_entry: *mut zend_class_entry;
    static mut php_soap_defEncNs: HashTable;
    static mut php_soap_defEncIndex: HashTable;
    fn soap_xmlParseMemory(buf: *const ::core::ffi::c_void, size: size_t) -> xmlDocPtr;
    fn get_attribute_any_ns(
        node: xmlAttrPtr,
        name: *const ::core::ffi::c_char,
    ) -> xmlAttrPtr;
    fn get_attribute_ex(
        node: xmlAttrPtr,
        name: *const ::core::ffi::c_char,
        ns: *const ::core::ffi::c_char,
    ) -> xmlAttrPtr;
    fn get_node_ex(
        node: xmlNodePtr,
        name: *const ::core::ffi::c_char,
        ns: *const ::core::ffi::c_char,
    ) -> xmlNodePtr;
    fn get_node_with_attribute_recursive_ex(
        node: xmlNodePtr,
        name: *const ::core::ffi::c_char,
        name_ns: *const ::core::ffi::c_char,
        attribute: *const ::core::ffi::c_char,
        value: *const ::core::ffi::c_char,
        attr_ns: *const ::core::ffi::c_char,
    ) -> xmlNodePtr;
    fn parse_namespace(
        inval: *const xmlChar,
        value: *mut *const ::core::ffi::c_char,
        namespace: *mut *mut ::core::ffi::c_char,
    );
    fn php_format_date_obj(
        format: *const ::core::ffi::c_char,
        format_len: size_t,
        date_obj: *const php_date_obj,
    ) -> *mut zend_string;
    fn php_date_get_interface_ce() -> *mut zend_class_entry;
    static mut zend_ce_traversable: *mut zend_class_entry;
    static xmlStringTextNoenc: [xmlChar; 0];
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type time_t = __time_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tm {
    pub tm_sec: ::core::ffi::c_int,
    pub tm_min: ::core::ffi::c_int,
    pub tm_hour: ::core::ffi::c_int,
    pub tm_mday: ::core::ffi::c_int,
    pub tm_mon: ::core::ffi::c_int,
    pub tm_year: ::core::ffi::c_int,
    pub tm_wday: ::core::ffi::c_int,
    pub tm_yday: ::core::ffi::c_int,
    pub tm_isdst: ::core::ffi::c_int,
    pub tm_gmtoff: ::core::ffi::c_long,
    pub tm_zone: *const ::core::ffi::c_char,
}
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
pub type xmlChar = ::core::ffi::c_uchar;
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
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlAttr = _xmlAttr;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlBufferAllocationScheme = ::core::ffi::c_uint;
pub const XML_BUFFER_ALLOC_BOUNDED: xmlBufferAllocationScheme = 5;
pub const XML_BUFFER_ALLOC_HYBRID: xmlBufferAllocationScheme = 4;
pub const XML_BUFFER_ALLOC_IO: xmlBufferAllocationScheme = 3;
pub const XML_BUFFER_ALLOC_IMMUTABLE: xmlBufferAllocationScheme = 2;
pub const XML_BUFFER_ALLOC_EXACT: xmlBufferAllocationScheme = 1;
pub const XML_BUFFER_ALLOC_DOUBLEIT: xmlBufferAllocationScheme = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlBuffer {
    pub content: *mut xmlChar,
    pub use_0: ::core::ffi::c_uint,
    pub size: ::core::ffi::c_uint,
    pub alloc: xmlBufferAllocationScheme,
    pub contentIO: *mut xmlChar,
}
pub type xmlBuffer = _xmlBuffer;
pub type xmlBufferPtr = *mut xmlBuffer;
pub type xmlNsPtr = *mut xmlNs;
pub type xmlFreeFunc = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _encodeType {
    pub type_0: ::core::ffi::c_int,
    pub type_str: *mut ::core::ffi::c_char,
    pub ns: *mut ::core::ffi::c_char,
    pub clark_notation: *mut zend_string,
    pub sdl_type: sdlTypePtr,
    pub map: soapMappingPtr,
}
pub type soapMappingPtr = *mut _soapMapping;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _soapMapping {
    pub to_xml: zval,
    pub to_zval: zval,
}
pub type sdlTypePtr = *mut _sdlType;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlType {
    pub kind: sdlTypeKind,
    pub nillable: ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
    pub namens: *mut ::core::ffi::c_char,
    pub elements: *mut HashTable,
    pub attributes: *mut HashTable,
    pub restrictions: sdlRestrictionsPtr,
    pub encode: encodePtr,
    pub model: sdlContentModelPtr,
    pub def: *mut ::core::ffi::c_char,
    pub fixed: *mut ::core::ffi::c_char,
    pub ref_0: *mut ::core::ffi::c_char,
    pub form: sdlForm,
}
pub type sdlForm = _sdlForm;
pub type _sdlForm = ::core::ffi::c_uint;
pub const XSD_FORM_UNQUALIFIED: _sdlForm = 2;
pub const XSD_FORM_QUALIFIED: _sdlForm = 1;
pub const XSD_FORM_DEFAULT: _sdlForm = 0;
pub type sdlContentModelPtr = *mut _sdlContentModel;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlContentModel {
    pub kind: sdlContentKind,
    pub min_occurs: ::core::ffi::c_int,
    pub max_occurs: ::core::ffi::c_int,
    pub u: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub element: sdlTypePtr,
    pub group: sdlTypePtr,
    pub content: *mut HashTable,
    pub group_ref: *mut ::core::ffi::c_char,
}
pub type sdlContentKind = _sdlContentKind;
pub type _sdlContentKind = ::core::ffi::c_uint;
pub const XSD_CONTENT_ANY: _sdlContentKind = 6;
pub const XSD_CONTENT_GROUP: _sdlContentKind = 5;
pub const XSD_CONTENT_GROUP_REF: _sdlContentKind = 4;
pub const XSD_CONTENT_CHOICE: _sdlContentKind = 3;
pub const XSD_CONTENT_ALL: _sdlContentKind = 2;
pub const XSD_CONTENT_SEQUENCE: _sdlContentKind = 1;
pub const XSD_CONTENT_ELEMENT: _sdlContentKind = 0;
pub type encodePtr = *mut _encode;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _encode {
    pub details: encodeType,
    pub to_zval: Option<
        unsafe extern "C" fn(*mut zval, encodeTypePtr, xmlNodePtr) -> *mut zval,
    >,
    pub to_xml: Option<
        unsafe extern "C" fn(
            encodeTypePtr,
            *mut zval,
            ::core::ffi::c_int,
            xmlNodePtr,
        ) -> xmlNodePtr,
    >,
}
pub type encodeTypePtr = *mut _encodeType;
pub type encodeType = _encodeType;
pub type sdlRestrictionsPtr = *mut _sdlRestrictions;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlRestrictions {
    pub enumeration: *mut HashTable,
    pub minExclusive: sdlRestrictionIntPtr,
    pub minInclusive: sdlRestrictionIntPtr,
    pub maxExclusive: sdlRestrictionIntPtr,
    pub maxInclusive: sdlRestrictionIntPtr,
    pub totalDigits: sdlRestrictionIntPtr,
    pub fractionDigits: sdlRestrictionIntPtr,
    pub length: sdlRestrictionIntPtr,
    pub minLength: sdlRestrictionIntPtr,
    pub maxLength: sdlRestrictionIntPtr,
    pub whiteSpace: sdlRestrictionCharPtr,
    pub pattern: sdlRestrictionCharPtr,
}
pub type sdlRestrictionCharPtr = *mut _sdlRestrictionChar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlRestrictionChar {
    pub value: *mut ::core::ffi::c_char,
    pub fixed: ::core::ffi::c_char,
}
pub type sdlRestrictionIntPtr = *mut _sdlRestrictionInt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlRestrictionInt {
    pub value: ::core::ffi::c_int,
    pub fixed: ::core::ffi::c_char,
}
pub type sdlTypeKind = _sdlTypeKind;
pub type _sdlTypeKind = ::core::ffi::c_uint;
pub const XSD_TYPEKIND_EXTENSION: _sdlTypeKind = 5;
pub const XSD_TYPEKIND_RESTRICTION: _sdlTypeKind = 4;
pub const XSD_TYPEKIND_COMPLEX: _sdlTypeKind = 3;
pub const XSD_TYPEKIND_UNION: _sdlTypeKind = 2;
pub const XSD_TYPEKIND_LIST: _sdlTypeKind = 1;
pub const XSD_TYPEKIND_SIMPLE: _sdlTypeKind = 0;
pub type encode = _encode;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdl {
    pub functions: HashTable,
    pub types: *mut HashTable,
    pub elements: *mut HashTable,
    pub encoders: *mut HashTable,
    pub bindings: *mut HashTable,
    pub requests: *mut HashTable,
    pub groups: *mut HashTable,
    pub target_ns: *mut ::core::ffi::c_char,
    pub source: *mut ::core::ffi::c_char,
    pub is_persistent: bool,
}
pub type sdlPtr = *mut _sdl;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlAttribute {
    pub name: *mut ::core::ffi::c_char,
    pub namens: *mut ::core::ffi::c_char,
    pub ref_0: *mut ::core::ffi::c_char,
    pub def: *mut ::core::ffi::c_char,
    pub fixed: *mut ::core::ffi::c_char,
    pub form: sdlForm,
    pub use_0: sdlUse,
    pub extraAttributes: *mut HashTable,
    pub encode: encodePtr,
}
pub type sdlUse = _sdlUse;
pub type _sdlUse = ::core::ffi::c_uint;
pub const XSD_USE_REQUIRED: _sdlUse = 3;
pub const XSD_USE_PROHIBITED: _sdlUse = 2;
pub const XSD_USE_OPTIONAL: _sdlUse = 1;
pub const XSD_USE_DEFAULT: _sdlUse = 0;
pub type sdlAttributePtr = *mut _sdlAttribute;
pub type _sdlEncodingUse = ::core::ffi::c_uint;
pub const SOAP_LITERAL: _sdlEncodingUse = 2;
pub const SOAP_ENCODED: _sdlEncodingUse = 1;
pub type zend_soap_globals = _zend_soap_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_soap_globals {
    pub typemap: *mut HashTable,
    pub cur_uniq_ns: ::core::ffi::c_int,
    pub soap_version: ::core::ffi::c_int,
    pub sdl: sdlPtr,
    pub error_code: *mut ::core::ffi::c_char,
    pub error_object: zval,
    pub use_soap_error_handler: bool,
    pub cache_mode: ::core::ffi::c_char,
    pub cache_enabled: ::core::ffi::c_char,
    pub cache_dir: *mut ::core::ffi::c_char,
    pub cache_ttl: zend_long,
    pub cache_limit: zend_long,
    pub mem_cache: *mut HashTable,
    pub encoding: xmlCharEncodingHandlerPtr,
    pub class_map: *mut HashTable,
    pub features: ::core::ffi::c_int,
    pub wsdl_cache: HashTable,
    pub cur_uniq_ref: ::core::ffi::c_int,
    pub ref_map: *mut HashTable,
    pub decode_depth: ::core::ffi::c_uint,
}
pub type sdlExtraAttributePtr = *mut _sdlExtraAttribute;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlExtraAttribute {
    pub ns: *mut ::core::ffi::c_char,
    pub val: *mut ::core::ffi::c_char,
}
pub type php_date_obj = _php_date_obj;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_date_obj {
    pub time: *mut timelib_time,
    pub std: zend_object,
}
pub type timelib_time = _timelib_time;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_time {
    pub y: timelib_sll,
    pub m: timelib_sll,
    pub d: timelib_sll,
    pub h: timelib_sll,
    pub i: timelib_sll,
    pub s: timelib_sll,
    pub us: timelib_sll,
    pub z: ::core::ffi::c_int,
    pub tz_abbr: *mut ::core::ffi::c_char,
    pub tz_info: *mut timelib_tzinfo,
    pub dst: ::core::ffi::c_int,
    pub relative: timelib_rel_time,
    pub sse: timelib_sll,
    pub have_time: ::core::ffi::c_uint,
    pub have_date: ::core::ffi::c_uint,
    pub have_zone: ::core::ffi::c_uint,
    pub have_relative: ::core::ffi::c_uint,
    pub have_weeknr_day: ::core::ffi::c_uint,
    pub sse_uptodate: ::core::ffi::c_uint,
    pub tim_uptodate: ::core::ffi::c_uint,
    pub is_localtime: ::core::ffi::c_uint,
    pub zone_type: ::core::ffi::c_uint,
}
pub type timelib_sll = ::core::ffi::c_longlong;
pub type timelib_rel_time = _timelib_rel_time;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_rel_time {
    pub y: timelib_sll,
    pub m: timelib_sll,
    pub d: timelib_sll,
    pub h: timelib_sll,
    pub i: timelib_sll,
    pub s: timelib_sll,
    pub us: timelib_sll,
    pub weekday: ::core::ffi::c_int,
    pub weekday_behavior: ::core::ffi::c_int,
    pub first_last_day_of: ::core::ffi::c_int,
    pub invert: ::core::ffi::c_int,
    pub days: timelib_sll,
    pub special: C2RustUnnamed_16,
    pub have_weekday_relative: ::core::ffi::c_uint,
    pub have_special_relative: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub type_0: ::core::ffi::c_uint,
    pub amount: timelib_sll,
}
pub type timelib_tzinfo = _timelib_tzinfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_tzinfo {
    pub name: *mut ::core::ffi::c_char,
    pub _bit32: C2RustUnnamed_20,
    pub bit64: C2RustUnnamed_19,
    pub trans: *mut int64_t,
    pub trans_idx: *mut ::core::ffi::c_uchar,
    pub type_0: *mut ttinfo,
    pub timezone_abbr: *mut ::core::ffi::c_char,
    pub leap_times: *mut tlinfo,
    pub bc: ::core::ffi::c_uchar,
    pub location: tlocinfo,
    pub posix_string: *mut ::core::ffi::c_char,
    pub posix_info: *mut timelib_posix_str,
}
pub type timelib_posix_str = _timelib_posix_str;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_posix_str {
    pub std: *mut ::core::ffi::c_char,
    pub std_offset: timelib_sll,
    pub dst: *mut ::core::ffi::c_char,
    pub dst_offset: timelib_sll,
    pub dst_begin: *mut timelib_posix_trans_info,
    pub dst_end: *mut timelib_posix_trans_info,
    pub type_index_std_type: ::core::ffi::c_int,
    pub type_index_dst_type: ::core::ffi::c_int,
}
pub type timelib_posix_trans_info = _timelib_posix_trans_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_posix_trans_info {
    pub type_0: ::core::ffi::c_int,
    pub c2rust_unnamed: C2RustUnnamed_17,
    pub hour: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub days: ::core::ffi::c_int,
    pub mwd: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub month: ::core::ffi::c_int,
    pub week: ::core::ffi::c_int,
    pub dow: ::core::ffi::c_int,
}
pub type tlocinfo = _tlocinfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _tlocinfo {
    pub country_code: [::core::ffi::c_char; 3],
    pub latitude: ::core::ffi::c_double,
    pub longitude: ::core::ffi::c_double,
    pub comments: *mut ::core::ffi::c_char,
}
pub type tlinfo = _tlinfo;
pub type ttinfo = _ttinfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub ttisgmtcnt: uint64_t,
    pub ttisstdcnt: uint64_t,
    pub leapcnt: uint64_t,
    pub timecnt: uint64_t,
    pub typecnt: uint64_t,
    pub charcnt: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub ttisgmtcnt: uint32_t,
    pub ttisstdcnt: uint32_t,
    pub leapcnt: uint32_t,
    pub timecnt: uint32_t,
    pub typecnt: uint32_t,
    pub charcnt: uint32_t,
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
pub const GC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 28 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_AUTO: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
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
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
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
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_ulong_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
#[inline(always)]
unsafe extern "C" fn zend_print_long_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_long,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_long_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const HASH_NOMEM: *mut zval = -(1 as ::core::ffi::c_int) as *mut zval;
#[inline(always)]
unsafe extern "C" fn zend_hash_internal_pointer_reset(mut ht: *mut HashTable) {
    zend_hash_internal_pointer_reset_ex(ht, &raw mut (*ht).nInternalPointer);
}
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
unsafe extern "C" fn zend_hash_index_fupdate_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut fallible: bool,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    if fallible {
        zv = zend_hash_index_fupdate(ht, h, &raw mut tmp);
        if (zv == -(1 as ::core::ffi::c_int) as *mut zval) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return HASH_NOMEM as *mut ::core::ffi::c_void;
        }
    } else {
        zv = zend_hash_index_update(ht, h, &raw mut tmp);
    }
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_update_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return zend_hash_index_fupdate_ptr(ht, h, pData, false_0 != 0);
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
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_deref(
    mut ht: *const HashTable,
    mut str: *mut zend_string,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_find(ht, str);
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
unsafe extern "C" fn zend_hash_str_find_deref(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_str_find(ht, str, len);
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
unsafe extern "C" fn zend_hash_get_current_data_ptr_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_get_current_data_ex(ht, pos);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_array_is_list(mut array: *const zend_array) -> bool {
    let mut expected_idx: zend_ulong = 0 as zend_ulong;
    let mut num_idx: zend_ulong = 0;
    let mut str_idx: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_hash_num_elements(array as *const HashTable) == 0 as uint32_t {
        return 1 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::flags_any_set((*array).u.flags, HASH_FLAG_PACKED as uint32_t) {
        if (*array).nNumUsed == (*array).nNumOfElements {
            return 1 as ::core::ffi::c_int != 0;
        }
        let mut __ht: *const HashTable = array as *const HashTable;
        let mut _idx: zend_ulong = 0 as zend_ulong;
        let mut _z: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset((*__ht).nNumUsed as isize);
        while _z != _end {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                num_idx = _idx;
                let fresh0 = expected_idx;
                expected_idx = expected_idx.wrapping_add(1);
                if num_idx != fresh0 {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            _z = _z.offset(1);
            _idx = _idx.wrapping_add(1);
        }
    } else {
        let mut __ht_0: *const HashTable = array as *const HashTable;
        let mut _p: *mut Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *const Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset((*__ht_0).nNumUsed as isize);
        while _p != _end_0 as *mut Bucket {
            let mut _z_0: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                num_idx = (*_p).h;
                str_idx = (*_p).key as *mut zend_string;
                if php_zend_type_core::ptr_is_present(str_idx.is_null())
                    || {
                        let fresh1 = expected_idx;
                        expected_idx = expected_idx.wrapping_add(1);
                        num_idx != fresh1
                    }
                {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            _p = _p.offset(1);
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
#[inline]
unsafe extern "C" fn php_base64_encode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    return php_base64_encode_ex(str, len, 0 as zend_long);
}
#[inline]
unsafe extern "C" fn php_base64_decode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    return php_base64_decode_ex(str, len, 0 as ::core::ffi::c_int != 0);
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
        current_block_11 = 9439422952634714499;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 9439422952634714499;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        9439422952634714499 => {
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
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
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
unsafe extern "C" fn smart_str_append_ex(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
    mut persistent: bool,
) {
    smart_str_appendl_ex(
        dest,
        &raw const (*src).val as *const ::core::ffi::c_char,
        (*src).len,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_smart_str_ex(
    mut dest: *mut smart_str,
    mut src: *const smart_str,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*src).s.is_null()) && (*(*src).s).len != 0 {
        smart_str_append_ex(dest, (*src).s, persistent);
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long_ex(
    mut dest: *mut smart_str,
    mut num: zend_long,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_long_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long(
    mut dest: *mut smart_str,
    mut num: zend_long,
) {
    smart_str_append_long_ex(dest, num, false_0 != 0);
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
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
) {
    smart_str_append_ex(dest, src, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_smart_str(
    mut dest: *mut smart_str,
    mut src: *const smart_str,
) {
    smart_str_append_smart_str_ex(dest, src, false_0 != 0);
}
pub const TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SOAP_1_1: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SOAP_1_2: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SOAP_SINGLE_ELEMENT_ARRAYS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const SOAP_USE_XSI_ARRAY_TYPE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const SOAP_MAX_XML_DEPTH: ::core::ffi::c_int = 2048 as ::core::ffi::c_int;
pub const SOAP_MAX_DECODE_DEPTH: ::core::ffi::c_int = SOAP_MAX_XML_DEPTH
    * 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn php_soap_deref(mut zv: *mut zval) -> *mut zval {
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return &raw mut (*(*zv).value.ref_0).val;
    }
    return zv;
}
pub const XSD_1999_NAMESPACE: [::core::ffi::c_char; 33] = unsafe {
    ::core::mem::transmute::<
        [u8; 33],
        [::core::ffi::c_char; 33],
    >(*b"http://www.w3.org/1999/XMLSchema\0")
};
pub const XSD_1999_TIMEINSTANT: ::core::ffi::c_int = 401 as ::core::ffi::c_int;
pub const XSD_1999_TIMEINSTANT_STRING: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"timeInstant\0")
};
pub const SOAP_1_1_ENC_NAMESPACE: [::core::ffi::c_char; 42] = unsafe {
    ::core::mem::transmute::<
        [u8; 42],
        [::core::ffi::c_char; 42],
    >(*b"http://schemas.xmlsoap.org/soap/encoding/\0")
};
pub const SOAP_1_2_ENC_NAMESPACE: [::core::ffi::c_char; 40] = unsafe {
    ::core::mem::transmute::<
        [u8; 40],
        [::core::ffi::c_char; 40],
    >(*b"http://www.w3.org/2003/05/soap-encoding\0")
};
pub const XSD_NAMESPACE: [::core::ffi::c_char; 33] = unsafe {
    ::core::mem::transmute::<
        [u8; 33],
        [::core::ffi::c_char; 33],
    >(*b"http://www.w3.org/2001/XMLSchema\0")
};
pub const XSI_NAMESPACE: [::core::ffi::c_char; 42] = unsafe {
    ::core::mem::transmute::<
        [u8; 42],
        [::core::ffi::c_char; 42],
    >(*b"http://www.w3.org/2001/XMLSchema-instance\0")
};
pub const XML_NAMESPACE: [::core::ffi::c_char; 37] = unsafe {
    ::core::mem::transmute::<
        [u8; 37],
        [::core::ffi::c_char; 37],
    >(*b"http://www.w3.org/XML/1998/namespace\0")
};
pub const XSD_STRING: ::core::ffi::c_int = 101 as ::core::ffi::c_int;
pub const XSD_STRING_STRING: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"string\0")
};
pub const XSD_BOOLEAN: ::core::ffi::c_int = 102 as ::core::ffi::c_int;
pub const XSD_BOOLEAN_STRING: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"boolean\0")
};
pub const XSD_DECIMAL: ::core::ffi::c_int = 103 as ::core::ffi::c_int;
pub const XSD_DECIMAL_STRING: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"decimal\0")
};
pub const XSD_FLOAT: ::core::ffi::c_int = 104 as ::core::ffi::c_int;
pub const XSD_FLOAT_STRING: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"float\0")
};
pub const XSD_DOUBLE: ::core::ffi::c_int = 105 as ::core::ffi::c_int;
pub const XSD_DOUBLE_STRING: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"double\0")
};
pub const XSD_DURATION: ::core::ffi::c_int = 106 as ::core::ffi::c_int;
pub const XSD_DURATION_STRING: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"duration\0")
};
pub const XSD_DATETIME: ::core::ffi::c_int = 107 as ::core::ffi::c_int;
pub const XSD_DATETIME_STRING: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"dateTime\0")
};
pub const XSD_TIME: ::core::ffi::c_int = 108 as ::core::ffi::c_int;
pub const XSD_TIME_STRING: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"time\0")
};
pub const XSD_DATE: ::core::ffi::c_int = 109 as ::core::ffi::c_int;
pub const XSD_DATE_STRING: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"date\0")
};
pub const XSD_GYEARMONTH: ::core::ffi::c_int = 110 as ::core::ffi::c_int;
pub const XSD_GYEARMONTH_STRING: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"gYearMonth\0")
};
pub const XSD_GYEAR: ::core::ffi::c_int = 111 as ::core::ffi::c_int;
pub const XSD_GYEAR_STRING: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"gYear\0")
};
pub const XSD_GMONTHDAY: ::core::ffi::c_int = 112 as ::core::ffi::c_int;
pub const XSD_GMONTHDAY_STRING: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"gMonthDay\0")
};
pub const XSD_GDAY: ::core::ffi::c_int = 113 as ::core::ffi::c_int;
pub const XSD_GDAY_STRING: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"gDay\0")
};
pub const XSD_GMONTH: ::core::ffi::c_int = 114 as ::core::ffi::c_int;
pub const XSD_GMONTH_STRING: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"gMonth\0")
};
pub const XSD_HEXBINARY: ::core::ffi::c_int = 115 as ::core::ffi::c_int;
pub const XSD_HEXBINARY_STRING: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"hexBinary\0")
};
pub const XSD_BASE64BINARY: ::core::ffi::c_int = 116 as ::core::ffi::c_int;
pub const XSD_BASE64BINARY_STRING: [::core::ffi::c_char; 13] = unsafe {
    ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"base64Binary\0")
};
pub const XSD_ANYURI: ::core::ffi::c_int = 117 as ::core::ffi::c_int;
pub const XSD_ANYURI_STRING: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"anyURI\0")
};
pub const XSD_QNAME: ::core::ffi::c_int = 118 as ::core::ffi::c_int;
pub const XSD_QNAME_STRING: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"QName\0")
};
pub const XSD_NOTATION: ::core::ffi::c_int = 119 as ::core::ffi::c_int;
pub const XSD_NOTATION_STRING: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"NOTATION\0")
};
pub const XSD_NORMALIZEDSTRING: ::core::ffi::c_int = 120 as ::core::ffi::c_int;
pub const XSD_NORMALIZEDSTRING_STRING: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"normalizedString\0")
};
pub const XSD_TOKEN: ::core::ffi::c_int = 121 as ::core::ffi::c_int;
pub const XSD_TOKEN_STRING: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"token\0")
};
pub const XSD_LANGUAGE: ::core::ffi::c_int = 122 as ::core::ffi::c_int;
pub const XSD_LANGUAGE_STRING: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"language\0")
};
pub const XSD_NMTOKEN: ::core::ffi::c_int = 123 as ::core::ffi::c_int;
pub const XSD_NMTOKEN_STRING: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"NMTOKEN\0")
};
pub const XSD_NAME: ::core::ffi::c_int = 124 as ::core::ffi::c_int;
pub const XSD_NAME_STRING: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"Name\0")
};
pub const XSD_NCNAME: ::core::ffi::c_int = 125 as ::core::ffi::c_int;
pub const XSD_NCNAME_STRING: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"NCName\0")
};
pub const XSD_ID: ::core::ffi::c_int = 126 as ::core::ffi::c_int;
pub const XSD_ID_STRING: [::core::ffi::c_char; 3] = unsafe {
    ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b"ID\0")
};
pub const XSD_IDREF: ::core::ffi::c_int = 127 as ::core::ffi::c_int;
pub const XSD_IDREF_STRING: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"IDREF\0")
};
pub const XSD_IDREFS: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const XSD_IDREFS_STRING: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"IDREFS\0")
};
pub const XSD_ENTITY: ::core::ffi::c_int = 129 as ::core::ffi::c_int;
pub const XSD_ENTITY_STRING: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"ENTITY\0")
};
pub const XSD_ENTITIES: ::core::ffi::c_int = 130 as ::core::ffi::c_int;
pub const XSD_ENTITIES_STRING: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"ENTITIES\0")
};
pub const XSD_INTEGER: ::core::ffi::c_int = 131 as ::core::ffi::c_int;
pub const XSD_INTEGER_STRING: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"integer\0")
};
pub const XSD_NONPOSITIVEINTEGER: ::core::ffi::c_int = 132 as ::core::ffi::c_int;
pub const XSD_NONPOSITIVEINTEGER_STRING: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"nonPositiveInteger\0")
};
pub const XSD_NEGATIVEINTEGER: ::core::ffi::c_int = 133 as ::core::ffi::c_int;
pub const XSD_NEGATIVEINTEGER_STRING: [::core::ffi::c_char; 16] = unsafe {
    ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"negativeInteger\0")
};
pub const XSD_LONG: ::core::ffi::c_int = 134 as ::core::ffi::c_int;
pub const XSD_LONG_STRING: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"long\0")
};
pub const XSD_INT: ::core::ffi::c_int = 135 as ::core::ffi::c_int;
pub const XSD_INT_STRING: [::core::ffi::c_char; 4] = unsafe {
    ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"int\0")
};
pub const XSD_SHORT: ::core::ffi::c_int = 136 as ::core::ffi::c_int;
pub const XSD_SHORT_STRING: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"short\0")
};
pub const XSD_BYTE: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const XSD_BYTE_STRING: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"byte\0")
};
pub const XSD_NONNEGATIVEINTEGER: ::core::ffi::c_int = 138 as ::core::ffi::c_int;
pub const XSD_NONNEGATIVEINTEGER_STRING: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"nonNegativeInteger\0")
};
pub const XSD_UNSIGNEDLONG: ::core::ffi::c_int = 139 as ::core::ffi::c_int;
pub const XSD_UNSIGNEDLONG_STRING: [::core::ffi::c_char; 13] = unsafe {
    ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"unsignedLong\0")
};
pub const XSD_UNSIGNEDINT: ::core::ffi::c_int = 140 as ::core::ffi::c_int;
pub const XSD_UNSIGNEDINT_STRING: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"unsignedInt\0")
};
pub const XSD_UNSIGNEDSHORT: ::core::ffi::c_int = 141 as ::core::ffi::c_int;
pub const XSD_UNSIGNEDSHORT_STRING: [::core::ffi::c_char; 14] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"unsignedShort\0")
};
pub const XSD_UNSIGNEDBYTE: ::core::ffi::c_int = 142 as ::core::ffi::c_int;
pub const XSD_UNSIGNEDBYTE_STRING: [::core::ffi::c_char; 13] = unsafe {
    ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"unsignedByte\0")
};
pub const XSD_POSITIVEINTEGER: ::core::ffi::c_int = 143 as ::core::ffi::c_int;
pub const XSD_POSITIVEINTEGER_STRING: [::core::ffi::c_char; 16] = unsafe {
    ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"positiveInteger\0")
};
pub const XSD_NMTOKENS: ::core::ffi::c_int = 144 as ::core::ffi::c_int;
pub const XSD_NMTOKENS_STRING: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"NMTOKENS\0")
};
pub const XSD_ANYTYPE: ::core::ffi::c_int = 145 as ::core::ffi::c_int;
pub const XSD_ANYTYPE_STRING: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"anyType\0")
};
pub const XSD_UR_TYPE: ::core::ffi::c_int = 146 as ::core::ffi::c_int;
pub const XSD_UR_TYPE_STRING: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"ur-type\0")
};
pub const XSD_ANYXML: ::core::ffi::c_int = 147 as ::core::ffi::c_int;
pub const APACHE_NAMESPACE: [::core::ffi::c_char; 31] = unsafe {
    ::core::mem::transmute::<
        [u8; 31],
        [::core::ffi::c_char; 31],
    >(*b"http://xml.apache.org/xml-soap\0")
};
pub const APACHE_MAP: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const APACHE_MAP_STRING: [::core::ffi::c_char; 4] = unsafe {
    ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"Map\0")
};
pub const SOAP_ENC_ARRAY: ::core::ffi::c_int = 300 as ::core::ffi::c_int;
pub const SOAP_ENC_ARRAY_STRING: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"Array\0")
};
pub const SOAP_ENC_OBJECT: ::core::ffi::c_int = 301 as ::core::ffi::c_int;
pub const SOAP_ENC_OBJECT_STRING: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"Struct\0")
};
pub const UNKNOWN_TYPE: ::core::ffi::c_int = 999998 as ::core::ffi::c_int;
pub const END_KNOWN_TYPES: ::core::ffi::c_int = 999999 as ::core::ffi::c_int;
#[no_mangle]
pub static mut defaultEncoding: [encode; 74] = unsafe {
    [
        _encode {
            details: _encodeType {
                type_0: UNKNOWN_TYPE,
                type_str: ::core::ptr::null::<::core::ffi::c_char>()
                    as *mut ::core::ffi::c_char,
                ns: ::core::ptr::null::<::core::ffi::c_char>()
                    as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                guess_zval_convert
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                guess_xml_convert
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: IS_NULL,
                type_str: b"nil\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ns: XSI_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_null
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_null
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: IS_STRING,
                type_str: XSD_STRING_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_string
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: IS_LONG,
                type_str: XSD_INT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: IS_DOUBLE,
                type_str: XSD_FLOAT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_double
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_double
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: IS_FALSE,
                type_str: XSD_BOOLEAN_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_bool
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_bool
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: IS_TRUE,
                type_str: XSD_BOOLEAN_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_bool
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_bool
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: IS_ARRAY,
                type_str: SOAP_ENC_ARRAY_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: SOAP_1_1_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_array
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                guess_array_map
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: IS_OBJECT,
                type_str: SOAP_ENC_OBJECT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: SOAP_1_1_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_object
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_object
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: IS_ARRAY,
                type_str: SOAP_ENC_ARRAY_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: SOAP_1_2_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_array
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                guess_array_map
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: IS_OBJECT,
                type_str: SOAP_ENC_OBJECT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: SOAP_1_2_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_object
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_object
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_STRING,
                type_str: XSD_STRING_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_string
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_BOOLEAN,
                type_str: XSD_BOOLEAN_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_bool
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_bool
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_DECIMAL,
                type_str: XSD_DECIMAL_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_FLOAT,
                type_str: XSD_FLOAT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_double
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_double
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_DOUBLE,
                type_str: XSD_DOUBLE_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_double
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_double
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_DATETIME,
                type_str: XSD_DATETIME_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_datetime
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_TIME,
                type_str: XSD_TIME_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_time
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_DATE,
                type_str: XSD_DATE_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_date
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_GYEARMONTH,
                type_str: XSD_GYEARMONTH_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_gyearmonth
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_GYEAR,
                type_str: XSD_GYEAR_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_gyear
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_GMONTHDAY,
                type_str: XSD_GMONTHDAY_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_gmonthday
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_GDAY,
                type_str: XSD_GDAY_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_gday
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_GMONTH,
                type_str: XSD_GMONTH_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_gmonth
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_DURATION,
                type_str: XSD_DURATION_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_duration
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_HEXBINARY,
                type_str: XSD_HEXBINARY_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_hexbin
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_hexbin
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_BASE64BINARY,
                type_str: XSD_BASE64BINARY_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_base64
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_base64
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_LONG,
                type_str: XSD_LONG_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_INT,
                type_str: XSD_INT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_SHORT,
                type_str: XSD_SHORT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_BYTE,
                type_str: XSD_BYTE_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_NONPOSITIVEINTEGER,
                type_str: XSD_NONPOSITIVEINTEGER_STRING.as_ptr()
                    as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_POSITIVEINTEGER,
                type_str: XSD_POSITIVEINTEGER_STRING.as_ptr()
                    as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_NONNEGATIVEINTEGER,
                type_str: XSD_NONNEGATIVEINTEGER_STRING.as_ptr()
                    as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_NEGATIVEINTEGER,
                type_str: XSD_NEGATIVEINTEGER_STRING.as_ptr()
                    as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_UNSIGNEDBYTE,
                type_str: XSD_UNSIGNEDBYTE_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_UNSIGNEDSHORT,
                type_str: XSD_UNSIGNEDSHORT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_UNSIGNEDINT,
                type_str: XSD_UNSIGNEDINT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_UNSIGNEDLONG,
                type_str: XSD_UNSIGNEDLONG_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_INTEGER,
                type_str: XSD_INTEGER_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_ANYTYPE,
                type_str: XSD_ANYTYPE_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                guess_zval_convert
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                guess_xml_convert
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_UR_TYPE,
                type_str: XSD_UR_TYPE_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                guess_zval_convert
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                guess_xml_convert
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_ANYURI,
                type_str: XSD_ANYURI_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_QNAME,
                type_str: XSD_QNAME_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_NOTATION,
                type_str: XSD_NOTATION_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_NORMALIZEDSTRING,
                type_str: XSD_NORMALIZEDSTRING_STRING.as_ptr()
                    as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringr
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_TOKEN,
                type_str: XSD_TOKEN_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_LANGUAGE,
                type_str: XSD_LANGUAGE_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_NMTOKEN,
                type_str: XSD_NMTOKEN_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_NMTOKENS,
                type_str: XSD_NMTOKENS_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_list1
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_NAME,
                type_str: XSD_NAME_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_NCNAME,
                type_str: XSD_NCNAME_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_ID,
                type_str: XSD_ID_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_IDREF,
                type_str: XSD_IDREF_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_IDREFS,
                type_str: XSD_IDREFS_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_list1
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_ENTITY,
                type_str: XSD_ENTITY_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_ENTITIES,
                type_str: XSD_ENTITIES_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_list1
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: APACHE_MAP,
                type_str: APACHE_MAP_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: APACHE_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_map
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_map
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: SOAP_ENC_OBJECT,
                type_str: SOAP_ENC_OBJECT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: SOAP_1_1_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_object
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_object
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: SOAP_ENC_ARRAY,
                type_str: SOAP_ENC_ARRAY_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: SOAP_1_1_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_array
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_array
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: SOAP_ENC_OBJECT,
                type_str: SOAP_ENC_OBJECT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: SOAP_1_2_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_object
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_object
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: SOAP_ENC_ARRAY,
                type_str: SOAP_ENC_ARRAY_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: SOAP_1_2_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_array
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_array
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_STRING,
                type_str: XSD_STRING_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_1999_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_string
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_BOOLEAN,
                type_str: XSD_BOOLEAN_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_1999_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_bool
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_bool
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_DECIMAL,
                type_str: XSD_DECIMAL_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_1999_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_FLOAT,
                type_str: XSD_FLOAT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_1999_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_double
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_double
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_DOUBLE,
                type_str: XSD_DOUBLE_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_1999_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_double
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_double
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_LONG,
                type_str: XSD_LONG_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_1999_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_INT,
                type_str: XSD_INT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_1999_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_SHORT,
                type_str: XSD_SHORT_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_1999_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_BYTE,
                type_str: XSD_BYTE_STRING.as_ptr() as *mut ::core::ffi::c_char,
                ns: XSD_1999_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_long
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_long
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_1999_TIMEINSTANT,
                type_str: XSD_1999_TIMEINSTANT_STRING.as_ptr()
                    as *mut ::core::ffi::c_char,
                ns: XSD_1999_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_stringc
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_string
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: XSD_ANYXML,
                type_str: b"<anyXML>\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ns: b"<anyXML>\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                to_zval_any
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                to_xml_any
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
        _encode {
            details: _encodeType {
                type_0: END_KNOWN_TYPES,
                type_str: ::core::ptr::null::<::core::ffi::c_char>()
                    as *mut ::core::ffi::c_char,
                ns: ::core::ptr::null::<::core::ffi::c_char>()
                    as *mut ::core::ffi::c_char,
                clark_notation: ::core::ptr::null::<zend_string>() as *mut zend_string,
                sdl_type: ::core::ptr::null::<_sdlType>() as *mut _sdlType,
                map: ::core::ptr::null::<_soapMapping>() as *mut _soapMapping,
            },
            to_zval: Some(
                guess_zval_convert
                    as unsafe extern "C" fn(
                        *mut zval,
                        encodeTypePtr,
                        xmlNodePtr,
                    ) -> *mut zval,
            ),
            to_xml: Some(
                guess_xml_convert
                    as unsafe extern "C" fn(
                        encodeTypePtr,
                        *mut zval,
                        ::core::ffi::c_int,
                        xmlNodePtr,
                    ) -> xmlNodePtr,
            ),
        },
    ]
};
#[no_mangle]
pub static mut numDefaultEncodings: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn whiteSpace_replace(mut str: *mut xmlChar) {
    while *str as ::core::ffi::c_int != '\0' as i32 {
        if *str as ::core::ffi::c_int == '\t' as i32
            || *str as ::core::ffi::c_int == '\n' as i32
            || *str as ::core::ffi::c_int == '\r' as i32
        {
            *str = ' ' as i32 as xmlChar;
        }
        str = str.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn whiteSpace_collapse(mut str: *mut xmlChar) {
    let mut pos: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut old: xmlChar = 0;
    pos = str;
    whiteSpace_replace(str);
    while *str as ::core::ffi::c_int == ' ' as i32 {
        str = str.offset(1);
    }
    old = '\0' as i32 as xmlChar;
    while *str as ::core::ffi::c_int != '\0' as i32 {
        if *str as ::core::ffi::c_int != ' ' as i32
            || old as ::core::ffi::c_int != ' ' as i32
        {
            *pos = *str;
            pos = pos.offset(1);
        }
        old = *str;
        str = str.offset(1);
    }
    if old as ::core::ffi::c_int == ' ' as i32 {
        pos = pos.offset(-1);
    }
    *pos = '\0' as i32 as xmlChar;
}
unsafe extern "C" fn find_encoder_by_type_name(
    mut sdl: sdlPtr,
    mut type_0: *const ::core::ffi::c_char,
) -> encodePtr {
    if php_zend_type_core::ptr_is_present(sdl.is_null()) && php_zend_type_core::ptr_is_present((*sdl).encoders.is_null()) {
        let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
        let mut __ht: *const HashTable = (*sdl).encoders;
        let mut _count: uint32_t = (*__ht).nNumUsed as uint32_t;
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
                enc = (*_z).value.ptr as encodePtr;
                if *type_0.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '{' as i32
                {
                    if php_zend_type_core::ptr_is_present((*enc).details.clark_notation.is_null())
                        && strcmp(
                            &raw mut (*(*enc).details.clark_notation).val
                                as *mut ::core::ffi::c_char,
                            type_0,
                        ) == 0 as ::core::ffi::c_int
                    {
                        return enc;
                    }
                } else if strcmp((*enc).details.type_str, type_0)
                    == 0 as ::core::ffi::c_int
                {
                    return enc
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    return ::core::ptr::null_mut::<_encode>();
}
unsafe extern "C" fn soap_check_zval_ref(
    mut data: *mut zval,
    mut node: xmlNodePtr,
) -> bool {
    let mut node_ptr: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(soap_globals.ref_map.is_null()) {
        if zval_get_type(data) as ::core::ffi::c_int == IS_OBJECT {
            data = (*data).value.obj as *mut zval;
        }
        node_ptr = zend_hash_index_find_ptr(soap_globals.ref_map, data as zend_ulong)
            as xmlNodePtr;
        if php_zend_type_core::ptr_is_present(node_ptr.is_null()) {
            let mut attr: xmlAttrPtr = (*node_ptr).properties as xmlAttrPtr;
            let mut id: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut prefix: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            if node_ptr == node {
                return 0 as ::core::ffi::c_int != 0;
            }
            if soap_globals.soap_version == SOAP_1_1 {
                attr = get_attribute_ex(
                    attr,
                    b"id\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(attr.is_null()) {
                    id = (*(*attr).children).content as *mut ::core::ffi::c_char;
                    smart_str_appendc(
                        &raw mut prefix,
                        '#' as i32 as ::core::ffi::c_char,
                    );
                    smart_str_appends(&raw mut prefix, id);
                    smart_str_0(&raw mut prefix);
                    id = &raw mut (*prefix.s).val as *mut ::core::ffi::c_char;
                } else {
                    soap_globals.cur_uniq_ref += 1;
                    smart_str_appendl(
                        &raw mut prefix,
                        b"#ref\0" as *const u8 as *const ::core::ffi::c_char,
                        4 as size_t,
                    );
                    smart_str_append_long(
                        &raw mut prefix,
                        soap_globals.cur_uniq_ref as zend_long,
                    );
                    smart_str_0(&raw mut prefix);
                    id = &raw mut (*prefix.s).val as *mut ::core::ffi::c_char;
                    xmlSetProp(
                        node_ptr,
                        b"id\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut xmlChar,
                        id.offset(1 as ::core::ffi::c_int as isize) as *mut xmlChar,
                    );
                }
                xmlSetProp(
                    node,
                    b"href\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                    id as *mut xmlChar,
                );
            } else {
                attr = get_attribute_ex(
                    attr,
                    b"id\0" as *const u8 as *const ::core::ffi::c_char,
                    SOAP_1_2_ENC_NAMESPACE.as_ptr(),
                );
                if php_zend_type_core::ptr_is_present(attr.is_null()) {
                    id = (*(*attr).children).content as *mut ::core::ffi::c_char;
                    smart_str_appendc(
                        &raw mut prefix,
                        '#' as i32 as ::core::ffi::c_char,
                    );
                    smart_str_appends(&raw mut prefix, id);
                    smart_str_0(&raw mut prefix);
                    id = &raw mut (*prefix.s).val as *mut ::core::ffi::c_char;
                } else {
                    soap_globals.cur_uniq_ref += 1;
                    smart_str_appendl(
                        &raw mut prefix,
                        b"#ref\0" as *const u8 as *const ::core::ffi::c_char,
                        4 as size_t,
                    );
                    smart_str_append_long(
                        &raw mut prefix,
                        soap_globals.cur_uniq_ref as zend_long,
                    );
                    smart_str_0(&raw mut prefix);
                    id = &raw mut (*prefix.s).val as *mut ::core::ffi::c_char;
                    set_ns_prop(
                        node_ptr,
                        SOAP_1_2_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                        b"id\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        id.offset(1 as ::core::ffi::c_int as isize),
                    );
                }
                set_ns_prop(
                    node,
                    SOAP_1_2_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                    b"ref\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    id,
                );
            }
            smart_str_free(&raw mut prefix);
            return 1 as ::core::ffi::c_int != 0;
        } else {
            zend_hash_index_update_ptr(
                soap_globals.ref_map,
                data as zend_ulong,
                node as *mut ::core::ffi::c_void,
            );
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn soap_check_xml_ref(
    mut data: *mut zval,
    mut node: xmlNodePtr,
) -> bool {
    let mut data_ptr: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_present(soap_globals.ref_map.is_null()) {
        data_ptr = zend_hash_index_find(soap_globals.ref_map, node as zend_ulong)
            as *mut zval;
        if php_zend_type_core::ptr_is_present(data_ptr.is_null()) {
            if !((*data).u1.v.type_flags as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int)
                || !((*data_ptr).u1.v.type_flags as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int)
                || (*data).value.counted != (*data_ptr).value.counted
            {
                zval_ptr_dtor(data as *mut zval);
                let mut _z1: *mut zval = data;
                let mut _z2: *const zval = data_ptr;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info as uint32_t;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t as uint32_t;
                if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
                return 1 as ::core::ffi::c_int != 0;
            }
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn soap_add_xml_ref(mut data: *mut zval, mut node: xmlNodePtr) {
    if php_zend_type_core::ptr_is_present(soap_globals.ref_map.is_null()) {
        let mut _pz: *mut zval = data;
        if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
            zval_addref_p(_pz as *mut zval);
        }
        zend_hash_index_update(
            soap_globals.ref_map,
            node as zend_ulong,
            data as *mut zval,
        );
    }
}
unsafe extern "C" fn master_to_xml_int(
    mut encode: encodePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
    mut check_class_map: ::core::ffi::c_int,
) -> xmlNodePtr {
    let mut node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut add_type: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(data.is_null()) {
        if (zval_get_type(data) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            data = &raw mut (*(*data).value.ref_0).val as *mut zval;
        }
    }
    if php_zend_type_core::ptr_is_present(data.is_null()) && zval_get_type(data) as ::core::ffi::c_int == IS_OBJECT
        && (*(*data).value.obj).ce == soap_var_class_entry
    {
        let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
        let mut ztype: *mut zval = php_soap_deref(
            (&raw mut (*(*data).value.obj).properties_table as *mut zval)
                .offset(0 as ::core::ffi::c_int as isize) as *mut zval,
        );
        if zval_get_type(ztype) as ::core::ffi::c_int != IS_LONG {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: SoapVar has no 'enc_type' property\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        let mut zstype: *mut zval = php_soap_deref(
            (&raw mut (*(*data).value.obj).properties_table as *mut zval)
                .offset(2 as ::core::ffi::c_int as isize) as *mut zval,
        );
        if zval_get_type(zstype) as ::core::ffi::c_int == IS_STRING {
            let mut zns: *mut zval = php_soap_deref(
                (&raw mut (*(*data).value.obj).properties_table as *mut zval)
                    .offset(3 as ::core::ffi::c_int as isize) as *mut zval,
            );
            if zval_get_type(zns) as ::core::ffi::c_int == IS_STRING {
                enc = get_encoder(
                    soap_globals.sdl,
                    &raw mut (*(*zns).value.str_0).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*zstype).value.str_0).val as *mut ::core::ffi::c_char,
                );
            } else {
                zns = ::core::ptr::null_mut::<zval>();
                enc = get_encoder_ex(
                    soap_globals.sdl,
                    &raw mut (*(*zstype).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*zstype).value.str_0).len,
                );
            }
            if php_zend_type_core::ptr_is_absent(enc.is_null()) && php_zend_type_core::ptr_is_present(soap_globals.typemap.is_null()) {
                let mut nscat: smart_str = smart_str {
                    s: ::core::ptr::null_mut::<zend_string>(),
                    a: 0,
                };
                if php_zend_type_core::ptr_is_present(zns.is_null()) {
                    smart_str_append(&raw mut nscat, (*zns).value.str_0);
                    smart_str_appendc(&raw mut nscat, ':' as i32 as ::core::ffi::c_char);
                }
                smart_str_append(&raw mut nscat, (*zstype).value.str_0);
                smart_str_0(&raw mut nscat);
                enc = zend_hash_find_ptr(
                    soap_globals.typemap,
                    nscat.s as *mut zend_string,
                ) as encodePtr;
                smart_str_free(&raw mut nscat);
            }
        }
        if php_zend_type_core::ptr_is_absent(enc.is_null()) {
            enc = get_conversion((*ztype).value.lval as ::core::ffi::c_int);
        }
        if php_zend_type_core::ptr_is_absent(enc.is_null()) {
            enc = encode;
        }
        node = master_to_xml(
            enc,
            php_soap_deref(
                (&raw mut (*(*data).value.obj).properties_table as *mut zval)
                    .offset(1 as ::core::ffi::c_int as isize) as *mut zval,
            ),
            style,
            parent,
        );
        if style == SOAP_ENCODED as ::core::ffi::c_int
            || php_zend_type_core::ptr_is_present(soap_globals.sdl.is_null()) && encode != enc
        {
            let mut zstype_0: *mut zval = php_soap_deref(
                (&raw mut (*(*data).value.obj).properties_table as *mut zval)
                    .offset(2 as ::core::ffi::c_int as isize) as *mut zval,
            );
            if zval_get_type(zstype_0) as ::core::ffi::c_int == IS_STRING {
                let mut zns_0: *mut zval = php_soap_deref(
                    (&raw mut (*(*data).value.obj).properties_table as *mut zval)
                        .offset(3 as ::core::ffi::c_int as isize) as *mut zval,
                );
                if zval_get_type(zns_0) as ::core::ffi::c_int == IS_STRING {
                    set_ns_and_type_ex(
                        node,
                        &raw mut (*(*zns_0).value.str_0).val as *mut ::core::ffi::c_char,
                        &raw mut (*(*zstype_0).value.str_0).val
                            as *mut ::core::ffi::c_char,
                    );
                } else {
                    set_ns_and_type_ex(
                        node,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        &raw mut (*(*zstype_0).value.str_0).val
                            as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
        let mut zname: *mut zval = php_soap_deref(
            (&raw mut (*(*data).value.obj).properties_table as *mut zval)
                .offset(4 as ::core::ffi::c_int as isize) as *mut zval,
        );
        if zval_get_type(zname) as ::core::ffi::c_int == IS_STRING {
            xmlNodeSetName(
                node,
                &raw mut (*(*zname).value.str_0).val as *mut ::core::ffi::c_char
                    as *mut xmlChar,
            );
        }
        let mut znamens: *mut zval = php_soap_deref(
            (&raw mut (*(*data).value.obj).properties_table as *mut zval)
                .offset(5 as ::core::ffi::c_int as isize) as *mut zval,
        );
        if zval_get_type(znamens) as ::core::ffi::c_int == IS_STRING {
            let mut nsp: xmlNsPtr = encode_add_ns(
                node,
                &raw mut (*(*znamens).value.str_0).val as *mut ::core::ffi::c_char,
            );
            xmlSetNs(node, nsp);
        }
    } else {
        if php_zend_type_core::value_is_nonzero(check_class_map) && php_zend_type_core::ptr_is_present(soap_globals.class_map.is_null()) && php_zend_type_core::ptr_is_present(data.is_null())
            && zval_get_type(data) as ::core::ffi::c_int == IS_OBJECT
            && zval_gc_flags(
                (*(*(*(*data).value.obj).handlers)
                    .get_properties
                    .expect(
                        "non-null function pointer",
                    )((*data).value.obj as *mut zend_object))
                    .gc
                    .u
                    .type_info,
            ) & GC_PROTECTED as uint32_t == 0
        {
            let mut ce: *mut zend_class_entry = (*(*data).value.obj).ce
                as *mut zend_class_entry;
            let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut type_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut __ht: *const HashTable = soap_globals.class_map;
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
                    type_name = (*_p).key as *mut zend_string;
                    tmp = _z;
                    if (zval_get_type(tmp) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        tmp = &raw mut (*(*tmp).value.ref_0).val as *mut zval;
                    }
                    if zval_get_type(tmp) as ::core::ffi::c_int == IS_STRING
                        && (*(*ce).name).len == (*(*tmp).value.str_0).len
                        && zend_binary_strncasecmp(
                            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            (*(*ce).name).len,
                            &raw mut (*(*tmp).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            (*(*ce).name).len,
                            (*(*ce).name).len,
                        ) == 0 as ::core::ffi::c_int && php_zend_type_core::ptr_is_present(type_name.is_null())
                    {
                        let mut enc_0: encodePtr = ::core::ptr::null_mut::<_encode>();
                        if php_zend_type_core::ptr_is_present(soap_globals.sdl.is_null()) {
                            enc_0 = get_encoder(
                                soap_globals.sdl,
                                (*soap_globals.sdl).target_ns,
                                &raw mut (*type_name).val as *mut ::core::ffi::c_char,
                            );
                            if php_zend_type_core::ptr_is_absent(enc_0.is_null()) {
                                enc_0 = find_encoder_by_type_name(
                                    soap_globals.sdl,
                                    &raw mut (*type_name).val as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                        if php_zend_type_core::ptr_is_present(enc_0.is_null()) {
                            if encode != enc_0
                                && style == SOAP_LITERAL as ::core::ffi::c_int
                            {
                                add_type = 1 as ::core::ffi::c_int;
                            }
                            encode = enc_0;
                        }
                        break;
                    }
                }
                _p = _p.offset(1);
            }
        }
        if php_zend_type_core::ptr_is_absent(encode.is_null()) {
            encode = get_conversion(UNKNOWN_TYPE);
        }
        if php_zend_type_core::ptr_is_present(soap_globals.typemap.is_null()) && php_zend_type_core::ptr_is_present((*encode).details.type_str.is_null()) {
            let mut nscat_0: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            let mut new_enc: encodePtr = ::core::ptr::null_mut::<_encode>();
            if php_zend_type_core::ptr_is_present((*encode).details.ns.is_null()) {
                smart_str_appends(&raw mut nscat_0, (*encode).details.ns);
                smart_str_appendc(&raw mut nscat_0, ':' as i32 as ::core::ffi::c_char);
            }
            smart_str_appends(&raw mut nscat_0, (*encode).details.type_str);
            smart_str_0(&raw mut nscat_0);
            new_enc = zend_hash_find_ptr(
                soap_globals.typemap,
                nscat_0.s as *mut zend_string,
            ) as encodePtr;
            if php_zend_type_core::ptr_is_present(new_enc.is_null()) {
                encode = new_enc;
            }
            smart_str_free(&raw mut nscat_0);
        }
        if (*encode).to_xml.is_some() {
            node = (*encode)
                .to_xml
                .expect(
                    "non-null function pointer",
                )(&raw mut (*encode).details, data, style, parent);
            if php_zend_type_core::value_is_nonzero(add_type) {
                set_ns_and_type(node, &raw mut (*encode).details);
            }
        }
    }
    return node;
}
#[no_mangle]
pub unsafe extern "C" fn master_to_xml(
    mut encode: encodePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return master_to_xml_int(encode, data, style, parent, 1 as ::core::ffi::c_int);
}
unsafe extern "C" fn master_to_zval_int(
    mut ret: *mut zval,
    mut encode: encodePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    if php_zend_type_core::ptr_is_present(soap_globals.typemap.is_null()) {
        if php_zend_type_core::ptr_is_present((*encode).details.type_str.is_null()) {
            let mut nscat: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            let mut new_enc: encodePtr = ::core::ptr::null_mut::<_encode>();
            if php_zend_type_core::ptr_is_present((*encode).details.ns.is_null()) {
                smart_str_appends(&raw mut nscat, (*encode).details.ns);
                smart_str_appendc(&raw mut nscat, ':' as i32 as ::core::ffi::c_char);
            }
            smart_str_appends(&raw mut nscat, (*encode).details.type_str);
            smart_str_0(&raw mut nscat);
            new_enc = zend_hash_find_ptr(
                soap_globals.typemap,
                nscat.s as *mut zend_string,
            ) as encodePtr;
            if php_zend_type_core::ptr_is_present(new_enc.is_null()) {
                encode = new_enc;
            }
            smart_str_free(&raw mut nscat);
        } else {
            let mut type_attr: xmlAttrPtr = get_attribute_ex(
                (*data).properties as xmlAttrPtr,
                b"type\0" as *const u8 as *const ::core::ffi::c_char,
                XSI_NAMESPACE.as_ptr(),
            );
            if php_zend_type_core::ptr_is_present(type_attr.is_null()) {
                let mut new_enc_0: encodePtr = ::core::ptr::null_mut::<_encode>();
                let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
                let mut cptype: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut nscat_0: smart_str = smart_str {
                    s: ::core::ptr::null_mut::<zend_string>(),
                    a: 0,
                };
                parse_namespace(
                    (*(*type_attr).children).content,
                    &raw mut cptype,
                    &raw mut ns,
                );
                nsptr = xmlSearchNs((*data).doc as xmlDocPtr, data, ns as *mut xmlChar);
                if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
                    smart_str_appends(
                        &raw mut nscat_0,
                        (*nsptr).href as *mut ::core::ffi::c_char,
                    );
                    smart_str_appendc(
                        &raw mut nscat_0,
                        ':' as i32 as ::core::ffi::c_char,
                    );
                }
                smart_str_appends(&raw mut nscat_0, cptype);
                smart_str_0(&raw mut nscat_0);
                if php_zend_type_core::ptr_is_present(ns.is_null()) {
                    _efree(ns as *mut ::core::ffi::c_void);
                }
                new_enc_0 = zend_hash_find_ptr(
                    soap_globals.typemap,
                    nscat_0.s as *mut zend_string,
                ) as encodePtr;
                if php_zend_type_core::ptr_is_present(new_enc_0.is_null()) {
                    encode = new_enc_0;
                }
                smart_str_free(&raw mut nscat_0);
            }
        }
    }
    if (*encode).to_zval.is_some() {
        if soap_globals.decode_depth >= SOAP_MAX_DECODE_DEPTH as ::core::ffi::c_uint {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Nesting level too deep\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        soap_globals.decode_depth = soap_globals.decode_depth.wrapping_add(1);
        ret = (*encode)
            .to_zval
            .expect("non-null function pointer")(ret, &raw mut (*encode).details, data);
        soap_globals.decode_depth = soap_globals.decode_depth.wrapping_sub(1);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn master_to_zval(
    mut ret: *mut zval,
    mut encode: encodePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    data = check_and_resolve_href(data);
    if php_zend_type_core::ptr_is_absent(encode.is_null()) {
        encode = get_conversion(UNKNOWN_TYPE);
    } else {
        let mut type_attr: xmlAttrPtr = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"type\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(type_attr.is_null()) {
            let mut enc: encodePtr = get_encoder_from_prefix(
                soap_globals.sdl,
                data,
                (*(*type_attr).children).content,
            );
            if php_zend_type_core::ptr_is_present(enc.is_null()) && enc != encode {
                let mut tmp: encodePtr = enc;
                while php_zend_type_core::ptr_is_present(tmp.is_null()) && php_zend_type_core::ptr_is_present((*tmp).details.sdl_type.is_null())
                    && (*(*tmp).details.sdl_type).kind as ::core::ffi::c_uint
                        != XSD_TYPEKIND_COMPLEX as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                {
                    if enc == (*(*tmp).details.sdl_type).encode
                        || tmp == (*(*tmp).details.sdl_type).encode
                    {
                        enc = ::core::ptr::null_mut::<_encode>();
                        break;
                    } else {
                        tmp = (*(*tmp).details.sdl_type).encode;
                    }
                }
                if php_zend_type_core::ptr_is_present(enc.is_null()) {
                    encode = enc;
                }
            }
        }
    }
    return master_to_zval_int(ret, encode, data);
}
#[no_mangle]
pub unsafe extern "C" fn to_xml_user(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut return_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if php_zend_type_core::ptr_is_present(type_0.is_null()) && php_zend_type_core::ptr_is_present((*type_0).map.is_null())
        && zval_get_type(&raw mut (*(*type_0).map).to_xml) as ::core::ffi::c_int
            != IS_UNDEF
    {
        return_value.u1.type_info = IS_NULL as uint32_t;
        if _call_user_function_impl(
            ::core::ptr::null_mut::<zval>(),
            &raw mut (*(*type_0).map).to_xml,
            &raw mut return_value,
            1 as uint32_t,
            data as *mut zval,
            ::core::ptr::null_mut::<HashTable>(),
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Error calling to_xml callback\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        if zval_get_type(&raw mut return_value) as ::core::ffi::c_int == IS_STRING {
            let mut doc: xmlDocPtr = soap_xmlParseMemory(
                &raw mut (*return_value.value.str_0).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (*return_value.value.str_0).len,
            );
            if php_zend_type_core::ptr_is_present(doc.is_null()) {
                let mut root: xmlNodePtr = xmlDocGetRootElement(doc as *const xmlDoc);
                if php_zend_type_core::ptr_is_present(root.is_null()) {
                    ret = xmlDocCopyNode(
                        root,
                        (*parent).doc as xmlDocPtr,
                        1 as ::core::ffi::c_int,
                    );
                }
            }
            xmlFreeDoc(doc);
        }
        zval_ptr_dtor(&raw mut return_value);
    }
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        ret = xmlNewDocNode(
            (*parent).doc as xmlDocPtr,
            ::core::ptr::null_mut::<xmlNs>(),
            b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        );
    }
    xmlAddChild(parent, ret);
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        set_ns_and_type(ret, type_0);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn to_zval_user(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut node: xmlNodePtr,
) -> *mut zval {
    if php_zend_type_core::ptr_is_present(type_0.is_null()) && php_zend_type_core::ptr_is_present((*type_0).map.is_null())
        && zval_get_type(&raw mut (*(*type_0).map).to_zval) as ::core::ffi::c_int
            != IS_UNDEF
    {
        let mut buf: xmlBufferPtr = ::core::ptr::null_mut::<xmlBuffer>();
        let mut data: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut copy: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
        copy = xmlCopyNode(node, 1 as ::core::ffi::c_int);
        buf = xmlBufferCreate();
        xmlNodeDump(
            buf,
            ::core::ptr::null_mut::<xmlDoc>(),
            copy,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut _s: *const ::core::ffi::c_char = xmlBufferContent(
            buf as *const xmlBuffer,
        ) as *mut ::core::ffi::c_char;
        let mut __z: *mut zval = &raw mut data;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        xmlBufferFree(buf);
        xmlFreeNode(copy);
        if _call_user_function_impl(
            ::core::ptr::null_mut::<zval>(),
            &raw mut (*(*type_0).map).to_zval,
            ret,
            1 as uint32_t,
            &raw mut data,
            ::core::ptr::null_mut::<HashTable>(),
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Error calling from_xml callback\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
        }
        zval_ptr_dtor(&raw mut data);
    } else {
        (*ret).u1.type_info = IS_NULL as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn to_zval_string(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    (*ret).u1.type_info = IS_NULL as uint32_t;
    let mut null: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        return ret;
    }
    if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
        null = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"nil\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(null.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            return ret;
        }
    }
    if php_zend_type_core::ptr_is_present(data.is_null()) && php_zend_type_core::ptr_is_present((*data).children.is_null()) {
        if (*(*data).children).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(*data).children).next.is_null()
        {
            if php_zend_type_core::ptr_is_present(soap_globals.encoding.is_null()) {
                let mut in_0: xmlBufferPtr = xmlBufferCreateStatic(
                    (*(*data).children).content as *mut ::core::ffi::c_void,
                    xmlStrlen((*(*data).children).content) as size_t,
                );
                let mut out: xmlBufferPtr = xmlBufferCreate();
                let mut n: ::core::ffi::c_int = xmlCharEncOutFunc(
                    soap_globals.encoding as *mut xmlCharEncodingHandler,
                    out,
                    in_0,
                );
                if n >= 0 as ::core::ffi::c_int {
                    let mut _s: *const ::core::ffi::c_char = xmlBufferContent(
                        out as *const xmlBuffer,
                    ) as *mut ::core::ffi::c_char;
                    let mut __z: *mut zval = ret;
                    let mut __s: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                } else {
                    let mut _s_0: *const ::core::ffi::c_char = (*(*data).children)
                        .content as *mut ::core::ffi::c_char;
                    let mut __z_0: *mut zval = ret;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s_0,
                        strlen(_s_0),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                }
                xmlBufferFree(out);
                xmlBufferFree(in_0);
            } else {
                let mut _s_1: *const ::core::ffi::c_char = (*(*data).children).content
                    as *mut ::core::ffi::c_char;
                let mut __z_1: *mut zval = ret;
                let mut __s_1: *mut zend_string = zend_string_init(
                    _s_1,
                    strlen(_s_1),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            }
        } else if (*(*data).children).type_0 as ::core::ffi::c_uint
            == XML_CDATA_SECTION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(*data).children).next.is_null()
        {
            let mut _s_2: *const ::core::ffi::c_char = (*(*data).children).content
                as *mut ::core::ffi::c_char;
            let mut __z_2: *mut zval = ret;
            let mut __s_2: *mut zend_string = zend_string_init(
                _s_2,
                strlen(_s_2),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_2).value.str_0 = __s_2 as *mut zend_string;
            (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    } else {
        let mut __z_3: *mut zval = ret;
        let mut __s_3: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_3).value.str_0 = __s_3 as *mut zend_string;
        (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn to_zval_stringr(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    (*ret).u1.type_info = IS_NULL as uint32_t;
    let mut null: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        return ret;
    }
    if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
        null = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"nil\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(null.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            return ret;
        }
    }
    if php_zend_type_core::ptr_is_present(data.is_null()) && php_zend_type_core::ptr_is_present((*data).children.is_null()) {
        if (*(*data).children).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(*data).children).next.is_null()
        {
            whiteSpace_replace((*(*data).children).content);
            if php_zend_type_core::ptr_is_present(soap_globals.encoding.is_null()) {
                let mut in_0: xmlBufferPtr = xmlBufferCreateStatic(
                    (*(*data).children).content as *mut ::core::ffi::c_void,
                    xmlStrlen((*(*data).children).content) as size_t,
                );
                let mut out: xmlBufferPtr = xmlBufferCreate();
                let mut n: ::core::ffi::c_int = xmlCharEncOutFunc(
                    soap_globals.encoding as *mut xmlCharEncodingHandler,
                    out,
                    in_0,
                );
                if n >= 0 as ::core::ffi::c_int {
                    let mut _s: *const ::core::ffi::c_char = xmlBufferContent(
                        out as *const xmlBuffer,
                    ) as *mut ::core::ffi::c_char;
                    let mut __z: *mut zval = ret;
                    let mut __s: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                } else {
                    let mut _s_0: *const ::core::ffi::c_char = (*(*data).children)
                        .content as *mut ::core::ffi::c_char;
                    let mut __z_0: *mut zval = ret;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s_0,
                        strlen(_s_0),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                }
                xmlBufferFree(out);
                xmlBufferFree(in_0);
            } else {
                let mut _s_1: *const ::core::ffi::c_char = (*(*data).children).content
                    as *mut ::core::ffi::c_char;
                let mut __z_1: *mut zval = ret;
                let mut __s_1: *mut zend_string = zend_string_init(
                    _s_1,
                    strlen(_s_1),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            }
        } else if (*(*data).children).type_0 as ::core::ffi::c_uint
            == XML_CDATA_SECTION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(*data).children).next.is_null()
        {
            let mut _s_2: *const ::core::ffi::c_char = (*(*data).children).content
                as *mut ::core::ffi::c_char;
            let mut __z_2: *mut zval = ret;
            let mut __s_2: *mut zend_string = zend_string_init(
                _s_2,
                strlen(_s_2),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_2).value.str_0 = __s_2 as *mut zend_string;
            (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    } else {
        let mut __z_3: *mut zval = ret;
        let mut __s_3: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_3).value.str_0 = __s_3 as *mut zend_string;
        (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn to_zval_stringc(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    (*ret).u1.type_info = IS_NULL as uint32_t;
    let mut null: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        return ret;
    }
    if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
        null = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"nil\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(null.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            return ret;
        }
    }
    if php_zend_type_core::ptr_is_present(data.is_null()) && php_zend_type_core::ptr_is_present((*data).children.is_null()) {
        if (*(*data).children).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(*data).children).next.is_null()
        {
            whiteSpace_collapse((*(*data).children).content);
            if php_zend_type_core::ptr_is_present(soap_globals.encoding.is_null()) {
                let mut in_0: xmlBufferPtr = xmlBufferCreateStatic(
                    (*(*data).children).content as *mut ::core::ffi::c_void,
                    xmlStrlen((*(*data).children).content) as size_t,
                );
                let mut out: xmlBufferPtr = xmlBufferCreate();
                let mut n: ::core::ffi::c_int = xmlCharEncOutFunc(
                    soap_globals.encoding as *mut xmlCharEncodingHandler,
                    out,
                    in_0,
                );
                if n >= 0 as ::core::ffi::c_int {
                    let mut _s: *const ::core::ffi::c_char = xmlBufferContent(
                        out as *const xmlBuffer,
                    ) as *mut ::core::ffi::c_char;
                    let mut __z: *mut zval = ret;
                    let mut __s: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                } else {
                    let mut _s_0: *const ::core::ffi::c_char = (*(*data).children)
                        .content as *mut ::core::ffi::c_char;
                    let mut __z_0: *mut zval = ret;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s_0,
                        strlen(_s_0),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                }
                xmlBufferFree(out);
                xmlBufferFree(in_0);
            } else {
                let mut _s_1: *const ::core::ffi::c_char = (*(*data).children).content
                    as *mut ::core::ffi::c_char;
                let mut __z_1: *mut zval = ret;
                let mut __s_1: *mut zend_string = zend_string_init(
                    _s_1,
                    strlen(_s_1),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            }
        } else if (*(*data).children).type_0 as ::core::ffi::c_uint
            == XML_CDATA_SECTION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(*data).children).next.is_null()
        {
            let mut _s_2: *const ::core::ffi::c_char = (*(*data).children).content
                as *mut ::core::ffi::c_char;
            let mut __z_2: *mut zval = ret;
            let mut __s_2: *mut zend_string = zend_string_init(
                _s_2,
                strlen(_s_2),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_2).value.str_0 = __s_2 as *mut zend_string;
            (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    } else {
        let mut __z_3: *mut zval = ret;
        let mut __s_3: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_3).value.str_0 = __s_3 as *mut zend_string;
        (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn to_zval_base64(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    (*ret).u1.type_info = IS_NULL as uint32_t;
    let mut null: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        return ret;
    }
    if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
        null = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"nil\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(null.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            return ret;
        }
    }
    if php_zend_type_core::ptr_is_present(data.is_null()) && php_zend_type_core::ptr_is_present((*data).children.is_null()) {
        if (*(*data).children).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(*data).children).next.is_null()
        {
            whiteSpace_collapse((*(*data).children).content);
            str = php_base64_decode(
                (*(*data).children).content,
                strlen((*(*data).children).content as *mut ::core::ffi::c_char),
            );
            if php_zend_type_core::ptr_is_absent(str.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            let mut __z: *mut zval = ret;
            let mut __s: *mut zend_string = str;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        } else if (*(*data).children).type_0 as ::core::ffi::c_uint
            == XML_CDATA_SECTION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(*data).children).next.is_null()
        {
            str = php_base64_decode(
                (*(*data).children).content,
                strlen((*(*data).children).content as *mut ::core::ffi::c_char),
            );
            if php_zend_type_core::ptr_is_absent(str.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            let mut __z_0: *mut zval = ret;
            let mut __s_0: *mut zend_string = str;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    } else {
        let mut __z_1: *mut zval = ret;
        let mut __s_1: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn to_zval_hexbin(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut c: ::core::ffi::c_uchar = 0;
    (*ret).u1.type_info = IS_NULL as uint32_t;
    let mut null: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        return ret;
    }
    if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
        null = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"nil\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(null.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            return ret;
        }
    }
    if php_zend_type_core::ptr_is_present(data.is_null()) && php_zend_type_core::ptr_is_present((*data).children.is_null()) {
        if (*(*data).children).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(*data).children).next.is_null()
        {
            whiteSpace_collapse((*(*data).children).content);
        } else if (*(*data).children).type_0 as ::core::ffi::c_uint
            != XML_CDATA_SECTION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || !(*(*data).children).next.is_null()
        {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ret;
        }
        str = zend_string_alloc(
            strlen((*(*data).children).content as *mut ::core::ffi::c_char)
                .wrapping_div(2 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        j = 0 as size_t;
        i = j;
        while i < (*str).len {
            let fresh13 = j;
            j = j.wrapping_add(1);
            c = *(*(*data).children).content.offset(fresh13 as isize)
                as ::core::ffi::c_uchar;
            if c as ::core::ffi::c_int >= '0' as i32
                && c as ::core::ffi::c_int <= '9' as i32
            {
                *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize) = ((c
                    as ::core::ffi::c_int - '0' as i32) << 4 as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
            } else if c as ::core::ffi::c_int >= 'a' as i32
                && c as ::core::ffi::c_int <= 'f' as i32
            {
                *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize) = ((c
                    as ::core::ffi::c_int - 'a' as i32 + 10 as ::core::ffi::c_int)
                    << 4 as ::core::ffi::c_int) as ::core::ffi::c_char;
            } else if c as ::core::ffi::c_int >= 'A' as i32
                && c as ::core::ffi::c_int <= 'F' as i32
            {
                *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(i as isize) = ((c
                    as ::core::ffi::c_int - 'A' as i32 + 10 as ::core::ffi::c_int)
                    << 4 as ::core::ffi::c_int) as ::core::ffi::c_char;
            } else {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            let fresh14 = j;
            j = j.wrapping_add(1);
            c = *(*(*data).children).content.offset(fresh14 as isize)
                as ::core::ffi::c_uchar;
            if c as ::core::ffi::c_int >= '0' as i32
                && c as ::core::ffi::c_int <= '9' as i32
            {
                let ref mut fresh15 = *(&raw mut (*str).val as *mut ::core::ffi::c_char)
                    .offset(i as isize);
                *fresh15 = (*fresh15 as ::core::ffi::c_int
                    | c as ::core::ffi::c_int - '0' as i32) as ::core::ffi::c_char;
            } else if c as ::core::ffi::c_int >= 'a' as i32
                && c as ::core::ffi::c_int <= 'f' as i32
            {
                let ref mut fresh16 = *(&raw mut (*str).val as *mut ::core::ffi::c_char)
                    .offset(i as isize);
                *fresh16 = (*fresh16 as ::core::ffi::c_int
                    | c as ::core::ffi::c_int - 'a' as i32 + 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
            } else if c as ::core::ffi::c_int >= 'A' as i32
                && c as ::core::ffi::c_int <= 'F' as i32
            {
                let ref mut fresh17 = *(&raw mut (*str).val as *mut ::core::ffi::c_char)
                    .offset(i as isize);
                *fresh17 = (*fresh17 as ::core::ffi::c_int
                    | c as ::core::ffi::c_int - 'A' as i32 + 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
            } else {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            i = i.wrapping_add(1);
        }
        *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize) = '\0'
            as i32 as ::core::ffi::c_char;
        let mut __z: *mut zval = ret;
        let mut __s: *mut zend_string = str;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        let mut __z_0: *mut zval = ret;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn get_serialization_string_from_zval(
    mut data: *mut zval,
) -> *mut zend_string {
    match zval_get_type(data) as ::core::ffi::c_int {
        IS_OBJECT => {
            if php_zend_type_core::flags_any_set((*(*(*data).value.obj).ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
                if ((*(*(*data).value.obj).ce).enum_backing_type == 0 as uint32_t)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    zend_value_error(
                        b"Non-backed enums have no default serialization\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return zend_empty_string as *mut zend_string;
                } else {
                    let mut value: *mut zval = zend_enum_fetch_case_value(
                        (*data).value.obj as *mut zend_object,
                    );
                    return zval_get_string_func(value as *mut zval);
                }
            }
        }
        _ => {}
    }
    return zval_get_string_func(data as *mut zval);
}
unsafe extern "C" fn get_serialization_long_from_zval(mut data: *mut zval) -> zend_long {
    match zval_get_type(data) as ::core::ffi::c_int {
        IS_OBJECT => {
            if php_zend_type_core::flags_any_set((*(*(*data).value.obj).ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
                if ((*(*(*data).value.obj).ce).enum_backing_type != 4 as uint32_t)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if (*(*(*data).value.obj).ce).enum_backing_type
                        == IS_UNDEF as uint32_t
                    {
                        zend_value_error(
                            b"Non-backed enums have no default serialization\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        zend_value_error(
                            b"String-backed enum cannot be serialized as int\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    return 0 as zend_long;
                } else {
                    let mut value: *mut zval = zend_enum_fetch_case_value(
                        (*data).value.obj as *mut zend_object,
                    );
                    return (*value).value.lval;
                }
            }
        }
        _ => {}
    }
    return zval_get_long(data);
}
unsafe extern "C" fn to_xml_string(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut text: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    ret = xmlNewDocNode(
        (*parent).doc as xmlDocPtr,
        ::core::ptr::null_mut::<xmlNs>(),
        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(parent, ret);
    if php_zend_type_core::ptr_is_absent(data.is_null()) || zval_get_type(data) as ::core::ffi::c_int == IS_NULL {
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_xsi_nil(ret);
        }
        return ret;
    }
    let mut serialization: *mut zend_string = get_serialization_string_from_zval(data);
    let mut str: *mut ::core::ffi::c_char = &raw mut (*serialization).val
        as *mut ::core::ffi::c_char;
    let mut new_len: size_t = (*serialization).len;
    if php_zend_type_core::ptr_is_present(soap_globals.encoding.is_null()) {
        let mut in_0: xmlBufferPtr = xmlBufferCreateStatic(
            str as *mut ::core::ffi::c_void,
            new_len,
        );
        let mut out: xmlBufferPtr = xmlBufferCreate();
        let mut n: ::core::ffi::c_int = xmlCharEncInFunc(
            soap_globals.encoding as *mut xmlCharEncodingHandler,
            out,
            in_0,
        );
        if n >= 0 as ::core::ffi::c_int {
            zend_string_release(serialization as *mut zend_string);
            serialization = ::core::ptr::null_mut::<zend_string>();
            str = _estrdup(
                xmlBufferContent(out as *const xmlBuffer) as *mut ::core::ffi::c_char,
            );
            new_len = n as size_t;
        }
        xmlBufferFree(out);
        xmlBufferFree(in_0);
    }
    if xmlCheckUTF8(str as *mut xmlChar) == 0 {
        let mut err: *mut ::core::ffi::c_char = (if 0 != 0 {
            if new_len.wrapping_add(8 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if new_len.wrapping_add(8 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if new_len.wrapping_add(8 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if new_len.wrapping_add(8 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if new_len.wrapping_add(8 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if new_len.wrapping_add(8 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if new_len.wrapping_add(8 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if new_len.wrapping_add(8 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if new_len.wrapping_add(8 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if new_len.wrapping_add(8 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if new_len.wrapping_add(8 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if new_len.wrapping_add(8 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if new_len.wrapping_add(8 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if new_len.wrapping_add(8 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if new_len.wrapping_add(8 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if new_len.wrapping_add(8 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if new_len.wrapping_add(8 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if new_len.wrapping_add(8 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if new_len.wrapping_add(8 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if new_len.wrapping_add(8 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if new_len.wrapping_add(8 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if new_len.wrapping_add(8 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if new_len.wrapping_add(8 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if new_len.wrapping_add(8 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if new_len.wrapping_add(8 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if new_len.wrapping_add(8 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if new_len.wrapping_add(8 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if new_len.wrapping_add(8 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if new_len.wrapping_add(8 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if new_len.wrapping_add(8 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if new_len.wrapping_add(8 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(new_len.wrapping_add(8 as size_t))
            } else {
                _emalloc_huge(new_len.wrapping_add(8 as size_t))
            }
        } else {
            _emalloc(new_len.wrapping_add(8 as size_t))
        }) as *mut ::core::ffi::c_char;
        let mut c: ::core::ffi::c_char = 0;
        let mut i: ::core::ffi::c_int = 0;
        memcpy(
            err as *mut ::core::ffi::c_void,
            str as *const ::core::ffi::c_void,
            new_len.wrapping_add(1 as size_t),
        );
        i = 0 as ::core::ffi::c_int;
        loop {
            let fresh3 = i;
            i = i + 1;
            c = *err.offset(fresh3 as isize);
            if !(php_zend_type_core::value_is_nonzero(c)) {
                break;
            }
            if c as ::core::ffi::c_int & 0x80 as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
            {
                continue;
            }
            if c as ::core::ffi::c_int & 0xe0 as ::core::ffi::c_int
                == 0xc0 as ::core::ffi::c_int
            {
                if *err.offset(i as isize) as ::core::ffi::c_int
                    & 0xc0 as ::core::ffi::c_int != 0x80 as ::core::ffi::c_int
                {
                    break;
                }
                i += 1;
            } else if c as ::core::ffi::c_int & 0xf0 as ::core::ffi::c_int
                == 0xe0 as ::core::ffi::c_int
            {
                if *err.offset(i as isize) as ::core::ffi::c_int
                    & 0xc0 as ::core::ffi::c_int != 0x80 as ::core::ffi::c_int
                    || *err.offset((i + 1 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                        != 0x80 as ::core::ffi::c_int
                {
                    break;
                }
                i += 2 as ::core::ffi::c_int;
            } else {
                if !(c as ::core::ffi::c_int & 0xf8 as ::core::ffi::c_int
                    == 0xf0 as ::core::ffi::c_int)
                {
                    break;
                }
                if *err.offset(i as isize) as ::core::ffi::c_int
                    & 0xc0 as ::core::ffi::c_int != 0x80 as ::core::ffi::c_int
                    || *err.offset((i + 1 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                        != 0x80 as ::core::ffi::c_int
                    || *err.offset((i + 2 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int & 0xc0 as ::core::ffi::c_int
                        != 0x80 as ::core::ffi::c_int
                {
                    break;
                }
                i += 3 as ::core::ffi::c_int;
            }
        }
        if php_zend_type_core::value_is_nonzero(c) {
            *err.offset((i - 1 as ::core::ffi::c_int) as isize) = '\\' as i32
                as ::core::ffi::c_char;
            let fresh4 = i;
            i = i + 1;
            *err.offset(fresh4 as isize) = 'x' as i32 as ::core::ffi::c_char;
            let fresh5 = i;
            i = i + 1;
            *err.offset(fresh5 as isize) = ((c as ::core::ffi::c_uchar
                as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
                + (if c as ::core::ffi::c_uchar as ::core::ffi::c_int
                    >> 4 as ::core::ffi::c_int > 9 as ::core::ffi::c_int
                {
                    'a' as i32 - 10 as ::core::ffi::c_int
                } else {
                    '0' as i32
                })) as ::core::ffi::c_char;
            let fresh6 = i;
            i = i + 1;
            *err.offset(fresh6 as isize) = ((c as ::core::ffi::c_int
                & 15 as ::core::ffi::c_int)
                + (if c as ::core::ffi::c_int & 15 as ::core::ffi::c_int
                    > 9 as ::core::ffi::c_int
                {
                    'a' as i32 - 10 as ::core::ffi::c_int
                } else {
                    '0' as i32
                })) as ::core::ffi::c_char;
            let fresh7 = i;
            i = i + 1;
            *err.offset(fresh7 as isize) = '.' as i32 as ::core::ffi::c_char;
            let fresh8 = i;
            i = i + 1;
            *err.offset(fresh8 as isize) = '.' as i32 as ::core::ffi::c_char;
            let fresh9 = i;
            i = i + 1;
            *err.offset(fresh9 as isize) = '.' as i32 as ::core::ffi::c_char;
            let fresh10 = i;
            i = i + 1;
            *err.offset(fresh10 as isize) = 0 as ::core::ffi::c_char;
        }
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Encoding: string '%s' is not a valid utf-8 string\0"
                as *const u8 as *const ::core::ffi::c_char,
            err,
        );
    }
    text = xmlNewTextLen(str as *mut xmlChar, new_len as ::core::ffi::c_int);
    xmlAddChild(ret, text);
    if php_zend_type_core::ptr_is_present(serialization.is_null()) {
        zend_string_release(serialization as *mut zend_string);
    } else {
        _efree(str as *mut ::core::ffi::c_void);
    }
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        set_ns_and_type(ret, type_0);
    }
    return ret;
}
unsafe extern "C" fn to_xml_base64(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut text: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    ret = xmlNewDocNode(
        (*parent).doc as xmlDocPtr,
        ::core::ptr::null_mut::<xmlNs>(),
        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(parent, ret);
    if php_zend_type_core::ptr_is_absent(data.is_null()) || zval_get_type(data) as ::core::ffi::c_int == IS_NULL {
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_xsi_nil(ret);
        }
        return ret;
    }
    let mut serialization: *mut zend_string = get_serialization_string_from_zval(data);
    let mut str: *mut zend_string = php_base64_encode(
        &raw mut (*serialization).val as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_uchar,
        (*serialization).len,
    );
    zend_string_release(serialization as *mut zend_string);
    text = xmlNewTextLen(
        &raw mut (*str).val as *mut ::core::ffi::c_char as *mut xmlChar,
        (*str).len as ::core::ffi::c_int,
    );
    xmlAddChild(ret, text);
    zend_string_release_ex(str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        set_ns_and_type(ret, type_0);
    }
    return ret;
}
unsafe extern "C" fn to_xml_hexbin(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    static mut hexconvtab: [::core::ffi::c_char; 17] = unsafe {
        ::core::mem::transmute::<
            [u8; 17],
            [::core::ffi::c_char; 17],
        >(*b"0123456789ABCDEF\0")
    };
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut text: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut str: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    ret = xmlNewDocNode(
        (*parent).doc as xmlDocPtr,
        ::core::ptr::null_mut::<xmlNs>(),
        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(parent, ret);
    if php_zend_type_core::ptr_is_absent(data.is_null()) || zval_get_type(data) as ::core::ffi::c_int == IS_NULL {
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_xsi_nil(ret);
        }
        return ret;
    }
    if zval_get_type(data) as ::core::ffi::c_int != IS_STRING {
        let mut __z: *mut zval = &raw mut tmp;
        let mut __s: *mut zend_string = get_serialization_string_from_zval(data);
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        data = &raw mut tmp;
    }
    str = _safe_emalloc((*(*data).value.str_0).len, 2 as size_t, 1 as size_t)
        as *mut ::core::ffi::c_uchar;
    j = 0 as size_t;
    i = j;
    while i < (*(*data).value.str_0).len {
        let fresh11 = j;
        j = j.wrapping_add(1);
        *str.offset(fresh11 as isize) = hexconvtab[(*(&raw mut (*(*data).value.str_0).val
            as *mut ::core::ffi::c_char)
            .offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
            >> 4 as ::core::ffi::c_int) as usize] as ::core::ffi::c_uchar;
        let fresh12 = j;
        j = j.wrapping_add(1);
        *str.offset(fresh12 as isize) = hexconvtab[(*(&raw mut (*(*data).value.str_0).val
            as *mut ::core::ffi::c_char)
            .offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
            & 15 as ::core::ffi::c_int) as usize] as ::core::ffi::c_uchar;
        i = i.wrapping_add(1);
    }
    *str.offset(j as isize) = '\0' as i32 as ::core::ffi::c_uchar;
    text = xmlNewTextLen(
        str,
        (*(*data).value.str_0)
            .len
            .wrapping_mul(2 as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
            as ::core::ffi::c_int,
    );
    xmlAddChild(ret, text);
    _efree(str as *mut ::core::ffi::c_void);
    if data == &raw mut tmp {
        zval_ptr_dtor_str(&raw mut tmp);
    }
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        set_ns_and_type(ret, type_0);
    }
    return ret;
}
unsafe extern "C" fn to_zval_double(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    (*ret).u1.type_info = IS_NULL as uint32_t;
    let mut null: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        return ret;
    }
    if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
        null = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"nil\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(null.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            return ret;
        }
    }
    if php_zend_type_core::ptr_is_present(data.is_null()) && php_zend_type_core::ptr_is_present((*data).children.is_null()) {
        if (*(*data).children).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(*data).children).next.is_null()
        {
            let mut lval: zend_long = 0;
            let mut dval: ::core::ffi::c_double = 0.;
            whiteSpace_collapse((*(*data).children).content);
            match is_numeric_string(
                (*(*data).children).content as *mut ::core::ffi::c_char,
                strlen((*(*data).children).content as *mut ::core::ffi::c_char),
                &raw mut lval,
                &raw mut dval,
                0 as ::core::ffi::c_int != 0,
            ) as ::core::ffi::c_int
            {
                IS_LONG => {
                    let mut __z: *mut zval = ret;
                    (*__z).value.dval = lval as ::core::ffi::c_double;
                    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
                }
                IS_DOUBLE => {
                    let mut __z_0: *mut zval = ret;
                    (*__z_0).value.dval = dval;
                    (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                }
                _ => {
                    if strncasecmp(
                        (*(*data).children).content as *mut ::core::ffi::c_char,
                        b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0 as ::core::ffi::c_int
                    {
                        let mut __z_1: *mut zval = ret;
                        (*__z_1).value.dval = php_get_nan();
                        (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
                    } else if strncasecmp(
                        (*(*data).children).content as *mut ::core::ffi::c_char,
                        b"INF\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0 as ::core::ffi::c_int
                    {
                        let mut __z_2: *mut zval = ret;
                        (*__z_2).value.dval = php_get_inf();
                        (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
                    } else if strncasecmp(
                        (*(*data).children).content as *mut ::core::ffi::c_char,
                        b"-INF\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0 as ::core::ffi::c_int
                    {
                        let mut __z_3: *mut zval = ret;
                        (*__z_3).value.dval = -php_get_inf();
                        (*__z_3).u1.type_info = IS_DOUBLE as uint32_t;
                    } else {
                        zend_error(
                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                            b"SOAP-ERROR: Encoding: Violation of encoding rules\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                }
            }
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    } else {
        (*ret).u1.type_info = IS_NULL as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn to_zval_long(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    (*ret).u1.type_info = IS_NULL as uint32_t;
    let mut null: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        return ret;
    }
    if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
        null = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"nil\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(null.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            return ret;
        }
    }
    if php_zend_type_core::ptr_is_present(data.is_null()) && php_zend_type_core::ptr_is_present((*data).children.is_null()) {
        if (*(*data).children).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*(*data).children).next.is_null()
        {
            let mut lval: zend_long = 0;
            let mut dval: ::core::ffi::c_double = 0.;
            whiteSpace_collapse((*(*data).children).content);
            *__errno_location() = 0 as ::core::ffi::c_int;
            match is_numeric_string(
                (*(*data).children).content as *mut ::core::ffi::c_char,
                strlen((*(*data).children).content as *mut ::core::ffi::c_char),
                &raw mut lval,
                &raw mut dval,
                0 as ::core::ffi::c_int != 0,
            ) as ::core::ffi::c_int
            {
                IS_LONG => {
                    let mut __z: *mut zval = ret;
                    (*__z).value.lval = lval;
                    (*__z).u1.type_info = IS_LONG as uint32_t;
                }
                IS_DOUBLE => {
                    let mut __z_0: *mut zval = ret;
                    (*__z_0).value.dval = dval;
                    (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                }
                _ => {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Encoding: Violation of encoding rules\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    } else {
        (*ret).u1.type_info = IS_NULL as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn to_xml_long(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    ret = xmlNewDocNode(
        (*parent).doc as xmlDocPtr,
        ::core::ptr::null_mut::<xmlNs>(),
        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(parent, ret);
    if php_zend_type_core::ptr_is_absent(data.is_null()) || zval_get_type(data) as ::core::ffi::c_int == IS_NULL {
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_xsi_nil(ret);
        }
        return ret;
    }
    if zval_get_type(data) as ::core::ffi::c_int == IS_DOUBLE {
        let mut s: [::core::ffi::c_char; 256] = [0; 256];
        ap_php_snprintf(
            &raw mut s as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            b"%0.0F\0" as *const u8 as *const ::core::ffi::c_char,
            floor((*data).value.dval),
        );
        xmlNodeSetContent(ret, &raw mut s as *mut ::core::ffi::c_char as *mut xmlChar);
    } else {
        let mut str: *mut zend_string = zend_long_to_str(
            get_serialization_long_from_zval(data),
        );
        xmlNodeSetContentLen(
            ret,
            &raw mut (*str).val as *mut ::core::ffi::c_char as *mut xmlChar,
            (*str).len as ::core::ffi::c_int,
        );
        zend_string_release_ex(str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        set_ns_and_type(ret, type_0);
    }
    return ret;
}
unsafe extern "C" fn to_xml_double(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    ret = xmlNewDocNode(
        (*parent).doc as xmlDocPtr,
        ::core::ptr::null_mut::<xmlNs>(),
        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(parent, ret);
    if php_zend_type_core::ptr_is_absent(data.is_null()) || zval_get_type(data) as ::core::ffi::c_int == IS_NULL {
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_xsi_nil(ret);
        }
        return ret;
    }
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.dval = zval_get_double(data);
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    str = _safe_emalloc(
        (if php_zend_type_core::value_is_nonnegative(executor_globals.precision) {
            executor_globals.precision
        } else {
            17 as zend_long
        }) as size_t,
        1 as size_t,
        (32 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
    ) as *mut ::core::ffi::c_char;
    zend_gcvt(
        tmp.value.dval,
        executor_globals.precision as ::core::ffi::c_int,
        '.' as i32 as ::core::ffi::c_char,
        'E' as i32 as ::core::ffi::c_char,
        str,
    );
    xmlNodeSetContentLen(ret, str as *mut xmlChar, strlen(str) as ::core::ffi::c_int);
    _efree(str as *mut ::core::ffi::c_void);
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        set_ns_and_type(ret, type_0);
    }
    return ret;
}
unsafe extern "C" fn to_zval_bool(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    let mut null: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        return ret;
    }
    if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
        null = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"nil\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(null.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            return ret;
        }
    }
    if php_zend_type_core::ptr_is_absent((*data).children.is_null()) {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        return ret;
    }
    if (*(*data).children).type_0 as ::core::ffi::c_uint
        != XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || !(*(*data).children).next.is_null()
    {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    whiteSpace_collapse((*(*data).children).content);
    if *(*(*data).children).content.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int == '\0' as i32
        || strcmp(
            (*(*data).children).content as *const ::core::ffi::c_char,
            b"0\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        || strcasecmp(
            (*(*data).children).content as *const ::core::ffi::c_char,
            b"f\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        || strcasecmp(
            (*(*data).children).content as *const ::core::ffi::c_char,
            b"false\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        (*ret).u1.type_info = IS_FALSE as uint32_t;
    } else {
        (*ret).u1.type_info = IS_TRUE as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn to_xml_bool(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    ret = xmlNewDocNode(
        (*parent).doc as xmlDocPtr,
        ::core::ptr::null_mut::<xmlNs>(),
        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(parent, ret);
    if php_zend_type_core::ptr_is_absent(data.is_null()) || zval_get_type(data) as ::core::ffi::c_int == IS_NULL {
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_xsi_nil(ret);
        }
        return ret;
    }
    if zend_is_true(data) {
        xmlNodeSetContent(
            ret,
            b"true\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        );
    } else {
        xmlNodeSetContent(
            ret,
            b"false\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        );
    }
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        set_ns_and_type(ret, type_0);
    }
    return ret;
}
unsafe extern "C" fn to_zval_null(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    (*ret).u1.type_info = IS_NULL as uint32_t;
    return ret;
}
unsafe extern "C" fn to_xml_null(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    ret = xmlNewDocNode(
        (*parent).doc as xmlDocPtr,
        ::core::ptr::null_mut::<xmlNs>(),
        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(parent, ret);
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        set_xsi_nil(ret);
    }
    return ret;
}
unsafe extern "C" fn set_zval_property(
    mut object: *mut zval,
    mut name: *mut ::core::ffi::c_char,
    mut val: *mut zval,
) {
    zend_update_property(
        (*(*object).value.obj).ce,
        (*object).value.obj as *mut zend_object,
        name,
        strlen(name),
        val,
    );
    let mut _pz: *mut zval = val;
    if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
        zval_delref_p(_pz as *mut zval);
    }
}
unsafe extern "C" fn get_zval_property(
    mut object: *mut zval,
    mut name: *mut ::core::ffi::c_char,
    mut rv: *mut zval,
) -> *mut zval {
    if zval_get_type(object) as ::core::ffi::c_int == IS_OBJECT {
        let mut data: *mut zval = zend_read_property(
            (*(*object).value.obj).ce as *mut zend_class_entry,
            (*object).value.obj as *mut zend_object,
            name,
            strlen(name),
            1 as ::core::ffi::c_int != 0,
            rv,
        );
        if data == &raw mut executor_globals.uninitialized_zval {
            return ::core::ptr::null_mut::<zval>();
        }
        if (zval_get_type(data) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            data = &raw mut (*(*data).value.ref_0).val as *mut zval;
        }
        return data;
    } else if zval_get_type(object) as ::core::ffi::c_int == IS_ARRAY {
        return zend_hash_str_find_deref((*object).value.arr, name, strlen(name))
            as *mut zval
    }
    return ::core::ptr::null_mut::<zval>();
}
unsafe extern "C" fn unset_zval_property(
    mut object: *mut zval,
    mut name: *mut ::core::ffi::c_char,
) {
    if zval_get_type(object) as ::core::ffi::c_int == IS_OBJECT {
        zend_unset_property(
            (*(*object).value.obj).ce,
            (*object).value.obj as *mut zend_object,
            name,
            strlen(name),
        );
    } else if zval_get_type(object) as ::core::ffi::c_int == IS_ARRAY {
        zend_hash_str_del((*object).value.arr as *mut HashTable, name, strlen(name));
    }
}
unsafe extern "C" fn model_to_zval_any(mut ret: *mut zval, mut node: xmlNodePtr) {
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut arr: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut keepVal: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut any: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if get_zval_property(ret, (*node).name as *mut ::core::ffi::c_char, &raw mut rv)
            .is_null()
        {
            val.u1.type_info = IS_NULL as uint32_t;
            master_to_zval(&raw mut val, get_conversion(XSD_ANYXML), node);
            if php_zend_type_core::ptr_is_present(any.is_null()) && zval_get_type(any) as ::core::ffi::c_int != IS_ARRAY {
                let mut __arr: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z: *mut zval = &raw mut arr;
                (*__z).value.arr = __arr as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                if php_zend_type_core::ptr_is_present(name.is_null()) {
                    add_assoc_zval(&raw mut arr, name, any);
                } else {
                    add_next_index_zval(&raw mut arr, any);
                }
                any = &raw mut arr;
            }
            if zval_get_type(&raw mut val) as ::core::ffi::c_int == IS_STRING
                && *(&raw mut (*val.value.str_0).val as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_int == '<' as i32
            {
                name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                while php_zend_type_core::ptr_is_present((*node).next.is_null()) {
                    let mut val2: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    val2.u1.type_info = IS_NULL as uint32_t;
                    master_to_zval(
                        &raw mut val2,
                        get_conversion(XSD_ANYXML),
                        (*node).next as xmlNodePtr,
                    );
                    if zval_get_type(&raw mut val2) as ::core::ffi::c_int != IS_STRING
                        || *(&raw mut (*val.value.str_0).val as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_int != '<' as i32
                    {
                        let mut _pz: *mut zval = &raw mut val2;
                        if (*_pz).u1.v.type_flags as ::core::ffi::c_int
                            != 0 as ::core::ffi::c_int
                        {
                            zval_delref_p(_pz as *mut zval);
                        }
                        break;
                    } else {
                        concat_function(&raw mut val, &raw mut val, &raw mut val2);
                        zval_ptr_dtor(&raw mut val2);
                        node = (*node).next as xmlNodePtr;
                    }
                }
            } else {
                name = (*node).name as *mut ::core::ffi::c_char;
            }
            if php_zend_type_core::ptr_is_absent(any.is_null()) {
                if php_zend_type_core::ptr_is_present(name.is_null()) {
                    let mut __arr_0: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z_0: *mut zval = &raw mut arr;
                    (*__z_0).value.arr = __arr_0 as *mut zend_array;
                    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                    add_assoc_zval(&raw mut arr, name, &raw mut val);
                    any = &raw mut arr;
                    name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                } else {
                    let mut _z1: *mut zval = &raw mut keepVal;
                    let mut _z2: *const zval = &raw mut val;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info as uint32_t;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t as uint32_t;
                    any = &raw mut keepVal;
                }
            } else {
                if php_zend_type_core::ptr_is_present(name.is_null()) {
                    let mut el: *mut zval = ::core::ptr::null_mut::<zval>();
                    el = zend_hash_str_find((*any).value.arr, name, strlen(name))
                        as *mut zval;
                    if php_zend_type_core::ptr_is_present(el.is_null()) {
                        if zval_get_type(el) as ::core::ffi::c_int != IS_ARRAY {
                            let mut __arr_1: *mut zend_array = if 0 != 0 {
                                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                                    _zend_new_array_0() as *mut zend_array
                                } else {
                                    _zend_new_array(0 as uint32_t) as *mut zend_array
                                }
                            } else {
                                _zend_new_array(0 as uint32_t) as *mut zend_array
                            };
                            let mut __z_1: *mut zval = &raw mut arr;
                            (*__z_1).value.arr = __arr_1 as *mut zend_array;
                            (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
                            add_next_index_zval(&raw mut arr, el);
                            el = &raw mut arr;
                        }
                        add_next_index_zval(el, &raw mut val);
                    } else {
                        add_assoc_zval(any, name, &raw mut val);
                    }
                } else {
                    add_next_index_zval(any, &raw mut val);
                }
                name = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
        }
        node = (*node).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(any.is_null()) {
        set_zval_property(
            ret,
            (if php_zend_type_core::ptr_is_present(name.is_null()) {
                name as *const ::core::ffi::c_char
            } else {
                b"any\0" as *const u8 as *const ::core::ffi::c_char
            }) as *mut ::core::ffi::c_char,
            any,
        );
    }
}
unsafe extern "C" fn model_to_zval_object(
    mut ret: *mut zval,
    mut model: sdlContentModelPtr,
    mut data: xmlNodePtr,
    mut sdl: sdlPtr,
) {
    match (*model).kind as ::core::ffi::c_uint {
        0 => {
            if !(*(*model).u.element).name.is_null() {
                let mut node: xmlNodePtr = get_node_ex(
                    (*data).children as xmlNodePtr,
                    (*(*model).u.element).name,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(node.is_null()) {
                    let mut val: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut r_node: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
                    val.u1.type_info = IS_NULL as uint32_t;
                    r_node = check_and_resolve_href(node);
                    if php_zend_type_core::ptr_is_present(r_node.is_null()) && php_zend_type_core::ptr_is_present((*r_node).children.is_null())
                        && !(*(*r_node).children).content.is_null()
                    {
                        if !(*(*model).u.element).fixed.is_null()
                            && strcmp(
                                (*(*model).u.element).fixed,
                                (*(*r_node).children).content as *mut ::core::ffi::c_char,
                            ) != 0 as ::core::ffi::c_int
                        {
                            zend_error(
                                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                b"SOAP-ERROR: Encoding: Element '%s' has fixed value '%s' (value '%s' is not allowed)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(*model).u.element).name,
                                (*(*model).u.element).fixed,
                                (*(*r_node).children).content,
                            );
                        }
                        master_to_zval(
                            &raw mut val,
                            (*(*model).u.element).encode,
                            r_node,
                        );
                    } else if !(*(*model).u.element).fixed.is_null() {
                        let mut dummy: xmlNodePtr = xmlNewDocNode(
                            (*node).doc as xmlDocPtr,
                            ::core::ptr::null_mut::<xmlNs>(),
                            b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut xmlChar,
                            ::core::ptr::null::<xmlChar>(),
                        );
                        xmlNodeSetContent(
                            dummy,
                            (*(*model).u.element).fixed as *mut xmlChar,
                        );
                        master_to_zval(
                            &raw mut val,
                            (*(*model).u.element).encode,
                            dummy,
                        );
                        xmlFreeNode(dummy);
                    } else if !(*(*model).u.element).def.is_null()
                        && (*(*model).u.element).nillable == 0
                    {
                        let mut dummy_0: xmlNodePtr = xmlNewDocNode(
                            (*node).doc as xmlDocPtr,
                            ::core::ptr::null_mut::<xmlNs>(),
                            b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut xmlChar,
                            ::core::ptr::null::<xmlChar>(),
                        );
                        xmlNodeSetContent(
                            dummy_0,
                            (*(*model).u.element).def as *mut xmlChar,
                        );
                        master_to_zval(
                            &raw mut val,
                            (*(*model).u.element).encode,
                            dummy_0,
                        );
                        xmlFreeNode(dummy_0);
                    } else {
                        master_to_zval(
                            &raw mut val,
                            (*(*model).u.element).encode,
                            r_node,
                        );
                    }
                    node = get_node_ex(
                        (*node).next as xmlNodePtr,
                        (*(*model).u.element).name,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    if php_zend_type_core::ptr_is_present(node.is_null()) {
                        let mut array: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut __arr: *mut zend_array = if 0 != 0 {
                            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                                _zend_new_array_0() as *mut zend_array
                            } else {
                                _zend_new_array(0 as uint32_t) as *mut zend_array
                            }
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        };
                        let mut __z: *mut zval = &raw mut array;
                        (*__z).value.arr = __arr as *mut zend_array;
                        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                        add_next_index_zval(&raw mut array, &raw mut val);
                        loop {
                            val.u1.type_info = IS_NULL as uint32_t;
                            if php_zend_type_core::ptr_is_present(node.is_null()) && php_zend_type_core::ptr_is_present((*node).children.is_null())
                                && !(*(*node).children).content.is_null()
                            {
                                if !(*(*model).u.element).fixed.is_null()
                                    && strcmp(
                                        (*(*model).u.element).fixed,
                                        (*(*node).children).content as *mut ::core::ffi::c_char,
                                    ) != 0 as ::core::ffi::c_int
                                {
                                    zend_error(
                                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                        b"SOAP-ERROR: Encoding: Element '%s' has fixed value '%s' (value '%s' is not allowed)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        (*(*model).u.element).name,
                                        (*(*model).u.element).fixed,
                                        (*(*node).children).content,
                                    );
                                }
                                master_to_zval(
                                    &raw mut val,
                                    (*(*model).u.element).encode,
                                    node,
                                );
                            } else if !(*(*model).u.element).fixed.is_null() {
                                let mut dummy_1: xmlNodePtr = xmlNewDocNode(
                                    (*node).doc as xmlDocPtr,
                                    ::core::ptr::null_mut::<xmlNs>(),
                                    b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut xmlChar,
                                    ::core::ptr::null::<xmlChar>(),
                                );
                                xmlNodeSetContent(
                                    dummy_1,
                                    (*(*model).u.element).fixed as *mut xmlChar,
                                );
                                master_to_zval(
                                    &raw mut val,
                                    (*(*model).u.element).encode,
                                    dummy_1,
                                );
                                xmlFreeNode(dummy_1);
                            } else if !(*(*model).u.element).def.is_null()
                                && (*(*model).u.element).nillable == 0
                            {
                                let mut dummy_2: xmlNodePtr = xmlNewDocNode(
                                    (*node).doc as xmlDocPtr,
                                    ::core::ptr::null_mut::<xmlNs>(),
                                    b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut xmlChar,
                                    ::core::ptr::null::<xmlChar>(),
                                );
                                xmlNodeSetContent(
                                    dummy_2,
                                    (*(*model).u.element).def as *mut xmlChar,
                                );
                                master_to_zval(
                                    &raw mut val,
                                    (*(*model).u.element).encode,
                                    dummy_2,
                                );
                                xmlFreeNode(dummy_2);
                            } else {
                                master_to_zval(
                                    &raw mut val,
                                    (*(*model).u.element).encode,
                                    node,
                                );
                            }
                            add_next_index_zval(&raw mut array, &raw mut val);
                            node = get_node_ex(
                                (*node).next as xmlNodePtr,
                                (*(*model).u.element).name,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            if php_zend_type_core::ptr_is_absent(node.is_null()) {
                                break;
                            }
                        }
                        let mut _z1: *mut zval = &raw mut val;
                        let mut _z2: *const zval = &raw mut array;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info as uint32_t;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t as uint32_t;
                    } else if (zval_get_type(&raw mut val) as ::core::ffi::c_int
                        != IS_NULL || (*(*model).u.element).nillable == 0)
                        && php_zend_type_core::flags_any_set(soap_globals.features, SOAP_SINGLE_ELEMENT_ARRAYS)
                        && ((*model).max_occurs == -(1 as ::core::ffi::c_int)
                            || (*model).max_occurs > 1 as ::core::ffi::c_int)
                    {
                        let mut array_0: zval = _zval_struct {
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
                        let mut __z_0: *mut zval = &raw mut array_0;
                        (*__z_0).value.arr = __arr_0 as *mut zend_array;
                        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                        add_next_index_zval(&raw mut array_0, &raw mut val);
                        let mut _z1_0: *mut zval = &raw mut val;
                        let mut _z2_0: *const zval = &raw mut array_0;
                        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                        let mut _t_0: uint32_t = (*_z2_0).u1.type_info as uint32_t;
                        (*_z1_0).value.counted = _gc_0;
                        (*_z1_0).u1.type_info = _t_0 as uint32_t;
                    }
                    set_zval_property(ret, (*(*model).u.element).name, &raw mut val);
                }
            }
        }
        2 | 1 | 3 => {
            let mut tmp: sdlContentModelPtr = ::core::ptr::null_mut::<
                _sdlContentModel,
            >();
            let mut any: sdlContentModelPtr = ::core::ptr::null_mut::<
                _sdlContentModel,
            >();
            let mut __ht: *const HashTable = (*model).u.content;
            let mut _count: uint32_t = (*__ht).nNumUsed as uint32_t;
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
                    tmp = (*_z).value.ptr as sdlContentModelPtr;
                    if (*tmp).kind as ::core::ffi::c_uint
                        == XSD_CONTENT_ANY as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        any = tmp;
                    } else {
                        model_to_zval_object(ret, tmp, data, sdl);
                    }
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
            if php_zend_type_core::ptr_is_present(any.is_null()) {
                model_to_zval_any(ret, (*data).children as xmlNodePtr);
            }
        }
        5 => {
            model_to_zval_object(ret, (*(*model).u.group).model, data, sdl);
        }
        _ => {}
    };
}
unsafe extern "C" fn to_zval_object_ex(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
    mut pce: *mut zend_class_entry,
) -> *mut zval {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut sdl: sdlPtr = ::core::ptr::null_mut::<_sdl>();
    let mut sdlType: sdlTypePtr = (*type_0).sdl_type;
    let mut ce: *mut zend_class_entry = zend_standard_class_def as *mut zend_class_entry;
    let mut redo_any: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut arr: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if php_zend_type_core::ptr_is_present(pce.is_null()) {
        ce = pce;
    } else if php_zend_type_core::ptr_is_present(soap_globals.class_map.is_null()) && php_zend_type_core::ptr_is_present((*type_0).type_str.is_null()) {
        let mut classname: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut tmp: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        if php_zend_type_core::ptr_is_present((*type_0).clark_notation.is_null()) {
            classname = zend_hash_find_deref(
                soap_globals.class_map,
                (*type_0).clark_notation as *mut zend_string,
            ) as *mut zval;
        }
        if php_zend_type_core::ptr_is_absent(classname.is_null()) {
            classname = zend_hash_str_find_deref(
                soap_globals.class_map,
                (*type_0).type_str,
                strlen((*type_0).type_str),
            ) as *mut zval;
        }
        if php_zend_type_core::ptr_is_present(classname.is_null())
            && zval_get_type(classname) as ::core::ffi::c_int == IS_STRING
            && {
                tmp = zend_fetch_class(
                    (*classname).value.str_0 as *mut zend_string,
                    ZEND_FETCH_CLASS_AUTO as uint32_t,
                );
                php_zend_type_core::ptr_is_present(tmp.is_null())
            }
        {
            ce = tmp;
        }
    }
    sdl = soap_globals.sdl;
    if php_zend_type_core::ptr_is_present(sdlType.is_null()) {
        if (*sdlType).kind as ::core::ffi::c_uint
            == XSD_TYPEKIND_RESTRICTION as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::ptr_is_present((*sdlType).encode.is_null())
            && type_0 != &raw mut (*(*sdlType).encode).details
        {
            let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
            enc = (*sdlType).encode;
            while php_zend_type_core::ptr_is_present(enc.is_null()) && php_zend_type_core::ptr_is_present((*enc).details.sdl_type.is_null())
                && (*(*enc).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_SIMPLE as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*(*enc).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_LIST as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*(*enc).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_UNION as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                enc = (*(*enc).details.sdl_type).encode;
            }
            if php_zend_type_core::ptr_is_present(enc.is_null()) {
                let mut base: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                (*ret).u1.type_info = IS_NULL as uint32_t;
                if soap_check_xml_ref(ret, data) {
                    return ret;
                }
                if object_init_ex(ret, ce) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int
                {
                    return ret;
                }
                master_to_zval_int(&raw mut base, enc, data);
                set_zval_property(
                    ret,
                    b"_\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut base,
                );
            } else {
                (*ret).u1.type_info = IS_NULL as uint32_t;
                let mut null: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
                if php_zend_type_core::ptr_is_absent(data.is_null()) {
                    (*ret).u1.type_info = IS_NULL as uint32_t;
                    return ret;
                }
                if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
                    null = get_attribute_ex(
                        (*data).properties as xmlAttrPtr,
                        b"nil\0" as *const u8 as *const ::core::ffi::c_char,
                        XSI_NAMESPACE.as_ptr(),
                    );
                    if php_zend_type_core::ptr_is_present(null.is_null()) {
                        (*ret).u1.type_info = IS_NULL as uint32_t;
                        return ret;
                    }
                }
                if soap_check_xml_ref(ret, data) {
                    return ret;
                }
                if object_init_ex(ret, ce) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int
                {
                    return ret;
                }
                soap_add_xml_ref(ret, data);
            }
        } else if (*sdlType).kind as ::core::ffi::c_uint
            == XSD_TYPEKIND_EXTENSION as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::ptr_is_present((*sdlType).encode.is_null())
            && type_0 != &raw mut (*(*sdlType).encode).details
        {
            if !(*(*sdlType).encode).details.sdl_type.is_null()
                && (*(*(*sdlType).encode).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_SIMPLE as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*(*(*sdlType).encode).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_LIST as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*(*(*sdlType).encode).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_UNION as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut null_0: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
                if php_zend_type_core::ptr_is_absent(data.is_null()) {
                    (*ret).u1.type_info = IS_NULL as uint32_t;
                    return ret;
                }
                if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
                    null_0 = get_attribute_ex(
                        (*data).properties as xmlAttrPtr,
                        b"nil\0" as *const u8 as *const ::core::ffi::c_char,
                        XSI_NAMESPACE.as_ptr(),
                    );
                    if php_zend_type_core::ptr_is_present(null_0.is_null()) {
                        (*ret).u1.type_info = IS_NULL as uint32_t;
                        return ret;
                    }
                }
                if soap_check_xml_ref(ret, data) {
                    return ret;
                }
                if ce != zend_standard_class_def
                    && (*(*sdlType).encode).to_zval
                        == Some(
                            sdl_guess_convert_zval
                                as unsafe extern "C" fn(
                                    *mut zval,
                                    encodeTypePtr,
                                    xmlNodePtr,
                                ) -> *mut zval,
                        ) && !(*(*sdlType).encode).details.sdl_type.is_null()
                    && ((*(*(*sdlType).encode).details.sdl_type).kind
                        as ::core::ffi::c_uint
                        == XSD_TYPEKIND_COMPLEX as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                        || (*(*(*sdlType).encode).details.sdl_type).kind
                            as ::core::ffi::c_uint
                            == XSD_TYPEKIND_RESTRICTION as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                        || (*(*(*sdlType).encode).details.sdl_type).kind
                            as ::core::ffi::c_uint
                            == XSD_TYPEKIND_EXTENSION as ::core::ffi::c_int
                                as ::core::ffi::c_uint)
                    && ((*(*(*sdlType).encode).details.sdl_type).encode.is_null()
                        || (*(*(*(*sdlType).encode).details.sdl_type).encode)
                            .details
                            .type_0 != IS_ARRAY
                            && (*(*(*(*sdlType).encode).details.sdl_type).encode)
                                .details
                                .type_0 != SOAP_ENC_ARRAY)
                {
                    to_zval_object_ex(
                        ret,
                        &raw mut (*(*sdlType).encode).details,
                        data,
                        ce,
                    );
                } else {
                    master_to_zval_int(ret, (*sdlType).encode, data);
                }
                soap_add_xml_ref(ret, data);
                redo_any = get_zval_property(
                    ret,
                    b"any\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut rv,
                );
                if zval_get_type(ret) as ::core::ffi::c_int == IS_OBJECT
                    && ce != zend_standard_class_def
                {
                    let mut zobj: *mut zend_object = (*ret).value.obj
                        as *mut zend_object;
                    (*zobj).ce = ce as *mut zend_class_entry;
                }
            } else {
                let mut base_0: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                (*ret).u1.type_info = IS_NULL as uint32_t;
                if soap_check_xml_ref(ret, data) {
                    return ret;
                }
                if object_init_ex(ret, ce) as ::core::ffi::c_int
                    != SUCCESS as ::core::ffi::c_int
                {
                    return ret;
                }
                soap_add_xml_ref(ret, data);
                master_to_zval_int(&raw mut base_0, (*sdlType).encode, data);
                set_zval_property(
                    ret,
                    b"_\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut base_0,
                );
            }
        } else {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            let mut null_1: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
            if php_zend_type_core::ptr_is_absent(data.is_null()) {
                (*ret).u1.type_info = IS_NULL as uint32_t;
                return ret;
            }
            if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
                null_1 = get_attribute_ex(
                    (*data).properties as xmlAttrPtr,
                    b"nil\0" as *const u8 as *const ::core::ffi::c_char,
                    XSI_NAMESPACE.as_ptr(),
                );
                if php_zend_type_core::ptr_is_present(null_1.is_null()) {
                    (*ret).u1.type_info = IS_NULL as uint32_t;
                    return ret;
                }
            }
            if soap_check_xml_ref(ret, data) {
                return ret;
            }
            if object_init_ex(ret, ce) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int
            {
                return ret;
            }
            soap_add_xml_ref(ret, data);
        }
        if php_zend_type_core::ptr_is_present((*sdlType).model.is_null()) {
            model_to_zval_object(ret, (*sdlType).model, data, sdl);
            if php_zend_type_core::ptr_is_present(redo_any.is_null()) {
                if get_zval_property(
                        ret,
                        b"any\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        &raw mut rv,
                    )
                    .is_null()
                {
                    model_to_zval_any(ret, (*data).children as xmlNodePtr);
                    soap_add_xml_ref(ret, data);
                } else {
                    unset_zval_property(
                        ret,
                        b"any\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
        if php_zend_type_core::ptr_is_present((*sdlType).attributes.is_null()) {
            let mut attr: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
            let mut __ht: *const HashTable = (*sdlType).attributes;
            let mut _count: uint32_t = (*__ht).nNumUsed as uint32_t;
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
                    attr = (*_z).value.ptr as sdlAttributePtr;
                    if php_zend_type_core::ptr_is_present((*attr).name.is_null()) {
                        let mut val: xmlAttrPtr = get_attribute_any_ns(
                            (*data).properties as xmlAttrPtr,
                            (*attr).name,
                        );
                        let mut str_val: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                        if php_zend_type_core::ptr_is_present(val.is_null()) && php_zend_type_core::ptr_is_present((*val).children.is_null())
                            && !(*(*val).children).content.is_null()
                        {
                            str_val = (*(*val).children).content
                                as *mut ::core::ffi::c_char;
                            if php_zend_type_core::ptr_is_present((*attr).fixed.is_null())
                                && strcmp((*attr).fixed, str_val) != 0 as ::core::ffi::c_int
                            {
                                zend_error(
                                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                    b"SOAP-ERROR: Encoding: Attribute '%s' has fixed value '%s' (value '%s' is not allowed)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*attr).name,
                                    (*attr).fixed,
                                    str_val,
                                );
                            }
                        } else if php_zend_type_core::ptr_is_present((*attr).fixed.is_null()) {
                            str_val = (*attr).fixed;
                        } else if php_zend_type_core::ptr_is_present((*attr).def.is_null()) {
                            str_val = (*attr).def;
                        }
                        if php_zend_type_core::ptr_is_present(str_val.is_null()) {
                            let mut dummy: xmlNodePtr = ::core::ptr::null_mut::<
                                xmlNode,
                            >();
                            let mut text: xmlNodePtr = ::core::ptr::null_mut::<
                                xmlNode,
                            >();
                            let mut data_0: zval = _zval_struct {
                                value: _zend_value { lval: 0 },
                                u1: C2RustUnnamed_0 { type_info: 0 },
                                u2: C2RustUnnamed { next: 0 },
                            };
                            dummy = xmlNewDocNode(
                                ::core::ptr::null_mut::<xmlDoc>(),
                                ::core::ptr::null_mut::<xmlNs>(),
                                b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut xmlChar,
                                ::core::ptr::null::<xmlChar>(),
                            );
                            text = xmlNewText(str_val as *mut xmlChar);
                            xmlAddChild(dummy, text);
                            data_0.u1.type_info = IS_NULL as uint32_t;
                            let mut __orig_bailout: *mut sigjmp_buf = executor_globals
                                .bailout;
    let __orig_bailout_ptr = &raw mut __orig_bailout;
                            let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
                                __jmpbuf: [0; 8],
                                __mask_was_saved: 0,
                                __saved_mask: __sigset_t { __val: [0; 16] },
                            }; 1];
                            executor_globals.bailout = &raw mut __bailout;
                            if __sigsetjmp(
                                &raw mut __bailout as *mut __jmp_buf_tag,
                                0 as ::core::ffi::c_int,
                            ) == 0 as ::core::ffi::c_int
                            {
                                master_to_zval(&raw mut data_0, (*attr).encode, dummy);
                            } else {
                                executor_globals.bailout = ::core::ptr::read_volatile(__orig_bailout_ptr);
                                xmlFreeNode(dummy);
                                _zend_bailout(
                                    b"/home/hatch/workspace/php-src/ext/soap/php_encoding.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    1564 as uint32_t,
                                );
                            }
                            executor_globals.bailout = ::core::ptr::read_volatile(__orig_bailout_ptr);
                            xmlFreeNode(dummy);
                            set_zval_property(ret, (*attr).name, &raw mut data_0);
                        }
                    }
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
        }
    } else {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        let mut null_2: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
        if php_zend_type_core::ptr_is_absent(data.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            return ret;
        }
        if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
            null_2 = get_attribute_ex(
                (*data).properties as xmlAttrPtr,
                b"nil\0" as *const u8 as *const ::core::ffi::c_char,
                XSI_NAMESPACE.as_ptr(),
            );
            if php_zend_type_core::ptr_is_present(null_2.is_null()) {
                (*ret).u1.type_info = IS_NULL as uint32_t;
                return ret;
            }
        }
        if soap_check_xml_ref(ret, data) {
            return ret;
        }
        if object_init_ex(ret, ce) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
        {
            return ret;
        }
        soap_add_xml_ref(ret, data);
        trav = (*data).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(trav.is_null()) {
            if (*trav).type_0 as ::core::ffi::c_uint
                == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut tmpVal: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut rv_0: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
                tmpVal.u1.type_info = IS_NULL as uint32_t;
                master_to_zval(
                    &raw mut tmpVal,
                    ::core::ptr::null_mut::<_encode>(),
                    trav,
                );
                prop = get_zval_property(
                    ret,
                    (*trav).name as *mut ::core::ffi::c_char,
                    &raw mut rv_0,
                );
                if php_zend_type_core::ptr_is_absent(prop.is_null()) {
                    if php_zend_type_core::ptr_is_absent((*trav).next.is_null())
                        || get_node_ex(
                                (*trav).next as xmlNodePtr,
                                (*trav).name as *mut ::core::ffi::c_char,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            )
                            .is_null()
                    {
                        set_zval_property(
                            ret,
                            (*trav).name as *mut ::core::ffi::c_char,
                            &raw mut tmpVal,
                        );
                    } else {
                        let mut arr_0: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut __arr: *mut zend_array = if 0 != 0 {
                            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                                _zend_new_array_0() as *mut zend_array
                            } else {
                                _zend_new_array(0 as uint32_t) as *mut zend_array
                            }
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        };
                        let mut __z: *mut zval = &raw mut arr_0;
                        (*__z).value.arr = __arr as *mut zend_array;
                        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                        add_next_index_zval(&raw mut arr_0, &raw mut tmpVal);
                        set_zval_property(
                            ret,
                            (*trav).name as *mut ::core::ffi::c_char,
                            &raw mut arr_0,
                        );
                    }
                } else {
                    if zval_get_type(prop) as ::core::ffi::c_int != IS_ARRAY {
                        let mut __arr_0: *mut zend_array = if 0 != 0 {
                            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                                _zend_new_array_0() as *mut zend_array
                            } else {
                                _zend_new_array(0 as uint32_t) as *mut zend_array
                            }
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        };
                        let mut __z_0: *mut zval = &raw mut arr;
                        (*__z_0).value.arr = __arr_0 as *mut zend_array;
                        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                        let mut _pz: *mut zval = prop;
                        if (*_pz).u1.v.type_flags as ::core::ffi::c_int
                            != 0 as ::core::ffi::c_int
                        {
                            zval_addref_p(_pz as *mut zval);
                        }
                        add_next_index_zval(&raw mut arr, prop);
                        set_zval_property(
                            ret,
                            (*trav).name as *mut ::core::ffi::c_char,
                            &raw mut arr,
                        );
                        prop = &raw mut arr;
                    } else {
                        let mut __zv: *mut zval = prop;
                        let mut _arr: *mut zend_array = (*__zv).value.arr
                            as *mut zend_array;
                        if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t)
                            as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        {
                            let mut __arr_1: *mut zend_array = zend_array_dup(_arr)
                                as *mut zend_array;
                            let mut __z_1: *mut zval = __zv;
                            (*__z_1).value.arr = __arr_1 as *mut zend_array;
                            (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
                            zend_gc_try_delref(&raw mut (*_arr).gc);
                        }
                    }
                    add_next_index_zval(prop, &raw mut tmpVal);
                }
            }
            trav = (*trav).next as xmlNodePtr;
        }
    }
    return ret;
}
unsafe extern "C" fn to_zval_object(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    return to_zval_object_ex(
        ret,
        type_0,
        data,
        ::core::ptr::null_mut::<zend_class_entry>(),
    );
}
unsafe extern "C" fn model_to_xml_object(
    mut node: xmlNodePtr,
    mut model: sdlContentModelPtr,
    mut object: *mut zval,
    mut style: ::core::ffi::c_int,
    mut strict: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    match (*model).kind as ::core::ffi::c_uint {
        0 => {
            let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut property: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
            let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
            let mut rv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            data = get_zval_property(object, (*(*model).u.element).name, &raw mut rv);
            if php_zend_type_core::ptr_is_present(data.is_null()) && zval_get_type(data) as ::core::ffi::c_int == IS_NULL
                && (*(*model).u.element).nillable == 0
                && (*model).min_occurs > 0 as ::core::ffi::c_int && php_zend_type_core::value_is_zero(strict)
            {
                return 0 as ::core::ffi::c_int;
            }
            if php_zend_type_core::ptr_is_present(data.is_null()) {
                enc = (*(*model).u.element).encode;
                if ((*model).max_occurs == -(1 as ::core::ffi::c_int)
                    || (*model).max_occurs > 1 as ::core::ffi::c_int)
                    && zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY
                    && php_zend_type_core::value_is_nonzero(zend_array_is_list((*data).value.arr) as ::core::ffi::c_int)
                {
                    let mut ht: *mut HashTable = (*data).value.arr as *mut HashTable;
                    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut __ht: *const HashTable = ht;
                    let mut _count: uint32_t = (*__ht).nNumUsed as uint32_t;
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
                        if !((zval_get_type(_z) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            val = _z;
                            if (zval_get_type(val) as ::core::ffi::c_int
                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                val = &raw mut (*(*val).value.ref_0).val as *mut zval;
                            }
                            if zval_get_type(val) as ::core::ffi::c_int == IS_NULL
                                && php_zend_type_core::value_is_nonzero((*(*model).u.element).nillable as ::core::ffi::c_int)
                            {
                                property = xmlNewDocNode(
                                    (*node).doc as xmlDocPtr,
                                    ::core::ptr::null_mut::<xmlNs>(),
                                    b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut xmlChar,
                                    ::core::ptr::null::<xmlChar>(),
                                );
                                xmlAddChild(node, property);
                                set_xsi_nil(property);
                            } else {
                                property = master_to_xml(enc, val, style, node);
                                if php_zend_type_core::ptr_is_present((*property).children.is_null())
                                    && !(*(*property).children).content.is_null()
                                    && !(*(*model).u.element).fixed.is_null()
                                    && strcmp(
                                        (*(*model).u.element).fixed,
                                        (*(*property).children).content as *mut ::core::ffi::c_char,
                                    ) != 0 as ::core::ffi::c_int
                                {
                                    zend_error(
                                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                        b"SOAP-ERROR: Encoding: Element '%s' has fixed value '%s' (value '%s' is not allowed)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        (*(*model).u.element).name,
                                        (*(*model).u.element).fixed,
                                        (*(*property).children).content,
                                    );
                                }
                            }
                            xmlNodeSetName(
                                property,
                                (*(*model).u.element).name as *mut xmlChar,
                            );
                            if style == SOAP_LITERAL as ::core::ffi::c_int
                                && !(*(*model).u.element).namens.is_null()
                                && (*(*model).u.element).form as ::core::ffi::c_uint
                                    == XSD_FORM_QUALIFIED as ::core::ffi::c_int
                                        as ::core::ffi::c_uint
                            {
                                let mut nsp: xmlNsPtr = encode_add_ns(
                                    property,
                                    (*(*model).u.element).namens,
                                );
                                xmlSetNs(property, nsp);
                            }
                        }
                        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                            as *mut zval;
                        _count = _count.wrapping_sub(1);
                    }
                } else {
                    if zval_get_type(data) as ::core::ffi::c_int == IS_NULL
                        && php_zend_type_core::value_is_nonzero((*(*model).u.element).nillable as ::core::ffi::c_int)
                    {
                        property = xmlNewDocNode(
                            (*node).doc as xmlDocPtr,
                            ::core::ptr::null_mut::<xmlNs>(),
                            b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut xmlChar,
                            ::core::ptr::null::<xmlChar>(),
                        );
                        xmlAddChild(node, property);
                        set_xsi_nil(property);
                    } else if zval_get_type(data) as ::core::ffi::c_int == IS_NULL
                        && (*model).min_occurs == 0 as ::core::ffi::c_int
                    {
                        return 1 as ::core::ffi::c_int
                    } else {
                        property = master_to_xml(enc, data, style, node);
                        if php_zend_type_core::ptr_is_present((*property).children.is_null())
                            && !(*(*property).children).content.is_null()
                            && !(*(*model).u.element).fixed.is_null()
                            && strcmp(
                                (*(*model).u.element).fixed,
                                (*(*property).children).content as *mut ::core::ffi::c_char,
                            ) != 0 as ::core::ffi::c_int
                        {
                            zend_error(
                                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                b"SOAP-ERROR: Encoding: Element '%s' has fixed value '%s' (value '%s' is not allowed)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*(*model).u.element).name,
                                (*(*model).u.element).fixed,
                                (*(*property).children).content,
                            );
                        }
                    }
                    xmlNodeSetName(property, (*(*model).u.element).name as *mut xmlChar);
                    if style == SOAP_LITERAL as ::core::ffi::c_int
                        && !(*(*model).u.element).namens.is_null()
                        && (*(*model).u.element).form as ::core::ffi::c_uint
                            == XSD_FORM_QUALIFIED as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                    {
                        let mut nsp_0: xmlNsPtr = encode_add_ns(
                            property,
                            (*(*model).u.element).namens,
                        );
                        xmlSetNs(property, nsp_0);
                    }
                }
                return 1 as ::core::ffi::c_int;
            } else if php_zend_type_core::value_is_nonzero(strict)
                && php_zend_type_core::value_is_nonzero((*(*model).u.element).nillable as ::core::ffi::c_int)
                && (*model).min_occurs > 0 as ::core::ffi::c_int
            {
                property = xmlNewDocNode(
                    (*node).doc as xmlDocPtr,
                    ::core::ptr::null_mut::<xmlNs>(),
                    (*(*model).u.element).name as *mut xmlChar,
                    ::core::ptr::null::<xmlChar>(),
                );
                xmlAddChild(node, property);
                set_xsi_nil(property);
                if style == SOAP_LITERAL as ::core::ffi::c_int
                    && !(*(*model).u.element).namens.is_null()
                    && (*(*model).u.element).form as ::core::ffi::c_uint
                        == XSD_FORM_QUALIFIED as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                {
                    let mut nsp_1: xmlNsPtr = encode_add_ns(
                        property,
                        (*(*model).u.element).namens,
                    );
                    xmlSetNs(property, nsp_1);
                }
                return 1 as ::core::ffi::c_int;
            } else if (*model).min_occurs == 0 as ::core::ffi::c_int {
                return 2 as ::core::ffi::c_int
            } else {
                if php_zend_type_core::value_is_nonzero(strict) {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Encoding: object has no '%s' property\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*(*model).u.element).name,
                    );
                }
                return 0 as ::core::ffi::c_int;
            }
        }
        6 => {
            let mut data_0: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut enc_0: encodePtr = ::core::ptr::null_mut::<_encode>();
            let mut rv_0: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            data_0 = get_zval_property(
                object,
                b"any\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                &raw mut rv_0,
            );
            if php_zend_type_core::ptr_is_present(data_0.is_null()) {
                enc_0 = get_conversion(XSD_ANYXML);
                if ((*model).max_occurs == -(1 as ::core::ffi::c_int)
                    || (*model).max_occurs > 1 as ::core::ffi::c_int)
                    && zval_get_type(data_0) as ::core::ffi::c_int == IS_ARRAY
                    && php_zend_type_core::value_is_nonzero(zend_array_is_list((*data_0).value.arr) as ::core::ffi::c_int)
                {
                    let mut ht_0: *mut HashTable = (*data_0).value.arr as *mut HashTable;
                    let mut val_0: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut __ht_0: *const HashTable = ht_0;
                    let mut _count_0: uint32_t = (*__ht_0).nNumUsed as uint32_t;
                    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t)
                                as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked
                        as *mut zval;
                    while php_zend_type_core::value_is_positive(_count_0) {
                        if !((zval_get_type(_z_0) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            val_0 = _z_0;
                            master_to_xml(enc_0, val_0, style, node);
                        }
                        _z_0 = (_z_0 as *mut ::core::ffi::c_char)
                            .offset(_size_0 as isize) as *mut zval;
                        _count_0 = _count_0.wrapping_sub(1);
                    }
                } else {
                    master_to_xml(enc_0, data_0, style, node);
                }
                return 1 as ::core::ffi::c_int;
            } else if (*model).min_occurs == 0 as ::core::ffi::c_int {
                return 2 as ::core::ffi::c_int
            } else {
                if php_zend_type_core::value_is_nonzero(strict) {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Encoding: object has no 'any' property\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return 0 as ::core::ffi::c_int;
            }
        }
        1 | 2 => {
            let mut tmp: sdlContentModelPtr = ::core::ptr::null_mut::<
                _sdlContentModel,
            >();
            let mut __ht_1: *const HashTable = (*model).u.content;
            let mut _count_1: uint32_t = (*__ht_1).nNumUsed as uint32_t;
            let mut _size_1: size_t = (::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((!(*__ht_1).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                        .wrapping_mul(
                            (::core::mem::size_of::<Bucket>() as size_t)
                                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                .wrapping_div(HASH_FLAG_PACKED as size_t),
                        ),
                );
            let mut _z_1: *mut zval = (*__ht_1).c2rust_unnamed.arPacked as *mut zval;
            while php_zend_type_core::value_is_positive(_count_1) {
                if !((zval_get_type(_z_1) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0)
                {
                    tmp = (*_z_1).value.ptr as sdlContentModelPtr;
                    if model_to_xml_object(
                        node,
                        tmp,
                        object,
                        style,
                        (php_zend_type_core::value_is_nonzero(strict) && (*tmp).min_occurs > 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int,
                    ) == 0
                    {
                        if php_zend_type_core::value_is_zero(strict) || (*tmp).min_occurs > 0 as ::core::ffi::c_int {
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                    strict = 1 as ::core::ffi::c_int;
                }
                _z_1 = (_z_1 as *mut ::core::ffi::c_char).offset(_size_1 as isize)
                    as *mut zval;
                _count_1 = _count_1.wrapping_sub(1);
            }
            return 1 as ::core::ffi::c_int;
        }
        3 => {
            let mut tmp_0: sdlContentModelPtr = ::core::ptr::null_mut::<
                _sdlContentModel,
            >();
            let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut __ht_2: *const HashTable = (*model).u.content;
            let mut _count_2: uint32_t = (*__ht_2).nNumUsed as uint32_t;
            let mut _size_2: size_t = (::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((!(*__ht_2).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                        .wrapping_mul(
                            (::core::mem::size_of::<Bucket>() as size_t)
                                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                .wrapping_div(HASH_FLAG_PACKED as size_t),
                        ),
                );
            let mut _z_2: *mut zval = (*__ht_2).c2rust_unnamed.arPacked as *mut zval;
            while php_zend_type_core::value_is_positive(_count_2) {
                if !((zval_get_type(_z_2) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0)
                {
                    tmp_0 = (*_z_2).value.ptr as sdlContentModelPtr;
                    let mut tmp_ret: ::core::ffi::c_int = model_to_xml_object(
                        node,
                        tmp_0,
                        object,
                        style,
                        0 as ::core::ffi::c_int,
                    );
                    if tmp_ret == 1 as ::core::ffi::c_int {
                        return 1 as ::core::ffi::c_int
                    } else if tmp_ret != 0 as ::core::ffi::c_int {
                        ret = 1 as ::core::ffi::c_int;
                    }
                }
                _z_2 = (_z_2 as *mut ::core::ffi::c_char).offset(_size_2 as isize)
                    as *mut zval;
                _count_2 = _count_2.wrapping_sub(1);
            }
            return ret;
        }
        5 => {
            return model_to_xml_object(
                node,
                (*(*model).u.group).model,
                object,
                style,
                (php_zend_type_core::value_is_nonzero(strict) && (*model).min_occurs > 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int,
            );
        }
        _ => {}
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn model_array_element(mut model: sdlContentModelPtr) -> sdlTypePtr {
    's_104: {
        match (*model).kind as ::core::ffi::c_uint {
            0 => {
                if (*model).max_occurs == -(1 as ::core::ffi::c_int)
                    || (*model).max_occurs > 1 as ::core::ffi::c_int
                {
                    return (*model).u.element
                } else {
                    return ::core::ptr::null_mut::<_sdlType>()
                }
            }
            1 | 2 | 3 => {
                let mut tmp: sdlContentModelPtr = ::core::ptr::null_mut::<
                    _sdlContentModel,
                >();
                if zend_hash_num_elements((*model).u.content) != 1 as uint32_t {
                    return ::core::ptr::null_mut::<_sdlType>();
                }
                let mut __ht: *const HashTable = (*model).u.content;
                let mut _count: uint32_t = (*__ht).nNumUsed as uint32_t;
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
                    if (zval_get_type(_z) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                            as *mut zval;
                        _count = _count.wrapping_sub(1);
                    } else {
                        tmp = (*_z).value.ptr as sdlContentModelPtr;
                        return model_array_element(tmp);
                    }
                }
            }
            5 => {}
            _ => {
                break 's_104;
            }
        }
        return model_array_element((*(*model).u.group).model);
    }
    return ::core::ptr::null_mut::<_sdlType>();
}
unsafe extern "C" fn to_xml_object(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut xmlParam: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut prop: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut sdlType: sdlTypePtr = (*type_0).sdl_type;
    if php_zend_type_core::ptr_is_absent(data.is_null()) || zval_get_type(data) as ::core::ffi::c_int == IS_NULL {
        xmlParam = xmlNewDocNode(
            (*parent).doc as xmlDocPtr,
            ::core::ptr::null_mut::<xmlNs>(),
            b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        );
        xmlAddChild(parent, xmlParam);
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_xsi_nil(xmlParam);
            set_ns_and_type(xmlParam, type_0);
        }
        return xmlParam;
    }
    if zval_get_type(data) as ::core::ffi::c_int == IS_OBJECT {
        prop = (*(*(*data).value.obj).handlers)
            .get_properties
            .expect("non-null function pointer")((*data).value.obj as *mut zend_object);
    } else if zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY {
        prop = (*data).value.arr as *mut HashTable;
    }
    if php_zend_type_core::ptr_is_present(sdlType.is_null()) {
        if (*sdlType).kind as ::core::ffi::c_uint
            == XSD_TYPEKIND_RESTRICTION as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::ptr_is_present((*sdlType).encode.is_null())
            && type_0 != &raw mut (*(*sdlType).encode).details
        {
            let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
            enc = (*sdlType).encode;
            while php_zend_type_core::ptr_is_present(enc.is_null()) && php_zend_type_core::ptr_is_present((*enc).details.sdl_type.is_null())
                && (*(*enc).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_SIMPLE as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*(*enc).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_LIST as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*(*enc).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_UNION as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                enc = (*(*enc).details.sdl_type).encode;
            }
            if php_zend_type_core::ptr_is_present(enc.is_null()) {
                let mut rv: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut tmp: *mut zval = get_zval_property(
                    data,
                    b"_\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut rv,
                );
                if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                    xmlParam = master_to_xml(enc, tmp, style, parent);
                } else if php_zend_type_core::ptr_is_absent(prop.is_null()) {
                    xmlParam = master_to_xml(enc, data, style, parent);
                } else {
                    xmlParam = xmlNewDocNode(
                        (*parent).doc as xmlDocPtr,
                        ::core::ptr::null_mut::<xmlNs>(),
                        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut xmlChar,
                        ::core::ptr::null::<xmlChar>(),
                    );
                    xmlAddChild(parent, xmlParam);
                }
            } else {
                xmlParam = xmlNewDocNode(
                    (*parent).doc as xmlDocPtr,
                    ::core::ptr::null_mut::<xmlNs>(),
                    b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut xmlChar,
                    ::core::ptr::null::<xmlChar>(),
                );
                xmlAddChild(parent, xmlParam);
            }
        } else if (*sdlType).kind as ::core::ffi::c_uint
            == XSD_TYPEKIND_EXTENSION as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::ptr_is_present((*sdlType).encode.is_null())
            && type_0 != &raw mut (*(*sdlType).encode).details
        {
            if !(*(*sdlType).encode).details.sdl_type.is_null()
                && (*(*(*sdlType).encode).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_SIMPLE as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*(*(*sdlType).encode).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_LIST as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*(*(*sdlType).encode).details.sdl_type).kind as ::core::ffi::c_uint
                    != XSD_TYPEKIND_UNION as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if php_zend_type_core::ptr_is_present(prop.is_null()) {
                    if php_zend_type_core::flags_are_clear(zval_gc_flags((*prop).gc.u.type_info), GC_IMMUTABLE as uint32_t)
                    {
                        (*prop).gc.u.type_info
                            |= (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                }
                xmlParam = master_to_xml((*sdlType).encode, data, style, parent);
                if php_zend_type_core::ptr_is_present(prop.is_null()) {
                    if php_zend_type_core::flags_are_clear(zval_gc_flags((*prop).gc.u.type_info), GC_IMMUTABLE as uint32_t)
                    {
                        (*prop).gc.u.type_info
                            &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                    }
                }
            } else {
                let mut rv_0: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut tmp_0: *mut zval = get_zval_property(
                    data,
                    b"_\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut rv_0,
                );
                if php_zend_type_core::ptr_is_present(tmp_0.is_null()) {
                    xmlParam = master_to_xml((*sdlType).encode, tmp_0, style, parent);
                } else if php_zend_type_core::ptr_is_absent(prop.is_null()) {
                    xmlParam = master_to_xml((*sdlType).encode, data, style, parent);
                } else {
                    xmlParam = xmlNewDocNode(
                        (*parent).doc as xmlDocPtr,
                        ::core::ptr::null_mut::<xmlNs>(),
                        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut xmlChar,
                        ::core::ptr::null::<xmlChar>(),
                    );
                    xmlAddChild(parent, xmlParam);
                }
            }
        } else {
            xmlParam = xmlNewDocNode(
                (*parent).doc as xmlDocPtr,
                ::core::ptr::null_mut::<xmlNs>(),
                b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                ::core::ptr::null::<xmlChar>(),
            );
            xmlAddChild(parent, xmlParam);
        }
        if soap_check_zval_ref(data, xmlParam) {
            return xmlParam;
        }
        if php_zend_type_core::ptr_is_present(prop.is_null()) {
            let mut array_el: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
            if zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY
                && php_zend_type_core::value_is_nonzero(zend_array_is_list((*data).value.arr) as ::core::ffi::c_int)
                && php_zend_type_core::ptr_is_absent((*sdlType).attributes.is_null()) && php_zend_type_core::ptr_is_present((*sdlType).model.is_null())
                && {
                    array_el = model_array_element((*sdlType).model);
                    php_zend_type_core::ptr_is_present(array_el.is_null())
                }
            {
                let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut __ht: *const HashTable = prop;
                let mut _count: uint32_t = (*__ht).nNumUsed as uint32_t;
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
                    if !((zval_get_type(_z) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        val = _z;
                        let mut property: xmlNodePtr = ::core::ptr::null_mut::<
                            xmlNode,
                        >();
                        if (zval_get_type(val) as ::core::ffi::c_int
                            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            val = &raw mut (*(*val).value.ref_0).val as *mut zval;
                        }
                        if zval_get_type(val) as ::core::ffi::c_int == IS_NULL
                            && php_zend_type_core::value_is_nonzero((*array_el).nillable as ::core::ffi::c_int)
                        {
                            property = xmlNewDocNode(
                                (*parent).doc as xmlDocPtr,
                                ::core::ptr::null_mut::<xmlNs>(),
                                b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut xmlChar,
                                ::core::ptr::null::<xmlChar>(),
                            );
                            xmlAddChild(xmlParam, property);
                            set_xsi_nil(property);
                        } else {
                            property = master_to_xml(
                                (*array_el).encode,
                                val,
                                style,
                                xmlParam,
                            );
                        }
                        xmlNodeSetName(property, (*array_el).name as *mut xmlChar);
                        if style == SOAP_LITERAL as ::core::ffi::c_int
                            && php_zend_type_core::ptr_is_present((*array_el).namens.is_null())
                            && (*array_el).form as ::core::ffi::c_uint
                                == XSD_FORM_QUALIFIED as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                        {
                            let mut nsp: xmlNsPtr = encode_add_ns(
                                property,
                                (*array_el).namens,
                            );
                            xmlSetNs(property, nsp);
                        }
                    }
                    _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                        as *mut zval;
                    _count = _count.wrapping_sub(1);
                }
            } else if php_zend_type_core::ptr_is_present((*sdlType).model.is_null()) {
                model_to_xml_object(
                    xmlParam,
                    (*sdlType).model,
                    data,
                    style,
                    1 as ::core::ffi::c_int,
                );
            }
            if php_zend_type_core::ptr_is_present((*sdlType).attributes.is_null()) {
                let mut attr: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
                let mut zattr: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut rv_1: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut ref_map: *mut *mut HashTable = &raw mut soap_globals.ref_map;
                let mut old_ref_map: *mut HashTable = *ref_map;
                *ref_map = ::core::ptr::null_mut::<HashTable>();
                let mut __ht_0: *const HashTable = (*sdlType).attributes;
                let mut _count_0: uint32_t = (*__ht_0).nNumUsed as uint32_t;
                let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                            .wrapping_mul(
                                (::core::mem::size_of::<Bucket>() as size_t)
                                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_div(HASH_FLAG_PACKED as size_t),
                            ),
                    );
                let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
                while php_zend_type_core::value_is_positive(_count_0) {
                    if !((zval_get_type(_z_0) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        attr = (*_z_0).value.ptr as sdlAttributePtr;
                        if php_zend_type_core::ptr_is_present((*attr).name.is_null()) {
                            zattr = get_zval_property(data, (*attr).name, &raw mut rv_1);
                            if php_zend_type_core::ptr_is_present(zattr.is_null()) {
                                let mut dummy: xmlNodePtr = ::core::ptr::null_mut::<
                                    xmlNode,
                                >();
                                dummy = master_to_xml(
                                    (*attr).encode,
                                    zattr,
                                    SOAP_LITERAL as ::core::ffi::c_int,
                                    xmlParam,
                                );
                                if php_zend_type_core::ptr_is_present((*dummy).children.is_null())
                                    && !(*(*dummy).children).content.is_null()
                                {
                                    if php_zend_type_core::ptr_is_present((*attr).fixed.is_null())
                                        && strcmp(
                                            (*attr).fixed,
                                            (*(*dummy).children).content as *mut ::core::ffi::c_char,
                                        ) != 0 as ::core::ffi::c_int
                                    {
                                        zend_error(
                                            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                                            b"SOAP-ERROR: Encoding: Attribute '%s' has fixed value '%s' (value '%s' is not allowed)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            (*attr).name,
                                            (*attr).fixed,
                                            (*(*dummy).children).content,
                                        );
                                    }
                                    if php_zend_type_core::ptr_is_present((*attr).namens.is_null())
                                        && (strncmp(
                                            (*attr).namens,
                                            XML_NAMESPACE.as_ptr(),
                                            ::core::mem::size_of::<[::core::ffi::c_char; 37]>()
                                                as size_t,
                                        ) == 0
                                            || (*attr).form as ::core::ffi::c_uint
                                                == XSD_FORM_QUALIFIED as ::core::ffi::c_int
                                                    as ::core::ffi::c_uint)
                                    {
                                        let mut nsp_0: xmlNsPtr = encode_add_ns(
                                            xmlParam,
                                            (*attr).namens,
                                        );
                                        xmlSetNsProp(
                                            xmlParam,
                                            nsp_0,
                                            (*attr).name as *mut xmlChar,
                                            (*(*dummy).children).content,
                                        );
                                    } else {
                                        xmlSetProp(
                                            xmlParam,
                                            (*attr).name as *mut xmlChar,
                                            (*(*dummy).children).content,
                                        );
                                    }
                                }
                                xmlUnlinkNode(dummy);
                                xmlFreeNode(dummy);
                            }
                        }
                    }
                    _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize)
                        as *mut zval;
                    _count_0 = _count_0.wrapping_sub(1);
                }
                *ref_map = old_ref_map;
            }
        }
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_ns_and_type(xmlParam, type_0);
        }
    } else {
        xmlParam = xmlNewDocNode(
            (*parent).doc as xmlDocPtr,
            ::core::ptr::null_mut::<xmlNs>(),
            b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        );
        xmlAddChild(parent, xmlParam);
        if soap_check_zval_ref(data, xmlParam) {
            return xmlParam;
        }
        if php_zend_type_core::ptr_is_present(prop.is_null()) {
            let mut zprop: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut property_0: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
            let mut __ht_1: *const HashTable = prop;
            let mut __h: zend_ulong = 0;
            let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut _idx: uint32_t = 0 as uint32_t;
            let mut _size_1: size_t = (::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((!(*__ht_1).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                        .wrapping_mul(
                            (::core::mem::size_of::<Bucket>() as size_t)
                                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                .wrapping_div(HASH_FLAG_PACKED as size_t),
                        ),
                );
            let mut __z: *mut zval = ((*__ht_1).c2rust_unnamed.arPacked
                as *mut ::core::ffi::c_char)
                .offset((_idx as size_t).wrapping_mul(_size_1) as isize) as *mut zval;
            let mut _count_1: uint32_t = ((*__ht_1).nNumUsed as uint32_t)
                .wrapping_sub(_idx);
            while php_zend_type_core::value_is_positive(_count_1) {
                let mut _z_1: *mut zval = __z;
                if php_zend_type_core::flags_any_set((*__ht_1).u.flags, HASH_FLAG_PACKED as uint32_t) {
                    __z = __z.offset(1);
                    __h = _idx as zend_ulong;
                    _idx = _idx.wrapping_add(1);
                } else {
                    let mut _p: *mut Bucket = __z as *mut Bucket;
                    __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                        as *mut zval;
                    __h = (*_p).h;
                    __key = (*_p).key as *mut zend_string;
                    if 1 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_1 = (*_z_1).value.zv as *mut zval;
                    }
                }
                if !((zval_get_type(_z_1) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0)
                {
                    str_key = __key;
                    zprop = _z_1;
                    if (zval_get_type(zprop) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        zprop = &raw mut (*(*zprop).value.ref_0).val as *mut zval;
                    }
                    property_0 = master_to_xml(
                        get_conversion(zval_get_type(zprop) as ::core::ffi::c_int),
                        zprop,
                        style,
                        xmlParam,
                    );
                    if php_zend_type_core::ptr_is_present(str_key.is_null()) {
                        let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<
                            ::core::ffi::c_char,
                        >();
                        if zval_get_type(data) as ::core::ffi::c_int == IS_OBJECT {
                            let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<
                                ::core::ffi::c_char,
                            >();
                            zend_unmangle_property_name_ex(
                                str_key,
                                &raw mut class_name,
                                &raw mut prop_name,
                                ::core::ptr::null_mut::<size_t>(),
                            );
                        } else {
                            prop_name = &raw mut (*str_key).val
                                as *mut ::core::ffi::c_char;
                        }
                        if php_zend_type_core::ptr_is_present(prop_name.is_null()) {
                            xmlNodeSetName(property_0, prop_name as *mut xmlChar);
                        }
                    }
                }
                _count_1 = _count_1.wrapping_sub(1);
            }
        }
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_ns_and_type(xmlParam, type_0);
        }
    }
    return xmlParam;
}
unsafe extern "C" fn guess_array_map(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
    if php_zend_type_core::ptr_is_present(data.is_null()) && zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY {
        if !zend_array_is_list((*data).value.arr) {
            enc = get_conversion(APACHE_MAP);
        } else {
            enc = get_conversion(SOAP_ENC_ARRAY);
        }
    }
    if php_zend_type_core::ptr_is_absent(enc.is_null()) {
        enc = get_conversion(IS_NULL);
    }
    return master_to_xml(enc, data, style, parent);
}
unsafe extern "C" fn calc_dimension_12(
    mut str: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while *str as ::core::ffi::c_int != '\0' as i32
        && ((*str as ::core::ffi::c_int) < '0' as i32
            || *str as ::core::ffi::c_int > '9' as i32)
        && *str as ::core::ffi::c_int != '*' as i32
    {
        str = str.offset(1);
    }
    if *str as ::core::ffi::c_int == '*' as i32 {
        i += 1;
        str = str.offset(1);
    }
    while *str as ::core::ffi::c_int != '\0' as i32 {
        if *str as ::core::ffi::c_int >= '0' as i32
            && *str as ::core::ffi::c_int <= '9' as i32
        {
            if flag == 0 as ::core::ffi::c_int {
                i += 1;
                flag = 1 as ::core::ffi::c_int;
            }
        } else if *str as ::core::ffi::c_int == '*' as i32 {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: '*' may only be first arraySize value in list\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            flag = 0 as ::core::ffi::c_int;
        }
        str = str.offset(1);
    }
    return if i != 0 as ::core::ffi::c_int { i } else { 1 as ::core::ffi::c_int };
}
unsafe extern "C" fn soap_array_position_add_digit(
    mut position: *mut ::core::ffi::c_int,
    mut digit: ::core::ffi::c_int,
) {
    if *position > (INT_MAX - digit) / 10 as ::core::ffi::c_int {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Encoding: array index out of range\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    *position = *position * 10 as ::core::ffi::c_int + digit;
}
unsafe extern "C" fn get_position_12(
    mut dimension: ::core::ffi::c_int,
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_int {
    let mut pos: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    pos = _safe_emalloc(
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        dimension as size_t,
        0 as size_t,
    ) as *mut ::core::ffi::c_int;
    memset(
        pos as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(dimension as size_t),
    );
    while *str as ::core::ffi::c_int != '\0' as i32
        && ((*str as ::core::ffi::c_int) < '0' as i32
            || *str as ::core::ffi::c_int > '9' as i32)
        && *str as ::core::ffi::c_int != '*' as i32
    {
        str = str.offset(1);
    }
    if *str as ::core::ffi::c_int == '*' as i32 {
        str = str.offset(1);
        i += 1;
    }
    while *str as ::core::ffi::c_int != '\0' as i32 {
        if *str as ::core::ffi::c_int >= '0' as i32
            && *str as ::core::ffi::c_int <= '9' as i32
        {
            if flag == 0 as ::core::ffi::c_int {
                i += 1;
                flag = 1 as ::core::ffi::c_int;
            }
            soap_array_position_add_digit(
                pos.offset(i as isize) as *mut ::core::ffi::c_int,
                *str as ::core::ffi::c_int - '0' as i32,
            );
        } else if *str as ::core::ffi::c_int == '*' as i32 {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: '*' may only be first arraySize value in list\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            flag = 0 as ::core::ffi::c_int;
        }
        str = str.offset(1);
    }
    return pos;
}
unsafe extern "C" fn calc_dimension(
    mut str: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while *str as ::core::ffi::c_int != ']' as i32
        && *str as ::core::ffi::c_int != '\0' as i32
    {
        if *str as ::core::ffi::c_int == ',' as i32 {
            i += 1;
        }
        str = str.offset(1);
    }
    return i;
}
unsafe extern "C" fn get_position_ex(
    mut dimension: ::core::ffi::c_int,
    mut str: *const ::core::ffi::c_char,
    mut pos: *mut *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    memset(
        *pos as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(dimension as size_t),
    );
    while *str as ::core::ffi::c_int != ']' as i32
        && *str as ::core::ffi::c_int != '\0' as i32 && i < dimension
    {
        if *str as ::core::ffi::c_int >= '0' as i32
            && *str as ::core::ffi::c_int <= '9' as i32
        {
            soap_array_position_add_digit(
                (*pos).offset(i as isize) as *mut ::core::ffi::c_int,
                *str as ::core::ffi::c_int - '0' as i32,
            );
        } else if *str as ::core::ffi::c_int == ',' as i32 {
            i += 1;
        }
        str = str.offset(1);
    }
}
unsafe extern "C" fn get_position(
    mut dimension: ::core::ffi::c_int,
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_int {
    let mut pos: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    pos = _safe_emalloc(
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        dimension as size_t,
        0 as size_t,
    ) as *mut ::core::ffi::c_int;
    get_position_ex(dimension, str, &raw mut pos);
    return pos;
}
unsafe extern "C" fn add_xml_array_elements(
    mut xmlParam: xmlNodePtr,
    mut type_0: sdlTypePtr,
    mut enc: encodePtr,
    mut ns: xmlNsPtr,
    mut dimension: ::core::ffi::c_int,
    mut dims: *mut ::core::ffi::c_int,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
) {
    let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut zdata: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut xparam: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(data.is_null()) && zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY {
        if (zval_gc_flags((*(*data).value.counted).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_value_error(
                b"Recursive array cannot be encoded\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        if php_zend_type_core::flags_are_clear(zval_gc_flags((*(*data).value.arr).gc.u.type_info), GC_IMMUTABLE as uint32_t)
        {
            (*(*data).value.arr).gc.u.type_info
                |= (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
        }
        let mut __ht: *const HashTable = (*data).value.arr;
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
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t).wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 1 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                zdata = _z;
                if j >= *dims.offset(0 as ::core::ffi::c_int as isize) {
                    break;
                }
                if (zval_get_type(zdata) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zdata = &raw mut (*(*zdata).value.ref_0).val as *mut zval;
                }
                if dimension == 1 as ::core::ffi::c_int {
                    if php_zend_type_core::ptr_is_absent(enc.is_null()) {
                        xparam = master_to_xml(
                            get_conversion(zval_get_type(zdata) as ::core::ffi::c_int),
                            zdata,
                            style,
                            xmlParam,
                        );
                    } else {
                        xparam = master_to_xml(enc, zdata, style, xmlParam);
                    }
                    if php_zend_type_core::ptr_is_present(type_0.is_null()) {
                        xmlNodeSetName(xparam, (*type_0).name as *mut xmlChar);
                    } else if style == SOAP_LITERAL as ::core::ffi::c_int
                        && php_zend_type_core::ptr_is_present(enc.is_null()) && php_zend_type_core::ptr_is_present((*enc).details.type_str.is_null())
                    {
                        xmlNodeSetName(xparam, (*enc).details.type_str as *mut xmlChar);
                        xmlSetNs(xparam, ns);
                    } else {
                        xmlNodeSetName(
                            xparam,
                            b"item\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut xmlChar,
                        );
                    }
                } else {
                    add_xml_array_elements(
                        xmlParam,
                        type_0,
                        enc,
                        ns,
                        dimension - 1 as ::core::ffi::c_int,
                        dims.offset(1 as ::core::ffi::c_int as isize),
                        zdata,
                        style,
                    );
                }
                j += 1;
            }
            _count = _count.wrapping_sub(1);
        }
        if dimension == 1 as ::core::ffi::c_int {
            while j < *dims.offset(0 as ::core::ffi::c_int as isize) {
                xparam = xmlNewDocNode(
                    (*xmlParam).doc as xmlDocPtr,
                    ::core::ptr::null_mut::<xmlNs>(),
                    b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut xmlChar,
                    ::core::ptr::null::<xmlChar>(),
                );
                xmlAddChild(xmlParam, xparam);
                if php_zend_type_core::ptr_is_present(type_0.is_null()) {
                    xmlNodeSetName(xparam, (*type_0).name as *mut xmlChar);
                } else if style == SOAP_LITERAL as ::core::ffi::c_int && php_zend_type_core::ptr_is_present(enc.is_null())
                    && php_zend_type_core::ptr_is_present((*enc).details.type_str.is_null())
                {
                    xmlNodeSetName(xparam, (*enc).details.type_str as *mut xmlChar);
                    xmlSetNs(xparam, ns);
                } else {
                    xmlNodeSetName(
                        xparam,
                        b"item\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut xmlChar,
                    );
                }
                j += 1;
            }
        } else {
            while j < *dims.offset(0 as ::core::ffi::c_int as isize) {
                add_xml_array_elements(
                    xmlParam,
                    type_0,
                    enc,
                    ns,
                    dimension - 1 as ::core::ffi::c_int,
                    dims.offset(1 as ::core::ffi::c_int as isize),
                    ::core::ptr::null_mut::<zval>(),
                    style,
                );
                j += 1;
            }
        }
        if php_zend_type_core::flags_are_clear(zval_gc_flags((*(*data).value.arr).gc.u.type_info), GC_IMMUTABLE as uint32_t)
        {
            (*(*data).value.arr).gc.u.type_info
                &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
        }
    } else {
        j = 0 as ::core::ffi::c_int;
        while j < *dims.offset(0 as ::core::ffi::c_int as isize) {
            if dimension == 1 as ::core::ffi::c_int {
                let mut xparam_0: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
                xparam_0 = xmlNewDocNode(
                    (*xmlParam).doc as xmlDocPtr,
                    ::core::ptr::null_mut::<xmlNs>(),
                    b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut xmlChar,
                    ::core::ptr::null::<xmlChar>(),
                );
                xmlAddChild(xmlParam, xparam_0);
                if php_zend_type_core::ptr_is_present(type_0.is_null()) {
                    xmlNodeSetName(xparam_0, (*type_0).name as *mut xmlChar);
                } else if style == SOAP_LITERAL as ::core::ffi::c_int && php_zend_type_core::ptr_is_present(enc.is_null())
                    && php_zend_type_core::ptr_is_present((*enc).details.type_str.is_null())
                {
                    xmlNodeSetName(xparam_0, (*enc).details.type_str as *mut xmlChar);
                    xmlSetNs(xparam_0, ns);
                } else {
                    xmlNodeSetName(
                        xparam_0,
                        b"item\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut xmlChar,
                    );
                }
            } else {
                add_xml_array_elements(
                    xmlParam,
                    type_0,
                    enc,
                    ns,
                    dimension - 1 as ::core::ffi::c_int,
                    dims.offset(1 as ::core::ffi::c_int as isize),
                    ::core::ptr::null_mut::<zval>(),
                    style,
                );
            }
            j += 1;
        }
    };
}
unsafe extern "C" fn to_xml_array(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut current_block: u64;
    let mut sdl_type: sdlTypePtr = (*type_0).sdl_type;
    let mut element_type: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    let mut array_type: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut array_size: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut i: ::core::ffi::c_int = 0;
    let mut xmlParam: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
    let mut dimension: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut dims: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
    let mut soap_version: ::core::ffi::c_int = 0;
    let mut array_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    array_copy.u1.type_info = IS_UNDEF as uint32_t;
    soap_version = soap_globals.soap_version;
    xmlParam = xmlNewDocNode(
        (*parent).doc as xmlDocPtr,
        ::core::ptr::null_mut::<xmlNs>(),
        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(parent, xmlParam);
    if php_zend_type_core::ptr_is_absent(data.is_null()) || zval_get_type(data) as ::core::ffi::c_int == IS_NULL {
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_xsi_nil(xmlParam);
            if php_zend_type_core::flags_any_set(soap_globals.features, SOAP_USE_XSI_ARRAY_TYPE) {
                set_ns_and_type_ex(
                    xmlParam,
                    (if soap_version == SOAP_1_1 {
                        SOAP_1_1_ENC_NAMESPACE.as_ptr()
                    } else {
                        SOAP_1_2_ENC_NAMESPACE.as_ptr()
                    }) as *mut ::core::ffi::c_char,
                    b"Array\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
            } else {
                set_ns_and_type(xmlParam, type_0);
            }
        }
        return xmlParam;
    }
    if zval_get_type(data) as ::core::ffi::c_int == IS_OBJECT
        && instanceof_function((*(*data).value.obj).ce, zend_ce_traversable)
            as ::core::ffi::c_int != 0
    {
        let mut iter: *mut zend_object_iterator = ::core::ptr::null_mut::<
            zend_object_iterator,
        >();
        let mut ce: *mut zend_class_entry = (*(*data).value.obj).ce
            as *mut zend_class_entry;
        let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut array_copy;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        iter = (*ce)
            .get_iterator
            .expect(
                "non-null function pointer",
            )(ce as *mut zend_class_entry, data as *mut zval, 0 as ::core::ffi::c_int)
            as *mut zend_object_iterator;
        if php_zend_type_core::ptr_is_present(iter.is_null()) {
            if (*(*iter).funcs).rewind.is_some() {
                (*(*iter).funcs)
                    .rewind
                    .expect(
                        "non-null function pointer",
                    )(iter as *mut zend_object_iterator);
                if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    current_block = 10669906021408635846;
                } else {
                    current_block = 15345278821338558188;
                }
            } else {
                current_block = 15345278821338558188;
            }
            loop {
                match current_block {
                    10669906021408635846 => {
                        zend_object_release(&raw mut (*iter).std);
                        break;
                    }
                    _ => {
                        if !((*(*iter).funcs)
                            .valid
                            .expect(
                                "non-null function pointer",
                            )(iter as *mut zend_object_iterator) as ::core::ffi::c_int
                            == SUCCESS as ::core::ffi::c_int)
                        {
                            current_block = 10669906021408635846;
                            continue;
                        }
                        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                            current_block = 10669906021408635846;
                            continue;
                        }
                        val = (*(*iter).funcs)
                            .get_current_data
                            .expect(
                                "non-null function pointer",
                            )(iter as *mut zend_object_iterator) as *mut zval;
                        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                            current_block = 10669906021408635846;
                            continue;
                        }
                        if (*(*iter).funcs).get_current_key.is_some() {
                            let mut key: zval = _zval_struct {
                                value: _zend_value { lval: 0 },
                                u1: C2RustUnnamed_0 { type_info: 0 },
                                u2: C2RustUnnamed { next: 0 },
                            };
                            (*(*iter).funcs)
                                .get_current_key
                                .expect(
                                    "non-null function pointer",
                                )(iter as *mut zend_object_iterator, &raw mut key);
                            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                                current_block = 10669906021408635846;
                                continue;
                            }
                            let mut status: zend_result = array_set_zval_key(
                                array_copy.value.arr as *mut HashTable,
                                &raw mut key,
                                val,
                            );
                            zval_ptr_dtor(&raw mut key);
                            if status as ::core::ffi::c_int
                                == FAILURE as ::core::ffi::c_int
                            {
                                current_block = 10669906021408635846;
                                continue;
                            }
                        } else {
                            let mut _pz: *mut zval = val;
                            if (*_pz).u1.v.type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int
                            {
                                zval_addref_p(_pz as *mut zval);
                            }
                            add_next_index_zval(&raw mut array_copy, val);
                        }
                        (*(*iter).funcs)
                            .move_forward
                            .expect(
                                "non-null function pointer",
                            )(iter as *mut zend_object_iterator);
                        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                            current_block = 10669906021408635846;
                        } else {
                            current_block = 15345278821338558188;
                        }
                    }
                }
            }
        }
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            zval_ptr_dtor(&raw mut array_copy);
            array_copy.u1.type_info = IS_UNDEF as uint32_t;
        } else {
            data = &raw mut array_copy;
        }
    }
    if zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY {
        let mut arrayType: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
        let mut ext: sdlExtraAttributePtr = ::core::ptr::null_mut::<
            _sdlExtraAttribute,
        >();
        let mut elementType: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        i = zend_hash_num_elements((*data).value.arr) as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present(sdl_type.is_null()) && php_zend_type_core::ptr_is_present((*sdl_type).attributes.is_null())
            && {
                arrayType = zend_hash_str_find_ptr(
                    (*sdl_type).attributes,
                    b"http://schemas.xmlsoap.org/soap/encoding/:arrayType\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 52]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as sdlAttributePtr;
                php_zend_type_core::ptr_is_present(arrayType.is_null())
            } && php_zend_type_core::ptr_is_present((*arrayType).extraAttributes.is_null())
            && {
                ext = zend_hash_str_find_ptr(
                    (*arrayType).extraAttributes,
                    b"http://schemas.xmlsoap.org/wsdl/:arrayType\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 43]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as sdlExtraAttributePtr;
                php_zend_type_core::ptr_is_present(ext.is_null())
            }
        {
            let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut el: *mut zval = ::core::ptr::null_mut::<zval>();
            value = _estrdup((*ext).val);
            end = strrchr(value, '[' as i32);
            if php_zend_type_core::ptr_is_present(end.is_null()) {
                *end = '\0' as i32 as ::core::ffi::c_char;
                end = end.offset(1);
                dimension = calc_dimension(end);
            }
            if php_zend_type_core::ptr_is_present((*ext).ns.is_null()) {
                enc = get_encoder(soap_globals.sdl, (*ext).ns, value);
                get_type_str(xmlParam, (*ext).ns, value, &raw mut array_type);
            } else {
                smart_str_appends(&raw mut array_type, value);
            }
            dims = _safe_emalloc(
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                dimension as size_t,
                0 as size_t,
            ) as *mut ::core::ffi::c_int;
            *dims.offset(0 as ::core::ffi::c_int as isize) = i;
            el = data;
            i = 1 as ::core::ffi::c_int;
            while i < dimension {
                if php_zend_type_core::ptr_is_present(el.is_null()) && zval_get_type(el) as ::core::ffi::c_int == IS_ARRAY
                    && zend_hash_num_elements((*el).value.arr) > 0 as uint32_t
                {
                    let mut __ht: *const HashTable = (*el).value.arr;
                    let mut __h: zend_ulong = 0;
                    let mut __key: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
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
                    let mut __z_0: *mut zval = ((*__ht).c2rust_unnamed.arPacked
                        as *mut ::core::ffi::c_char)
                        .offset((_idx as size_t).wrapping_mul(_size) as isize)
                        as *mut zval;
                    let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t)
                        .wrapping_sub(_idx);
                    while php_zend_type_core::value_is_positive(_count) {
                        let mut _z: *mut zval = __z_0;
                        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t)
                        {
                            __z_0 = __z_0.offset(1);
                            __h = _idx as zend_ulong;
                            _idx = _idx.wrapping_add(1);
                        } else {
                            let mut _p: *mut Bucket = __z_0 as *mut Bucket;
                            __z_0 = &raw mut (*_p
                                .offset(1 as ::core::ffi::c_int as isize))
                                .val as *mut zval;
                            __h = (*_p).h;
                            __key = (*_p).key as *mut zend_string;
                            if 1 as ::core::ffi::c_int != 0
                                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z = (*_z).value.zv as *mut zval;
                            }
                        }
                        if (zval_get_type(_z) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            _count = _count.wrapping_sub(1);
                        } else {
                            el = _z;
                            break;
                        }
                    }
                    if (zval_get_type(el) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        el = &raw mut (*(*el).value.ref_0).val as *mut zval;
                    }
                    if zval_get_type(el) as ::core::ffi::c_int == IS_ARRAY {
                        *dims.offset(i as isize) = zend_hash_num_elements(
                            (*el).value.arr,
                        ) as ::core::ffi::c_int;
                    } else {
                        *dims.offset(i as isize) = 0 as ::core::ffi::c_int;
                    }
                }
                i += 1;
            }
            smart_str_append_long(
                &raw mut array_size,
                *dims.offset(0 as ::core::ffi::c_int as isize) as zend_long,
            );
            i = 1 as ::core::ffi::c_int;
            while i < dimension {
                smart_str_appendc(
                    &raw mut array_size,
                    ',' as i32 as ::core::ffi::c_char,
                );
                smart_str_append_long(
                    &raw mut array_size,
                    *dims.offset(i as isize) as zend_long,
                );
                i += 1;
            }
            _efree(value as *mut ::core::ffi::c_void);
        } else if php_zend_type_core::ptr_is_present(sdl_type.is_null()) && php_zend_type_core::ptr_is_present((*sdl_type).attributes.is_null())
            && {
                arrayType = zend_hash_str_find_ptr(
                    (*sdl_type).attributes,
                    b"http://www.w3.org/2003/05/soap-encoding:itemType\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 49]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as sdlAttributePtr;
                php_zend_type_core::ptr_is_present(arrayType.is_null())
            } && php_zend_type_core::ptr_is_present((*arrayType).extraAttributes.is_null())
            && {
                ext = zend_hash_str_find_ptr(
                    (*arrayType).extraAttributes,
                    b"http://schemas.xmlsoap.org/wsdl/:itemType\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 42]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as sdlExtraAttributePtr;
                php_zend_type_core::ptr_is_present(ext.is_null())
            }
        {
            if php_zend_type_core::ptr_is_present((*ext).ns.is_null()) {
                enc = get_encoder(soap_globals.sdl, (*ext).ns, (*ext).val);
                get_type_str(xmlParam, (*ext).ns, (*ext).val, &raw mut array_type);
            } else {
                smart_str_appends(&raw mut array_type, (*ext).val);
            }
            arrayType = zend_hash_str_find_ptr(
                (*sdl_type).attributes,
                b"http://www.w3.org/2003/05/soap-encoding:arraySize\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 50]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as sdlAttributePtr;
            if php_zend_type_core::ptr_is_present(arrayType.is_null()) && php_zend_type_core::ptr_is_present((*arrayType).extraAttributes.is_null())
                && {
                    ext = zend_hash_str_find_ptr(
                        (*arrayType).extraAttributes,
                        b"http://schemas.xmlsoap.org/wsdl/:arraySize\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 43]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as sdlExtraAttributePtr;
                    php_zend_type_core::ptr_is_present(ext.is_null())
                }
            {
                dimension = calc_dimension_12((*ext).val);
                dims = get_position_12(dimension, (*ext).val);
                if *dims.offset(0 as ::core::ffi::c_int as isize)
                    == 0 as ::core::ffi::c_int
                {
                    *dims.offset(0 as ::core::ffi::c_int as isize) = i;
                }
                smart_str_append_long(
                    &raw mut array_size,
                    *dims.offset(0 as ::core::ffi::c_int as isize) as zend_long,
                );
                i = 1 as ::core::ffi::c_int;
                while i < dimension {
                    smart_str_appendc(
                        &raw mut array_size,
                        ',' as i32 as ::core::ffi::c_char,
                    );
                    smart_str_append_long(
                        &raw mut array_size,
                        *dims.offset(i as isize) as zend_long,
                    );
                    i += 1;
                }
            } else {
                dims = (if 0 != 0 {
                    if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 8 as usize
                    {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        )
                    } else {
                        _emalloc_huge(
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        )
                    }
                } else {
                    _emalloc(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                }) as *mut ::core::ffi::c_int;
                *dims = 0 as ::core::ffi::c_int;
                smart_str_append_long(&raw mut array_size, i as zend_long);
            }
        } else if php_zend_type_core::ptr_is_present(sdl_type.is_null()) && php_zend_type_core::ptr_is_present((*sdl_type).attributes.is_null())
            && {
                arrayType = zend_hash_str_find_ptr(
                    (*sdl_type).attributes,
                    b"http://www.w3.org/2003/05/soap-encoding:arraySize\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 50]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as sdlAttributePtr;
                php_zend_type_core::ptr_is_present(arrayType.is_null())
            } && php_zend_type_core::ptr_is_present((*arrayType).extraAttributes.is_null())
            && {
                ext = zend_hash_str_find_ptr(
                    (*arrayType).extraAttributes,
                    b"http://schemas.xmlsoap.org/wsdl/:arraySize\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 43]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as sdlExtraAttributePtr;
                php_zend_type_core::ptr_is_present(ext.is_null())
            }
        {
            dimension = calc_dimension_12((*ext).val);
            dims = get_position_12(dimension, (*ext).val);
            if *dims.offset(0 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int
            {
                *dims.offset(0 as ::core::ffi::c_int as isize) = i;
            }
            smart_str_append_long(
                &raw mut array_size,
                *dims.offset(0 as ::core::ffi::c_int as isize) as zend_long,
            );
            i = 1 as ::core::ffi::c_int;
            while i < dimension {
                smart_str_appendc(
                    &raw mut array_size,
                    ',' as i32 as ::core::ffi::c_char,
                );
                smart_str_append_long(
                    &raw mut array_size,
                    *dims.offset(i as isize) as zend_long,
                );
                i += 1;
            }
            if php_zend_type_core::ptr_is_present(sdl_type.is_null()) && php_zend_type_core::ptr_is_present((*sdl_type).elements.is_null())
                && zend_hash_num_elements((*sdl_type).elements) == 1 as uint32_t
                && {
                    zend_hash_internal_pointer_reset((*sdl_type).elements);
                    elementType = zend_hash_get_current_data_ptr_ex(
                        (*sdl_type).elements,
                        &raw mut (*(*sdl_type).elements).nInternalPointer,
                    ) as sdlTypePtr;
                    elementType != NULL_0 as sdlTypePtr
                } && php_zend_type_core::ptr_is_present((*elementType).encode.is_null())
                && !(*(*elementType).encode).details.type_str.is_null()
            {
                element_type = elementType;
                enc = (*elementType).encode;
                get_type_str(
                    xmlParam,
                    (*(*elementType).encode).details.ns,
                    (*(*elementType).encode).details.type_str,
                    &raw mut array_type,
                );
            } else {
                enc = get_array_type(xmlParam, data, &raw mut array_type);
            }
        } else if php_zend_type_core::ptr_is_present(sdl_type.is_null()) && php_zend_type_core::ptr_is_present((*sdl_type).elements.is_null())
            && zend_hash_num_elements((*sdl_type).elements) == 1 as uint32_t
            && {
                zend_hash_internal_pointer_reset((*sdl_type).elements);
                elementType = zend_hash_get_current_data_ptr_ex(
                    (*sdl_type).elements,
                    &raw mut (*(*sdl_type).elements).nInternalPointer,
                ) as sdlTypePtr;
                elementType != NULL_0 as sdlTypePtr
            } && php_zend_type_core::ptr_is_present((*elementType).encode.is_null())
            && !(*(*elementType).encode).details.type_str.is_null()
        {
            element_type = elementType;
            enc = (*elementType).encode;
            get_type_str(
                xmlParam,
                (*(*elementType).encode).details.ns,
                (*(*elementType).encode).details.type_str,
                &raw mut array_type,
            );
            smart_str_append_long(&raw mut array_size, i as zend_long);
            dims = _safe_emalloc(
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                dimension as size_t,
                0 as size_t,
            ) as *mut ::core::ffi::c_int;
            *dims.offset(0 as ::core::ffi::c_int as isize) = i;
        } else {
            enc = get_array_type(xmlParam, data, &raw mut array_type);
            smart_str_append_long(&raw mut array_size, i as zend_long);
            dims = _safe_emalloc(
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                dimension as size_t,
                0 as size_t,
            ) as *mut ::core::ffi::c_int;
            *dims.offset(0 as ::core::ffi::c_int as isize) = i;
        }
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            if soap_version == SOAP_1_1 {
                smart_str_0(&raw mut array_type);
                let mut is_xsd_any_type: bool = strcmp(
                    &raw mut (*array_type.s).val as *mut ::core::ffi::c_char,
                    b"xsd:anyType\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int;
                if is_xsd_any_type {
                    smart_str_free(&raw mut array_type);
                    smart_str_appendl(
                        &raw mut array_type,
                        b"xsd:ur-type\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                }
                smart_str_appendc(
                    &raw mut array_type,
                    '[' as i32 as ::core::ffi::c_char,
                );
                smart_str_append_smart_str(&raw mut array_type, &raw mut array_size);
                smart_str_appendc(
                    &raw mut array_type,
                    ']' as i32 as ::core::ffi::c_char,
                );
                smart_str_0(&raw mut array_type);
                set_ns_prop(
                    xmlParam,
                    SOAP_1_1_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                    b"arrayType\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut (*array_type.s).val as *mut ::core::ffi::c_char,
                );
            } else {
                let mut i_0: size_t = 0 as size_t;
                while i_0 < (*array_size.s).len {
                    if *(&raw mut (*array_size.s).val as *mut ::core::ffi::c_char)
                        .offset(i_0 as isize) as ::core::ffi::c_int == ',' as i32
                    {
                        *(&raw mut (*array_size.s).val as *mut ::core::ffi::c_char)
                            .offset(i_0 as isize) = ' ' as i32 as ::core::ffi::c_char;
                    }
                    i_0 = i_0.wrapping_add(1);
                }
                smart_str_0(&raw mut array_type);
                smart_str_0(&raw mut array_size);
                set_ns_prop(
                    xmlParam,
                    SOAP_1_2_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                    b"itemType\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut (*array_type.s).val as *mut ::core::ffi::c_char,
                );
                set_ns_prop(
                    xmlParam,
                    SOAP_1_2_ENC_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
                    b"arraySize\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut (*array_size.s).val as *mut ::core::ffi::c_char,
                );
            }
        }
        smart_str_free(&raw mut array_type);
        smart_str_free(&raw mut array_size);
        add_xml_array_elements(
            xmlParam,
            element_type,
            enc,
            if php_zend_type_core::ptr_is_present(enc.is_null()) {
                encode_add_ns(xmlParam, (*enc).details.ns)
            } else {
                ::core::ptr::null_mut::<xmlNs>()
            },
            dimension,
            dims,
            data,
            style,
        );
        _efree(dims as *mut ::core::ffi::c_void);
    }
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        if php_zend_type_core::flags_any_set(soap_globals.features, SOAP_USE_XSI_ARRAY_TYPE) {
            set_ns_and_type_ex(
                xmlParam,
                (if soap_version == SOAP_1_1 {
                    SOAP_1_1_ENC_NAMESPACE.as_ptr()
                } else {
                    SOAP_1_2_ENC_NAMESPACE.as_ptr()
                }) as *mut ::core::ffi::c_char,
                b"Array\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        } else {
            set_ns_and_type(xmlParam, type_0);
        }
    }
    zval_ptr_dtor(&raw mut array_copy);
    return xmlParam;
}
unsafe extern "C" fn get_soap_1_1_enc_attribute(
    mut props: xmlAttrPtr,
    mut name: *const ::core::ffi::c_char,
) -> xmlAttrPtr {
    return get_attribute_ex(props, name, SOAP_1_1_ENC_NAMESPACE.as_ptr());
}
unsafe extern "C" fn get_soap_1_2_enc_attribute(
    mut props: xmlAttrPtr,
    mut name: *const ::core::ffi::c_char,
) -> xmlAttrPtr {
    return get_attribute_ex(props, name, SOAP_1_2_ENC_NAMESPACE.as_ptr());
}
unsafe extern "C" fn get_soap_enc_attribute(
    mut props: xmlAttrPtr,
    mut name: *const ::core::ffi::c_char,
) -> xmlAttrPtr {
    let mut res: xmlAttrPtr = get_soap_1_1_enc_attribute(props, name);
    if php_zend_type_core::ptr_is_absent(res.is_null()) {
        res = get_soap_1_2_enc_attribute(props, name);
    }
    return res;
}
unsafe extern "C" fn to_zval_array(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
    let mut dimension: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut dims: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
    let mut pos: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut arrayType: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
    let mut ext: sdlExtraAttributePtr = ::core::ptr::null_mut::<_sdlExtraAttribute>();
    let mut elementType: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    (*ret).u1.type_info = IS_NULL as uint32_t;
    let mut null: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        return ret;
    }
    if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
        null = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"nil\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(null.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            return ret;
        }
    }
    if php_zend_type_core::ptr_is_present(data.is_null())
        && {
            attr = get_soap_enc_attribute(
                (*data).properties as xmlAttrPtr,
                b"arrayType\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(attr.is_null())
        } && php_zend_type_core::ptr_is_present((*attr).children.is_null()) && !(*(*attr).children).content.is_null()
    {
        let mut type_1: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        parse_namespace((*(*attr).children).content, &raw mut type_1, &raw mut ns);
        let mut type_dup: *mut ::core::ffi::c_char = _estrdup(type_1);
        nsptr = xmlSearchNs(
            (*attr).doc as xmlDocPtr,
            (*attr).parent as xmlNodePtr,
            ns as *mut xmlChar,
        );
        end = strrchr(type_dup, '[' as i32);
        if php_zend_type_core::ptr_is_present(end.is_null()) {
            *end = '\0' as i32 as ::core::ffi::c_char;
            dimension = calc_dimension(end.offset(1 as ::core::ffi::c_int as isize));
            dims = get_position(dimension, end.offset(1 as ::core::ffi::c_int as isize));
        }
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
            enc = get_encoder(
                soap_globals.sdl,
                (*nsptr).href as *mut ::core::ffi::c_char,
                type_dup,
            );
        }
        if php_zend_type_core::ptr_is_present(ns.is_null()) {
            _efree(ns as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(type_dup.is_null()) {
            _efree(type_dup as *mut ::core::ffi::c_void);
        }
    } else {
        attr = get_soap_enc_attribute(
            (*data).properties as xmlAttrPtr,
            b"itemType\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(attr.is_null()) && php_zend_type_core::ptr_is_present((*attr).children.is_null())
            && !(*(*attr).children).content.is_null()
        {
            let mut type_2: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let mut ns_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut nsptr_0: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
            parse_namespace((*(*attr).children).content, &raw mut type_2, &raw mut ns_0);
            nsptr_0 = xmlSearchNs(
                (*attr).doc as xmlDocPtr,
                (*attr).parent as xmlNodePtr,
                ns_0 as *mut xmlChar,
            );
            if php_zend_type_core::ptr_is_present(nsptr_0.is_null()) {
                enc = get_encoder(
                    soap_globals.sdl,
                    (*nsptr_0).href as *mut ::core::ffi::c_char,
                    type_2,
                );
            }
            if php_zend_type_core::ptr_is_present(ns_0.is_null()) {
                _efree(ns_0 as *mut ::core::ffi::c_void);
            }
            attr = get_soap_enc_attribute(
                (*data).properties as xmlAttrPtr,
                b"arraySize\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(attr.is_null()) && php_zend_type_core::ptr_is_present((*attr).children.is_null())
                && !(*(*attr).children).content.is_null()
            {
                dimension = calc_dimension_12(
                    (*(*attr).children).content as *mut ::core::ffi::c_char,
                );
                dims = get_position_12(
                    dimension,
                    (*(*attr).children).content as *mut ::core::ffi::c_char,
                );
            } else {
                dims = (if 0 != 0 {
                    if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 8 as usize
                    {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        )
                    } else {
                        _emalloc_huge(
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        )
                    }
                } else {
                    _emalloc(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                }) as *mut ::core::ffi::c_int;
                *dims = 0 as ::core::ffi::c_int;
            }
        } else {
            attr = get_soap_enc_attribute(
                (*data).properties as xmlAttrPtr,
                b"arraySize\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(attr.is_null()) && php_zend_type_core::ptr_is_present((*attr).children.is_null())
                && !(*(*attr).children).content.is_null()
            {
                dimension = calc_dimension_12(
                    (*(*attr).children).content as *mut ::core::ffi::c_char,
                );
                dims = get_position_12(
                    dimension,
                    (*(*attr).children).content as *mut ::core::ffi::c_char,
                );
            } else if php_zend_type_core::ptr_is_present((*type_0).sdl_type.is_null())
                && !(*(*type_0).sdl_type).attributes.is_null()
                && {
                    arrayType = zend_hash_str_find_ptr(
                        (*(*type_0).sdl_type).attributes,
                        b"http://schemas.xmlsoap.org/soap/encoding/:arrayType\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 52]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as sdlAttributePtr;
                    php_zend_type_core::ptr_is_present(arrayType.is_null())
                } && php_zend_type_core::ptr_is_present((*arrayType).extraAttributes.is_null())
                && {
                    ext = zend_hash_str_find_ptr(
                        (*arrayType).extraAttributes,
                        b"http://schemas.xmlsoap.org/wsdl/:arrayType\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 43]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as sdlExtraAttributePtr;
                    php_zend_type_core::ptr_is_present(ext.is_null())
                }
            {
                let mut type_3: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut end_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                type_3 = _estrdup((*ext).val);
                end_0 = strrchr(type_3, '[' as i32);
                if php_zend_type_core::ptr_is_present(end_0.is_null()) {
                    *end_0 = '\0' as i32 as ::core::ffi::c_char;
                }
                if php_zend_type_core::ptr_is_present((*ext).ns.is_null()) {
                    enc = get_encoder(soap_globals.sdl, (*ext).ns, type_3);
                }
                _efree(type_3 as *mut ::core::ffi::c_void);
                dims = (if 0 != 0 {
                    if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 8 as usize
                    {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        )
                    } else {
                        _emalloc_huge(
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        )
                    }
                } else {
                    _emalloc(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                }) as *mut ::core::ffi::c_int;
                *dims = 0 as ::core::ffi::c_int;
            } else if php_zend_type_core::ptr_is_present((*type_0).sdl_type.is_null())
                && !(*(*type_0).sdl_type).attributes.is_null()
                && {
                    arrayType = zend_hash_str_find_ptr(
                        (*(*type_0).sdl_type).attributes,
                        b"http://www.w3.org/2003/05/soap-encoding:itemType\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 49]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as sdlAttributePtr;
                    php_zend_type_core::ptr_is_present(arrayType.is_null())
                } && php_zend_type_core::ptr_is_present((*arrayType).extraAttributes.is_null())
                && {
                    ext = zend_hash_str_find_ptr(
                        (*arrayType).extraAttributes,
                        b"http://schemas.xmlsoap.org/wsdl/:itemType\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 42]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as sdlExtraAttributePtr;
                    php_zend_type_core::ptr_is_present(ext.is_null())
                }
            {
                if php_zend_type_core::ptr_is_present((*ext).ns.is_null()) {
                    enc = get_encoder(soap_globals.sdl, (*ext).ns, (*ext).val);
                }
                arrayType = zend_hash_str_find_ptr(
                    (*(*type_0).sdl_type).attributes,
                    b"http://www.w3.org/2003/05/soap-encoding:arraySize\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 50]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as sdlAttributePtr;
                if php_zend_type_core::ptr_is_present(arrayType.is_null()) && php_zend_type_core::ptr_is_present((*arrayType).extraAttributes.is_null())
                    && {
                        ext = zend_hash_str_find_ptr(
                            (*arrayType).extraAttributes,
                            b"http://schemas.xmlsoap.org/wsdl/:arraySize\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 43]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as sdlExtraAttributePtr;
                        php_zend_type_core::ptr_is_present(ext.is_null())
                    }
                {
                    dimension = calc_dimension_12((*ext).val);
                    dims = get_position_12(dimension, (*ext).val);
                } else {
                    dims = (if 0 != 0 {
                        if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 8 as usize
                        {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            )
                        } else {
                            _emalloc_huge(
                                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            )
                        }
                    } else {
                        _emalloc(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    }) as *mut ::core::ffi::c_int;
                    *dims = 0 as ::core::ffi::c_int;
                }
            } else if php_zend_type_core::ptr_is_present((*type_0).sdl_type.is_null())
                && !(*(*type_0).sdl_type).attributes.is_null()
                && {
                    arrayType = zend_hash_str_find_ptr(
                        (*(*type_0).sdl_type).attributes,
                        b"http://www.w3.org/2003/05/soap-encoding:arraySize\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 50]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as sdlAttributePtr;
                    php_zend_type_core::ptr_is_present(arrayType.is_null())
                } && php_zend_type_core::ptr_is_present((*arrayType).extraAttributes.is_null())
                && {
                    ext = zend_hash_str_find_ptr(
                        (*arrayType).extraAttributes,
                        b"http://schemas.xmlsoap.org/wsdl/:arraySize\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 43]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as sdlExtraAttributePtr;
                    php_zend_type_core::ptr_is_present(ext.is_null())
                }
            {
                dimension = calc_dimension_12((*ext).val);
                dims = get_position_12(dimension, (*ext).val);
                if php_zend_type_core::ptr_is_present((*type_0).sdl_type.is_null())
                    && !(*(*type_0).sdl_type).elements.is_null()
                    && zend_hash_num_elements((*(*type_0).sdl_type).elements)
                        == 1 as uint32_t
                    && {
                        zend_hash_internal_pointer_reset((*(*type_0).sdl_type).elements);
                        elementType = zend_hash_get_current_data_ptr_ex(
                            (*(*type_0).sdl_type).elements,
                            &raw mut (*(*(*type_0).sdl_type).elements).nInternalPointer,
                        ) as sdlTypePtr;
                        elementType != NULL_0 as sdlTypePtr
                    } && php_zend_type_core::ptr_is_present((*elementType).encode.is_null())
                {
                    enc = (*elementType).encode;
                }
            } else if php_zend_type_core::ptr_is_present((*type_0).sdl_type.is_null())
                && !(*(*type_0).sdl_type).elements.is_null()
                && zend_hash_num_elements((*(*type_0).sdl_type).elements)
                    == 1 as uint32_t
                && {
                    zend_hash_internal_pointer_reset((*(*type_0).sdl_type).elements);
                    elementType = zend_hash_get_current_data_ptr_ex(
                        (*(*type_0).sdl_type).elements,
                        &raw mut (*(*(*type_0).sdl_type).elements).nInternalPointer,
                    ) as sdlTypePtr;
                    elementType != NULL_0 as sdlTypePtr
                } && php_zend_type_core::ptr_is_present((*elementType).encode.is_null())
            {
                enc = (*elementType).encode;
            }
        }
    }
    if php_zend_type_core::ptr_is_absent(dims.is_null()) {
        dimension = 1 as ::core::ffi::c_int;
        dims = (if 0 != 0 {
            if ::core::mem::size_of::<::core::ffi::c_int>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 16 as usize
            {
                _emalloc_16()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 24 as usize
            {
                _emalloc_24()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 32 as usize
            {
                _emalloc_32()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 40 as usize
            {
                _emalloc_40()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 48 as usize
            {
                _emalloc_48()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 56 as usize
            {
                _emalloc_56()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 64 as usize
            {
                _emalloc_64()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 80 as usize
            {
                _emalloc_80()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 96 as usize
            {
                _emalloc_96()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<::core::ffi::c_int>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
        }) as *mut ::core::ffi::c_int;
        *dims = 0 as ::core::ffi::c_int;
    }
    pos = _safe_emalloc(
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        dimension as size_t,
        0 as size_t,
    ) as *mut ::core::ffi::c_int;
    memset(
        pos as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(dimension as size_t),
    );
    if php_zend_type_core::ptr_is_present(data.is_null())
        && {
            attr = get_soap_enc_attribute(
                (*data).properties as xmlAttrPtr,
                b"offset\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_zend_type_core::ptr_is_present(attr.is_null())
        } && php_zend_type_core::ptr_is_present((*attr).children.is_null()) && !(*(*attr).children).content.is_null()
    {
        let mut tmp: *mut ::core::ffi::c_char = strrchr(
            (*(*attr).children).content as *mut ::core::ffi::c_char,
            '[' as i32,
        );
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            tmp = (*(*attr).children).content as *mut ::core::ffi::c_char;
        }
        get_position_ex(dimension, tmp, &raw mut pos);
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
    let mut __z: *mut zval = ret;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    trav = (*data).children as xmlNodePtr;
    's_476: while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if (*trav).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut i: ::core::ffi::c_int = 0;
            let mut tmpVal: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut ar: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut position: xmlAttrPtr = get_soap_enc_attribute(
                (*trav).properties as xmlAttrPtr,
                b"position\0" as *const u8 as *const ::core::ffi::c_char,
            );
            tmpVal.u1.type_info = IS_NULL as uint32_t;
            master_to_zval(&raw mut tmpVal, enc, trav);
            if php_zend_type_core::ptr_is_present(position.is_null()) && php_zend_type_core::ptr_is_present((*position).children.is_null())
                && !(*(*position).children).content.is_null()
            {
                let mut tmp_0: *mut ::core::ffi::c_char = strrchr(
                    (*(*position).children).content as *mut ::core::ffi::c_char,
                    '[' as i32,
                );
                if php_zend_type_core::ptr_is_absent(tmp_0.is_null()) {
                    tmp_0 = (*(*position).children).content as *mut ::core::ffi::c_char;
                }
                get_position_ex(dimension, tmp_0, &raw mut pos);
            }
            i = 0 as ::core::ffi::c_int;
            ar = ret;
            while i < dimension - 1 as ::core::ffi::c_int {
                let mut ar2: *mut zval = ::core::ptr::null_mut::<zval>();
                ar2 = zend_hash_index_find(
                    (*ar).value.arr,
                    *pos.offset(i as isize) as zend_ulong,
                ) as *mut zval;
                if php_zend_type_core::ptr_is_present(ar2.is_null()) {
                    ar = ar2;
                } else {
                    let mut tmpAr: zval = _zval_struct {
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
                    let mut __z_0: *mut zval = &raw mut tmpAr;
                    (*__z_0).value.arr = __arr_0 as *mut zend_array;
                    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                    ar = zend_hash_index_update(
                        (*ar).value.arr as *mut HashTable,
                        *pos.offset(i as isize) as zend_ulong,
                        &raw mut tmpAr,
                    ) as *mut zval;
                }
                i += 1;
                if !((executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                {
                    continue;
                }
                zval_ptr_dtor(ret as *mut zval);
                (*ret).u1.type_info = IS_NULL as uint32_t;
                break 's_476;
            }
            zend_hash_index_update(
                (*ar).value.arr as *mut HashTable,
                *pos.offset(i as isize) as zend_ulong,
                &raw mut tmpVal,
            );
            i = dimension;
            while i > 0 as ::core::ffi::c_int {
                i -= 1;
                if *pos.offset(i as isize) == INT_MAX {
                    _efree(dims as *mut ::core::ffi::c_void);
                    _efree(pos as *mut ::core::ffi::c_void);
                    zval_ptr_dtor(ret as *mut zval);
                    (*ret).u1.type_info = IS_UNDEF as uint32_t;
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Encoding: array index out of range\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                let ref mut fresh2 = *pos.offset(i as isize);
                *fresh2 += 1;
                if *pos.offset(i as isize) < *dims.offset(i as isize) {
                    break;
                }
                if i > 0 as ::core::ffi::c_int {
                    *pos.offset(i as isize) = 0 as ::core::ffi::c_int;
                }
            }
        }
        trav = (*trav).next as xmlNodePtr;
    }
    _efree(dims as *mut ::core::ffi::c_void);
    _efree(pos as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn to_xml_map(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut temp_data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut key_val: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut int_val: zend_ulong = 0;
    let mut xmlParam: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut xparam: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut item: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut key: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    xmlParam = xmlNewDocNode(
        (*parent).doc as xmlDocPtr,
        ::core::ptr::null_mut::<xmlNs>(),
        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(parent, xmlParam);
    if php_zend_type_core::ptr_is_absent(data.is_null()) || zval_get_type(data) as ::core::ffi::c_int == IS_NULL {
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_xsi_nil(xmlParam);
        }
        return xmlParam;
    }
    if zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY {
        if (zval_gc_flags((*(*data).value.counted).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_value_error(
                b"Recursive array cannot be encoded\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<xmlNode>();
        }
        if php_zend_type_core::flags_are_clear(zval_gc_flags((*(*data).value.arr).gc.u.type_info), GC_IMMUTABLE as uint32_t)
        {
            (*(*data).value.arr).gc.u.type_info
                |= (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
        }
        let mut __ht: *const HashTable = (*data).value.arr;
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
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t).wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 1 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                int_val = __h;
                key_val = __key;
                temp_data = _z;
                item = xmlNewDocNode(
                    (*parent).doc as xmlDocPtr,
                    ::core::ptr::null_mut::<xmlNs>(),
                    b"item\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                    ::core::ptr::null::<xmlChar>(),
                );
                xmlAddChild(xmlParam, item);
                key = xmlNewDocNode(
                    (*parent).doc as xmlDocPtr,
                    ::core::ptr::null_mut::<xmlNs>(),
                    b"key\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                    ::core::ptr::null::<xmlChar>(),
                );
                xmlAddChild(item, key);
                if php_zend_type_core::ptr_is_present(key_val.is_null()) {
                    if style == SOAP_ENCODED as ::core::ffi::c_int {
                        set_xsi_type(
                            key,
                            b"xsd:string\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                        );
                    }
                    xmlNodeSetContent(
                        key,
                        &raw mut (*key_val).val as *mut ::core::ffi::c_char
                            as *mut xmlChar,
                    );
                } else {
                    let mut tmp: smart_str = smart_str {
                        s: ::core::ptr::null_mut::<zend_string>(),
                        a: 0,
                    };
                    smart_str_append_long(&raw mut tmp, int_val as zend_long);
                    smart_str_0(&raw mut tmp);
                    if style == SOAP_ENCODED as ::core::ffi::c_int {
                        set_xsi_type(
                            key,
                            b"xsd:int\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                        );
                    }
                    xmlNodeSetContentLen(
                        key,
                        &raw mut (*tmp.s).val as *mut ::core::ffi::c_char
                            as *mut xmlChar,
                        (*tmp.s).len as ::core::ffi::c_int,
                    );
                    smart_str_free(&raw mut tmp);
                }
                if (zval_get_type(temp_data) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    temp_data = &raw mut (*(*temp_data).value.ref_0).val as *mut zval;
                }
                xparam = master_to_xml(
                    get_conversion(zval_get_type(temp_data) as ::core::ffi::c_int),
                    temp_data,
                    style,
                    item,
                );
                xmlNodeSetName(
                    xparam,
                    b"value\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                );
            }
            _count = _count.wrapping_sub(1);
        }
        if php_zend_type_core::flags_are_clear(zval_gc_flags((*(*data).value.arr).gc.u.type_info), GC_IMMUTABLE as uint32_t)
        {
            (*(*data).value.arr).gc.u.type_info
                &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
        }
    }
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        set_ns_and_type(xmlParam, type_0);
    }
    return xmlParam;
}
unsafe extern "C" fn to_zval_map(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    let mut key: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut item: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut xmlKey: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut xmlValue: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    (*ret).u1.type_info = IS_NULL as uint32_t;
    let mut null: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        (*ret).u1.type_info = IS_NULL as uint32_t;
        return ret;
    }
    if php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
        null = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"nil\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(null.is_null()) {
            (*ret).u1.type_info = IS_NULL as uint32_t;
            return ret;
        }
    }
    if php_zend_type_core::ptr_is_present(data.is_null()) && php_zend_type_core::ptr_is_present((*data).children.is_null()) {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = ret;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        trav = (*data).children as xmlNodePtr;
        trav = (*data).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(trav.is_null()) {
            if !(b"item\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
                item = get_node_ex(
                    trav,
                    b"item\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
            } else {
                item = trav;
            }
            if php_zend_type_core::ptr_is_present(item.is_null()) {
                trav = item;
                xmlKey = get_node_ex(
                    (*item).children as xmlNodePtr,
                    b"key\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_absent(xmlKey.is_null()) {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Encoding: Can't decode apache map, missing key\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                xmlValue = get_node_ex(
                    (*item).children as xmlNodePtr,
                    b"value\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_absent(xmlValue.is_null()) {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Encoding: Can't decode apache map, missing value\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                key.u1.type_info = IS_NULL as uint32_t;
                master_to_zval(&raw mut key, ::core::ptr::null_mut::<_encode>(), xmlKey);
                value.u1.type_info = IS_NULL as uint32_t;
                master_to_zval(
                    &raw mut value,
                    ::core::ptr::null_mut::<_encode>(),
                    xmlValue,
                );
                if zval_get_type(&raw mut key) as ::core::ffi::c_int == IS_STRING {
                    zend_symtable_update(
                        (*ret).value.arr as *mut HashTable,
                        key.value.str_0 as *mut zend_string,
                        &raw mut value,
                    );
                } else if zval_get_type(&raw mut key) as ::core::ffi::c_int == IS_LONG {
                    zend_hash_index_update(
                        (*ret).value.arr as *mut HashTable,
                        key.value.lval as zend_ulong,
                        &raw mut value,
                    );
                } else {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Encoding: Can't decode apache map, only Strings or Longs are allowed as keys\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                zval_ptr_dtor(&raw mut key);
            }
            trav = (*trav).next as xmlNodePtr;
            if php_zend_type_core::ptr_is_absent(trav.is_null()) {
                break;
            }
        }
    } else {
        (*ret).u1.type_info = IS_NULL as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn guess_xml_convert(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if php_zend_type_core::ptr_is_present(data.is_null()) {
        enc = get_conversion(zval_get_type(data) as ::core::ffi::c_int);
    } else {
        enc = get_conversion(IS_NULL);
    }
    ret = master_to_xml_int(enc, data, style, parent, 0 as ::core::ffi::c_int);
    return ret;
}
unsafe extern "C" fn guess_zval_convert(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
    let mut tmpattr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut type_name: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    data = check_and_resolve_href(data);
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        enc = get_conversion(IS_NULL);
    } else if php_zend_type_core::ptr_is_present((*data).properties.is_null())
        && !get_attribute_ex(
                (*data).properties as xmlAttrPtr,
                b"nil\0" as *const u8 as *const ::core::ffi::c_char,
                XSI_NAMESPACE.as_ptr(),
            )
            .is_null()
    {
        enc = get_conversion(IS_NULL);
    } else {
        tmpattr = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"type\0" as *const u8 as *const ::core::ffi::c_char,
            XSI_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(tmpattr.is_null()) {
            type_name = (*(*tmpattr).children).content;
            enc = get_encoder_from_prefix(
                soap_globals.sdl,
                data,
                (*(*tmpattr).children).content,
            );
            if php_zend_type_core::ptr_is_present(enc.is_null()) && type_0 == &raw mut (*enc).details {
                enc = ::core::ptr::null_mut::<_encode>();
            }
            if php_zend_type_core::ptr_is_present(enc.is_null()) {
                let mut tmp: encodePtr = enc;
                while php_zend_type_core::ptr_is_present(tmp.is_null()) && php_zend_type_core::ptr_is_present((*tmp).details.sdl_type.is_null())
                    && (*(*tmp).details.sdl_type).kind as ::core::ffi::c_uint
                        != XSD_TYPEKIND_COMPLEX as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                {
                    if enc == (*(*tmp).details.sdl_type).encode
                        || tmp == (*(*tmp).details.sdl_type).encode
                    {
                        enc = ::core::ptr::null_mut::<_encode>();
                        break;
                    } else {
                        tmp = (*(*tmp).details.sdl_type).encode;
                    }
                }
            }
        }
        if php_zend_type_core::ptr_is_absent(enc.is_null()) {
            let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
            if !get_soap_enc_attribute(
                    (*data).properties as xmlAttrPtr,
                    b"arrayType\0" as *const u8 as *const ::core::ffi::c_char,
                )
                .is_null()
                || !get_soap_enc_attribute(
                        (*data).properties as xmlAttrPtr,
                        b"itemType\0" as *const u8 as *const ::core::ffi::c_char,
                    )
                    .is_null()
                || !get_soap_enc_attribute(
                        (*data).properties as xmlAttrPtr,
                        b"arraySize\0" as *const u8 as *const ::core::ffi::c_char,
                    )
                    .is_null()
            {
                enc = get_conversion(SOAP_ENC_ARRAY);
            } else {
                enc = get_conversion(XSD_STRING);
                trav = (*data).children as xmlNodePtr;
                while php_zend_type_core::ptr_is_present(trav.is_null()) {
                    if (*trav).type_0 as ::core::ffi::c_uint
                        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        enc = get_conversion(SOAP_ENC_OBJECT);
                        break;
                    } else {
                        trav = (*trav).next as xmlNodePtr;
                    }
                }
            }
        }
    }
    master_to_zval_int(ret, enc, data);
    if php_zend_type_core::ptr_is_present(soap_globals.sdl.is_null()) && php_zend_type_core::ptr_is_present(type_name.is_null())
        && php_zend_type_core::ptr_is_present((*enc).details.sdl_type.is_null())
    {
        let mut soapvar: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut cptype: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        object_init_ex(&raw mut soapvar, soap_var_class_entry);
        let mut __z: *mut zval = php_soap_deref(
            (&raw mut (*soapvar.value.obj).properties_table as *mut zval)
                .offset(0 as ::core::ffi::c_int as isize) as *mut zval,
        );
        (*__z).value.lval = (*enc).details.type_0 as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        let mut _z1: *mut zval = php_soap_deref(
            (&raw mut (*soapvar.value.obj).properties_table as *mut zval)
                .offset(1 as ::core::ffi::c_int as isize) as *mut zval,
        );
        let mut _z2: *const zval = ret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info as uint32_t;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t as uint32_t;
        parse_namespace(type_name, &raw mut cptype, &raw mut ns);
        nsptr = xmlSearchNs((*data).doc as xmlDocPtr, data, ns as *mut xmlChar);
        let mut _s: *const ::core::ffi::c_char = cptype;
        let mut __z_0: *mut zval = php_soap_deref(
            (&raw mut (*soapvar.value.obj).properties_table as *mut zval)
                .offset(2 as ::core::ffi::c_int as isize) as *mut zval,
        );
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
            let mut _s_0: *const ::core::ffi::c_char = (*nsptr).href
                as *mut ::core::ffi::c_char;
            let mut __z_1: *mut zval = php_soap_deref(
                (&raw mut (*soapvar.value.obj).properties_table as *mut zval)
                    .offset(3 as ::core::ffi::c_int as isize) as *mut zval,
            );
            let mut __s_0: *mut zend_string = zend_string_init(
                _s_0,
                strlen(_s_0),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_1).value.str_0 = __s_0 as *mut zend_string;
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        }
        if php_zend_type_core::ptr_is_present(ns.is_null()) {
            _efree(ns as *mut ::core::ffi::c_void);
        }
        let mut _z1_0: *mut zval = ret;
        let mut _z2_0: *const zval = &raw mut soapvar;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info as uint32_t;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0 as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn to_xml_datetime_ex(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut format: *mut ::core::ffi::c_char,
    mut ext_date_format: *const ::core::ffi::c_char,
    mut ext_date_format_len: size_t,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut ta: *mut tm = ::core::ptr::null_mut::<tm>();
    let mut tmbuf: tm = tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut timestamp: time_t = 0;
    let mut max_reallocs: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
    let mut buf_len: size_t = 64 as size_t;
    let mut real_len: size_t = 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tzbuf: [::core::ffi::c_char; 8] = [0; 8];
    let mut xmlParam: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    xmlParam = xmlNewDocNode(
        (*parent).doc as xmlDocPtr,
        ::core::ptr::null_mut::<xmlNs>(),
        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(parent, xmlParam);
    if php_zend_type_core::ptr_is_absent(data.is_null()) || zval_get_type(data) as ::core::ffi::c_int == IS_NULL {
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_xsi_nil(xmlParam);
        }
        return xmlParam;
    }
    if zval_get_type(data) as ::core::ffi::c_int == IS_LONG {
        timestamp = (*data).value.lval as time_t;
        ta = localtime_r(&raw mut timestamp, &raw mut tmbuf);
        if php_zend_type_core::ptr_is_absent(ta.is_null()) {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Invalid timestamp %ld\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*data).value.lval,
            );
        }
        buf = (if 0 != 0 {
            if buf_len <= 8 as size_t {
                _emalloc_8()
            } else if buf_len <= 16 as size_t {
                _emalloc_16()
            } else if buf_len <= 24 as size_t {
                _emalloc_24()
            } else if buf_len <= 32 as size_t {
                _emalloc_32()
            } else if buf_len <= 40 as size_t {
                _emalloc_40()
            } else if buf_len <= 48 as size_t {
                _emalloc_48()
            } else if buf_len <= 56 as size_t {
                _emalloc_56()
            } else if buf_len <= 64 as size_t {
                _emalloc_64()
            } else if buf_len <= 80 as size_t {
                _emalloc_80()
            } else if buf_len <= 96 as size_t {
                _emalloc_96()
            } else if buf_len <= 112 as size_t {
                _emalloc_112()
            } else if buf_len <= 128 as size_t {
                _emalloc_128()
            } else if buf_len <= 160 as size_t {
                _emalloc_160()
            } else if buf_len <= 192 as size_t {
                _emalloc_192()
            } else if buf_len <= 224 as size_t {
                _emalloc_224()
            } else if buf_len <= 256 as size_t {
                _emalloc_256()
            } else if buf_len <= 320 as size_t {
                _emalloc_320()
            } else if buf_len <= 384 as size_t {
                _emalloc_384()
            } else if buf_len <= 448 as size_t {
                _emalloc_448()
            } else if buf_len <= 512 as size_t {
                _emalloc_512()
            } else if buf_len <= 640 as size_t {
                _emalloc_640()
            } else if buf_len <= 768 as size_t {
                _emalloc_768()
            } else if buf_len <= 896 as size_t {
                _emalloc_896()
            } else if buf_len <= 1024 as size_t {
                _emalloc_1024()
            } else if buf_len <= 1280 as size_t {
                _emalloc_1280()
            } else if buf_len <= 1536 as size_t {
                _emalloc_1536()
            } else if buf_len <= 1792 as size_t {
                _emalloc_1792()
            } else if buf_len <= 2048 as size_t {
                _emalloc_2048()
            } else if buf_len <= 2560 as size_t {
                _emalloc_2560()
            } else if buf_len <= 3072 as size_t {
                _emalloc_3072()
            } else if buf_len <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(buf_len)
            } else {
                _emalloc_huge(buf_len)
            }
        } else {
            _emalloc(buf_len)
        }) as *mut ::core::ffi::c_char;
        loop {
            real_len = strftime(buf, buf_len, format, ta);
            if !(real_len == buf_len || php_zend_type_core::value_is_zero(real_len)) {
                break;
            }
            buf_len = buf_len.wrapping_mul(2 as size_t);
            buf = _erealloc(buf as *mut ::core::ffi::c_void, buf_len)
                as *mut ::core::ffi::c_char;
            max_reallocs -= 1;
            if php_zend_type_core::value_is_zero(max_reallocs) {
                break;
            }
        }
        ap_php_snprintf(
            &raw mut tzbuf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
            b"%c%02ld:%02ld\0" as *const u8 as *const ::core::ffi::c_char,
            if (*ta).tm_gmtoff < 0 as ::core::ffi::c_long {
                '-' as i32
            } else {
                '+' as i32
            },
            labs((*ta).tm_gmtoff / 3600 as ::core::ffi::c_long),
            labs(
                (*ta).tm_gmtoff % 3600 as ::core::ffi::c_long / 60 as ::core::ffi::c_long,
            ),
        );
        if strcmp(
            &raw mut tzbuf as *mut ::core::ffi::c_char,
            b"+00:00\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            strcpy(
                &raw mut tzbuf as *mut ::core::ffi::c_char,
                b"Z\0" as *const u8 as *const ::core::ffi::c_char,
            );
            real_len = real_len.wrapping_add(1);
        } else {
            real_len = real_len.wrapping_add(6 as size_t);
        }
        if real_len >= buf_len {
            buf = _erealloc(
                buf as *mut ::core::ffi::c_void,
                real_len.wrapping_add(1 as size_t),
            ) as *mut ::core::ffi::c_char;
        }
        strcat(buf, &raw mut tzbuf as *mut ::core::ffi::c_char);
        xmlNodeSetContent(xmlParam, buf as *mut xmlChar);
        _efree(buf as *mut ::core::ffi::c_void);
    } else if zval_get_type(data) as ::core::ffi::c_int == IS_STRING {
        xmlNodeSetContentLen(
            xmlParam,
            &raw mut (*(*data).value.str_0).val as *mut ::core::ffi::c_char
                as *mut xmlChar,
            (*(*data).value.str_0).len as ::core::ffi::c_int,
        );
    } else if zval_get_type(data) as ::core::ffi::c_int == IS_OBJECT {
        if instanceof_function_slow(
            (*(*data).value.obj).ce,
            php_date_get_interface_ce(),
        ) {
            let mut date_obj: *mut php_date_obj = php_date_obj_from_obj(
                (*data).value.obj as *mut zend_object,
            );
            let mut formatted_date_string: *mut zend_string = php_format_date_obj(
                ext_date_format,
                ext_date_format_len,
                date_obj,
            );
            if php_zend_type_core::ptr_is_present(formatted_date_string.is_null()) {
                xmlNodeSetContentLen(
                    xmlParam,
                    &raw mut (*formatted_date_string).val as *mut ::core::ffi::c_char
                        as *mut xmlChar,
                    (*formatted_date_string).len as ::core::ffi::c_int,
                );
                zend_string_release_ex(
                    formatted_date_string as *mut zend_string,
                    false_0 != 0,
                );
            } else {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Encoding: Invalid DateTimeInterface\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
    }
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        set_ns_and_type(xmlParam, type_0);
    }
    return xmlParam;
}
unsafe extern "C" fn to_xml_duration(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return to_xml_string(type_0, data, style, parent);
}
unsafe extern "C" fn to_xml_datetime(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return to_xml_datetime_ex(
        type_0,
        data,
        b"%Y-%m-%dT%H:%M:%S\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"Y-m-d\\TH:i:s.up\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Y-m-d\\TH:i:s.up\0" as *const u8 as *const ::core::ffi::c_char),
        style,
        parent,
    );
}
unsafe extern "C" fn to_xml_time(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return to_xml_datetime_ex(
        type_0,
        data,
        b"%H:%M:%S\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"H:i:s.up\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"H:i:s.up\0" as *const u8 as *const ::core::ffi::c_char),
        style,
        parent,
    );
}
unsafe extern "C" fn to_xml_date(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return to_xml_datetime_ex(
        type_0,
        data,
        b"%Y-%m-%d\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"Y-m-dp\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Y-m-dp\0" as *const u8 as *const ::core::ffi::c_char),
        style,
        parent,
    );
}
unsafe extern "C" fn to_xml_gyearmonth(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return to_xml_datetime_ex(
        type_0,
        data,
        b"%Y-%m\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"Y-mp\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Y-mp\0" as *const u8 as *const ::core::ffi::c_char),
        style,
        parent,
    );
}
unsafe extern "C" fn to_xml_gyear(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return to_xml_datetime_ex(
        type_0,
        data,
        b"%Y\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"Yp\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Yp\0" as *const u8 as *const ::core::ffi::c_char),
        style,
        parent,
    );
}
unsafe extern "C" fn to_xml_gmonthday(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return to_xml_datetime_ex(
        type_0,
        data,
        b"--%m-%d\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"--m-dp\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"--m-dp\0" as *const u8 as *const ::core::ffi::c_char),
        style,
        parent,
    );
}
unsafe extern "C" fn to_xml_gday(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return to_xml_datetime_ex(
        type_0,
        data,
        b"---%d\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"---dp\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"---dp\0" as *const u8 as *const ::core::ffi::c_char),
        style,
        parent,
    );
}
unsafe extern "C" fn to_xml_gmonth(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return to_xml_datetime_ex(
        type_0,
        data,
        b"--%m--\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"--m--p\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"--m--p\0" as *const u8 as *const ::core::ffi::c_char),
        style,
        parent,
    );
}
unsafe extern "C" fn to_zval_list(
    mut ret: *mut zval,
    mut enc: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    return to_zval_stringc(ret, enc, data);
}
unsafe extern "C" fn to_xml_list(
    mut enc: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut list_enc: encodePtr = ::core::ptr::null_mut::<_encode>();
    if php_zend_type_core::ptr_is_present((*enc).sdl_type.is_null())
        && (*(*enc).sdl_type).kind as ::core::ffi::c_uint
            == XSD_TYPEKIND_LIST as ::core::ffi::c_int as ::core::ffi::c_uint
        && !(*(*enc).sdl_type).elements.is_null()
    {
        let mut type_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut __ht: *const HashTable = (*(*enc).sdl_type).elements;
        let mut _count: uint32_t = (*__ht).nNumUsed as uint32_t;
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
            if (php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            } else {
                type_0 = (*_z).value.ptr as sdlTypePtr;
                list_enc = (*type_0).encode;
                break;
            }
        }
    }
    ret = xmlNewDocNode(
        (*parent).doc as xmlDocPtr,
        ::core::ptr::null_mut::<xmlNs>(),
        b"BOGUS\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        ::core::ptr::null::<xmlChar>(),
    );
    xmlAddChild(parent, ret);
    if php_zend_type_core::ptr_is_absent(data.is_null()) || zval_get_type(data) as ::core::ffi::c_int == IS_NULL {
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_xsi_nil(ret);
        }
        return ret;
    }
    let mut ref_map: *mut *mut HashTable = &raw mut soap_globals.ref_map;
    let mut old_ref_map: *mut HashTable = *ref_map;
    *ref_map = ::core::ptr::null_mut::<HashTable>();
    if zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY {
        let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut list: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        let mut ht: *mut HashTable = (*data).value.arr as *mut HashTable;
        let mut __ht_0: *const HashTable = ht;
        let mut _count_0: uint32_t = (*__ht_0).nNumUsed as uint32_t;
        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count_0) {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                tmp = _z_0;
                let mut dummy: xmlNodePtr = master_to_xml(
                    list_enc,
                    tmp,
                    SOAP_LITERAL as ::core::ffi::c_int,
                    ret,
                );
                if php_zend_type_core::ptr_is_present(dummy.is_null()) && php_zend_type_core::ptr_is_present((*dummy).children.is_null())
                    && !(*(*dummy).children).content.is_null()
                {
                    if php_zend_type_core::ptr_is_present(list.s.is_null()) && php_zend_type_core::value_is_nonzero((*list.s).len) {
                        smart_str_appendc(
                            &raw mut list,
                            ' ' as i32 as ::core::ffi::c_char,
                        );
                    }
                    smart_str_appends(
                        &raw mut list,
                        (*(*dummy).children).content as *mut ::core::ffi::c_char,
                    );
                } else {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Encoding: Violation of encoding rules\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                xmlUnlinkNode(dummy);
                xmlFreeNode(dummy);
            }
            _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize)
                as *mut zval;
            _count_0 = _count_0.wrapping_sub(1);
        }
        smart_str_0(&raw mut list);
        if php_zend_type_core::ptr_is_present(list.s.is_null()) {
            xmlNodeSetContentLen(
                ret,
                &raw mut (*list.s).val as *mut ::core::ffi::c_char as *mut xmlChar,
                (*list.s).len as ::core::ffi::c_int,
            );
        } else {
            xmlNodeSetContentLen(
                ret,
                b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                0 as ::core::ffi::c_int,
            );
        }
        smart_str_free(&raw mut list);
    } else {
        let mut tmp_0: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut start: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut next: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut list_0: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        if zval_get_type(data) as ::core::ffi::c_int != IS_STRING {
            let mut __z: *mut zval = &raw mut tmp_0;
            let mut __s: *mut zend_string = get_serialization_string_from_zval(data);
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
            data = &raw mut tmp_0;
        }
        str = _estrndup(
            &raw mut (*(*data).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*data).value.str_0).len,
        );
        whiteSpace_collapse(str as *mut xmlChar);
        start = str;
        while php_zend_type_core::ptr_is_present(start.is_null()) && *start as ::core::ffi::c_int != '\0' as i32 {
            let mut dummy_0: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
            let mut dummy_zval: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            next = strchr(start, ' ' as i32);
            if php_zend_type_core::ptr_is_present(next.is_null()) {
                *next = '\0' as i32 as ::core::ffi::c_char;
                next = next.offset(1);
            }
            let mut _s: *const ::core::ffi::c_char = start;
            let mut __z_0: *mut zval = &raw mut dummy_zval;
            let mut __s_0: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            dummy_0 = master_to_xml(
                list_enc,
                &raw mut dummy_zval,
                SOAP_LITERAL as ::core::ffi::c_int,
                ret,
            );
            zval_ptr_dtor(&raw mut dummy_zval);
            if php_zend_type_core::ptr_is_present(dummy_0.is_null()) && php_zend_type_core::ptr_is_present((*dummy_0).children.is_null())
                && !(*(*dummy_0).children).content.is_null()
            {
                if php_zend_type_core::ptr_is_present(list_0.s.is_null()) && php_zend_type_core::value_is_nonzero((*list_0.s).len) {
                    smart_str_appendc(
                        &raw mut list_0,
                        ' ' as i32 as ::core::ffi::c_char,
                    );
                }
                smart_str_appends(
                    &raw mut list_0,
                    (*(*dummy_0).children).content as *mut ::core::ffi::c_char,
                );
            } else {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Encoding: Violation of encoding rules\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            xmlUnlinkNode(dummy_0);
            xmlFreeNode(dummy_0);
            start = next;
        }
        smart_str_0(&raw mut list_0);
        if php_zend_type_core::ptr_is_present(list_0.s.is_null()) {
            xmlNodeSetContentLen(
                ret,
                &raw mut (*list_0.s).val as *mut ::core::ffi::c_char as *mut xmlChar,
                (*list_0.s).len as ::core::ffi::c_int,
            );
        } else {
            xmlNodeSetContentLen(
                ret,
                b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
                0 as ::core::ffi::c_int,
            );
        }
        smart_str_free(&raw mut list_0);
        _efree(str as *mut ::core::ffi::c_void);
        if data == &raw mut tmp_0 {
            zval_ptr_dtor_str(&raw mut tmp_0);
        }
    }
    *ref_map = old_ref_map;
    return ret;
}
unsafe extern "C" fn to_xml_list1(
    mut enc: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return to_xml_list(enc, data, style, parent);
}
unsafe extern "C" fn to_zval_union(
    mut ret: *mut zval,
    mut enc: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    return to_zval_list(ret, enc, data);
}
unsafe extern "C" fn to_xml_union(
    mut enc: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    return to_xml_list(enc, data, style, parent);
}
unsafe extern "C" fn to_zval_any(
    mut ret: *mut zval,
    mut type_0: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    let mut buf: xmlBufferPtr = ::core::ptr::null_mut::<xmlBuffer>();
    if php_zend_type_core::ptr_is_present(soap_globals.sdl.is_null()) && php_zend_type_core::ptr_is_present((*soap_globals.sdl).elements.is_null())
        && php_zend_type_core::ptr_is_present((*data).name.is_null())
    {
        let mut nscat: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        let mut sdl_type: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        if php_zend_type_core::ptr_is_present((*data).ns.is_null()) && !(*(*data).ns).href.is_null() {
            smart_str_appends(
                &raw mut nscat,
                (*(*data).ns).href as *mut ::core::ffi::c_char,
            );
            smart_str_appendc(&raw mut nscat, ':' as i32 as ::core::ffi::c_char);
        }
        smart_str_appends(&raw mut nscat, (*data).name as *mut ::core::ffi::c_char);
        smart_str_0(&raw mut nscat);
        sdl_type = zend_hash_find_ptr(
            (*soap_globals.sdl).elements,
            nscat.s as *mut zend_string,
        ) as sdlTypePtr;
        if php_zend_type_core::ptr_is_present(sdl_type.is_null()) && php_zend_type_core::ptr_is_present((*sdl_type).encode.is_null()) {
            smart_str_free(&raw mut nscat);
            return master_to_zval_int(ret, (*sdl_type).encode, data);
        }
        smart_str_free(&raw mut nscat);
    }
    buf = xmlBufferCreate();
    xmlNodeDump(
        buf,
        ::core::ptr::null_mut::<xmlDoc>(),
        data,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut _s: *const ::core::ffi::c_char = xmlBufferContent(buf as *const xmlBuffer)
        as *mut ::core::ffi::c_char;
    let mut __z: *mut zval = ret;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    xmlBufferFree(buf);
    return ret;
}
unsafe extern "C" fn to_xml_any(
    mut type_0: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    if zval_get_type(data) as ::core::ffi::c_int == IS_ARRAY {
        let mut el: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut enc: encodePtr = get_conversion(XSD_ANYXML);
        let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut __ht: *const HashTable = (*data).value.arr;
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
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t).wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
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
                name = __key;
                el = _z;
                ret = master_to_xml(enc, el, style, parent);
                if php_zend_type_core::ptr_is_present(ret.is_null()) && php_zend_type_core::ptr_is_present(name.is_null())
                    && (*ret).name != &raw const xmlStringTextNoenc as *const xmlChar
                {
                    xmlNodeSetName(
                        ret,
                        &raw mut (*name).val as *mut ::core::ffi::c_char as *mut xmlChar,
                    );
                }
            }
            _count = _count.wrapping_sub(1);
        }
        return ret;
    }
    let mut serialization: *mut zend_string = get_serialization_string_from_zval(data);
    ret = xmlNewTextLen(
        &raw mut (*serialization).val as *mut ::core::ffi::c_char as *mut xmlChar,
        (*serialization).len as ::core::ffi::c_int,
    );
    zend_string_release_ex(serialization as *mut zend_string, false_0 != 0);
    (*ret).name = &raw const xmlStringTextNoenc as *const xmlChar;
    (*ret).parent = parent as *mut _xmlNode;
    (*ret).doc = (*parent).doc;
    (*ret).prev = (*parent).last;
    (*ret).next = ::core::ptr::null_mut::<_xmlNode>();
    if php_zend_type_core::ptr_is_present((*parent).last.is_null()) {
        (*(*parent).last).next = ret as *mut _xmlNode;
    } else {
        (*parent).children = ret as *mut _xmlNode;
    }
    (*parent).last = ret as *mut _xmlNode;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn sdl_guess_convert_zval(
    mut ret: *mut zval,
    mut enc: encodeTypePtr,
    mut data: xmlNodePtr,
) -> *mut zval {
    let mut type_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    type_0 = (*enc).sdl_type;
    if php_zend_type_core::ptr_is_absent(type_0.is_null()) {
        return guess_zval_convert(ret, enc, data);
    }
    match (*type_0).kind as ::core::ffi::c_uint {
        0 => {
            if php_zend_type_core::ptr_is_present((*type_0).encode.is_null()) && enc != &raw mut (*(*type_0).encode).details
            {
                return master_to_zval_int(ret, (*type_0).encode, data)
            } else {
                return guess_zval_convert(ret, enc, data)
            }
        }
        1 => return to_zval_list(ret, enc, data),
        2 => return to_zval_union(ret, enc, data),
        3 | 4 | 5 => {
            if php_zend_type_core::ptr_is_present((*type_0).encode.is_null())
                && ((*(*type_0).encode).details.type_0 == IS_ARRAY
                    || (*(*type_0).encode).details.type_0 == SOAP_ENC_ARRAY)
            {
                return to_zval_array(ret, enc, data);
            }
            return to_zval_object(ret, enc, data);
        }
        _ => {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Internal Error\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return guess_zval_convert(ret, enc, data);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn sdl_guess_convert_xml(
    mut enc: encodeTypePtr,
    mut data: *mut zval,
    mut style: ::core::ffi::c_int,
    mut parent: xmlNodePtr,
) -> xmlNodePtr {
    let mut type_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    let mut ret: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    type_0 = (*enc).sdl_type;
    if php_zend_type_core::ptr_is_absent(type_0.is_null()) {
        ret = guess_xml_convert(enc, data, style, parent);
        if style == SOAP_ENCODED as ::core::ffi::c_int {
            set_ns_and_type(ret, enc);
        }
        return ret;
    }
    match (*type_0).kind as ::core::ffi::c_uint {
        0 => {
            if php_zend_type_core::ptr_is_present((*type_0).encode.is_null()) && enc != &raw mut (*(*type_0).encode).details
            {
                ret = master_to_xml((*type_0).encode, data, style, parent);
            } else {
                ret = guess_xml_convert(enc, data, style, parent);
            }
        }
        1 => {
            ret = to_xml_list(enc, data, style, parent);
        }
        2 => {
            ret = to_xml_union(enc, data, style, parent);
        }
        3 | 4 | 5 => {
            if php_zend_type_core::ptr_is_present((*type_0).encode.is_null())
                && ((*(*type_0).encode).details.type_0 == IS_ARRAY
                    || (*(*type_0).encode).details.type_0 == SOAP_ENC_ARRAY)
            {
                return to_xml_array(enc, data, style, parent)
            } else {
                return to_xml_object(enc, data, style, parent)
            }
        }
        _ => {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Encoding: Internal Error\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if style == SOAP_ENCODED as ::core::ffi::c_int {
        set_ns_and_type(ret, enc);
    }
    return ret;
}
unsafe extern "C" fn check_and_resolve_href(mut data: xmlNodePtr) -> xmlNodePtr {
    if php_zend_type_core::ptr_is_present(data.is_null()) && php_zend_type_core::ptr_is_present((*data).properties.is_null()) {
        let mut href: xmlAttrPtr = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"href\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        if php_zend_type_core::ptr_is_present(href.is_null()) {
            if *(*(*href).children).content.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int == '#' as i32
            {
                let mut ret: xmlNodePtr = get_node_with_attribute_recursive_ex(
                    (*(*data).doc).children as xmlNodePtr,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"id\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*href).children).content.offset(1 as ::core::ffi::c_int as isize)
                        as *mut xmlChar as *mut ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_absent(ret.is_null()) {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Encoding: Unresolved reference '%s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*(*href).children).content,
                    );
                }
                return ret;
            } else {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Encoding: External reference '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*href).children).content,
                );
            }
        }
        href = get_attribute_ex(
            (*data).properties as xmlAttrPtr,
            b"ref\0" as *const u8 as *const ::core::ffi::c_char,
            SOAP_1_2_ENC_NAMESPACE.as_ptr(),
        );
        if php_zend_type_core::ptr_is_present(href.is_null()) {
            let mut id: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
            let mut ret_0: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
            if *(*(*href).children).content.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int == '#' as i32
            {
                id = (*(*href).children)
                    .content
                    .offset(1 as ::core::ffi::c_int as isize);
            } else {
                id = (*(*href).children).content;
            }
            ret_0 = get_node_with_attribute_recursive_ex(
                (*(*data).doc).children as xmlNodePtr,
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"id\0" as *const u8 as *const ::core::ffi::c_char,
                id as *mut ::core::ffi::c_char,
                SOAP_1_2_ENC_NAMESPACE.as_ptr(),
            );
            if php_zend_type_core::ptr_is_absent(ret_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Encoding: Unresolved reference '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*href).children).content,
                );
            } else if ret_0 == data {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Encoding: Violation of id and ref information items '%s'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*href).children).content,
                );
            }
            return ret_0;
        }
    }
    return data;
}
unsafe extern "C" fn set_ns_and_type(mut node: xmlNodePtr, mut type_0: encodeTypePtr) {
    set_ns_and_type_ex(node, (*type_0).ns, (*type_0).type_str);
}
unsafe extern "C" fn set_ns_and_type_ex(
    mut node: xmlNodePtr,
    mut ns: *mut ::core::ffi::c_char,
    mut type_0: *mut ::core::ffi::c_char,
) {
    let mut nstype: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    get_type_str(node, ns, type_0, &raw mut nstype);
    set_xsi_type(node, &raw mut (*nstype.s).val as *mut ::core::ffi::c_char);
    smart_str_free(&raw mut nstype);
}
unsafe extern "C" fn xmlSearchNsPrefixByHref(
    mut doc: xmlDocPtr,
    mut node: xmlNodePtr,
    mut href: *const xmlChar,
) -> xmlNsPtr {
    let mut cur: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut orig: xmlNodePtr = node;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ENTITY_REF_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*node).type_0 as ::core::ffi::c_uint
                == XML_ENTITY_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*node).type_0 as ::core::ffi::c_uint
                == XML_ENTITY_DECL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return ::core::ptr::null_mut::<xmlNs>();
        }
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            cur = (*node).nsDef as xmlNsPtr;
            while php_zend_type_core::ptr_is_present(cur.is_null()) {
                if php_zend_type_core::ptr_is_present((*cur).prefix.is_null()) && php_zend_type_core::ptr_is_present((*cur).href.is_null())
                    && xmlStrEqual((*cur).href, href) != 0
                {
                    if xmlSearchNs(doc, node, (*cur).prefix) == cur {
                        return cur;
                    }
                }
                cur = (*cur).next as xmlNsPtr;
            }
            if orig != node {
                cur = (*node).ns as xmlNsPtr;
                if php_zend_type_core::ptr_is_present(cur.is_null()) {
                    if php_zend_type_core::ptr_is_present((*cur).prefix.is_null()) && php_zend_type_core::ptr_is_present((*cur).href.is_null())
                        && xmlStrEqual((*cur).href, href) != 0
                    {
                        if xmlSearchNs(doc, node, (*cur).prefix) == cur {
                            return cur;
                        }
                    }
                }
            }
        }
        node = (*node).parent as xmlNodePtr;
    }
    return ::core::ptr::null_mut::<xmlNs>();
}
#[no_mangle]
pub unsafe extern "C" fn encode_add_ns(
    mut node: xmlNodePtr,
    mut ns: *const ::core::ffi::c_char,
) -> xmlNsPtr {
    let mut xmlns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    if php_zend_type_core::ptr_is_absent(ns.is_null()) {
        return ::core::ptr::null_mut::<xmlNs>();
    }
    xmlns = xmlSearchNsByHref((*node).doc as xmlDocPtr, node, ns as *mut xmlChar);
    if php_zend_type_core::ptr_is_present(xmlns.is_null()) && php_zend_type_core::ptr_is_absent((*xmlns).prefix.is_null()) {
        xmlns = xmlSearchNsPrefixByHref(
            (*node).doc as xmlDocPtr,
            node,
            ns as *mut xmlChar,
        );
    }
    if php_zend_type_core::ptr_is_absent(xmlns.is_null()) {
        let mut prefix: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
        prefix = zend_hash_str_find_ptr(
            &raw mut php_soap_defEncNs,
            ns as *mut ::core::ffi::c_char,
            strlen(ns),
        ) as *mut xmlChar;
        if php_zend_type_core::ptr_is_present(prefix.is_null()) {
            xmlns = xmlNewNs(
                (*(*node).doc).children as xmlNodePtr,
                ns as *mut xmlChar,
                prefix,
            );
        } else {
            let mut prefix_0: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            soap_globals.cur_uniq_ns += 1;
            let mut num: ::core::ffi::c_int = soap_globals.cur_uniq_ns;
            loop {
                smart_str_appendl(
                    &raw mut prefix_0,
                    b"ns\0" as *const u8 as *const ::core::ffi::c_char,
                    2 as size_t,
                );
                smart_str_append_long(&raw mut prefix_0, num as zend_long);
                smart_str_0(&raw mut prefix_0);
                if xmlSearchNs(
                        (*node).doc as xmlDocPtr,
                        node,
                        &raw mut (*prefix_0.s).val as *mut ::core::ffi::c_char
                            as *mut xmlChar,
                    )
                    .is_null()
                {
                    break;
                }
                smart_str_free(&raw mut prefix_0);
                prefix_0.s = ::core::ptr::null_mut::<zend_string>();
                soap_globals.cur_uniq_ns += 1;
                num = soap_globals.cur_uniq_ns;
            }
            let mut enc_ns: *mut xmlChar = xmlEncodeSpecialChars(
                (*node).doc,
                ns as *mut xmlChar,
            );
            xmlns = xmlNewNs(
                (*(*node).doc).children as xmlNodePtr,
                enc_ns,
                (if php_zend_type_core::ptr_is_present(prefix_0.s.is_null()) {
                    &raw mut (*prefix_0.s).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                }) as *mut xmlChar,
            );
            xmlFree
                .expect("non-null function pointer")(enc_ns as *mut ::core::ffi::c_void);
            smart_str_free(&raw mut prefix_0);
        }
    }
    return xmlns;
}
unsafe extern "C" fn set_ns_prop(
    mut node: xmlNodePtr,
    mut ns: *mut ::core::ffi::c_char,
    mut name: *mut ::core::ffi::c_char,
    mut val: *mut ::core::ffi::c_char,
) {
    xmlSetNsProp(
        node,
        encode_add_ns(node, ns),
        name as *mut xmlChar,
        val as *mut xmlChar,
    );
}
unsafe extern "C" fn set_xsi_nil(mut node: xmlNodePtr) {
    set_ns_prop(
        node,
        XSI_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
        b"nil\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"true\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn set_xsi_type(
    mut node: xmlNodePtr,
    mut type_0: *mut ::core::ffi::c_char,
) {
    set_ns_prop(
        node,
        XSI_NAMESPACE.as_ptr() as *mut ::core::ffi::c_char,
        b"type\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        type_0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn encode_reset_ns() {
    soap_globals.cur_uniq_ns = 0 as ::core::ffi::c_int;
    soap_globals.cur_uniq_ref = 0 as ::core::ffi::c_int;
    soap_globals.decode_depth = 0 as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_present(soap_globals.ref_map.is_null()) {
        zend_hash_destroy(soap_globals.ref_map);
    } else {
        soap_globals.ref_map = (if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
    }
    _zend_hash_init(
        soap_globals.ref_map,
        0 as uint32_t,
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn encode_finish() {
    soap_globals.cur_uniq_ns = 0 as ::core::ffi::c_int;
    soap_globals.cur_uniq_ref = 0 as ::core::ffi::c_int;
    soap_globals.decode_depth = 0 as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_present(soap_globals.ref_map.is_null()) {
        zend_hash_destroy(soap_globals.ref_map);
        _efree(soap_globals.ref_map as *mut ::core::ffi::c_void);
        soap_globals.ref_map = ::core::ptr::null_mut::<HashTable>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn get_conversion(mut encode: ::core::ffi::c_int) -> encodePtr {
    let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
    enc = zend_hash_index_find_ptr(&raw mut php_soap_defEncIndex, encode as zend_ulong)
        as encodePtr;
    if php_zend_type_core::ptr_is_absent(enc.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Encoding: Cannot find encoding\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<_encode>();
    } else {
        return enc
    };
}
unsafe extern "C" fn get_array_type(
    mut node: xmlNodePtr,
    mut array: *mut zval,
    mut type_0: *mut smart_str,
) -> encodePtr {
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut i: ::core::ffi::c_int = 0;
    let mut cur_type: ::core::ffi::c_int = 0;
    let mut prev_type: ::core::ffi::c_int = 0;
    let mut different: ::core::ffi::c_int = 0;
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut prev_stype: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cur_stype: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut prev_ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cur_ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(array.is_null()) || zval_get_type(array) as ::core::ffi::c_int != IS_ARRAY {
        smart_str_appendl(
            type_0,
            b"xsd:anyType\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        return get_conversion(XSD_ANYTYPE);
    }
    i = 0 as ::core::ffi::c_int;
    different = FALSE;
    prev_type = 0 as ::core::ffi::c_int;
    cur_type = prev_type;
    ht = (*array).value.arr as *mut HashTable;
    let mut __ht: *const HashTable = ht;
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
    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
        as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = ((*__ht).nNumUsed as uint32_t).wrapping_sub(_idx);
    while php_zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 1 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            tmp = _z;
            if (zval_get_type(tmp) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                tmp = &raw mut (*(*tmp).value.ref_0).val as *mut zval;
            }
            if zval_get_type(tmp) as ::core::ffi::c_int == IS_OBJECT
                && (*(*tmp).value.obj).ce == soap_var_class_entry
            {
                let mut ztype: *mut zval = php_soap_deref(
                    (&raw mut (*(*tmp).value.obj).properties_table as *mut zval)
                        .offset(0 as ::core::ffi::c_int as isize) as *mut zval,
                );
                if zval_get_type(ztype) as ::core::ffi::c_int != IS_LONG {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Encoding: SoapVar has no 'enc_type' property\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                cur_type = (*ztype).value.lval as ::core::ffi::c_int;
                if cur_type == UNKNOWN_TYPE {
                    cur_type = zval_get_type(
                        php_soap_deref(
                            (&raw mut (*(*tmp).value.obj).properties_table as *mut zval)
                                .offset(1 as ::core::ffi::c_int as isize) as *mut zval,
                        ),
                    ) as ::core::ffi::c_int;
                }
                let mut zstype: *mut zval = php_soap_deref(
                    (&raw mut (*(*tmp).value.obj).properties_table as *mut zval)
                        .offset(2 as ::core::ffi::c_int as isize) as *mut zval,
                );
                if zval_get_type(zstype) as ::core::ffi::c_int == IS_STRING {
                    cur_stype = &raw mut (*(*zstype).value.str_0).val
                        as *mut ::core::ffi::c_char;
                } else {
                    cur_stype = ::core::ptr::null_mut::<::core::ffi::c_char>();
                }
                let mut zns: *mut zval = php_soap_deref(
                    (&raw mut (*(*tmp).value.obj).properties_table as *mut zval)
                        .offset(3 as ::core::ffi::c_int as isize) as *mut zval,
                );
                if zval_get_type(zns) as ::core::ffi::c_int == IS_STRING {
                    cur_ns = &raw mut (*(*zns).value.str_0).val
                        as *mut ::core::ffi::c_char;
                } else {
                    cur_ns = ::core::ptr::null_mut::<::core::ffi::c_char>();
                }
            } else if zval_get_type(tmp) as ::core::ffi::c_int == IS_ARRAY
                && !zend_array_is_list((*tmp).value.arr)
            {
                cur_type = APACHE_MAP;
                cur_stype = ::core::ptr::null_mut::<::core::ffi::c_char>();
                cur_ns = ::core::ptr::null_mut::<::core::ffi::c_char>();
            } else {
                cur_type = zval_get_type(tmp) as ::core::ffi::c_int;
                cur_stype = ::core::ptr::null_mut::<::core::ffi::c_char>();
                cur_ns = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            if i > 0 as ::core::ffi::c_int {
                if cur_type != prev_type
                    || php_zend_type_core::ptr_is_present(cur_stype.is_null()) && php_zend_type_core::ptr_is_present(prev_stype.is_null())
                        && strcmp(cur_stype, prev_stype) != 0 as ::core::ffi::c_int
                    || php_zend_type_core::ptr_is_absent(cur_stype.is_null()) && cur_stype != prev_stype
                    || php_zend_type_core::ptr_is_present(cur_ns.is_null()) && php_zend_type_core::ptr_is_present(prev_ns.is_null())
                        && strcmp(cur_ns, prev_ns) != 0 as ::core::ffi::c_int
                    || php_zend_type_core::ptr_is_absent(cur_ns.is_null()) && cur_ns != prev_ns
                {
                    different = TRUE;
                    break;
                }
            }
            prev_type = cur_type;
            prev_stype = cur_stype;
            prev_ns = cur_ns;
            i += 1;
        }
        _count = _count.wrapping_sub(1);
    }
    if php_zend_type_core::value_is_nonzero(different) || i == 0 as ::core::ffi::c_int {
        smart_str_appendl(
            type_0,
            b"xsd:anyType\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        return get_conversion(XSD_ANYTYPE);
    } else {
        let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
        if php_zend_type_core::ptr_is_present(cur_stype.is_null()) {
            let mut array_type: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            if php_zend_type_core::ptr_is_present(cur_ns.is_null()) {
                let mut ns: xmlNsPtr = encode_add_ns(node, cur_ns);
                smart_str_appends(type_0, (*ns).prefix as *mut ::core::ffi::c_char);
                smart_str_appendc(type_0, ':' as i32 as ::core::ffi::c_char);
                smart_str_appends(&raw mut array_type, cur_ns);
                smart_str_appendc(
                    &raw mut array_type,
                    ':' as i32 as ::core::ffi::c_char,
                );
            }
            smart_str_appends(type_0, cur_stype);
            smart_str_0(type_0);
            smart_str_appends(&raw mut array_type, cur_stype);
            smart_str_0(&raw mut array_type);
            enc = get_encoder_ex(
                soap_globals.sdl,
                &raw mut (*array_type.s).val as *mut ::core::ffi::c_char,
                (*array_type.s).len,
            );
            smart_str_free(&raw mut array_type);
            return enc;
        } else {
            enc = get_conversion(cur_type);
            get_type_str(node, (*enc).details.ns, (*enc).details.type_str, type_0);
            return enc;
        }
    };
}
unsafe extern "C" fn get_type_str(
    mut node: xmlNodePtr,
    mut ns: *const ::core::ffi::c_char,
    mut type_0: *const ::core::ffi::c_char,
    mut ret: *mut smart_str,
) {
    if php_zend_type_core::ptr_is_present(ns.is_null()) {
        let mut xmlns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        if soap_globals.soap_version == SOAP_1_2
            && strcmp(ns, SOAP_1_1_ENC_NAMESPACE.as_ptr()) == 0 as ::core::ffi::c_int
        {
            ns = SOAP_1_2_ENC_NAMESPACE.as_ptr();
        } else if soap_globals.soap_version == SOAP_1_1
            && strcmp(ns, SOAP_1_2_ENC_NAMESPACE.as_ptr()) == 0 as ::core::ffi::c_int
        {
            ns = SOAP_1_1_ENC_NAMESPACE.as_ptr();
        }
        xmlns = encode_add_ns(node, ns);
        smart_str_appends(ret, (*xmlns).prefix as *mut ::core::ffi::c_char);
        smart_str_appendc(ret, ':' as i32 as ::core::ffi::c_char);
    }
    smart_str_appendl(ret, type_0, strlen(type_0));
    smart_str_0(ret);
}
unsafe extern "C" fn delete_mapping(mut data: *mut ::core::ffi::c_void) {
    let mut map: soapMappingPtr = data as soapMappingPtr;
    zval_ptr_dtor(&raw mut (*map).to_xml);
    zval_ptr_dtor(&raw mut (*map).to_zval);
    _efree(map as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn delete_encoder(mut zv: *mut zval) {
    let mut t: encodePtr = (*zv).value.ptr as encodePtr;
    if php_zend_type_core::ptr_is_present((*t).details.ns.is_null()) {
        _efree((*t).details.ns as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*t).details.type_str.is_null()) {
        _efree((*t).details.type_str as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*t).details.map.is_null()) {
        delete_mapping((*t).details.map as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*t).details.clark_notation.is_null()) {
        zend_string_release_ex(
            (*t).details.clark_notation as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    _efree(t as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn delete_encoder_persistent(mut zv: *mut zval) {
    let mut t: encodePtr = (*zv).value.ptr as encodePtr;
    if php_zend_type_core::ptr_is_present((*t).details.ns.is_null()) {
        free((*t).details.ns as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*t).details.type_str.is_null()) {
        free((*t).details.type_str as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*t).details.clark_notation.is_null()) {
        zend_string_release_ex(
            (*t).details.clark_notation as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
        );
    }
    free(t as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn php_date_obj_from_obj(
    mut obj: *mut zend_object,
) -> *mut php_date_obj {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut php_date_obj;
}
#[inline(always)]
unsafe extern "C" fn zend_enum_fetch_case_value(
    mut zobj: *mut zend_object,
) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
}
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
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
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    numDefaultEncodings = (::core::mem::size_of::<[encode; 74]>() as usize)
        .wrapping_div(::core::mem::size_of::<encode>() as usize) as ::core::ffi::c_int;
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
