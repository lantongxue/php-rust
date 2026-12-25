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
pub struct _xmlDict {
    _private: [u8; 0],
}
extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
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
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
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
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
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
    fn zend_hash_index_add(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_move_forward_ex(
        ht: *const HashTable,
        pos: *mut HashPosition,
    ) -> zend_result;
    fn zend_hash_get_current_key_ex(
        ht: *const HashTable,
        str_index: *mut *mut zend_string,
        num_index: *mut zend_ulong,
        pos: *const HashPosition,
    ) -> zend_hash_key_type;
    fn zend_hash_get_current_key_type_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> zend_hash_key_type;
    fn zend_hash_get_current_data_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> *mut zval;
    fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut HashPosition);
    fn zend_hash_copy(
        target: *mut HashTable,
        source: *const HashTable,
        pCopyConstructor: copy_ctor_func_t,
    );
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn xmlStrcmp(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlStrlen(str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlNewNs(
        node: xmlNodePtr,
        href: *const xmlChar,
        prefix: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlFreeDoc(cur: xmlDocPtr);
    fn xmlSearchNs(
        doc: xmlDocPtr,
        node: xmlNodePtr,
        nameSpace: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlSetProp(
        node: xmlNodePtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlNodeGetBase(doc: *const xmlDoc, cur: *const xmlNode) -> *mut xmlChar;
    static mut xmlFree: xmlFreeFunc;
    fn get_encoder(
        sdl: sdlPtr,
        ns: *const ::core::ffi::c_char,
        type_0: *const ::core::ffi::c_char,
    ) -> encodePtr;
    fn sdl_set_uri_credentials(ctx: *mut sdlCtx, uri: *mut ::core::ffi::c_char);
    fn sdl_restore_uri_credentials(ctx: *mut sdlCtx);
    fn soap_xmlParseFile(filename: *const ::core::ffi::c_char) -> xmlDocPtr;
    fn attr_is_equal_ex(
        node: xmlAttrPtr,
        name: *const ::core::ffi::c_char,
        ns: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn node_is_equal_ex_one_of(
        node: xmlNodePtr,
        name: *const ::core::ffi::c_char,
        namespaces: *const *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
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
    fn parse_namespace(
        inval: *const xmlChar,
        value: *mut *const ::core::ffi::c_char,
        namespace: *mut *mut ::core::ffi::c_char,
    );
    fn whiteSpace_collapse(str: *mut xmlChar);
    fn sdl_guess_convert_xml(
        enc: encodeTypePtr,
        data: *mut zval,
        style: ::core::ffi::c_int,
        parent: xmlNodePtr,
    ) -> xmlNodePtr;
    fn sdl_guess_convert_zval(
        ret: *mut zval,
        enc: encodeTypePtr,
        data: xmlNodePtr,
    ) -> *mut zval;
    fn get_conversion(encode: ::core::ffi::c_int) -> encodePtr;
    fn delete_encoder(zv: *mut zval);
    fn xmlBuildURI(URI: *const xmlChar, base: *const xmlChar) -> *mut xmlChar;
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
pub type copy_ctor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
pub type HashPosition = uint32_t;
pub type zend_hash_key_type = ::core::ffi::c_uint;
pub const HASH_KEY_NON_EXISTENT: zend_hash_key_type = 3;
pub const HASH_KEY_IS_LONG: zend_hash_key_type = 2;
pub const HASH_KEY_IS_STRING: zend_hash_key_type = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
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
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlAttr = _xmlAttr;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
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
pub type sdlRestrictionInt = _sdlRestrictionInt;
pub type sdlRestrictionChar = _sdlRestrictionChar;
pub type sdlRestrictions = _sdlRestrictions;
pub type sdlType = _sdlType;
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
pub type sdlAttribute = _sdlAttribute;
pub type sdlAttributePtr = *mut _sdlAttribute;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sdlCtx {
    pub sdl: sdlPtr,
    pub docs: HashTable,
    pub messages: HashTable,
    pub bindings: HashTable,
    pub portTypes: HashTable,
    pub services: HashTable,
    pub attributes: *mut HashTable,
    pub attributeGroups: *mut HashTable,
    pub fixupInProgress: HashTable,
    pub context: *mut php_stream_context,
    pub old_header: zval,
}
pub type sdlContentModel = _sdlContentModel;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlExtraAttribute {
    pub ns: *mut ::core::ffi::c_char,
    pub val: *mut ::core::ffi::c_char,
}
pub type sdlExtraAttribute = _sdlExtraAttribute;
pub type sdlExtraAttributePtr = *mut _sdlExtraAttribute;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_move_forward(mut ht: *mut HashTable) -> zend_result {
    return zend_hash_move_forward_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_key(
    mut ht: *const HashTable,
    mut str_index: *mut *mut zend_string,
    mut num_index: *mut zend_ulong,
) -> zend_hash_key_type {
    return zend_hash_get_current_key_ex(
        ht,
        str_index,
        num_index,
        &raw const (*ht).nInternalPointer,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_key_type(
    mut ht: *const HashTable,
) -> zend_hash_key_type {
    return zend_hash_get_current_key_type_ex(ht, &raw const (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_internal_pointer_reset(mut ht: *mut HashTable) {
    zend_hash_internal_pointer_reset_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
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
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_update_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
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
    zv = zend_hash_update(ht, key, &raw mut tmp);
    return (*zv).value.ptr;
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
unsafe extern "C" fn zend_hash_index_add_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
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
    zv = zend_hash_index_add(ht, h, &raw mut tmp);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL_0 };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_next_index_insert_ptr(
    mut ht: *mut HashTable,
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
    zv = zend_hash_next_index_insert(ht, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_data_ptr_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_get_current_data_ex(ht, pos);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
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
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XSD_1999_NAMESPACE: [::core::ffi::c_char; 33] = unsafe {
    ::core::mem::transmute::<
        [u8; 33],
        [::core::ffi::c_char; 33],
    >(*b"http://www.w3.org/1999/XMLSchema\0")
};
pub const XSD_DRAFT_2000_NAMESPACE: [::core::ffi::c_char; 36] = unsafe {
    ::core::mem::transmute::<
        [u8; 36],
        [::core::ffi::c_char; 36],
    >(*b"http://www.w3.org/2000/10/XMLSchema\0")
};
pub const XSD_NAMESPACE: [::core::ffi::c_char; 33] = unsafe {
    ::core::mem::transmute::<
        [u8; 33],
        [::core::ffi::c_char; 33],
    >(*b"http://www.w3.org/2001/XMLSchema\0")
};
pub const XSD_ANYXML: ::core::ffi::c_int = 147 as ::core::ffi::c_int;
unsafe extern "C" fn node_is_equal_xsd(
    mut node: xmlNodePtr,
    mut name: *const ::core::ffi::c_char,
) -> bool {
    static mut ns: [*const ::core::ffi::c_char; 4] = [
        XSD_NAMESPACE.as_ptr(),
        XSD_DRAFT_2000_NAMESPACE.as_ptr(),
        XSD_1999_NAMESPACE.as_ptr(),
        ::core::ptr::null::<::core::ffi::c_char>(),
    ];
    return node_is_equal_ex_one_of(
        node,
        name,
        &raw mut ns as *mut *const ::core::ffi::c_char,
    ) != 0;
}
unsafe extern "C" fn create_encoder(
    mut sdl: sdlPtr,
    mut cur_type: sdlTypePtr,
    mut ns: *const xmlChar,
    mut type_0: *const xmlChar,
) -> encodePtr {
    let mut nscat: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
    let mut enc_ptr: encodePtr = ::core::ptr::null_mut::<_encode>();
    if php_zend_type_core::ptr_is_absent((*sdl).encoders.is_null()) {
        (*sdl).encoders = (if 0 != 0 {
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
        _zend_hash_init(
            (*sdl).encoders,
            0 as uint32_t,
            Some(delete_encoder as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
    }
    smart_str_appends(&raw mut nscat, ns as *mut ::core::ffi::c_char);
    smart_str_appendc(&raw mut nscat, ':' as i32 as ::core::ffi::c_char);
    smart_str_appends(&raw mut nscat, type_0 as *mut ::core::ffi::c_char);
    smart_str_0(&raw mut nscat);
    enc_ptr = zend_hash_find_ptr((*sdl).encoders, nscat.s as *mut zend_string)
        as encodePtr;
    if php_zend_type_core::ptr_is_present(enc_ptr.is_null()) {
        enc = enc_ptr;
        if php_zend_type_core::ptr_is_present((*enc).details.ns.is_null()) {
            _efree((*enc).details.ns as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present((*enc).details.type_str.is_null()) {
            _efree((*enc).details.type_str as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present((*enc).details.clark_notation.is_null()) {
            zend_string_release_ex(
                (*enc).details.clark_notation as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
    } else {
        enc_ptr = ::core::ptr::null_mut::<_encode>();
        enc = (if 0 != 0 {
            if ::core::mem::size_of::<encode>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<encode>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<encode>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<encode>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<encode>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<encode>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<encode>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<encode>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<encode>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<encode>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<encode>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<encode>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<encode>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<encode>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<encode>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<encode>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<encode>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<encode>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<encode>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<encode>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<encode>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<encode>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<encode>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<encode>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<encode>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<encode>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<encode>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<encode>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<encode>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<encode>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<encode>() as usize <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<encode>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<encode>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<encode>() as size_t)
        }) as encodePtr;
    }
    memset(
        enc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<encode>() as size_t,
    );
    (*enc).details.ns = _estrdup(ns as *mut ::core::ffi::c_char);
    (*enc).details.type_str = _estrdup(type_0 as *mut ::core::ffi::c_char);
    (*enc).details.sdl_type = cur_type;
    if php_zend_type_core::ptr_is_present((*enc).details.ns.is_null()) {
        (*enc).details.clark_notation = zend_strpprintf(
            0 as size_t,
            b"{%s}%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*enc).details.ns,
            (*enc).details.type_str,
        );
    }
    (*enc).to_xml = Some(
        sdl_guess_convert_xml
            as unsafe extern "C" fn(
                encodeTypePtr,
                *mut zval,
                ::core::ffi::c_int,
                xmlNodePtr,
            ) -> xmlNodePtr,
    )
        as Option<
            unsafe extern "C" fn(
                encodeTypePtr,
                *mut zval,
                ::core::ffi::c_int,
                xmlNodePtr,
            ) -> xmlNodePtr,
        >;
    (*enc).to_zval = Some(
        sdl_guess_convert_zval
            as unsafe extern "C" fn(*mut zval, encodeTypePtr, xmlNodePtr) -> *mut zval,
    ) as Option<unsafe extern "C" fn(*mut zval, encodeTypePtr, xmlNodePtr) -> *mut zval>;
    if php_zend_type_core::ptr_is_absent(enc_ptr.is_null()) {
        zend_hash_update_ptr(
            (*sdl).encoders,
            nscat.s as *mut zend_string,
            enc as *mut ::core::ffi::c_void,
        );
    }
    smart_str_free(&raw mut nscat);
    return enc;
}
unsafe extern "C" fn get_create_encoder(
    mut sdl: sdlPtr,
    mut cur_type: sdlTypePtr,
    mut ns: *const xmlChar,
    mut type_0: *const xmlChar,
) -> encodePtr {
    let mut enc: encodePtr = get_encoder(
        sdl,
        ns as *mut ::core::ffi::c_char,
        type_0 as *mut ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(enc.is_null()) {
        enc = create_encoder(sdl, cur_type, ns, type_0);
    }
    return enc;
}
unsafe extern "C" fn requestify_string(mut str: *mut *mut xmlChar) {
    let mut copy: *mut xmlChar = _estrdup(*str as *const ::core::ffi::c_char)
        as *mut xmlChar;
    xmlFree.expect("non-null function pointer")(*str as *mut ::core::ffi::c_void);
    *str = copy;
}
unsafe extern "C" fn schema_load_file(
    mut ctx: *mut sdlCtx,
    mut ns: xmlAttrPtr,
    mut location: *mut xmlChar,
    mut tns: xmlAttrPtr,
    mut import: ::core::ffi::c_int,
) {
    if php_zend_type_core::ptr_is_present(location.is_null())
        && !zend_hash_str_exists(
            &raw mut (*ctx).docs,
            location as *mut ::core::ffi::c_char,
            xmlStrlen(location) as size_t,
        )
    {
        let mut doc: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
        let mut schema: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
        let mut new_tns: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
        sdl_set_uri_credentials(ctx, location as *mut ::core::ffi::c_char);
        doc = soap_xmlParseFile(location as *mut ::core::ffi::c_char);
        sdl_restore_uri_credentials(ctx);
        if php_zend_type_core::ptr_is_absent(doc.is_null()) {
            requestify_string(&raw mut location);
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: can't import schema from '%s'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                location,
            );
        }
        schema = get_node_ex(
            (*doc).children as xmlNodePtr,
            b"schema\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        if php_zend_type_core::ptr_is_absent(schema.is_null()) {
            requestify_string(&raw mut location);
            xmlFreeDoc(doc);
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: can't import schema from '%s'\0"
                    as *const u8 as *const ::core::ffi::c_char,
                location,
            );
        }
        new_tns = get_attribute_ex(
            (*schema).properties as xmlAttrPtr,
            b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        if php_zend_type_core::value_is_nonzero(import) {
            if php_zend_type_core::ptr_is_present(ns.is_null())
                && (php_zend_type_core::ptr_is_absent(new_tns.is_null())
                    || xmlStrcmp(
                        (*(*ns).children).content,
                        (*(*new_tns).children).content,
                    ) != 0 as ::core::ffi::c_int)
            {
                requestify_string(&raw mut location);
                if php_zend_type_core::ptr_is_absent(new_tns.is_null()) {
                    xmlFreeDoc(doc);
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing Schema: can't import schema from '%s', missing 'targetNamespace', expected '%s'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        location,
                        (*(*ns).children).content,
                    );
                } else {
                    let mut target_ns_copy: *const ::core::ffi::c_char = _estrdup(
                        (*(*new_tns).children).content as *const ::core::ffi::c_char,
                    );
                    xmlFreeDoc(doc);
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing Schema: can't import schema from '%s', unexpected 'targetNamespace'='%s', expected '%s'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        location,
                        target_ns_copy,
                        (*(*ns).children).content,
                    );
                }
            }
            if php_zend_type_core::ptr_is_absent(ns.is_null()) && php_zend_type_core::ptr_is_present(new_tns.is_null()) {
                requestify_string(&raw mut location);
                let mut target_ns_copy_0: *const ::core::ffi::c_char = _estrdup(
                    (*(*new_tns).children).content as *const ::core::ffi::c_char,
                );
                xmlFreeDoc(doc);
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: can't import schema from '%s', unexpected 'targetNamespace'='%s', expected no 'targetNamespace'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    location,
                    target_ns_copy_0,
                );
            }
        } else {
            new_tns = get_attribute_ex(
                (*schema).properties as xmlAttrPtr,
                b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_absent(new_tns.is_null()) {
                if php_zend_type_core::ptr_is_present(tns.is_null()) {
                    xmlSetProp(
                        schema,
                        b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut xmlChar,
                        (*(*tns).children).content,
                    );
                }
            } else if php_zend_type_core::ptr_is_present(tns.is_null())
                && xmlStrcmp((*(*tns).children).content, (*(*new_tns).children).content)
                    != 0 as ::core::ffi::c_int
            {
                requestify_string(&raw mut location);
                xmlFreeDoc(doc);
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: can't include schema from '%s', different 'targetNamespace'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    location,
                );
            }
        }
        zend_hash_str_add_ptr(
            &raw mut (*ctx).docs,
            location as *mut ::core::ffi::c_char,
            xmlStrlen(location) as size_t,
            doc as *mut ::core::ffi::c_void,
        );
        load_schema(ctx, schema);
    }
}
#[no_mangle]
pub unsafe extern "C" fn schema_location_construct_uri(
    mut attribute: *const xmlAttr,
) -> *mut xmlChar {
    let mut uri: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut base: *mut xmlChar = xmlNodeGetBase((*attribute).doc, (*attribute).parent);
    if php_zend_type_core::ptr_is_absent(base.is_null()) {
        uri = xmlBuildURI((*(*attribute).children).content, (*(*attribute).doc).URL);
    } else {
        uri = xmlBuildURI((*(*attribute).children).content, base);
        xmlFree.expect("non-null function pointer")(base as *mut ::core::ffi::c_void);
    }
    return uri;
}
#[no_mangle]
pub unsafe extern "C" fn load_schema(
    mut ctx: *mut sdlCtx,
    mut schema: xmlNodePtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut tns: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if (*(*ctx).sdl).types.is_null() {
        (*(*ctx).sdl).types = (if 0 != 0 {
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
        _zend_hash_init(
            (*(*ctx).sdl).types,
            0 as uint32_t,
            Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
    }
    if php_zend_type_core::ptr_is_absent((*ctx).attributes.is_null()) {
        (*ctx).attributes = (if 0 != 0 {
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
        _zend_hash_init(
            (*ctx).attributes,
            0 as uint32_t,
            Some(delete_attribute as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
    }
    if php_zend_type_core::ptr_is_absent((*ctx).attributeGroups.is_null()) {
        (*ctx).attributeGroups = (if 0 != 0 {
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
        _zend_hash_init(
            (*ctx).attributeGroups,
            0 as uint32_t,
            Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
    }
    tns = get_attribute_ex(
        (*schema).properties as xmlAttrPtr,
        b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(tns.is_null()) {
        tns = xmlSetProp(
            schema,
            b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char
                as *mut xmlChar,
            b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        );
        xmlNewNs(
            schema,
            b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
            ::core::ptr::null::<xmlChar>(),
        );
    }
    trav = (*schema).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"include\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            let mut location: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
            location = get_attribute_ex(
                (*trav).properties as xmlAttrPtr,
                b"schemaLocation\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_absent(location.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: include has no 'schemaLocation' attribute\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                let mut uri: *mut xmlChar = schema_location_construct_uri(
                    location as *const xmlAttr,
                );
                schema_load_file(
                    ctx,
                    ::core::ptr::null_mut::<xmlAttr>(),
                    uri,
                    tns,
                    0 as ::core::ffi::c_int,
                );
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(uri as *mut ::core::ffi::c_void);
            }
        } else if node_is_equal_xsd(
            trav,
            b"redefine\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            let mut location_0: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
            location_0 = get_attribute_ex(
                (*trav).properties as xmlAttrPtr,
                b"schemaLocation\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_absent(location_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: redefine has no 'schemaLocation' attribute\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                let mut uri_0: *mut xmlChar = schema_location_construct_uri(
                    location_0 as *const xmlAttr,
                );
                schema_load_file(
                    ctx,
                    ::core::ptr::null_mut::<xmlAttr>(),
                    uri_0,
                    tns,
                    0 as ::core::ffi::c_int,
                );
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(uri_0 as *mut ::core::ffi::c_void);
            }
        } else if node_is_equal_xsd(
            trav,
            b"import\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            let mut ns: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
            let mut location_1: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
            let mut uri_1: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
            ns = get_attribute_ex(
                (*trav).properties as xmlAttrPtr,
                b"namespace\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            location_1 = get_attribute_ex(
                (*trav).properties as xmlAttrPtr,
                b"schemaLocation\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(ns.is_null()) && php_zend_type_core::ptr_is_present(tns.is_null())
                && xmlStrcmp((*(*ns).children).content, (*(*tns).children).content)
                    == 0 as ::core::ffi::c_int
            {
                if php_zend_type_core::ptr_is_present(location_1.is_null()) {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing Schema: can't import schema from '%s', namespace must not match the enclosing schema 'targetNamespace'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*(*location_1).children).content,
                    );
                } else {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing Schema: can't import schema. Namespace must not match the enclosing schema 'targetNamespace'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            if php_zend_type_core::ptr_is_present(location_1.is_null()) {
                uri_1 = schema_location_construct_uri(location_1 as *const xmlAttr);
            }
            schema_load_file(ctx, ns, uri_1, tns, 1 as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_present(uri_1.is_null()) {
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(uri_1 as *mut ::core::ffi::c_void);
            }
        } else if !node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            break;
        }
        trav = (*trav).next as xmlNodePtr;
    }
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"simpleType\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_simpleType(
                (*ctx).sdl,
                tns,
                trav,
                ::core::ptr::null_mut::<_sdlType>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"complexType\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_complexType(
                (*ctx).sdl,
                tns,
                trav,
                ::core::ptr::null_mut::<_sdlType>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"group\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_group(
                (*ctx).sdl,
                tns,
                trav,
                ::core::ptr::null_mut::<_sdlType>(),
                ::core::ptr::null_mut::<_sdlContentModel>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"attributeGroup\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_attributeGroup(
                (*ctx).sdl,
                tns,
                trav,
                ::core::ptr::null_mut::<_sdlType>(),
                ctx,
            );
        } else if node_is_equal_xsd(
            trav,
            b"element\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_element(
                (*ctx).sdl,
                tns,
                trav,
                ::core::ptr::null_mut::<_sdlType>(),
                ::core::ptr::null_mut::<_sdlContentModel>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_attribute(
                (*ctx).sdl,
                tns,
                trav,
                ::core::ptr::null_mut::<_sdlType>(),
                ctx,
            );
        } else if !node_is_equal_xsd(
            trav,
            b"notation\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            if !node_is_equal_xsd(
                trav,
                b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: unexpected <%s> in schema\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*trav).name,
                );
            }
        }
        trav = (*trav).next as xmlNodePtr;
    }
    return TRUE;
}
unsafe extern "C" fn schema_simpleType(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut simpleType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut name: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut ns: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    ns = get_attribute_ex(
        (*simpleType).properties as xmlAttrPtr,
        b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(ns.is_null()) {
        ns = tns;
    }
    name = get_attribute_ex(
        (*simpleType).properties as xmlAttrPtr,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(cur_type.is_null()) {
        let mut newType: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut ptr: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        newType = (if 0 != 0 {
            if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlType>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlType>() as size_t)
        }) as sdlTypePtr;
        memset(
            newType as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sdlType>() as size_t,
        );
        (*newType).kind = XSD_TYPEKIND_SIMPLE;
        if php_zend_type_core::ptr_is_present(name.is_null()) {
            (*newType).name = _estrdup(
                (*(*name).children).content as *mut ::core::ffi::c_char,
            );
            (*newType).namens = _estrdup(
                (*(*ns).children).content as *mut ::core::ffi::c_char,
            );
        } else {
            (*newType).name = _estrdup((*cur_type).name);
            (*newType).namens = _estrdup((*cur_type).namens);
        }
        ptr = zend_hash_next_index_insert_ptr(
            (*sdl).types,
            newType as *mut ::core::ffi::c_void,
        ) as sdlTypePtr;
        if php_zend_type_core::ptr_is_absent((*sdl).encoders.is_null()) {
            (*sdl).encoders = (if 0 != 0 {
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
            _zend_hash_init(
                (*sdl).encoders,
                0 as uint32_t,
                Some(delete_encoder as unsafe extern "C" fn(*mut zval) -> ()),
                0 as ::core::ffi::c_int != 0,
            );
        }
        (*cur_type).encode = (if 0 != 0 {
            if ::core::mem::size_of::<encode>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<encode>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<encode>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<encode>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<encode>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<encode>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<encode>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<encode>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<encode>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<encode>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<encode>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<encode>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<encode>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<encode>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<encode>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<encode>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<encode>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<encode>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<encode>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<encode>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<encode>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<encode>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<encode>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<encode>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<encode>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<encode>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<encode>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<encode>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<encode>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<encode>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<encode>() as usize <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<encode>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<encode>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<encode>() as size_t)
        }) as encodePtr;
        memset(
            (*cur_type).encode as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<encode>() as size_t,
        );
        (*(*cur_type).encode).details.ns = _estrdup((*newType).namens);
        (*(*cur_type).encode).details.type_str = _estrdup((*newType).name);
        if !(*(*cur_type).encode).details.ns.is_null() {
            (*(*cur_type).encode).details.clark_notation = zend_strpprintf(
                0 as size_t,
                b"{%s}%s\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*cur_type).encode).details.ns,
                (*(*cur_type).encode).details.type_str,
            );
        }
        (*(*cur_type).encode).details.sdl_type = ptr;
        (*(*cur_type).encode).to_xml = Some(
            sdl_guess_convert_xml
                as unsafe extern "C" fn(
                    encodeTypePtr,
                    *mut zval,
                    ::core::ffi::c_int,
                    xmlNodePtr,
                ) -> xmlNodePtr,
        )
            as Option<
                unsafe extern "C" fn(
                    encodeTypePtr,
                    *mut zval,
                    ::core::ffi::c_int,
                    xmlNodePtr,
                ) -> xmlNodePtr,
            >;
        (*(*cur_type).encode).to_zval = Some(
            sdl_guess_convert_zval
                as unsafe extern "C" fn(
                    *mut zval,
                    encodeTypePtr,
                    xmlNodePtr,
                ) -> *mut zval,
        )
            as Option<
                unsafe extern "C" fn(*mut zval, encodeTypePtr, xmlNodePtr) -> *mut zval,
            >;
        zend_hash_next_index_insert_ptr(
            (*sdl).encoders,
            (*cur_type).encode as *mut ::core::ffi::c_void,
        );
        cur_type = ptr;
    } else if php_zend_type_core::ptr_is_present(name.is_null()) {
        let mut newType_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut ptr_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        newType_0 = (if 0 != 0 {
            if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlType>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlType>() as size_t)
        }) as sdlTypePtr;
        memset(
            newType_0 as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sdlType>() as size_t,
        );
        (*newType_0).kind = XSD_TYPEKIND_SIMPLE;
        (*newType_0).name = _estrdup(
            (*(*name).children).content as *mut ::core::ffi::c_char,
        );
        (*newType_0).namens = _estrdup(
            (*(*ns).children).content as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent(cur_type.is_null()) {
            ptr_0 = zend_hash_next_index_insert_ptr(
                (*sdl).types,
                newType_0 as *mut ::core::ffi::c_void,
            ) as sdlTypePtr;
        } else {
            if php_zend_type_core::ptr_is_absent((*cur_type).elements.is_null()) {
                (*cur_type).elements = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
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
                _zend_hash_init(
                    (*cur_type).elements,
                    0 as uint32_t,
                    Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
            }
            ptr_0 = zend_hash_str_update_ptr(
                (*cur_type).elements,
                (*newType_0).name,
                strlen((*newType_0).name),
                newType_0 as *mut ::core::ffi::c_void,
            ) as sdlTypePtr;
        }
        cur_type = ptr_0;
        create_encoder(
            sdl,
            cur_type,
            (*(*ns).children).content,
            (*(*name).children).content,
        );
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: simpleType has no 'name' attribute\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    trav = (*simpleType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"restriction\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_simpleContent(
                sdl,
                tns,
                trav,
                cur_type,
                1 as ::core::ffi::c_int,
            );
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"list\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            (*cur_type).kind = XSD_TYPEKIND_LIST;
            schema_list(sdl, tns, trav, cur_type);
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"union\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            (*cur_type).kind = XSD_TYPEKIND_UNION;
            schema_union(sdl, tns, trav, cur_type);
            trav = (*trav).next as xmlNodePtr;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in simpleType\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: expected <restriction>, <list> or <union> in simpleType\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in simpleType\0" as *const u8
                as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_list(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut listType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut itemType: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    itemType = get_attribute_ex(
        (*listType).properties as xmlAttrPtr,
        b"itemType\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(itemType.is_null()) {
        let mut type_0: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        parse_namespace((*(*itemType).children).content, &raw mut type_0, &raw mut ns);
        nsptr = xmlSearchNs((*listType).doc as xmlDocPtr, listType, ns as *mut xmlChar);
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
            let mut newType: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
            newType = (if 0 != 0 {
                if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlType>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlType>() as size_t)
            }) as sdlTypePtr;
            memset(
                newType as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlType>() as size_t,
            );
            (*newType).name = _estrdup(type_0);
            (*newType).namens = _estrdup((*nsptr).href as *mut ::core::ffi::c_char);
            (*newType).encode = get_create_encoder(
                sdl,
                newType,
                (*nsptr).href,
                type_0 as *mut xmlChar,
            );
            if php_zend_type_core::ptr_is_absent((*cur_type).elements.is_null()) {
                (*cur_type).elements = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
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
                _zend_hash_init(
                    (*cur_type).elements,
                    0 as uint32_t,
                    Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
            }
            zend_hash_next_index_insert_ptr(
                (*cur_type).elements,
                newType as *mut ::core::ffi::c_void,
            );
        }
        if php_zend_type_core::ptr_is_present(ns.is_null()) {
            _efree(ns as *mut ::core::ffi::c_void);
        }
    }
    trav = (*listType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"simpleType\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        let mut newType_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        if php_zend_type_core::ptr_is_present(itemType.is_null()) {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: element has both 'itemType' attribute and subtype\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        newType_0 = (if 0 != 0 {
            if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlType>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlType>() as size_t)
        }) as sdlTypePtr;
        memset(
            newType_0 as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sdlType>() as size_t,
        );
        let mut buf: [::core::ffi::c_char; 21] = [0; 21];
        let mut res: *mut ::core::ffi::c_char = zend_print_long_to_buf(
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize)),
            zend_hash_num_elements((*sdl).types) as zend_long,
        );
        let mut str: *mut ::core::ffi::c_char = (if 0 != 0 {
            if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
                .wrapping_add(
                    (&raw mut buf as *mut ::core::ffi::c_char)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                as isize,
                        )
                        .offset_from(res) as ::core::ffi::c_long as usize,
                ) <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(
                            (&raw mut buf as *mut ::core::ffi::c_char)
                                .offset(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                        as isize,
                                )
                                .offset_from(res) as ::core::ffi::c_long as size_t,
                        ),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(
                            (&raw mut buf as *mut ::core::ffi::c_char)
                                .offset(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                        as isize,
                                )
                                .offset_from(res) as ::core::ffi::c_long as size_t,
                        ),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as size_t,
                    ),
            )
        }) as *mut ::core::ffi::c_char;
        memcpy(
            str as *mut ::core::ffi::c_void,
            b"anonymous\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        memcpy(
            str
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize as isize,
                )
                .offset(-(1 as ::core::ffi::c_int as isize)) as *mut ::core::ffi::c_void,
            res as *const ::core::ffi::c_void,
            (&raw mut buf as *mut ::core::ffi::c_char)
                .offset(
                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize as isize,
                )
                .offset_from(res) as ::core::ffi::c_long as size_t,
        );
        (*newType_0).name = str;
        (*newType_0).namens = _estrdup(
            (*(*tns).children).content as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent((*cur_type).elements.is_null()) {
            (*cur_type).elements = (if 0 != 0 {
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
            _zend_hash_init(
                (*cur_type).elements,
                0 as uint32_t,
                Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
                0 as ::core::ffi::c_int != 0,
            );
        }
        zend_hash_next_index_insert_ptr(
            (*cur_type).elements,
            newType_0 as *mut ::core::ffi::c_void,
        );
        schema_simpleType(sdl, tns, trav, newType_0);
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in list\0" as *const u8
                as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_union(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut unionType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut memberTypes: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    memberTypes = get_attribute_ex(
        (*unionType).properties as xmlAttrPtr,
        b"memberTypes\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(memberTypes.is_null()) {
        let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut start: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut next: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut type_0: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        str = _estrdup((*(*memberTypes).children).content as *mut ::core::ffi::c_char);
        whiteSpace_collapse(str as *mut xmlChar);
        start = str;
        while php_zend_type_core::ptr_is_present(start.is_null()) && *start as ::core::ffi::c_int != '\0' as i32 {
            end = strchr(start, ' ' as i32);
            if php_zend_type_core::ptr_is_absent(end.is_null()) {
                next = ::core::ptr::null_mut::<::core::ffi::c_char>();
            } else {
                *end = '\0' as i32 as ::core::ffi::c_char;
                next = end.offset(1 as ::core::ffi::c_int as isize);
            }
            parse_namespace(start as *mut xmlChar, &raw mut type_0, &raw mut ns);
            nsptr = xmlSearchNs(
                (*unionType).doc as xmlDocPtr,
                unionType,
                ns as *mut xmlChar,
            );
            if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
                let mut newType: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
                newType = (if 0 != 0 {
                    if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<sdlType>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
                    } else {
                        _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
                    }
                } else {
                    _emalloc(::core::mem::size_of::<sdlType>() as size_t)
                }) as sdlTypePtr;
                memset(
                    newType as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<sdlType>() as size_t,
                );
                (*newType).name = _estrdup(type_0);
                (*newType).namens = _estrdup((*nsptr).href as *mut ::core::ffi::c_char);
                (*newType).encode = get_create_encoder(
                    sdl,
                    newType,
                    (*nsptr).href,
                    type_0 as *mut xmlChar,
                );
                if php_zend_type_core::ptr_is_absent((*cur_type).elements.is_null()) {
                    (*cur_type).elements = (if 0 != 0 {
                        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 3072 as usize
                        {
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
                    _zend_hash_init(
                        (*cur_type).elements,
                        0 as uint32_t,
                        Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                zend_hash_next_index_insert_ptr(
                    (*cur_type).elements,
                    newType as *mut ::core::ffi::c_void,
                );
            }
            if php_zend_type_core::ptr_is_present(ns.is_null()) {
                _efree(ns as *mut ::core::ffi::c_void);
            }
            start = next;
        }
        _efree(str as *mut ::core::ffi::c_void);
    }
    trav = (*unionType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"simpleType\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            let mut newType_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
            newType_0 = (if 0 != 0 {
                if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlType>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlType>() as size_t)
            }) as sdlTypePtr;
            memset(
                newType_0 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlType>() as size_t,
            );
            let mut buf: [::core::ffi::c_char; 21] = [0; 21];
            let mut res: *mut ::core::ffi::c_char = zend_print_long_to_buf(
                (&raw mut buf as *mut ::core::ffi::c_char)
                    .offset(
                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                            as isize,
                    )
                    .offset(-(1 as ::core::ffi::c_int as isize)),
                zend_hash_num_elements((*sdl).types) as zend_long,
            );
            let mut str_0: *mut ::core::ffi::c_char = (if 0 != 0 {
                if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t)
                            .wrapping_add(
                                (&raw mut buf as *mut ::core::ffi::c_char)
                                    .offset(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                            as isize,
                                    )
                                    .offset_from(res) as ::core::ffi::c_long as size_t,
                            ),
                    )
                } else {
                    _emalloc_huge(
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t)
                            .wrapping_add(
                                (&raw mut buf as *mut ::core::ffi::c_char)
                                    .offset(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                            as isize,
                                    )
                                    .offset_from(res) as ::core::ffi::c_long as size_t,
                            ),
                    )
                }
            } else {
                _emalloc(
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(
                            (&raw mut buf as *mut ::core::ffi::c_char)
                                .offset(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                        as isize,
                                )
                                .offset_from(res) as ::core::ffi::c_long as size_t,
                        ),
                )
            }) as *mut ::core::ffi::c_char;
            memcpy(
                str_0 as *mut ::core::ffi::c_void,
                b"anonymous\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            memcpy(
                str_0
                    .offset(
                        ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize
                            as isize,
                    )
                    .offset(-(1 as ::core::ffi::c_int as isize))
                    as *mut ::core::ffi::c_void,
                res as *const ::core::ffi::c_void,
                (&raw mut buf as *mut ::core::ffi::c_char)
                    .offset(
                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                            as isize,
                    )
                    .offset_from(res) as ::core::ffi::c_long as size_t,
            );
            (*newType_0).name = str_0;
            (*newType_0).namens = _estrdup(
                (*(*tns).children).content as *mut ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_absent((*cur_type).elements.is_null()) {
                (*cur_type).elements = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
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
                _zend_hash_init(
                    (*cur_type).elements,
                    0 as uint32_t,
                    Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
            }
            zend_hash_next_index_insert_ptr(
                (*cur_type).elements,
                newType_0 as *mut ::core::ffi::c_void,
            );
            schema_simpleType(sdl, tns, trav, newType_0);
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in union\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in union\0" as *const u8
                as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_simpleContent(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut simpCompType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    trav = (*simpCompType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"restriction\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            (*cur_type).kind = XSD_TYPEKIND_RESTRICTION;
            schema_restriction_simpleContent(
                sdl,
                tns,
                trav,
                cur_type,
                0 as ::core::ffi::c_int,
            );
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"extension\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            (*cur_type).kind = XSD_TYPEKIND_EXTENSION;
            schema_extension_simpleContent(sdl, tns, trav, cur_type);
            trav = (*trav).next as xmlNodePtr;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in simpleContent\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: expected <restriction> or <extension> in simpleContent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in simpleContent\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_restriction_simpleContent(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut restType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
    mut simpleType: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut base: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    base = get_attribute_ex(
        (*restType).properties as xmlAttrPtr,
        b"base\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(base.is_null()) {
        let mut type_0: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        parse_namespace((*(*base).children).content, &raw mut type_0, &raw mut ns);
        nsptr = xmlSearchNs((*restType).doc as xmlDocPtr, restType, ns as *mut xmlChar);
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
            (*cur_type).encode = get_create_encoder(
                sdl,
                cur_type,
                (*nsptr).href,
                type_0 as *mut xmlChar,
            );
        }
        if php_zend_type_core::ptr_is_present(ns.is_null()) {
            _efree(ns as *mut ::core::ffi::c_void);
        }
    } else if php_zend_type_core::value_is_zero(simpleType) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: restriction has no 'base' attribute\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent((*cur_type).restrictions.is_null()) {
        (*cur_type).restrictions = (if 0 != 0 {
            if ::core::mem::size_of::<sdlRestrictions>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlRestrictions>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlRestrictions>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlRestrictions>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlRestrictions>() as size_t)
        }) as sdlRestrictionsPtr;
        memset(
            (*cur_type).restrictions as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sdlRestrictions>() as size_t,
        );
    }
    trav = (*restType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"simpleType\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        schema_simpleType(sdl, tns, trav, cur_type);
        trav = (*trav).next as xmlNodePtr;
    }
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"minExclusive\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_var_int(
                trav,
                &raw mut (*(*cur_type).restrictions).minExclusive,
            );
        } else if node_is_equal_xsd(
            trav,
            b"minInclusive\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_var_int(
                trav,
                &raw mut (*(*cur_type).restrictions).minInclusive,
            );
        } else if node_is_equal_xsd(
            trav,
            b"maxExclusive\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_var_int(
                trav,
                &raw mut (*(*cur_type).restrictions).maxExclusive,
            );
        } else if node_is_equal_xsd(
            trav,
            b"maxInclusive\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_var_int(
                trav,
                &raw mut (*(*cur_type).restrictions).maxInclusive,
            );
        } else if node_is_equal_xsd(
            trav,
            b"totalDigits\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_var_int(
                trav,
                &raw mut (*(*cur_type).restrictions).totalDigits,
            );
        } else if node_is_equal_xsd(
            trav,
            b"fractionDigits\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_var_int(
                trav,
                &raw mut (*(*cur_type).restrictions).fractionDigits,
            );
        } else if node_is_equal_xsd(
            trav,
            b"length\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_var_int(
                trav,
                &raw mut (*(*cur_type).restrictions).length,
            );
        } else if node_is_equal_xsd(
            trav,
            b"minLength\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_var_int(
                trav,
                &raw mut (*(*cur_type).restrictions).minLength,
            );
        } else if node_is_equal_xsd(
            trav,
            b"maxLength\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_var_int(
                trav,
                &raw mut (*(*cur_type).restrictions).maxLength,
            );
        } else if node_is_equal_xsd(
            trav,
            b"whiteSpace\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_var_char(
                trav,
                &raw mut (*(*cur_type).restrictions).whiteSpace,
            );
        } else if node_is_equal_xsd(
            trav,
            b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_restriction_var_char(
                trav,
                &raw mut (*(*cur_type).restrictions).pattern,
            );
        } else {
            if !node_is_equal_xsd(
                trav,
                b"enumeration\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                break;
            }
            let mut enumval: sdlRestrictionCharPtr = ::core::ptr::null_mut::<
                _sdlRestrictionChar,
            >();
            schema_restriction_var_char(trav, &raw mut enumval);
            if (*(*cur_type).restrictions).enumeration.is_null() {
                (*(*cur_type).restrictions).enumeration = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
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
                _zend_hash_init(
                    (*(*cur_type).restrictions).enumeration,
                    0 as uint32_t,
                    Some(
                        delete_restriction_var_char
                            as unsafe extern "C" fn(*mut zval) -> (),
                    ),
                    0 as ::core::ffi::c_int != 0,
                );
            }
            if zend_hash_str_add_ptr(
                    (*(*cur_type).restrictions).enumeration,
                    (*enumval).value,
                    strlen((*enumval).value),
                    enumval as *mut ::core::ffi::c_void,
                )
                .is_null()
            {
                delete_restriction_var_char_int(enumval);
            }
        }
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::value_is_zero(simpleType) {
        while php_zend_type_core::ptr_is_present(trav.is_null()) {
            if node_is_equal_xsd(
                trav,
                b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                schema_attribute(
                    sdl,
                    tns,
                    trav,
                    cur_type,
                    ::core::ptr::null_mut::<sdlCtx>(),
                );
            } else if node_is_equal_xsd(
                trav,
                b"attributeGroup\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                schema_attributeGroup(
                    sdl,
                    tns,
                    trav,
                    cur_type,
                    ::core::ptr::null_mut::<sdlCtx>(),
                );
            } else if node_is_equal_xsd(
                trav,
                b"anyAttribute\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                trav = (*trav).next as xmlNodePtr;
                break;
            } else {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: unexpected <%s> in restriction\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*trav).name,
                );
            }
            trav = (*trav).next as xmlNodePtr;
        }
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in restriction\0" as *const u8
                as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_restriction_complexContent(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut restType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
) -> ::core::ffi::c_int {
    let mut base: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    base = get_attribute_ex(
        (*restType).properties as xmlAttrPtr,
        b"base\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(base.is_null()) {
        let mut type_0: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        parse_namespace((*(*base).children).content, &raw mut type_0, &raw mut ns);
        nsptr = xmlSearchNs((*restType).doc as xmlDocPtr, restType, ns as *mut xmlChar);
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
            (*cur_type).encode = get_create_encoder(
                sdl,
                cur_type,
                (*nsptr).href,
                type_0 as *mut xmlChar,
            );
        }
        if php_zend_type_core::ptr_is_present(ns.is_null()) {
            _efree(ns as *mut ::core::ffi::c_void);
        }
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: restriction has no 'base' attribute\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    trav = (*restType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"group\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_group(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<_sdlContentModel>(),
            );
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"all\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_all(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<_sdlContentModel>(),
            );
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"choice\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_choice(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<_sdlContentModel>(),
            );
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"sequence\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_sequence(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<_sdlContentModel>(),
            );
            trav = (*trav).next as xmlNodePtr;
        }
    }
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_attribute(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<sdlCtx>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"attributeGroup\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_attributeGroup(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<sdlCtx>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"anyAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            trav = (*trav).next as xmlNodePtr;
            break;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in restriction\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in restriction\0" as *const u8
                as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_restriction_var_int(
    mut val: xmlNodePtr,
    mut valptr: *mut sdlRestrictionIntPtr,
) -> ::core::ffi::c_int {
    let mut fixed: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut value: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent((*valptr).is_null()) {
        *valptr = (if 0 != 0 {
            if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 16 as usize
            {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 24 as usize
            {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 32 as usize
            {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 40 as usize
            {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 48 as usize
            {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 56 as usize
            {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 64 as usize
            {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 80 as usize
            {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize <= 96 as usize
            {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlRestrictionInt>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlRestrictionInt>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlRestrictionInt>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlRestrictionInt>() as size_t)
        }) as sdlRestrictionIntPtr;
    }
    memset(
        *valptr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sdlRestrictionInt>() as size_t,
    );
    fixed = get_attribute_ex(
        (*val).properties as xmlAttrPtr,
        b"fixed\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    (**valptr).fixed = FALSE as ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(fixed.is_null()) {
        if strncmp(
            (*(*fixed).children).content as *mut ::core::ffi::c_char,
            b"true\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
        ) == 0
            || strncmp(
                (*(*fixed).children).content as *mut ::core::ffi::c_char,
                b"1\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t,
            ) == 0
        {
            (**valptr).fixed = TRUE as ::core::ffi::c_char;
        }
    }
    value = get_attribute_ex(
        (*val).properties as xmlAttrPtr,
        b"value\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(value.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: missing restriction value\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    (**valptr).value = atoi((*(*value).children).content as *mut ::core::ffi::c_char);
    return TRUE;
}
unsafe extern "C" fn schema_restriction_var_char(
    mut val: xmlNodePtr,
    mut valptr: *mut sdlRestrictionCharPtr,
) -> ::core::ffi::c_int {
    let mut fixed: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut value: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    if php_zend_type_core::ptr_is_absent((*valptr).is_null()) {
        *valptr = (if 0 != 0 {
            if ::core::mem::size_of::<sdlRestrictionChar>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 16 as usize
            {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 24 as usize
            {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 32 as usize
            {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 40 as usize
            {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 48 as usize
            {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 56 as usize
            {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 64 as usize
            {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 80 as usize
            {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 96 as usize
            {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlRestrictionChar>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlRestrictionChar>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlRestrictionChar>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlRestrictionChar>() as size_t)
        }) as sdlRestrictionCharPtr;
    }
    memset(
        *valptr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sdlRestrictionChar>() as size_t,
    );
    fixed = get_attribute_ex(
        (*val).properties as xmlAttrPtr,
        b"fixed\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    (**valptr).fixed = FALSE as ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(fixed.is_null()) {
        if strncmp(
            (*(*fixed).children).content as *mut ::core::ffi::c_char,
            b"true\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
        ) == 0
            || strncmp(
                (*(*fixed).children).content as *mut ::core::ffi::c_char,
                b"1\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t,
            ) == 0
        {
            (**valptr).fixed = TRUE as ::core::ffi::c_char;
        }
    }
    value = get_attribute_ex(
        (*val).properties as xmlAttrPtr,
        b"value\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(value.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: missing restriction value\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    (**valptr).value = _estrdup(
        (*(*value).children).content as *mut ::core::ffi::c_char,
    );
    return TRUE;
}
unsafe extern "C" fn schema_extension_simpleContent(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut extType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut base: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    base = get_attribute_ex(
        (*extType).properties as xmlAttrPtr,
        b"base\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(base.is_null()) {
        let mut type_0: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        parse_namespace((*(*base).children).content, &raw mut type_0, &raw mut ns);
        nsptr = xmlSearchNs((*extType).doc as xmlDocPtr, extType, ns as *mut xmlChar);
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
            (*cur_type).encode = get_create_encoder(
                sdl,
                cur_type,
                (*nsptr).href,
                type_0 as *mut xmlChar,
            );
        }
        if php_zend_type_core::ptr_is_present(ns.is_null()) {
            _efree(ns as *mut ::core::ffi::c_void);
        }
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: extension has no 'base' attribute\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    trav = (*extType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_attribute(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<sdlCtx>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"attributeGroup\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_attributeGroup(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<sdlCtx>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"anyAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            trav = (*trav).next as xmlNodePtr;
            break;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in extension\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in extension\0" as *const u8
                as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_extension_complexContent(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut extType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut base: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    base = get_attribute_ex(
        (*extType).properties as xmlAttrPtr,
        b"base\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(base.is_null()) {
        let mut type_0: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        parse_namespace((*(*base).children).content, &raw mut type_0, &raw mut ns);
        nsptr = xmlSearchNs((*extType).doc as xmlDocPtr, extType, ns as *mut xmlChar);
        if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
            (*cur_type).encode = get_create_encoder(
                sdl,
                cur_type,
                (*nsptr).href,
                type_0 as *mut xmlChar,
            );
        }
        if php_zend_type_core::ptr_is_present(ns.is_null()) {
            _efree(ns as *mut ::core::ffi::c_void);
        }
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: extension has no 'base' attribute\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    trav = (*extType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"group\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_group(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<_sdlContentModel>(),
            );
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"all\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_all(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<_sdlContentModel>(),
            );
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"choice\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_choice(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<_sdlContentModel>(),
            );
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"sequence\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_sequence(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<_sdlContentModel>(),
            );
            trav = (*trav).next as xmlNodePtr;
        }
    }
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_attribute(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<sdlCtx>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"attributeGroup\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_attributeGroup(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<sdlCtx>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"anyAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            trav = (*trav).next as xmlNodePtr;
            break;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in extension\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in extension\0" as *const u8
                as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn schema_min_max(
    mut node: xmlNodePtr,
    mut model: sdlContentModelPtr,
) {
    let mut attr: xmlAttrPtr = get_attribute_ex(
        (*node).properties as xmlAttrPtr,
        b"minOccurs\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(attr.is_null()) {
        (*model).min_occurs = atoi(
            (*(*attr).children).content as *mut ::core::ffi::c_char,
        );
    } else {
        (*model).min_occurs = 1 as ::core::ffi::c_int;
    }
    attr = get_attribute_ex(
        (*node).properties as xmlAttrPtr,
        b"maxOccurs\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(attr.is_null()) {
        if strncmp(
            (*(*attr).children).content as *mut ::core::ffi::c_char,
            b"unbounded\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t,
        ) == 0
        {
            (*model).max_occurs = -(1 as ::core::ffi::c_int);
        } else {
            (*model).max_occurs = atoi(
                (*(*attr).children).content as *mut ::core::ffi::c_char,
            );
        }
    } else {
        (*model).max_occurs = 1 as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn schema_all(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut all: xmlNodePtr,
    mut cur_type: sdlTypePtr,
    mut model: sdlContentModelPtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut newModel: sdlContentModelPtr = ::core::ptr::null_mut::<_sdlContentModel>();
    newModel = (if 0 != 0 {
        if ::core::mem::size_of::<sdlContentModel>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<sdlContentModel>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<sdlContentModel>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<sdlContentModel>() as size_t)
    }) as sdlContentModelPtr;
    (*newModel).kind = XSD_CONTENT_ALL;
    (*newModel).u.content = (if 0 != 0 {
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
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(
        (*newModel).u.content,
        0 as uint32_t,
        Some(delete_model as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    if php_zend_type_core::ptr_is_absent(model.is_null()) {
        (*cur_type).model = newModel;
    } else {
        zend_hash_next_index_insert_ptr(
            (*model).u.content,
            newModel as *mut ::core::ffi::c_void,
        );
    }
    schema_min_max(all, newModel);
    trav = (*all).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"element\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_element(sdl, tns, trav, cur_type, newModel);
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in all\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
        trav = (*trav).next as xmlNodePtr;
    }
    return TRUE;
}
unsafe extern "C" fn schema_group(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut groupType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
    mut model: sdlContentModelPtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut ns: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut name: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut ref_0: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut newModel: sdlContentModelPtr = ::core::ptr::null_mut::<_sdlContentModel>();
    ns = get_attribute_ex(
        (*groupType).properties as xmlAttrPtr,
        b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(ns.is_null()) {
        ns = tns;
    }
    name = get_attribute_ex(
        (*groupType).properties as xmlAttrPtr,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(name.is_null()) {
        ref_0 = get_attribute_ex(
            (*groupType).properties as xmlAttrPtr,
            b"ref\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        name = ref_0;
    }
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        let mut key: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
            let mut type_0: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let mut ns_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
            parse_namespace(
                (*(*ref_0).children).content,
                &raw mut type_0,
                &raw mut ns_0,
            );
            nsptr = xmlSearchNs(
                (*groupType).doc as xmlDocPtr,
                groupType,
                ns_0 as *mut xmlChar,
            );
            if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
                smart_str_appends(
                    &raw mut key,
                    (*nsptr).href as *mut ::core::ffi::c_char,
                );
            } else {
                let mut ns_1: xmlAttrPtr = get_attribute_ex(
                    (*groupType).properties as xmlAttrPtr,
                    b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_absent(ns_1.is_null()) {
                    ns_1 = tns;
                }
                if php_zend_type_core::ptr_is_present(ns_1.is_null()) {
                    smart_str_appends(
                        &raw mut key,
                        (*(*ns_1).children).content as *mut ::core::ffi::c_char,
                    );
                }
            }
            smart_str_appendc(&raw mut key, ':' as i32 as ::core::ffi::c_char);
            smart_str_appends(&raw mut key, type_0);
            smart_str_0(&raw mut key);
            newModel = (if 0 != 0 {
                if ::core::mem::size_of::<sdlContentModel>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlContentModel>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlContentModel>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlContentModel>() as size_t)
            }) as sdlContentModelPtr;
            (*newModel).kind = XSD_CONTENT_GROUP_REF;
            (*newModel).u.group_ref = _estrndup(
                &raw mut (*key.s).val as *mut ::core::ffi::c_char,
                (*key.s).len,
            );
            if php_zend_type_core::ptr_is_present(ns_0.is_null()) {
                _efree(ns_0 as *mut ::core::ffi::c_void);
            }
        } else {
            newModel = (if 0 != 0 {
                if ::core::mem::size_of::<sdlContentModel>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlContentModel>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlContentModel>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlContentModel>() as size_t)
            }) as sdlContentModelPtr;
            (*newModel).kind = XSD_CONTENT_SEQUENCE;
            (*newModel).u.content = (if 0 != 0 {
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
            _zend_hash_init(
                (*newModel).u.content,
                0 as uint32_t,
                Some(delete_model as unsafe extern "C" fn(*mut zval) -> ()),
                0 as ::core::ffi::c_int != 0,
            );
            smart_str_appends(
                &raw mut key,
                (*(*ns).children).content as *mut ::core::ffi::c_char,
            );
            smart_str_appendc(&raw mut key, ':' as i32 as ::core::ffi::c_char);
            smart_str_appends(
                &raw mut key,
                (*(*name).children).content as *mut ::core::ffi::c_char,
            );
            smart_str_0(&raw mut key);
        }
        if php_zend_type_core::ptr_is_absent(cur_type.is_null()) {
            let mut newType: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
            newType = (if 0 != 0 {
                if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlType>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlType>() as size_t)
            }) as sdlTypePtr;
            memset(
                newType as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlType>() as size_t,
            );
            if php_zend_type_core::ptr_is_absent((*sdl).groups.is_null()) {
                (*sdl).groups = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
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
                _zend_hash_init(
                    (*sdl).groups,
                    0 as uint32_t,
                    Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
            }
            if zend_hash_add_ptr(
                    (*sdl).groups,
                    key.s as *mut zend_string,
                    newType as *mut ::core::ffi::c_void,
                )
                .is_null()
            {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: group '%s' already defined\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*key.s).val as *mut ::core::ffi::c_char,
                );
            }
            cur_type = newType;
        }
        smart_str_free(&raw mut key);
        if php_zend_type_core::ptr_is_absent(model.is_null()) {
            (*cur_type).model = newModel;
        } else {
            zend_hash_next_index_insert_ptr(
                (*model).u.content,
                newModel as *mut ::core::ffi::c_void,
            );
        }
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: group has no 'name' nor 'ref' attributes\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    schema_min_max(groupType, newModel);
    trav = (*groupType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"choice\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: group has both 'ref' attribute and subcontent\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            (*newModel).kind = XSD_CONTENT_CHOICE;
            schema_choice(sdl, tns, trav, cur_type, newModel);
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"sequence\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: group has both 'ref' attribute and subcontent\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            (*newModel).kind = XSD_CONTENT_SEQUENCE;
            schema_sequence(sdl, tns, trav, cur_type, newModel);
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"all\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: group has both 'ref' attribute and subcontent\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            (*newModel).kind = XSD_CONTENT_ALL;
            schema_all(sdl, tns, trav, cur_type, newModel);
            trav = (*trav).next as xmlNodePtr;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in group\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in group\0" as *const u8
                as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_choice(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut choiceType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
    mut model: sdlContentModelPtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut newModel: sdlContentModelPtr = ::core::ptr::null_mut::<_sdlContentModel>();
    newModel = (if 0 != 0 {
        if ::core::mem::size_of::<sdlContentModel>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<sdlContentModel>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<sdlContentModel>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<sdlContentModel>() as size_t)
    }) as sdlContentModelPtr;
    (*newModel).kind = XSD_CONTENT_CHOICE;
    (*newModel).u.content = (if 0 != 0 {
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
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(
        (*newModel).u.content,
        0 as uint32_t,
        Some(delete_model as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    if php_zend_type_core::ptr_is_absent(model.is_null()) {
        (*cur_type).model = newModel;
    } else {
        zend_hash_next_index_insert_ptr(
            (*model).u.content,
            newModel as *mut ::core::ffi::c_void,
        );
    }
    schema_min_max(choiceType, newModel);
    trav = (*choiceType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"element\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_element(sdl, tns, trav, cur_type, newModel);
        } else if node_is_equal_xsd(
            trav,
            b"group\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_group(sdl, tns, trav, cur_type, newModel);
        } else if node_is_equal_xsd(
            trav,
            b"choice\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_choice(sdl, tns, trav, cur_type, newModel);
        } else if node_is_equal_xsd(
            trav,
            b"sequence\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_sequence(sdl, tns, trav, cur_type, newModel);
        } else if node_is_equal_xsd(
            trav,
            b"any\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_any(sdl, tns, trav, cur_type, newModel);
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in choice\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
        trav = (*trav).next as xmlNodePtr;
    }
    return TRUE;
}
unsafe extern "C" fn schema_sequence(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut seqType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
    mut model: sdlContentModelPtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut newModel: sdlContentModelPtr = ::core::ptr::null_mut::<_sdlContentModel>();
    newModel = (if 0 != 0 {
        if ::core::mem::size_of::<sdlContentModel>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<sdlContentModel>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<sdlContentModel>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<sdlContentModel>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<sdlContentModel>() as size_t)
    }) as sdlContentModelPtr;
    (*newModel).kind = XSD_CONTENT_SEQUENCE;
    (*newModel).u.content = (if 0 != 0 {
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
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(
        (*newModel).u.content,
        0 as uint32_t,
        Some(delete_model as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    if php_zend_type_core::ptr_is_absent(model.is_null()) {
        (*cur_type).model = newModel;
    } else {
        zend_hash_next_index_insert_ptr(
            (*model).u.content,
            newModel as *mut ::core::ffi::c_void,
        );
    }
    schema_min_max(seqType, newModel);
    trav = (*seqType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"element\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_element(sdl, tns, trav, cur_type, newModel);
        } else if node_is_equal_xsd(
            trav,
            b"group\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_group(sdl, tns, trav, cur_type, newModel);
        } else if node_is_equal_xsd(
            trav,
            b"choice\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_choice(sdl, tns, trav, cur_type, newModel);
        } else if node_is_equal_xsd(
            trav,
            b"sequence\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_sequence(sdl, tns, trav, cur_type, newModel);
        } else if node_is_equal_xsd(
            trav,
            b"any\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_any(sdl, tns, trav, cur_type, newModel);
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in sequence\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
        trav = (*trav).next as xmlNodePtr;
    }
    return TRUE;
}
unsafe extern "C" fn schema_any(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut anyType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
    mut model: sdlContentModelPtr,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(model.is_null()) {
        let mut newModel: sdlContentModelPtr = ::core::ptr::null_mut::<
            _sdlContentModel,
        >();
        newModel = (if 0 != 0 {
            if ::core::mem::size_of::<sdlContentModel>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlContentModel>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlContentModel>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlContentModel>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlContentModel>() as size_t)
        }) as sdlContentModelPtr;
        (*newModel).kind = XSD_CONTENT_ANY;
        schema_min_max(anyType, newModel);
        zend_hash_next_index_insert_ptr(
            (*model).u.content,
            newModel as *mut ::core::ffi::c_void,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_complexContent(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut compCont: xmlNodePtr,
    mut cur_type: sdlTypePtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    trav = (*compCont).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"restriction\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            (*cur_type).kind = XSD_TYPEKIND_RESTRICTION;
            schema_restriction_complexContent(sdl, tns, trav, cur_type);
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"extension\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            (*cur_type).kind = XSD_TYPEKIND_EXTENSION;
            schema_extension_complexContent(sdl, tns, trav, cur_type);
            trav = (*trav).next as xmlNodePtr;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in complexContent\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: <restriction> or <extension> expected in complexContent\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in complexContent\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_complexType(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut compType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attrs: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut name: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut ns: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    attrs = (*compType).properties as xmlAttrPtr;
    ns = get_attribute_ex(
        attrs,
        b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(ns.is_null()) {
        ns = tns;
    }
    name = get_attribute_ex(
        attrs,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(cur_type.is_null()) {
        let mut newType: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut ptr: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        newType = (if 0 != 0 {
            if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlType>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlType>() as size_t)
        }) as sdlTypePtr;
        memset(
            newType as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sdlType>() as size_t,
        );
        (*newType).kind = XSD_TYPEKIND_COMPLEX;
        if php_zend_type_core::ptr_is_present(name.is_null()) {
            (*newType).name = _estrdup(
                (*(*name).children).content as *mut ::core::ffi::c_char,
            );
            (*newType).namens = _estrdup(
                (*(*ns).children).content as *mut ::core::ffi::c_char,
            );
        } else {
            (*newType).name = _estrdup((*cur_type).name);
            (*newType).namens = _estrdup((*cur_type).namens);
        }
        ptr = zend_hash_next_index_insert_ptr(
            (*sdl).types,
            newType as *mut ::core::ffi::c_void,
        ) as sdlTypePtr;
        if php_zend_type_core::ptr_is_absent((*sdl).encoders.is_null()) {
            (*sdl).encoders = (if 0 != 0 {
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
            _zend_hash_init(
                (*sdl).encoders,
                0 as uint32_t,
                Some(delete_encoder as unsafe extern "C" fn(*mut zval) -> ()),
                0 as ::core::ffi::c_int != 0,
            );
        }
        (*cur_type).encode = (if 0 != 0 {
            if ::core::mem::size_of::<encode>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<encode>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<encode>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<encode>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<encode>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<encode>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<encode>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<encode>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<encode>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<encode>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<encode>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<encode>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<encode>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<encode>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<encode>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<encode>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<encode>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<encode>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<encode>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<encode>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<encode>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<encode>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<encode>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<encode>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<encode>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<encode>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<encode>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<encode>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<encode>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<encode>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<encode>() as usize <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<encode>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<encode>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<encode>() as size_t)
        }) as encodePtr;
        memset(
            (*cur_type).encode as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<encode>() as size_t,
        );
        (*(*cur_type).encode).details.ns = _estrdup((*newType).namens);
        (*(*cur_type).encode).details.type_str = _estrdup((*newType).name);
        if !(*(*cur_type).encode).details.ns.is_null() {
            (*(*cur_type).encode).details.clark_notation = zend_strpprintf(
                0 as size_t,
                b"{%s}%s\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*cur_type).encode).details.ns,
                (*(*cur_type).encode).details.type_str,
            );
        }
        (*(*cur_type).encode).details.sdl_type = ptr;
        (*(*cur_type).encode).to_xml = Some(
            sdl_guess_convert_xml
                as unsafe extern "C" fn(
                    encodeTypePtr,
                    *mut zval,
                    ::core::ffi::c_int,
                    xmlNodePtr,
                ) -> xmlNodePtr,
        )
            as Option<
                unsafe extern "C" fn(
                    encodeTypePtr,
                    *mut zval,
                    ::core::ffi::c_int,
                    xmlNodePtr,
                ) -> xmlNodePtr,
            >;
        (*(*cur_type).encode).to_zval = Some(
            sdl_guess_convert_zval
                as unsafe extern "C" fn(
                    *mut zval,
                    encodeTypePtr,
                    xmlNodePtr,
                ) -> *mut zval,
        )
            as Option<
                unsafe extern "C" fn(*mut zval, encodeTypePtr, xmlNodePtr) -> *mut zval,
            >;
        zend_hash_next_index_insert_ptr(
            (*sdl).encoders,
            (*cur_type).encode as *mut ::core::ffi::c_void,
        );
        cur_type = ptr;
    } else if php_zend_type_core::ptr_is_present(name.is_null()) {
        let mut newType_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut ptr_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        newType_0 = (if 0 != 0 {
            if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlType>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlType>() as size_t)
        }) as sdlTypePtr;
        memset(
            newType_0 as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sdlType>() as size_t,
        );
        (*newType_0).kind = XSD_TYPEKIND_COMPLEX;
        (*newType_0).name = _estrdup(
            (*(*name).children).content as *mut ::core::ffi::c_char,
        );
        (*newType_0).namens = _estrdup(
            (*(*ns).children).content as *mut ::core::ffi::c_char,
        );
        ptr_0 = zend_hash_next_index_insert_ptr(
            (*sdl).types,
            newType_0 as *mut ::core::ffi::c_void,
        ) as sdlTypePtr;
        cur_type = ptr_0;
        create_encoder(
            sdl,
            cur_type,
            (*(*ns).children).content,
            (*(*name).children).content,
        );
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: complexType has no 'name' attribute\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FALSE;
    }
    trav = (*compType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"simpleContent\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_simpleContent(sdl, tns, trav, cur_type);
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"complexContent\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            schema_complexContent(sdl, tns, trav, cur_type);
            trav = (*trav).next as xmlNodePtr;
        } else {
            if node_is_equal_xsd(
                trav,
                b"group\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                schema_group(
                    sdl,
                    tns,
                    trav,
                    cur_type,
                    ::core::ptr::null_mut::<_sdlContentModel>(),
                );
                trav = (*trav).next as xmlNodePtr;
            } else if node_is_equal_xsd(
                trav,
                b"all\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                schema_all(
                    sdl,
                    tns,
                    trav,
                    cur_type,
                    ::core::ptr::null_mut::<_sdlContentModel>(),
                );
                trav = (*trav).next as xmlNodePtr;
            } else if node_is_equal_xsd(
                trav,
                b"choice\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                schema_choice(
                    sdl,
                    tns,
                    trav,
                    cur_type,
                    ::core::ptr::null_mut::<_sdlContentModel>(),
                );
                trav = (*trav).next as xmlNodePtr;
            } else if node_is_equal_xsd(
                trav,
                b"sequence\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                schema_sequence(
                    sdl,
                    tns,
                    trav,
                    cur_type,
                    ::core::ptr::null_mut::<_sdlContentModel>(),
                );
                trav = (*trav).next as xmlNodePtr;
            }
            while php_zend_type_core::ptr_is_present(trav.is_null()) {
                if node_is_equal_xsd(
                    trav,
                    b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
                ) {
                    schema_attribute(
                        sdl,
                        tns,
                        trav,
                        cur_type,
                        ::core::ptr::null_mut::<sdlCtx>(),
                    );
                } else if node_is_equal_xsd(
                    trav,
                    b"attributeGroup\0" as *const u8 as *const ::core::ffi::c_char,
                ) {
                    schema_attributeGroup(
                        sdl,
                        tns,
                        trav,
                        cur_type,
                        ::core::ptr::null_mut::<sdlCtx>(),
                    );
                } else if node_is_equal_xsd(
                    trav,
                    b"anyAttribute\0" as *const u8 as *const ::core::ffi::c_char,
                ) {
                    trav = (*trav).next as xmlNodePtr;
                    break;
                } else {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing Schema: unexpected <%s> in complexType\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*trav).name,
                    );
                }
                trav = (*trav).next as xmlNodePtr;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in complexType\0" as *const u8
                as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_element(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut element: xmlNodePtr,
    mut cur_type: sdlTypePtr,
    mut model: sdlContentModelPtr,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attrs: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut ns: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut name: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut type_0: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut ref_0: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    attrs = (*element).properties as xmlAttrPtr;
    ns = get_attribute_ex(
        attrs,
        b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(ns.is_null()) {
        ns = tns;
    }
    name = get_attribute_ex(
        attrs,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(name.is_null()) {
        ref_0 = get_attribute_ex(
            attrs,
            b"ref\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        name = ref_0;
    }
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        let mut addHash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        let mut newType: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
        let mut key: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        newType = (if 0 != 0 {
            if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlType>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlType>() as size_t)
        }) as sdlTypePtr;
        memset(
            newType as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sdlType>() as size_t,
        );
        if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
            let mut nscat: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            let mut type_1: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let mut ns_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
            parse_namespace(
                (*(*ref_0).children).content,
                &raw mut type_1,
                &raw mut ns_0,
            );
            nsptr = xmlSearchNs(
                (*element).doc as xmlDocPtr,
                element,
                ns_0 as *mut xmlChar,
            );
            if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
                smart_str_appends(
                    &raw mut nscat,
                    (*nsptr).href as *mut ::core::ffi::c_char,
                );
                (*newType).namens = _estrdup((*nsptr).href as *mut ::core::ffi::c_char);
            } else {
                let mut ns_1: xmlAttrPtr = get_attribute_ex(
                    attrs,
                    b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_absent(ns_1.is_null()) {
                    ns_1 = tns;
                }
                if php_zend_type_core::ptr_is_present(ns_1.is_null()) {
                    smart_str_appends(
                        &raw mut nscat,
                        (*(*ns_1).children).content as *mut ::core::ffi::c_char,
                    );
                }
            }
            smart_str_appendc(&raw mut nscat, ':' as i32 as ::core::ffi::c_char);
            smart_str_appends(&raw mut nscat, type_1);
            (*newType).name = _estrdup(type_1);
            smart_str_0(&raw mut nscat);
            if php_zend_type_core::ptr_is_present(ns_0.is_null()) {
                _efree(ns_0 as *mut ::core::ffi::c_void);
            }
            (*newType).ref_0 = _estrndup(
                &raw mut (*nscat.s).val as *mut ::core::ffi::c_char,
                (*nscat.s).len,
            );
            smart_str_free(&raw mut nscat);
        } else {
            (*newType).name = _estrdup(
                (*(*name).children).content as *mut ::core::ffi::c_char,
            );
            (*newType).namens = _estrdup(
                (*(*ns).children).content as *mut ::core::ffi::c_char,
            );
        }
        (*newType).nillable = FALSE as ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(cur_type.is_null()) {
            if php_zend_type_core::ptr_is_absent((*sdl).elements.is_null()) {
                (*sdl).elements = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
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
                _zend_hash_init(
                    (*sdl).elements,
                    0 as uint32_t,
                    Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
            }
            addHash = (*sdl).elements;
            smart_str_appends(&raw mut key, (*newType).namens);
            smart_str_appendc(&raw mut key, ':' as i32 as ::core::ffi::c_char);
            smart_str_appends(&raw mut key, (*newType).name);
        } else {
            if php_zend_type_core::ptr_is_absent((*cur_type).elements.is_null()) {
                (*cur_type).elements = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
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
                _zend_hash_init(
                    (*cur_type).elements,
                    0 as uint32_t,
                    Some(delete_type as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
            }
            addHash = (*cur_type).elements;
            smart_str_appends(&raw mut key, (*newType).name);
        }
        smart_str_0(&raw mut key);
        if zend_hash_add_ptr(
                addHash,
                key.s as *mut zend_string,
                newType as *mut ::core::ffi::c_void,
            )
            .is_null()
        {
            if php_zend_type_core::ptr_is_absent(cur_type.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: element '%s' already defined\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*key.s).val as *mut ::core::ffi::c_char,
                );
            } else {
                zend_hash_next_index_insert_ptr(
                    addHash,
                    newType as *mut ::core::ffi::c_void,
                );
            }
        }
        smart_str_free(&raw mut key);
        if php_zend_type_core::ptr_is_present(model.is_null()) {
            let mut newModel: sdlContentModelPtr = (if 0 != 0 {
                if ::core::mem::size_of::<sdlContentModel>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlContentModel>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlContentModel>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlContentModel>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlContentModel>() as size_t)
            }) as sdlContentModelPtr;
            (*newModel).kind = XSD_CONTENT_ELEMENT;
            (*newModel).u.element = newType;
            schema_min_max(element, newModel);
            zend_hash_next_index_insert_ptr(
                (*model).u.content,
                newModel as *mut ::core::ffi::c_void,
            );
        }
        cur_type = newType;
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: element has no 'name' nor 'ref' attributes\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    attrs = (*element).properties as xmlAttrPtr;
    attr = get_attribute_ex(
        attrs,
        b"nillable\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(attr.is_null()) {
        if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: element has both 'ref' and 'nillable' attributes\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if strcasecmp(
            (*(*attr).children).content as *mut ::core::ffi::c_char,
            b"true\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
            || strcasecmp(
                (*(*attr).children).content as *mut ::core::ffi::c_char,
                b"1\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
        {
            (*cur_type).nillable = TRUE as ::core::ffi::c_char;
        } else {
            (*cur_type).nillable = FALSE as ::core::ffi::c_char;
        }
    } else {
        (*cur_type).nillable = FALSE as ::core::ffi::c_char;
    }
    attr = get_attribute_ex(
        attrs,
        b"fixed\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(attr.is_null()) {
        if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: element has both 'ref' and 'fixed' attributes\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        (*cur_type).fixed = _estrdup(
            (*(*attr).children).content as *mut ::core::ffi::c_char,
        );
    }
    attr = get_attribute_ex(
        attrs,
        b"default\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(attr.is_null()) {
        if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: element has both 'default' and 'fixed' attributes\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        (*cur_type).def = _estrdup(
            (*(*attr).children).content as *mut ::core::ffi::c_char,
        );
    }
    attr = get_attribute_ex(
        attrs,
        b"form\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(attr.is_null()) {
        if strncmp(
            (*(*attr).children).content as *mut ::core::ffi::c_char,
            b"qualified\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            (*cur_type).form = XSD_FORM_QUALIFIED;
        } else if strncmp(
            (*(*attr).children).content as *mut ::core::ffi::c_char,
            b"unqualified\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            (*cur_type).form = XSD_FORM_UNQUALIFIED;
        } else {
            (*cur_type).form = XSD_FORM_DEFAULT;
        }
    } else {
        (*cur_type).form = XSD_FORM_DEFAULT;
    }
    if (*cur_type).form as ::core::ffi::c_uint
        == XSD_FORM_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut parent: xmlNodePtr = (*element).parent as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(parent.is_null()) {
            if node_is_equal_xsd(
                parent,
                b"schema\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                let mut def: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
                def = get_attribute_ex(
                    (*parent).properties as xmlAttrPtr,
                    b"elementFormDefault\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_absent(def.is_null())
                    || strncmp(
                        (*(*def).children).content as *mut ::core::ffi::c_char,
                        b"qualified\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t,
                    ) != 0
                {
                    (*cur_type).form = XSD_FORM_UNQUALIFIED;
                } else {
                    (*cur_type).form = XSD_FORM_QUALIFIED;
                }
                break;
            } else {
                parent = (*parent).parent as xmlNodePtr;
            }
        }
        if php_zend_type_core::ptr_is_absent(parent.is_null()) {
            (*cur_type).form = XSD_FORM_UNQUALIFIED;
        }
    }
    type_0 = get_attribute_ex(
        attrs,
        b"type\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(type_0.is_null()) {
        let mut cptype: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut str_ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut nsptr_0: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: element has both 'ref' and 'type' attributes\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        parse_namespace((*(*type_0).children).content, &raw mut cptype, &raw mut str_ns);
        nsptr_0 = xmlSearchNs(
            (*element).doc as xmlDocPtr,
            element,
            str_ns as *mut xmlChar,
        );
        if php_zend_type_core::ptr_is_present(nsptr_0.is_null()) {
            (*cur_type).encode = get_create_encoder(
                sdl,
                cur_type,
                (*nsptr_0).href,
                cptype as *mut xmlChar,
            );
        }
        if php_zend_type_core::ptr_is_present(str_ns.is_null()) {
            _efree(str_ns as *mut ::core::ffi::c_void);
        }
    }
    trav = (*element).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"simpleType\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: element has both 'ref' attribute and subtype\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            } else if php_zend_type_core::ptr_is_present(type_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: element has both 'type' attribute and subtype\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            schema_simpleType(sdl, tns, trav, cur_type);
            trav = (*trav).next as xmlNodePtr;
        } else if node_is_equal_xsd(
            trav,
            b"complexType\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: element has both 'ref' attribute and subtype\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            } else if php_zend_type_core::ptr_is_present(type_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: element has both 'type' attribute and subtype\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            schema_complexType(sdl, tns, trav, cur_type);
            trav = (*trav).next as xmlNodePtr;
        }
    }
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if !node_is_equal_xsd(
            trav,
            b"unique\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            if !node_is_equal_xsd(
                trav,
                b"key\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                if !node_is_equal_xsd(
                    trav,
                    b"keyref\0" as *const u8 as *const ::core::ffi::c_char,
                ) {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing Schema: unexpected <%s> in element\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*trav).name,
                    );
                }
            }
        }
        trav = (*trav).next as xmlNodePtr;
    }
    return TRUE;
}
unsafe extern "C" fn schema_attribute(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut attrType: xmlNodePtr,
    mut cur_type: sdlTypePtr,
    mut ctx: *mut sdlCtx,
) -> ::core::ffi::c_int {
    let mut newAttr: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut name: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut ref_0: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut type_0: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    name = get_attribute_ex(
        (*attrType).properties as xmlAttrPtr,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(name.is_null()) {
        ref_0 = get_attribute_ex(
            (*attrType).properties as xmlAttrPtr,
            b"ref\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        name = ref_0;
    }
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        let mut addHash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        let mut key: smart_str = smart_str {
            s: ::core::ptr::null_mut::<zend_string>(),
            a: 0,
        };
        newAttr = (if 0 != 0 {
            if ::core::mem::size_of::<sdlAttribute>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<sdlAttribute>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<sdlAttribute>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<sdlAttribute>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<sdlAttribute>() as size_t)
        }) as sdlAttributePtr;
        memset(
            newAttr as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sdlAttribute>() as size_t,
        );
        if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
            let mut attr_name: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
            parse_namespace(
                (*(*ref_0).children).content,
                &raw mut attr_name,
                &raw mut ns,
            );
            nsptr = xmlSearchNs(
                (*attrType).doc as xmlDocPtr,
                attrType,
                ns as *mut xmlChar,
            );
            if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
                smart_str_appends(
                    &raw mut key,
                    (*nsptr).href as *mut ::core::ffi::c_char,
                );
                (*newAttr).namens = _estrdup((*nsptr).href as *mut ::core::ffi::c_char);
            } else {
                let mut ns_0: xmlAttrPtr = get_attribute_ex(
                    (*attrType).properties as xmlAttrPtr,
                    b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_absent(ns_0.is_null()) {
                    ns_0 = tns;
                }
                if php_zend_type_core::ptr_is_present(ns_0.is_null()) {
                    smart_str_appends(
                        &raw mut key,
                        (*(*ns_0).children).content as *mut ::core::ffi::c_char,
                    );
                }
            }
            smart_str_appendc(&raw mut key, ':' as i32 as ::core::ffi::c_char);
            smart_str_appends(&raw mut key, attr_name);
            smart_str_0(&raw mut key);
            (*newAttr).ref_0 = _estrndup(
                &raw mut (*key.s).val as *mut ::core::ffi::c_char,
                (*key.s).len,
            );
            if php_zend_type_core::ptr_is_present(ns.is_null()) {
                _efree(ns as *mut ::core::ffi::c_void);
            }
        } else {
            let mut ns_1: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
            ns_1 = get_attribute_ex(
                (*attrType).properties as xmlAttrPtr,
                b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_absent(ns_1.is_null()) {
                ns_1 = tns;
            }
            if php_zend_type_core::ptr_is_present(ns_1.is_null()) {
                smart_str_appends(
                    &raw mut key,
                    (*(*ns_1).children).content as *mut ::core::ffi::c_char,
                );
                smart_str_appendc(&raw mut key, ':' as i32 as ::core::ffi::c_char);
                (*newAttr).namens = _estrdup(
                    (*(*ns_1).children).content as *mut ::core::ffi::c_char,
                );
            }
            smart_str_appends(
                &raw mut key,
                (*(*name).children).content as *mut ::core::ffi::c_char,
            );
            smart_str_0(&raw mut key);
        }
        if php_zend_type_core::ptr_is_absent(cur_type.is_null()) {
            addHash = (*ctx).attributes;
        } else {
            if php_zend_type_core::ptr_is_absent((*cur_type).attributes.is_null()) {
                (*cur_type).attributes = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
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
                _zend_hash_init(
                    (*cur_type).attributes,
                    0 as uint32_t,
                    Some(delete_attribute as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
            }
            addHash = (*cur_type).attributes;
        }
        if zend_hash_add_ptr(
                addHash,
                key.s as *mut zend_string,
                newAttr as *mut ::core::ffi::c_void,
            )
            .is_null()
        {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: attribute '%s' already defined\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*key.s).val as *mut ::core::ffi::c_char,
            );
        }
        smart_str_free(&raw mut key);
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: attribute has no 'name' nor 'ref' attributes\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FALSE;
    }
    type_0 = get_attribute_ex(
        (*attrType).properties as xmlAttrPtr,
        b"type\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_present(type_0.is_null()) {
        let mut cptype: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut str_ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut nsptr_0: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
        if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: attribute has both 'ref' and 'type' attributes\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        parse_namespace((*(*type_0).children).content, &raw mut cptype, &raw mut str_ns);
        nsptr_0 = xmlSearchNs(
            (*attrType).doc as xmlDocPtr,
            attrType,
            str_ns as *mut xmlChar,
        );
        if php_zend_type_core::ptr_is_present(nsptr_0.is_null()) {
            (*newAttr).encode = get_create_encoder(
                sdl,
                cur_type,
                (*nsptr_0).href,
                cptype as *mut xmlChar,
            );
        }
        if php_zend_type_core::ptr_is_present(str_ns.is_null()) {
            _efree(str_ns as *mut ::core::ffi::c_void);
        }
    }
    attr = (*attrType).properties as xmlAttrPtr;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if attr_is_equal_ex(
            attr,
            b"default\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        ) != 0
        {
            (*newAttr).def = _estrdup(
                (*(*attr).children).content as *mut ::core::ffi::c_char,
            );
        } else if attr_is_equal_ex(
            attr,
            b"fixed\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        ) != 0
        {
            (*newAttr).fixed = _estrdup(
                (*(*attr).children).content as *mut ::core::ffi::c_char,
            );
        } else if attr_is_equal_ex(
            attr,
            b"form\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        ) != 0
        {
            if strncmp(
                (*(*attr).children).content as *mut ::core::ffi::c_char,
                b"qualified\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                (*newAttr).form = XSD_FORM_QUALIFIED;
            } else if strncmp(
                (*(*attr).children).content as *mut ::core::ffi::c_char,
                b"unqualified\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                (*newAttr).form = XSD_FORM_UNQUALIFIED;
            } else {
                (*newAttr).form = XSD_FORM_DEFAULT;
            }
        } else if !(attr_is_equal_ex(
            attr,
            b"id\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        ) != 0)
        {
            if attr_is_equal_ex(
                attr,
                b"name\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ) != 0
            {
                (*newAttr).name = _estrdup(
                    (*(*attr).children).content as *mut ::core::ffi::c_char,
                );
            } else if !(attr_is_equal_ex(
                attr,
                b"ref\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ) != 0)
            {
                if !(attr_is_equal_ex(
                    attr,
                    b"type\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ) != 0)
                {
                    if attr_is_equal_ex(
                        attr,
                        b"use\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ) != 0
                    {
                        if strncmp(
                            (*(*attr).children).content as *mut ::core::ffi::c_char,
                            b"prohibited\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t,
                        ) == 0 as ::core::ffi::c_int
                        {
                            (*newAttr).use_0 = XSD_USE_PROHIBITED;
                        } else if strncmp(
                            (*(*attr).children).content as *mut ::core::ffi::c_char,
                            b"required\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                        ) == 0 as ::core::ffi::c_int
                        {
                            (*newAttr).use_0 = XSD_USE_REQUIRED;
                        } else if strncmp(
                            (*(*attr).children).content as *mut ::core::ffi::c_char,
                            b"optional\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
                        ) == 0 as ::core::ffi::c_int
                        {
                            (*newAttr).use_0 = XSD_USE_OPTIONAL;
                        } else {
                            (*newAttr).use_0 = XSD_USE_DEFAULT;
                        }
                    } else {
                        let mut nsPtr: xmlNsPtr = (*attr).ns as xmlNsPtr;
                        if php_zend_type_core::ptr_is_present(nsPtr.is_null())
                            && strncmp(
                                (*nsPtr).href as *const ::core::ffi::c_char,
                                XSD_NAMESPACE.as_ptr(),
                                ::core::mem::size_of::<[::core::ffi::c_char; 33]>()
                                    as size_t,
                            ) != 0 as ::core::ffi::c_int
                        {
                            let mut key2: smart_str = smart_str {
                                s: ::core::ptr::null_mut::<zend_string>(),
                                a: 0,
                            };
                            let mut ext: sdlExtraAttributePtr = ::core::ptr::null_mut::<
                                _sdlExtraAttribute,
                            >();
                            let mut nsptr_1: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
                            let mut value: *const ::core::ffi::c_char = ::core::ptr::null::<
                                ::core::ffi::c_char,
                            >();
                            let mut ns_2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            ext = (if 0 != 0 {
                                if ::core::mem::size_of::<sdlExtraAttribute>() as usize
                                    <= 8 as usize
                                {
                                    _emalloc_8()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 16 as usize
                                {
                                    _emalloc_16()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 24 as usize
                                {
                                    _emalloc_24()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 32 as usize
                                {
                                    _emalloc_32()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 40 as usize
                                {
                                    _emalloc_40()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 48 as usize
                                {
                                    _emalloc_48()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 56 as usize
                                {
                                    _emalloc_56()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 64 as usize
                                {
                                    _emalloc_64()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 80 as usize
                                {
                                    _emalloc_80()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 96 as usize
                                {
                                    _emalloc_96()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 112 as usize
                                {
                                    _emalloc_112()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 128 as usize
                                {
                                    _emalloc_128()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 160 as usize
                                {
                                    _emalloc_160()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 192 as usize
                                {
                                    _emalloc_192()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 224 as usize
                                {
                                    _emalloc_224()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 256 as usize
                                {
                                    _emalloc_256()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 320 as usize
                                {
                                    _emalloc_320()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 384 as usize
                                {
                                    _emalloc_384()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 448 as usize
                                {
                                    _emalloc_448()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 512 as usize
                                {
                                    _emalloc_512()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 640 as usize
                                {
                                    _emalloc_640()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 768 as usize
                                {
                                    _emalloc_768()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 896 as usize
                                {
                                    _emalloc_896()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 1024 as usize
                                {
                                    _emalloc_1024()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 1280 as usize
                                {
                                    _emalloc_1280()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 1536 as usize
                                {
                                    _emalloc_1536()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 1792 as usize
                                {
                                    _emalloc_1792()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 2048 as usize
                                {
                                    _emalloc_2048()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 2560 as usize
                                {
                                    _emalloc_2560()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= 3072 as usize
                                {
                                    _emalloc_3072()
                                } else if ::core::mem::size_of::<sdlExtraAttribute>()
                                    as usize <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(
                                        ::core::mem::size_of::<sdlExtraAttribute>() as size_t,
                                    )
                                } else {
                                    _emalloc_huge(
                                        ::core::mem::size_of::<sdlExtraAttribute>() as size_t,
                                    )
                                }
                            } else {
                                _emalloc(
                                    ::core::mem::size_of::<sdlExtraAttribute>() as size_t,
                                )
                            }) as sdlExtraAttributePtr;
                            memset(
                                ext as *mut ::core::ffi::c_void,
                                0 as ::core::ffi::c_int,
                                ::core::mem::size_of::<sdlExtraAttribute>() as size_t,
                            );
                            parse_namespace(
                                (*(*attr).children).content,
                                &raw mut value,
                                &raw mut ns_2,
                            );
                            nsptr_1 = xmlSearchNs(
                                (*attr).doc as xmlDocPtr,
                                (*attr).parent as xmlNodePtr,
                                ns_2 as *mut xmlChar,
                            );
                            if php_zend_type_core::ptr_is_present(nsptr_1.is_null()) {
                                (*ext).ns = _estrdup(
                                    (*nsptr_1).href as *mut ::core::ffi::c_char,
                                );
                                (*ext).val = _estrdup(value);
                            } else {
                                (*ext).val = _estrdup(
                                    (*(*attr).children).content as *mut ::core::ffi::c_char,
                                );
                            }
                            if php_zend_type_core::ptr_is_present(ns_2.is_null()) {
                                _efree(ns_2 as *mut ::core::ffi::c_void);
                            }
                            if php_zend_type_core::ptr_is_absent((*newAttr).extraAttributes.is_null()) {
                                (*newAttr).extraAttributes = (if 0 != 0 {
                                    if ::core::mem::size_of::<HashTable>() as usize
                                        <= 8 as usize
                                    {
                                        _emalloc_8()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 16 as usize
                                    {
                                        _emalloc_16()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 24 as usize
                                    {
                                        _emalloc_24()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 32 as usize
                                    {
                                        _emalloc_32()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 40 as usize
                                    {
                                        _emalloc_40()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 48 as usize
                                    {
                                        _emalloc_48()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 56 as usize
                                    {
                                        _emalloc_56()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 64 as usize
                                    {
                                        _emalloc_64()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 80 as usize
                                    {
                                        _emalloc_80()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 96 as usize
                                    {
                                        _emalloc_96()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 112 as usize
                                    {
                                        _emalloc_112()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 128 as usize
                                    {
                                        _emalloc_128()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 160 as usize
                                    {
                                        _emalloc_160()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 192 as usize
                                    {
                                        _emalloc_192()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 224 as usize
                                    {
                                        _emalloc_224()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 256 as usize
                                    {
                                        _emalloc_256()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 320 as usize
                                    {
                                        _emalloc_320()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 384 as usize
                                    {
                                        _emalloc_384()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 448 as usize
                                    {
                                        _emalloc_448()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 512 as usize
                                    {
                                        _emalloc_512()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 640 as usize
                                    {
                                        _emalloc_640()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 768 as usize
                                    {
                                        _emalloc_768()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 896 as usize
                                    {
                                        _emalloc_896()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 1024 as usize
                                    {
                                        _emalloc_1024()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 1280 as usize
                                    {
                                        _emalloc_1280()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 1536 as usize
                                    {
                                        _emalloc_1536()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 1792 as usize
                                    {
                                        _emalloc_1792()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 2048 as usize
                                    {
                                        _emalloc_2048()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 2560 as usize
                                    {
                                        _emalloc_2560()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 3072 as usize
                                    {
                                        _emalloc_3072()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= ZEND_MM_MAX_LARGE_SIZE
                                    {
                                        _emalloc_large(
                                            ::core::mem::size_of::<HashTable>() as size_t,
                                        )
                                    } else {
                                        _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                                    }
                                } else {
                                    _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                                }) as *mut HashTable;
                                _zend_hash_init(
                                    (*newAttr).extraAttributes,
                                    0 as uint32_t,
                                    Some(
                                        delete_extra_attribute
                                            as unsafe extern "C" fn(*mut zval) -> (),
                                    ),
                                    0 as ::core::ffi::c_int != 0,
                                );
                            }
                            smart_str_appends(
                                &raw mut key2,
                                (*nsPtr).href as *mut ::core::ffi::c_char,
                            );
                            smart_str_appendc(
                                &raw mut key2,
                                ':' as i32 as ::core::ffi::c_char,
                            );
                            smart_str_appends(
                                &raw mut key2,
                                (*attr).name as *mut ::core::ffi::c_char,
                            );
                            smart_str_0(&raw mut key2);
                            zend_hash_add_ptr(
                                (*newAttr).extraAttributes,
                                key2.s as *mut zend_string,
                                ext as *mut ::core::ffi::c_void,
                            );
                            smart_str_free(&raw mut key2);
                        }
                    }
                }
            }
        }
        attr = (*attr).next as xmlAttrPtr;
    }
    if (*newAttr).form as ::core::ffi::c_uint
        == XSD_FORM_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut parent: xmlNodePtr = (*attrType).parent as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(parent.is_null()) {
            if node_is_equal_xsd(
                parent,
                b"schema\0" as *const u8 as *const ::core::ffi::c_char,
            ) {
                let mut def: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
                def = get_attribute_ex(
                    (*parent).properties as xmlAttrPtr,
                    b"attributeFormDefault\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_absent(def.is_null())
                    || strncmp(
                        (*(*def).children).content as *mut ::core::ffi::c_char,
                        b"qualified\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t,
                    ) != 0
                {
                    (*newAttr).form = XSD_FORM_UNQUALIFIED;
                } else {
                    (*newAttr).form = XSD_FORM_QUALIFIED;
                }
                break;
            } else {
                parent = (*parent).parent as xmlNodePtr;
            }
        }
        if php_zend_type_core::ptr_is_absent(parent.is_null()) {
            (*newAttr).form = XSD_FORM_UNQUALIFIED;
        }
    }
    trav = (*attrType).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"simpleType\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            let mut dummy_type: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
            let mut zv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: attribute has both 'ref' attribute and subtype\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            } else if php_zend_type_core::ptr_is_present(type_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: attribute has both 'type' attribute and subtype\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            dummy_type = (if 0 != 0 {
                if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlType>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlType>() as size_t)
            }) as sdlTypePtr;
            memset(
                dummy_type as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlType>() as size_t,
            );
            let mut buf: [::core::ffi::c_char; 21] = [0; 21];
            let mut res: *mut ::core::ffi::c_char = zend_print_long_to_buf(
                (&raw mut buf as *mut ::core::ffi::c_char)
                    .offset(
                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                            as isize,
                    )
                    .offset(-(1 as ::core::ffi::c_int as isize)),
                zend_hash_num_elements((*sdl).types) as zend_long,
            );
            let mut str: *mut ::core::ffi::c_char = (if 0 != 0 {
                if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize)
                    .wrapping_add(
                        (&raw mut buf as *mut ::core::ffi::c_char)
                            .offset(
                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                    as isize,
                            )
                            .offset_from(res) as ::core::ffi::c_long as usize,
                    ) <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t)
                            .wrapping_add(
                                (&raw mut buf as *mut ::core::ffi::c_char)
                                    .offset(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                            as isize,
                                    )
                                    .offset_from(res) as ::core::ffi::c_long as size_t,
                            ),
                    )
                } else {
                    _emalloc_huge(
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t)
                            .wrapping_add(
                                (&raw mut buf as *mut ::core::ffi::c_char)
                                    .offset(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                            as isize,
                                    )
                                    .offset_from(res) as ::core::ffi::c_long as size_t,
                            ),
                    )
                }
            } else {
                _emalloc(
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(
                            (&raw mut buf as *mut ::core::ffi::c_char)
                                .offset(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                                        as isize,
                                )
                                .offset_from(res) as ::core::ffi::c_long as size_t,
                        ),
                )
            }) as *mut ::core::ffi::c_char;
            memcpy(
                str as *mut ::core::ffi::c_void,
                b"anonymous\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            memcpy(
                str
                    .offset(
                        ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize
                            as isize,
                    )
                    .offset(-(1 as ::core::ffi::c_int as isize))
                    as *mut ::core::ffi::c_void,
                res as *const ::core::ffi::c_void,
                (&raw mut buf as *mut ::core::ffi::c_char)
                    .offset(
                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize
                            as isize,
                    )
                    .offset_from(res) as ::core::ffi::c_long as size_t,
            );
            (*dummy_type).name = str;
            (*dummy_type).namens = _estrdup(
                (*(*tns).children).content as *mut ::core::ffi::c_char,
            );
            schema_simpleType(sdl, tns, trav, dummy_type);
            (*newAttr).encode = (*dummy_type).encode;
            zv.value.ptr = dummy_type as *mut ::core::ffi::c_void;
            zv.u1.type_info = IS_PTR as uint32_t;
            delete_type(&raw mut zv);
            trav = (*trav).next as xmlNodePtr;
        }
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in attribute\0" as *const u8
                as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn schema_attributeGroup(
    mut sdl: sdlPtr,
    mut tns: xmlAttrPtr,
    mut attrGroup: xmlNodePtr,
    mut cur_type: sdlTypePtr,
    mut ctx: *mut sdlCtx,
) -> ::core::ffi::c_int {
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut name: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut ref_0: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    name = get_attribute_ex(
        (*attrGroup).properties as xmlAttrPtr,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(name.is_null()) {
        ref_0 = get_attribute_ex(
            (*attrGroup).properties as xmlAttrPtr,
            b"ref\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        name = ref_0;
    }
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        if php_zend_type_core::ptr_is_absent(cur_type.is_null()) {
            let mut ns: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
            let mut newType: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
            let mut key: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            ns = get_attribute_ex(
                (*attrGroup).properties as xmlAttrPtr,
                b"targetNamespace\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_absent(ns.is_null()) {
                ns = tns;
            }
            newType = (if 0 != 0 {
                if ::core::mem::size_of::<sdlType>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlType>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlType>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlType>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlType>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlType>() as size_t)
            }) as sdlTypePtr;
            memset(
                newType as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlType>() as size_t,
            );
            (*newType).name = _estrdup(
                (*(*name).children).content as *mut ::core::ffi::c_char,
            );
            (*newType).namens = _estrdup(
                (*(*ns).children).content as *mut ::core::ffi::c_char,
            );
            smart_str_appends(&raw mut key, (*newType).namens);
            smart_str_appendc(&raw mut key, ':' as i32 as ::core::ffi::c_char);
            smart_str_appends(&raw mut key, (*newType).name);
            smart_str_0(&raw mut key);
            if zend_hash_add_ptr(
                    (*ctx).attributeGroups,
                    key.s as *mut zend_string,
                    newType as *mut ::core::ffi::c_void,
                )
                .is_null()
            {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: attributeGroup '%s' already defined\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*key.s).val as *mut ::core::ffi::c_char,
                );
            }
            cur_type = newType;
            smart_str_free(&raw mut key);
        } else if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
            let mut newAttr: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
            let mut group_name: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let mut ns_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut key_0: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            let mut nsptr: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
            if php_zend_type_core::ptr_is_absent((*cur_type).attributes.is_null()) {
                (*cur_type).attributes = (if 0 != 0 {
                    if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<HashTable>() as usize
                        <= 3072 as usize
                    {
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
                _zend_hash_init(
                    (*cur_type).attributes,
                    0 as uint32_t,
                    Some(delete_attribute as unsafe extern "C" fn(*mut zval) -> ()),
                    0 as ::core::ffi::c_int != 0,
                );
            }
            newAttr = (if 0 != 0 {
                if ::core::mem::size_of::<sdlAttribute>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<sdlAttribute>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<sdlAttribute>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<sdlAttribute>() as size_t)
            }) as sdlAttributePtr;
            memset(
                newAttr as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<sdlAttribute>() as size_t,
            );
            parse_namespace(
                (*(*ref_0).children).content,
                &raw mut group_name,
                &raw mut ns_0,
            );
            nsptr = xmlSearchNs(
                (*attrGroup).doc as xmlDocPtr,
                attrGroup,
                ns_0 as *mut xmlChar,
            );
            if php_zend_type_core::ptr_is_present(nsptr.is_null()) {
                smart_str_appends(
                    &raw mut key_0,
                    (*nsptr).href as *mut ::core::ffi::c_char,
                );
            }
            smart_str_appendc(&raw mut key_0, ':' as i32 as ::core::ffi::c_char);
            smart_str_appends(&raw mut key_0, group_name);
            smart_str_0(&raw mut key_0);
            (*newAttr).ref_0 = _estrndup(
                &raw mut (*key_0.s).val as *mut ::core::ffi::c_char,
                (*key_0.s).len,
            );
            if php_zend_type_core::ptr_is_present(ns_0.is_null()) {
                _efree(ns_0 as *mut ::core::ffi::c_void);
            }
            smart_str_free(&raw mut key_0);
            zend_hash_next_index_insert_ptr(
                (*cur_type).attributes,
                newAttr as *mut ::core::ffi::c_void,
            );
            cur_type = ::core::ptr::null_mut::<_sdlType>();
        }
    } else {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: attributeGroup has no 'name' nor 'ref' attributes\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    trav = (*attrGroup).children as xmlNodePtr;
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_xsd(
            trav,
            b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int != 0
    {
        trav = (*trav).next as xmlNodePtr;
    }
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if node_is_equal_xsd(
            trav,
            b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: attributeGroup has both 'ref' attribute and subattribute\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            schema_attribute(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<sdlCtx>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"attributeGroup\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: attributeGroup has both 'ref' attribute and subattribute\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            schema_attributeGroup(
                sdl,
                tns,
                trav,
                cur_type,
                ::core::ptr::null_mut::<sdlCtx>(),
            );
        } else if node_is_equal_xsd(
            trav,
            b"anyAttribute\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: attributeGroup has both 'ref' attribute and subattribute\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            trav = (*trav).next as xmlNodePtr;
            break;
        } else {
            zend_error(
                (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                b"SOAP-ERROR: Parsing Schema: unexpected <%s> in attributeGroup\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*trav).name,
            );
        }
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) {
        zend_error(
            (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
            b"SOAP-ERROR: Parsing Schema: unexpected <%s> in attributeGroup\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*trav).name,
        );
    }
    return TRUE;
}
unsafe extern "C" fn copy_extra_attribute(mut zv: *mut zval) {
    let mut new_attr: sdlExtraAttributePtr = ::core::ptr::null_mut::<
        _sdlExtraAttribute,
    >();
    new_attr = (if 0 != 0 {
        if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<sdlExtraAttribute>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<sdlExtraAttribute>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<sdlExtraAttribute>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<sdlExtraAttribute>() as size_t)
    }) as sdlExtraAttributePtr;
    memcpy(
        new_attr as *mut ::core::ffi::c_void,
        (*zv).value.ptr,
        ::core::mem::size_of::<sdlExtraAttribute>() as size_t,
    );
    (*zv).value.ptr = new_attr as *mut ::core::ffi::c_void;
    if php_zend_type_core::ptr_is_present((*new_attr).ns.is_null()) {
        (*new_attr).ns = _estrdup((*new_attr).ns);
    }
    if php_zend_type_core::ptr_is_present((*new_attr).val.is_null()) {
        (*new_attr).val = _estrdup((*new_attr).val);
    }
}
unsafe extern "C" fn schema_find_by_ref(
    mut ht: *mut HashTable,
    mut ref_0: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    tmp = zend_hash_str_find_ptr(ht, ref_0, strlen(ref_0));
    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
        return tmp
    } else {
        ref_0 = strrchr(ref_0, ':' as i32);
        if php_zend_type_core::ptr_is_present(ref_0.is_null()) {
            tmp = zend_hash_str_find_ptr(ht, ref_0, strlen(ref_0));
            if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                return tmp;
            }
        }
    }
    return NULL_1;
}
unsafe extern "C" fn schema_attribute_fixup(
    mut ctx: *mut sdlCtx,
    mut attr: sdlAttributePtr,
) {
    let mut tmp: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
    if php_zend_type_core::ptr_is_present((*attr).ref_0.is_null()) {
        if php_zend_type_core::ptr_is_present((*ctx).attributes.is_null()) {
            tmp = schema_find_by_ref((*ctx).attributes, (*attr).ref_0)
                as sdlAttributePtr;
            if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                schema_attribute_fixup(ctx, tmp);
                if php_zend_type_core::ptr_is_present((*tmp).name.is_null()) && php_zend_type_core::ptr_is_absent((*attr).name.is_null()) {
                    (*attr).name = _estrdup((*tmp).name);
                }
                if php_zend_type_core::ptr_is_present((*tmp).namens.is_null()) && php_zend_type_core::ptr_is_absent((*attr).namens.is_null()) {
                    (*attr).namens = _estrdup((*tmp).namens);
                }
                if php_zend_type_core::ptr_is_present((*tmp).def.is_null()) && php_zend_type_core::ptr_is_absent((*attr).def.is_null()) {
                    (*attr).def = _estrdup((*tmp).def);
                }
                if php_zend_type_core::ptr_is_present((*tmp).fixed.is_null()) && php_zend_type_core::ptr_is_absent((*attr).fixed.is_null()) {
                    (*attr).fixed = _estrdup((*tmp).fixed);
                }
                if (*attr).form as ::core::ffi::c_uint
                    == XSD_FORM_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    (*attr).form = (*tmp).form;
                }
                if (*attr).use_0 as ::core::ffi::c_uint
                    == XSD_USE_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    (*attr).use_0 = (*tmp).use_0;
                }
                if php_zend_type_core::ptr_is_present((*tmp).extraAttributes.is_null()) {
                    (*attr).extraAttributes = (if 0 != 0 {
                        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<HashTable>() as usize
                            <= 3072 as usize
                        {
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
                    _zend_hash_init(
                        (*attr).extraAttributes,
                        zend_hash_num_elements((*tmp).extraAttributes),
                        Some(
                            delete_extra_attribute
                                as unsafe extern "C" fn(*mut zval) -> (),
                        ),
                        0 as ::core::ffi::c_int != 0,
                    );
                    zend_hash_copy(
                        (*attr).extraAttributes,
                        (*tmp).extraAttributes,
                        Some(
                            copy_extra_attribute as unsafe extern "C" fn(*mut zval) -> (),
                        ),
                    );
                }
                (*attr).encode = (*tmp).encode;
            }
        }
        if php_zend_type_core::ptr_is_absent((*attr).name.is_null()) && php_zend_type_core::ptr_is_present((*attr).ref_0.is_null()) {
            let mut name: *mut ::core::ffi::c_char = strrchr((*attr).ref_0, ':' as i32);
            if php_zend_type_core::ptr_is_present(name.is_null()) {
                (*attr).name = _estrdup(name.offset(1 as ::core::ffi::c_int as isize));
            } else {
                (*attr).name = _estrdup((*attr).ref_0);
            }
        }
        _efree((*attr).ref_0 as *mut ::core::ffi::c_void);
        (*attr).ref_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
unsafe extern "C" fn schema_attributegroup_fixup(
    mut ctx: *mut sdlCtx,
    mut attr: sdlAttributePtr,
    mut ht: *mut HashTable,
) {
    let mut tmp: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    let mut tmp_attr: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
    if php_zend_type_core::ptr_is_present((*attr).ref_0.is_null()) {
        if php_zend_type_core::ptr_is_present((*ctx).attributeGroups.is_null()) {
            tmp = schema_find_by_ref((*ctx).attributeGroups, (*attr).ref_0)
                as sdlTypePtr;
            if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                if !zend_hash_index_find_ptr(
                        &raw mut (*ctx).fixupInProgress,
                        tmp as zend_ulong,
                    )
                    .is_null()
                {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing Schema: recursive attributeGroup 'ref' attribute '%s'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*attr).ref_0,
                    );
                }
                zend_hash_index_add_ptr(
                    &raw mut (*ctx).fixupInProgress,
                    tmp as zend_ulong,
                    tmp as *mut ::core::ffi::c_void,
                );
                if php_zend_type_core::ptr_is_present((*tmp).attributes.is_null()) {
                    zend_hash_internal_pointer_reset((*tmp).attributes);
                    loop {
                        tmp_attr = zend_hash_get_current_data_ptr_ex(
                            (*tmp).attributes,
                            &raw mut (*(*tmp).attributes).nInternalPointer,
                        ) as sdlAttributePtr;
                        if php_zend_type_core::ptr_is_absent(tmp_attr.is_null()) {
                            break;
                        }
                        if zend_hash_get_current_key_type((*tmp).attributes)
                            as ::core::ffi::c_uint
                            == HASH_KEY_IS_STRING as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                        {
                            let mut _key: *mut zend_string = ::core::ptr::null_mut::<
                                zend_string,
                            >();
                            let mut newAttr: sdlAttributePtr = ::core::ptr::null_mut::<
                                _sdlAttribute,
                            >();
                            schema_attribute_fixup(ctx, tmp_attr);
                            newAttr = (if 0 != 0 {
                                if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 8 as usize
                                {
                                    _emalloc_8()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 16 as usize
                                {
                                    _emalloc_16()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 24 as usize
                                {
                                    _emalloc_24()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 32 as usize
                                {
                                    _emalloc_32()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 40 as usize
                                {
                                    _emalloc_40()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 48 as usize
                                {
                                    _emalloc_48()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 56 as usize
                                {
                                    _emalloc_56()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 64 as usize
                                {
                                    _emalloc_64()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 80 as usize
                                {
                                    _emalloc_80()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 96 as usize
                                {
                                    _emalloc_96()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 112 as usize
                                {
                                    _emalloc_112()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 128 as usize
                                {
                                    _emalloc_128()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 160 as usize
                                {
                                    _emalloc_160()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 192 as usize
                                {
                                    _emalloc_192()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 224 as usize
                                {
                                    _emalloc_224()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 256 as usize
                                {
                                    _emalloc_256()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 320 as usize
                                {
                                    _emalloc_320()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 384 as usize
                                {
                                    _emalloc_384()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 448 as usize
                                {
                                    _emalloc_448()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 512 as usize
                                {
                                    _emalloc_512()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 640 as usize
                                {
                                    _emalloc_640()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 768 as usize
                                {
                                    _emalloc_768()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 896 as usize
                                {
                                    _emalloc_896()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 1024 as usize
                                {
                                    _emalloc_1024()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 1280 as usize
                                {
                                    _emalloc_1280()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 1536 as usize
                                {
                                    _emalloc_1536()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 1792 as usize
                                {
                                    _emalloc_1792()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 2048 as usize
                                {
                                    _emalloc_2048()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 2560 as usize
                                {
                                    _emalloc_2560()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= 3072 as usize
                                {
                                    _emalloc_3072()
                                } else if ::core::mem::size_of::<sdlAttribute>() as usize
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(
                                        ::core::mem::size_of::<sdlAttribute>() as size_t,
                                    )
                                } else {
                                    _emalloc_huge(
                                        ::core::mem::size_of::<sdlAttribute>() as size_t,
                                    )
                                }
                            } else {
                                _emalloc(::core::mem::size_of::<sdlAttribute>() as size_t)
                            }) as sdlAttributePtr;
                            memcpy(
                                newAttr as *mut ::core::ffi::c_void,
                                tmp_attr as *const ::core::ffi::c_void,
                                ::core::mem::size_of::<sdlAttribute>() as size_t,
                            );
                            if php_zend_type_core::ptr_is_present((*newAttr).def.is_null()) {
                                (*newAttr).def = _estrdup((*newAttr).def);
                            }
                            if php_zend_type_core::ptr_is_present((*newAttr).fixed.is_null()) {
                                (*newAttr).fixed = _estrdup((*newAttr).fixed);
                            }
                            if php_zend_type_core::ptr_is_present((*newAttr).namens.is_null()) {
                                (*newAttr).namens = _estrdup((*newAttr).namens);
                            }
                            if php_zend_type_core::ptr_is_present((*newAttr).name.is_null()) {
                                (*newAttr).name = _estrdup((*newAttr).name);
                            }
                            if php_zend_type_core::ptr_is_present((*newAttr).extraAttributes.is_null()) {
                                let mut ht_0: *mut HashTable = (if 0 != 0 {
                                    if ::core::mem::size_of::<HashTable>() as usize
                                        <= 8 as usize
                                    {
                                        _emalloc_8()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 16 as usize
                                    {
                                        _emalloc_16()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 24 as usize
                                    {
                                        _emalloc_24()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 32 as usize
                                    {
                                        _emalloc_32()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 40 as usize
                                    {
                                        _emalloc_40()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 48 as usize
                                    {
                                        _emalloc_48()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 56 as usize
                                    {
                                        _emalloc_56()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 64 as usize
                                    {
                                        _emalloc_64()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 80 as usize
                                    {
                                        _emalloc_80()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 96 as usize
                                    {
                                        _emalloc_96()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 112 as usize
                                    {
                                        _emalloc_112()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 128 as usize
                                    {
                                        _emalloc_128()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 160 as usize
                                    {
                                        _emalloc_160()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 192 as usize
                                    {
                                        _emalloc_192()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 224 as usize
                                    {
                                        _emalloc_224()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 256 as usize
                                    {
                                        _emalloc_256()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 320 as usize
                                    {
                                        _emalloc_320()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 384 as usize
                                    {
                                        _emalloc_384()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 448 as usize
                                    {
                                        _emalloc_448()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 512 as usize
                                    {
                                        _emalloc_512()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 640 as usize
                                    {
                                        _emalloc_640()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 768 as usize
                                    {
                                        _emalloc_768()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 896 as usize
                                    {
                                        _emalloc_896()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 1024 as usize
                                    {
                                        _emalloc_1024()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 1280 as usize
                                    {
                                        _emalloc_1280()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 1536 as usize
                                    {
                                        _emalloc_1536()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 1792 as usize
                                    {
                                        _emalloc_1792()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 2048 as usize
                                    {
                                        _emalloc_2048()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 2560 as usize
                                    {
                                        _emalloc_2560()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= 3072 as usize
                                    {
                                        _emalloc_3072()
                                    } else if ::core::mem::size_of::<HashTable>() as usize
                                        <= ZEND_MM_MAX_LARGE_SIZE
                                    {
                                        _emalloc_large(
                                            ::core::mem::size_of::<HashTable>() as size_t,
                                        )
                                    } else {
                                        _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                                    }
                                } else {
                                    _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                                }) as *mut HashTable;
                                _zend_hash_init(
                                    ht_0,
                                    zend_hash_num_elements((*newAttr).extraAttributes),
                                    Some(
                                        delete_extra_attribute
                                            as unsafe extern "C" fn(*mut zval) -> (),
                                    ),
                                    0 as ::core::ffi::c_int != 0,
                                );
                                zend_hash_copy(
                                    ht_0,
                                    (*newAttr).extraAttributes,
                                    Some(
                                        copy_extra_attribute
                                            as unsafe extern "C" fn(*mut zval) -> (),
                                    ),
                                );
                                (*newAttr).extraAttributes = ht_0;
                            }
                            zend_hash_get_current_key(
                                (*tmp).attributes,
                                &raw mut _key,
                                ::core::ptr::null_mut::<zend_ulong>(),
                            );
                            zend_hash_add_ptr(
                                ht,
                                _key as *mut zend_string,
                                newAttr as *mut ::core::ffi::c_void,
                            );
                            zend_hash_move_forward((*tmp).attributes);
                        } else {
                            let mut index: zend_ulong = 0;
                            schema_attributegroup_fixup(ctx, tmp_attr, ht);
                            zend_hash_get_current_key(
                                (*tmp).attributes,
                                ::core::ptr::null_mut::<*mut zend_string>(),
                                &raw mut index,
                            );
                            zend_hash_index_del((*tmp).attributes, index);
                        }
                    }
                }
                zend_hash_index_del(&raw mut (*ctx).fixupInProgress, tmp as zend_ulong);
            }
        }
        _efree((*attr).ref_0 as *mut ::core::ffi::c_void);
        (*attr).ref_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
unsafe extern "C" fn schema_content_model_fixup(
    mut ctx: *mut sdlCtx,
    mut model: sdlContentModelPtr,
) {
    let mut current_block_32: u64;
    match (*model).kind as ::core::ffi::c_uint {
        4 => {
            let mut tmp: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
            if !(*(*ctx).sdl).groups.is_null()
                && {
                    tmp = zend_hash_str_find_ptr(
                        (*(*ctx).sdl).groups,
                        (*model).u.group_ref,
                        strlen((*model).u.group_ref),
                    ) as sdlTypePtr;
                    php_zend_type_core::ptr_is_present(tmp.is_null())
                }
            {
                if !zend_hash_index_find_ptr(
                        &raw mut (*ctx).fixupInProgress,
                        tmp as zend_ulong,
                    )
                    .is_null()
                {
                    zend_error(
                        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                        b"SOAP-ERROR: Parsing Schema: recursive group 'ref' attribute '%s'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*model).u.group_ref,
                    );
                }
                schema_type_fixup(ctx, tmp);
                _efree((*model).u.group_ref as *mut ::core::ffi::c_void);
                (*model).kind = XSD_CONTENT_GROUP;
                (*model).u.group = tmp;
            } else {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: unresolved group 'ref' attribute '%s'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*model).u.group_ref,
                );
            }
            current_block_32 = 15597372965620363352;
        }
        3 => {
            if (*model).max_occurs != 1 as ::core::ffi::c_int {
                let mut tmp_0: sdlContentModelPtr = ::core::ptr::null_mut::<
                    _sdlContentModel,
                >();
                let mut __ht: *const HashTable = (*model).u.content;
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
                    if !((zval_get_type(_z) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        tmp_0 = (*_z).value.ptr as sdlContentModelPtr;
                        (*tmp_0).min_occurs = 0 as ::core::ffi::c_int;
                        (*tmp_0).max_occurs = (*model).max_occurs;
                    }
                    _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                        as *mut zval;
                    _count = _count.wrapping_sub(1);
                }
                (*model).kind = XSD_CONTENT_ALL;
                (*model).min_occurs = 1 as ::core::ffi::c_int;
                (*model).max_occurs = 1 as ::core::ffi::c_int;
            }
            current_block_32 = 6669252993407410313;
        }
        1 | 2 => {
            current_block_32 = 6669252993407410313;
        }
        _ => {
            current_block_32 = 15597372965620363352;
        }
    }
    match current_block_32 {
        6669252993407410313 => {
            let mut tmp_1: sdlContentModelPtr = ::core::ptr::null_mut::<
                _sdlContentModel,
            >();
            let mut __ht_0: *const HashTable = (*model).u.content;
            let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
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
                    tmp_1 = (*_z_0).value.ptr as sdlContentModelPtr;
                    schema_content_model_fixup(ctx, tmp_1);
                }
                _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize)
                    as *mut zval;
                _count_0 = _count_0.wrapping_sub(1);
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn schema_type_fixup(mut ctx: *mut sdlCtx, mut type_0: sdlTypePtr) {
    let mut tmp: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    let mut attr: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
    zend_hash_index_add_ptr(
        &raw mut (*ctx).fixupInProgress,
        type_0 as zend_ulong,
        type_0 as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_present((*type_0).ref_0.is_null()) {
        if !(*(*ctx).sdl).elements.is_null() {
            tmp = schema_find_by_ref((*(*ctx).sdl).elements, (*type_0).ref_0)
                as sdlTypePtr;
            if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                (*type_0).kind = (*tmp).kind;
                (*type_0).encode = (*tmp).encode;
                if php_zend_type_core::value_is_nonzero((*tmp).nillable) {
                    (*type_0).nillable = 1 as ::core::ffi::c_char;
                }
                if php_zend_type_core::ptr_is_present((*tmp).fixed.is_null()) {
                    (*type_0).fixed = _estrdup((*tmp).fixed);
                }
                if php_zend_type_core::ptr_is_present((*tmp).def.is_null()) {
                    (*type_0).def = _estrdup((*tmp).def);
                }
                (*type_0).form = (*tmp).form;
            } else if strcmp(
                (*type_0).ref_0,
                b"http://www.w3.org/2001/XMLSchema:schema\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*type_0).encode = get_conversion(XSD_ANYXML);
            } else {
                zend_error(
                    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long,
                    b"SOAP-ERROR: Parsing Schema: unresolved element 'ref' attribute '%s'\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*type_0).ref_0,
                );
            }
        }
        _efree((*type_0).ref_0 as *mut ::core::ffi::c_void);
        (*type_0).ref_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*type_0).elements.is_null()) {
        let mut __ht: *const HashTable = (*type_0).elements;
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
                tmp = (*_z).value.ptr as sdlTypePtr;
                schema_type_fixup(ctx, tmp);
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*type_0).model.is_null()) {
        schema_content_model_fixup(ctx, (*type_0).model);
    }
    if php_zend_type_core::ptr_is_present((*type_0).attributes.is_null()) {
        let mut pos: HashPosition = 0;
        zend_hash_internal_pointer_reset_ex((*type_0).attributes, &raw mut pos);
        loop {
            attr = zend_hash_get_current_data_ptr_ex((*type_0).attributes, &raw mut pos)
                as sdlAttributePtr;
            if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                break;
            }
            let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut index: zend_ulong = 0;
            if zend_hash_get_current_key_ex(
                (*type_0).attributes,
                &raw mut str_key,
                &raw mut index,
                &raw mut pos,
            ) as ::core::ffi::c_uint
                == HASH_KEY_IS_STRING as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                schema_attribute_fixup(ctx, attr);
                let mut result: zend_result = zend_hash_move_forward_ex(
                    (*type_0).attributes,
                    &raw mut pos,
                );
            } else {
                schema_attributegroup_fixup(ctx, attr, (*type_0).attributes);
                let mut result_0: zend_result = zend_hash_index_del(
                    (*type_0).attributes,
                    index,
                );
            }
        }
    }
    zend_hash_index_del(&raw mut (*ctx).fixupInProgress, type_0 as zend_ulong);
}
#[no_mangle]
pub unsafe extern "C" fn schema_pass2(mut ctx: *mut sdlCtx) {
    let mut sdl: sdlPtr = (*ctx).sdl;
    let mut attr: sdlAttributePtr = ::core::ptr::null_mut::<_sdlAttribute>();
    let mut type_0: sdlTypePtr = ::core::ptr::null_mut::<_sdlType>();
    _zend_hash_init(
        &raw mut (*ctx).fixupInProgress,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    if php_zend_type_core::ptr_is_present((*ctx).attributes.is_null()) {
        let mut __ht: *const HashTable = (*ctx).attributes;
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
                attr = (*_z).value.ptr as sdlAttributePtr;
                schema_attribute_fixup(ctx, attr);
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*ctx).attributeGroups.is_null()) {
        let mut __ht_0: *const HashTable = (*ctx).attributeGroups;
        let mut _p: *mut Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset((*__ht_0).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z_0: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                type_0 = (*_z_0).value.ptr as sdlTypePtr;
                schema_type_fixup(ctx, type_0);
            }
            _p = _p.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).elements.is_null()) {
        let mut __ht_1: *const HashTable = (*sdl).elements;
        let mut _p_0: *mut Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *const Bucket = (*__ht_1)
            .c2rust_unnamed
            .arData
            .offset((*__ht_1).nNumUsed as isize);
        while _p_0 != _end_0 as *mut Bucket {
            let mut _z_1: *mut zval = &raw mut (*_p_0).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_1 = (*_z_1).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                type_0 = (*_z_1).value.ptr as sdlTypePtr;
                schema_type_fixup(ctx, type_0);
            }
            _p_0 = _p_0.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).groups.is_null()) {
        let mut __ht_2: *const HashTable = (*sdl).groups;
        let mut _p_1: *mut Bucket = (*__ht_2)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_1: *const Bucket = (*__ht_2)
            .c2rust_unnamed
            .arData
            .offset((*__ht_2).nNumUsed as isize);
        while _p_1 != _end_1 as *mut Bucket {
            let mut _z_2: *mut zval = &raw mut (*_p_1).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_2 = (*_z_2).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                type_0 = (*_z_2).value.ptr as sdlTypePtr;
                schema_type_fixup(ctx, type_0);
            }
            _p_1 = _p_1.offset(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*sdl).types.is_null()) {
        let mut __ht_3: *const HashTable = (*sdl).types;
        let mut _count_0: uint32_t = (*__ht_3).nNumUsed;
        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_3).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut _z_3: *mut zval = (*__ht_3).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count_0) {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_3) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                type_0 = (*_z_3).value.ptr as sdlTypePtr;
                schema_type_fixup(ctx, type_0);
            }
            _z_3 = (_z_3 as *mut ::core::ffi::c_char).offset(_size_0 as isize)
                as *mut zval;
            _count_0 = _count_0.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present((*ctx).attributes.is_null()) {
        zend_hash_destroy((*ctx).attributes);
        _efree((*ctx).attributes as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).attributeGroups.is_null()) {
        zend_hash_destroy((*ctx).attributeGroups);
        _efree((*ctx).attributeGroups as *mut ::core::ffi::c_void);
    }
    zend_hash_destroy(&raw mut (*ctx).fixupInProgress);
}
#[no_mangle]
pub unsafe extern "C" fn delete_model(mut zv: *mut zval) {
    let mut tmp: sdlContentModelPtr = (*zv).value.ptr as sdlContentModelPtr;
    match (*tmp).kind as ::core::ffi::c_uint {
        1 | 2 | 3 => {
            zend_hash_destroy((*tmp).u.content);
            _efree((*tmp).u.content as *mut ::core::ffi::c_void);
        }
        4 => {
            _efree((*tmp).u.group_ref as *mut ::core::ffi::c_void);
        }
        0 | 5 | _ => {}
    }
    _efree(tmp as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn delete_model_persistent_int(mut tmp: sdlContentModelPtr) {
    match (*tmp).kind as ::core::ffi::c_uint {
        1 | 2 | 3 => {
            zend_hash_destroy((*tmp).u.content);
            free((*tmp).u.content as *mut ::core::ffi::c_void);
        }
        4 => {
            free((*tmp).u.group_ref as *mut ::core::ffi::c_void);
        }
        0 | 5 | _ => {}
    }
    free(tmp as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn delete_model_persistent(mut zv: *mut zval) {
    delete_model_persistent_int((*zv).value.ptr as sdlContentModelPtr);
}
#[no_mangle]
pub unsafe extern "C" fn delete_type(mut zv: *mut zval) {
    let mut type_0: sdlTypePtr = (*zv).value.ptr as sdlTypePtr;
    if php_zend_type_core::ptr_is_present((*type_0).name.is_null()) {
        _efree((*type_0).name as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).namens.is_null()) {
        _efree((*type_0).namens as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).def.is_null()) {
        _efree((*type_0).def as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).fixed.is_null()) {
        _efree((*type_0).fixed as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).elements.is_null()) {
        zend_hash_destroy((*type_0).elements);
        _efree((*type_0).elements as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).attributes.is_null()) {
        zend_hash_destroy((*type_0).attributes);
        _efree((*type_0).attributes as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).model.is_null()) {
        let mut zv_0: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        zv_0.value.ptr = (*type_0).model as *mut ::core::ffi::c_void;
        zv_0.u1.type_info = IS_PTR as uint32_t;
        delete_model(&raw mut zv_0);
    }
    if php_zend_type_core::ptr_is_present((*type_0).restrictions.is_null()) {
        delete_restriction_var_int((*(*type_0).restrictions).minExclusive);
        delete_restriction_var_int((*(*type_0).restrictions).minInclusive);
        delete_restriction_var_int((*(*type_0).restrictions).maxExclusive);
        delete_restriction_var_int((*(*type_0).restrictions).maxInclusive);
        delete_restriction_var_int((*(*type_0).restrictions).totalDigits);
        delete_restriction_var_int((*(*type_0).restrictions).fractionDigits);
        delete_restriction_var_int((*(*type_0).restrictions).length);
        delete_restriction_var_int((*(*type_0).restrictions).minLength);
        delete_restriction_var_int((*(*type_0).restrictions).maxLength);
        delete_restriction_var_char_int((*(*type_0).restrictions).whiteSpace);
        delete_restriction_var_char_int((*(*type_0).restrictions).pattern);
        if !(*(*type_0).restrictions).enumeration.is_null() {
            zend_hash_destroy((*(*type_0).restrictions).enumeration);
            _efree((*(*type_0).restrictions).enumeration as *mut ::core::ffi::c_void);
        }
        _efree((*type_0).restrictions as *mut ::core::ffi::c_void);
    }
    _efree(type_0 as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn delete_type_persistent(mut zv: *mut zval) {
    let mut type_0: sdlTypePtr = (*zv).value.ptr as sdlTypePtr;
    if php_zend_type_core::ptr_is_present((*type_0).name.is_null()) {
        free((*type_0).name as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).namens.is_null()) {
        free((*type_0).namens as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).def.is_null()) {
        free((*type_0).def as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).fixed.is_null()) {
        free((*type_0).fixed as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).elements.is_null()) {
        zend_hash_destroy((*type_0).elements);
        free((*type_0).elements as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).attributes.is_null()) {
        zend_hash_destroy((*type_0).attributes);
        free((*type_0).attributes as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*type_0).model.is_null()) {
        delete_model_persistent_int((*type_0).model);
    }
    if php_zend_type_core::ptr_is_present((*type_0).restrictions.is_null()) {
        delete_restriction_var_int_persistent((*(*type_0).restrictions).minExclusive);
        delete_restriction_var_int_persistent((*(*type_0).restrictions).minInclusive);
        delete_restriction_var_int_persistent((*(*type_0).restrictions).maxExclusive);
        delete_restriction_var_int_persistent((*(*type_0).restrictions).maxInclusive);
        delete_restriction_var_int_persistent((*(*type_0).restrictions).totalDigits);
        delete_restriction_var_int_persistent((*(*type_0).restrictions).fractionDigits);
        delete_restriction_var_int_persistent((*(*type_0).restrictions).length);
        delete_restriction_var_int_persistent((*(*type_0).restrictions).minLength);
        delete_restriction_var_int_persistent((*(*type_0).restrictions).maxLength);
        delete_restriction_var_char_persistent_int((*(*type_0).restrictions).whiteSpace);
        delete_restriction_var_char_persistent_int((*(*type_0).restrictions).pattern);
        if !(*(*type_0).restrictions).enumeration.is_null() {
            zend_hash_destroy((*(*type_0).restrictions).enumeration);
            free((*(*type_0).restrictions).enumeration as *mut ::core::ffi::c_void);
        }
        free((*type_0).restrictions as *mut ::core::ffi::c_void);
    }
    free(type_0 as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn delete_extra_attribute(mut zv: *mut zval) {
    let mut attr: sdlExtraAttributePtr = (*zv).value.ptr as sdlExtraAttributePtr;
    if php_zend_type_core::ptr_is_present((*attr).ns.is_null()) {
        _efree((*attr).ns as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).val.is_null()) {
        _efree((*attr).val as *mut ::core::ffi::c_void);
    }
    _efree(attr as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn delete_extra_attribute_persistent(mut zv: *mut zval) {
    let mut attr: sdlExtraAttributePtr = (*zv).value.ptr as sdlExtraAttributePtr;
    if php_zend_type_core::ptr_is_present((*attr).ns.is_null()) {
        free((*attr).ns as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).val.is_null()) {
        free((*attr).val as *mut ::core::ffi::c_void);
    }
    free(attr as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn delete_attribute(mut zv: *mut zval) {
    let mut attr: sdlAttributePtr = (*zv).value.ptr as sdlAttributePtr;
    if php_zend_type_core::ptr_is_present((*attr).def.is_null()) {
        _efree((*attr).def as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).fixed.is_null()) {
        _efree((*attr).fixed as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).name.is_null()) {
        _efree((*attr).name as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).namens.is_null()) {
        _efree((*attr).namens as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).ref_0.is_null()) {
        _efree((*attr).ref_0 as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).extraAttributes.is_null()) {
        zend_hash_destroy((*attr).extraAttributes);
        _efree((*attr).extraAttributes as *mut ::core::ffi::c_void);
    }
    _efree(attr as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn delete_attribute_persistent(mut zv: *mut zval) {
    let mut attr: sdlAttributePtr = (*zv).value.ptr as sdlAttributePtr;
    if php_zend_type_core::ptr_is_present((*attr).def.is_null()) {
        free((*attr).def as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).fixed.is_null()) {
        free((*attr).fixed as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).name.is_null()) {
        free((*attr).name as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).namens.is_null()) {
        free((*attr).namens as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).ref_0.is_null()) {
        free((*attr).ref_0 as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*attr).extraAttributes.is_null()) {
        zend_hash_destroy((*attr).extraAttributes);
        free((*attr).extraAttributes as *mut ::core::ffi::c_void);
    }
    free(attr as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn delete_restriction_var_int(mut ptr: sdlRestrictionIntPtr) {
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        _efree(ptr as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn delete_restriction_var_int_persistent(
    mut ptr: sdlRestrictionIntPtr,
) {
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        free(ptr as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn delete_restriction_var_char_int(
    mut ptr: sdlRestrictionCharPtr,
) {
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        if php_zend_type_core::ptr_is_present((*ptr).value.is_null()) {
            _efree((*ptr).value as *mut ::core::ffi::c_void);
        }
        _efree(ptr as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn delete_restriction_var_char(mut zv: *mut zval) {
    delete_restriction_var_char_int((*zv).value.ptr as sdlRestrictionCharPtr);
}
#[no_mangle]
pub unsafe extern "C" fn delete_restriction_var_char_persistent_int(
    mut ptr: sdlRestrictionCharPtr,
) {
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        if php_zend_type_core::ptr_is_present((*ptr).value.is_null()) {
            free((*ptr).value as *mut ::core::ffi::c_void);
        }
        free(ptr as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn delete_restriction_var_char_persistent(mut zv: *mut zval) {
    delete_restriction_var_char_persistent_int((*zv).value.ptr as sdlRestrictionCharPtr);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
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
