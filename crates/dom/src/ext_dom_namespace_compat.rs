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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_add_new(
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
    fn zend_hash_index_add_new(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_index_lookup(ht: *mut HashTable, h: zend_ulong) -> *mut zval;
    fn xmlStrdup(cur: *const xmlChar) -> *mut xmlChar;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlStrlen(str: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlFreeNs(cur: xmlNsPtr);
    fn xmlSearchNs(
        doc: xmlDocPtr,
        node: xmlNodePtr,
        nameSpace: *const xmlChar,
    ) -> xmlNsPtr;
    fn xmlGetNsList(doc: *const xmlDoc, node: *const xmlNode) -> *mut xmlNsPtr;
    fn xmlSetNsProp(
        node: xmlNodePtr,
        ns: xmlNsPtr,
        name: *const xmlChar,
        value: *const xmlChar,
    ) -> xmlAttrPtr;
    fn xmlReconciliateNs(doc: xmlDocPtr, tree: xmlNodePtr) -> ::core::ffi::c_int;
    static mut xmlMalloc: xmlMallocFunc;
    static mut xmlFree: xmlFreeFunc;
    fn php_libxml_set_old_ns(doc: xmlDocPtr, ns: xmlNsPtr);
    fn php_libxml_attr_value(attr: *const xmlAttr, free_0: *mut bool) -> *mut xmlChar;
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
pub type xmlMallocFunc = Option<
    unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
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
// Hand-written bitfield accessors (round 499): c2rust-bitfields derive dropped, layout mirrors C.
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
pub struct _dom_object {
    pub ptr: *mut ::core::ffi::c_void,
    pub document: *mut php_libxml_ref_obj,
    pub prop_handler: *mut HashTable,
    pub std: zend_object,
}
pub type dom_object = _dom_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_private_data {
    pub header: php_libxml_private_data_header,
    pub ns_mapper: php_dom_libxml_ns_mapper,
    pub template_fragments: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_libxml_ns_mapper {
    pub html_ns: xmlNsPtr,
    pub prefixless_xmlns_ns: xmlNsPtr,
    pub uri_to_prefix_map: HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub val: [::core::ffi::c_char; 30],
    pub align: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub val: [::core::ffi::c_char; 29],
    pub align: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub val: [::core::ffi::c_char; 35],
    pub align: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub val: [::core::ffi::c_char; 27],
    pub align: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub val: [::core::ffi::c_char; 29],
    pub align: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub val: [::core::ffi::c_char; 37],
    pub align: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_libxml_reconcile_ctx {
    pub old_ns_to_new_ns_ptr: HashTable,
    pub last_mapped_src: xmlNsPtr,
    pub last_mapped_dst: xmlNsPtr,
    pub ns_mapper: *mut php_dom_libxml_ns_mapper,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_dom_in_scope_ns {
    pub list: *mut xmlNsPtr,
    pub count: size_t,
    pub origin_is_ns_compat: bool,
}
pub const SIZEOF_ZEND_LONG: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_add_new_ptr(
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
    zv = zend_hash_index_add_new(ht, h, &raw mut tmp);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL };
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
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn php_dom_get_private_data(
    mut intern: *mut dom_object,
) -> *mut php_dom_private_data {
    return (*(*intern).document).private_data as *mut php_dom_private_data;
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
#[no_mangle]
pub static mut php_dom_ns_is_html_magic_token: *const php_dom_ns_magic_token = unsafe {
    &raw const decl_php_dom_ns_is_html_magic_token as *const php_dom_ns_magic_token
};
static mut decl_php_dom_ns_is_html_magic_token: C2RustUnnamed_16 = unsafe {
    C2RustUnnamed_16 {
        val: ::core::mem::transmute::<
            [u8; 29],
            [::core::ffi::c_char; 29],
        >(*b"http://www.w3.org/1999/xhtml\0"),
        align: 0.0f64,
    }
};
#[no_mangle]
pub static mut php_dom_ns_is_mathml_magic_token: *const php_dom_ns_magic_token = unsafe {
    &raw const decl_php_dom_ns_is_mathml_magic_token as *const php_dom_ns_magic_token
};
static mut decl_php_dom_ns_is_mathml_magic_token: C2RustUnnamed_17 = unsafe {
    C2RustUnnamed_17 {
        val: ::core::mem::transmute::<
            [u8; 35],
            [::core::ffi::c_char; 35],
        >(*b"http://www.w3.org/1998/Math/MathML\0"),
        align: 0.0f64,
    }
};
#[no_mangle]
pub static mut php_dom_ns_is_svg_magic_token: *const php_dom_ns_magic_token = unsafe {
    &raw const decl_php_dom_ns_is_svg_magic_token as *const php_dom_ns_magic_token
};
static mut decl_php_dom_ns_is_svg_magic_token: C2RustUnnamed_18 = unsafe {
    C2RustUnnamed_18 {
        val: ::core::mem::transmute::<
            [u8; 27],
            [::core::ffi::c_char; 27],
        >(*b"http://www.w3.org/2000/svg\0"),
        align: 0.0f64,
    }
};
#[no_mangle]
pub static mut php_dom_ns_is_xlink_magic_token: *const php_dom_ns_magic_token = unsafe {
    &raw const decl_php_dom_ns_is_xlink_magic_token as *const php_dom_ns_magic_token
};
static mut decl_php_dom_ns_is_xlink_magic_token: C2RustUnnamed_19 = unsafe {
    C2RustUnnamed_19 {
        val: ::core::mem::transmute::<
            [u8; 29],
            [::core::ffi::c_char; 29],
        >(*b"http://www.w3.org/1999/xlink\0"),
        align: 0.0f64,
    }
};
#[no_mangle]
pub static mut php_dom_ns_is_xml_magic_token: *const php_dom_ns_magic_token = unsafe {
    &raw const decl_php_dom_ns_is_xml_magic_token as *const php_dom_ns_magic_token
};
static mut decl_php_dom_ns_is_xml_magic_token: C2RustUnnamed_20 = unsafe {
    C2RustUnnamed_20 {
        val: ::core::mem::transmute::<
            [u8; 37],
            [::core::ffi::c_char; 37],
        >(*b"http://www.w3.org/XML/1998/namespace\0"),
        align: 0.0f64,
    }
};
#[no_mangle]
pub static mut php_dom_ns_is_xmlns_magic_token: *const php_dom_ns_magic_token = unsafe {
    &raw const decl_php_dom_ns_is_xmlns_magic_token as *const php_dom_ns_magic_token
};
static mut decl_php_dom_ns_is_xmlns_magic_token: C2RustUnnamed_15 = unsafe {
    C2RustUnnamed_15 {
        val: ::core::mem::transmute::<
            [u8; 30],
            [::core::ffi::c_char; 30],
        >(*b"http://www.w3.org/2000/xmlns/\0"),
        align: 0.0f64,
    }
};
unsafe extern "C" fn php_dom_libxml_ns_mapper_prefix_map_element_dtor(
    mut zv: *mut zval,
) {
    if zval_get_type(zv) as ::core::ffi::c_int == IS_PTR {
        _efree((*zv).value.ptr);
    }
}
unsafe extern "C" fn php_dom_libxml_ns_mapper_ensure_prefix_map(
    mut mapper: *mut php_dom_libxml_ns_mapper,
    mut uri: *mut *mut zend_string,
) -> *mut HashTable {
    let mut zv: *mut zval = zend_hash_find(&raw mut (*mapper).uri_to_prefix_map, *uri)
        as *mut zval;
    let mut prefix_map: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if php_zend_type_core::ptr_is_absent(zv.is_null()) {
        prefix_map = (if 0 != 0 {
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
            prefix_map,
            0 as uint32_t,
            Some(
                php_dom_libxml_ns_mapper_prefix_map_element_dtor
                    as unsafe extern "C" fn(*mut zval) -> (),
            ),
            0 as ::core::ffi::c_int != 0,
        );
        let mut zv_prefix_map: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __arr: *mut zend_array = prefix_map as *mut zend_array;
        let mut __z: *mut zval = &raw mut zv_prefix_map;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        zend_hash_add_new(
            &raw mut (*mapper).uri_to_prefix_map,
            *uri,
            &raw mut zv_prefix_map,
        );
    } else {
        let mut bucket: *mut Bucket = zv as *mut Bucket;
        *uri = (*bucket).key as *mut zend_string;
        prefix_map = (*zv).value.arr as *mut HashTable;
    }
    return prefix_map;
}
unsafe extern "C" fn php_dom_libxml_ns_mapper_ensure_cached_ns(
    mut mapper: *mut php_dom_libxml_ns_mapper,
    mut ptr: *mut xmlNsPtr,
    mut uri: *const ::core::ffi::c_char,
    mut length: size_t,
    mut token: *const php_dom_ns_magic_token,
) -> xmlNsPtr {
    if php_zend_type_core::ptr_is_present((*ptr).is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return *ptr;
    }
    let mut uri_str: *mut zend_string = zend_string_init(uri, length, false_0 != 0)
        as *mut zend_string;
    *ptr = php_dom_libxml_ns_mapper_get_ns(
        mapper,
        ::core::ptr::null_mut::<zend_string>(),
        uri_str,
    );
    (**ptr)._private = token as *mut ::core::ffi::c_void;
    zend_string_release_ex(uri_str as *mut zend_string, false_0 != 0);
    return *ptr;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_libxml_ns_mapper_ensure_html_ns(
    mut mapper: *mut php_dom_libxml_ns_mapper,
) -> xmlNsPtr {
    return php_dom_libxml_ns_mapper_ensure_cached_ns(
        mapper,
        &raw mut (*mapper).html_ns,
        DOM_XHTML_NS_URI.as_ptr(),
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        php_dom_ns_is_html_magic_token as *const php_dom_ns_magic_token,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_libxml_ns_mapper_ensure_prefixless_xmlns_ns(
    mut mapper: *mut php_dom_libxml_ns_mapper,
) -> xmlNsPtr {
    return php_dom_libxml_ns_mapper_ensure_cached_ns(
        mapper,
        &raw mut (*mapper).prefixless_xmlns_ns,
        DOM_XMLNS_NS_URI.as_ptr(),
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
        php_dom_ns_is_xmlns_magic_token as *const php_dom_ns_magic_token,
    );
}
unsafe extern "C" fn dom_create_owned_ns(
    mut prefix: *mut zend_string,
    mut uri: *mut zend_string,
) -> xmlNsPtr {
    let mut ns: xmlNsPtr = (if 0 != 0 {
        if ::core::mem::size_of::<xmlNs>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<xmlNs>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<xmlNs>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<xmlNs>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<xmlNs>() as size_t)
    }) as xmlNsPtr;
    memset(
        ns as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xmlNs>() as size_t,
    );
    (*ns).type_0 = XML_NAMESPACE_DECL;
    (*ns).prefix = if php_zend_type_core::value_is_zero((*prefix).len) {
        ::core::ptr::null_mut::<xmlChar>()
    } else {
        &raw mut (*prefix).val as *mut ::core::ffi::c_char as *mut xmlChar
    };
    (*ns).href = &raw mut (*uri).val as *mut ::core::ffi::c_char as *mut xmlChar;
    return ns;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_libxml_ns_mapper_get_ns(
    mut mapper: *mut php_dom_libxml_ns_mapper,
    mut prefix: *mut zend_string,
    mut uri: *mut zend_string,
) -> xmlNsPtr {
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        uri = zend_empty_string as *mut zend_string;
    }
    if php_zend_type_core::ptr_is_absent(prefix.is_null()) {
        prefix = zend_empty_string as *mut zend_string;
    }
    if php_zend_type_core::value_is_zero((*prefix).len) && php_zend_type_core::value_is_zero((*uri).len) {
        return ::core::ptr::null_mut::<xmlNs>();
    }
    let mut prefix_map: *mut HashTable = php_dom_libxml_ns_mapper_ensure_prefix_map(
        mapper,
        &raw mut uri,
    );
    let mut found: xmlNsPtr = zend_hash_find_ptr(prefix_map, prefix as *mut zend_string)
        as xmlNsPtr;
    if php_zend_type_core::ptr_is_present(found.is_null()) {
        return found;
    }
    let mut ns: xmlNsPtr = dom_create_owned_ns(prefix, uri);
    let mut new_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    new_zv.value.ptr = ns as *mut ::core::ffi::c_void;
    new_zv.u1.type_info = IS_PTR as uint32_t;
    zend_hash_add_new(prefix_map, prefix as *mut zend_string, &raw mut new_zv);
    return ns;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_libxml_ns_mapper_get_ns_raw_prefix_string(
    mut mapper: *mut php_dom_libxml_ns_mapper,
    mut prefix: *const xmlChar,
    mut prefix_len: size_t,
    mut uri: *mut zend_string,
) -> xmlNsPtr {
    let mut ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    if php_zend_type_core::value_is_zero(prefix_len) {
        ns = php_dom_libxml_ns_mapper_get_ns(
            mapper,
            zend_empty_string as *mut zend_string,
            uri,
        );
    } else {
        let mut prefix_str: *mut zend_string = zend_string_init(
            prefix as *const ::core::ffi::c_char,
            prefix_len,
            false_0 != 0,
        ) as *mut zend_string;
        ns = php_dom_libxml_ns_mapper_get_ns(mapper, prefix_str, uri);
        zend_string_release_ex(prefix_str as *mut zend_string, false_0 != 0);
    }
    return ns;
}
unsafe extern "C" fn php_dom_libxml_ns_mapper_get_ns_raw_strings_ex(
    mut mapper: *mut php_dom_libxml_ns_mapper,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_len: size_t,
    mut uri: *const ::core::ffi::c_char,
    mut uri_len: size_t,
) -> xmlNsPtr {
    let mut prefix_str: *mut zend_string = zend_string_init(
        prefix,
        prefix_len,
        false_0 != 0,
    ) as *mut zend_string;
    let mut uri_str: *mut zend_string = zend_string_init(uri, uri_len, false_0 != 0)
        as *mut zend_string;
    let mut ns: xmlNsPtr = php_dom_libxml_ns_mapper_get_ns(mapper, prefix_str, uri_str);
    zend_string_release_ex(prefix_str as *mut zend_string, false_0 != 0);
    zend_string_release_ex(uri_str as *mut zend_string, false_0 != 0);
    return ns;
}
#[inline(always)]
unsafe extern "C" fn php_dom_libxml_ns_mapper_get_ns_raw_strings(
    mut mapper: *mut php_dom_libxml_ns_mapper,
    mut prefix: *const ::core::ffi::c_char,
    mut uri: *const ::core::ffi::c_char,
) -> xmlNsPtr {
    return php_dom_libxml_ns_mapper_get_ns_raw_strings_ex(
        mapper,
        prefix,
        strlen(prefix),
        uri,
        strlen(uri),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_libxml_ns_mapper_get_ns_raw_strings_nullsafe(
    mut mapper: *mut php_dom_libxml_ns_mapper,
    mut prefix: *const ::core::ffi::c_char,
    mut uri: *const ::core::ffi::c_char,
) -> xmlNsPtr {
    if php_zend_type_core::ptr_is_absent(prefix.is_null()) {
        prefix = b"\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        uri = b"\0" as *const u8 as *const ::core::ffi::c_char;
    }
    return php_dom_libxml_ns_mapper_get_ns_raw_strings(mapper, prefix, uri);
}
unsafe extern "C" fn php_dom_libxml_ns_mapper_store_and_normalize_parsed_ns(
    mut mapper: *mut php_dom_libxml_ns_mapper,
    mut ns: xmlNsPtr,
) {
    let mut href_str: *mut zend_string = zend_string_init(
        (*ns).href as *const ::core::ffi::c_char,
        xmlStrlen((*ns).href) as size_t,
        false_0 != 0,
    ) as *mut zend_string;
    let mut href_str_orig: *mut zend_string = href_str;
    let mut prefix_map: *mut HashTable = php_dom_libxml_ns_mapper_ensure_prefix_map(
        mapper,
        &raw mut href_str,
    );
    zend_string_release_ex(href_str_orig as *mut zend_string, false_0 != 0);
    let mut prefix: *const ::core::ffi::c_char = (*ns).prefix
        as *const ::core::ffi::c_char;
    let mut prefix_len: size_t = 0;
    if php_zend_type_core::ptr_is_absent(prefix.is_null()) {
        prefix = b"\0" as *const u8 as *const ::core::ffi::c_char;
        prefix_len = 0 as size_t;
    } else {
        prefix_len = xmlStrlen((*ns).prefix) as size_t;
    }
    let mut new_zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    new_zv.value.zv = ns as *mut ::core::ffi::c_void as *mut zval;
    new_zv.u1.type_info = IS_INDIRECT as uint32_t;
    zend_hash_str_add(prefix_map, prefix, prefix_len, &raw mut new_zv);
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_get_ns_mapper(
    mut object: *mut dom_object,
) -> *mut php_dom_libxml_ns_mapper {
    return &raw mut (*(php_dom_get_private_data
        as unsafe extern "C" fn(*mut dom_object) -> *mut php_dom_private_data)(object))
        .ns_mapper;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_ns_compat_mark_attribute(
    mut mapper: *mut php_dom_libxml_ns_mapper,
    mut node: xmlNodePtr,
    mut ns: xmlNsPtr,
) -> xmlAttrPtr {
    let mut xmlns_ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut name: *const xmlChar = ::core::ptr::null::<xmlChar>();
    if php_zend_type_core::ptr_is_present((*ns).prefix.is_null()) {
        xmlns_ns = php_dom_libxml_ns_mapper_get_ns_raw_strings(
            mapper,
            b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
            DOM_XMLNS_NS_URI.as_ptr(),
        );
        name = (*ns).prefix;
    } else {
        xmlns_ns = php_dom_libxml_ns_mapper_ensure_prefixless_xmlns_ns(mapper);
        name = b"xmlns\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar;
    }
    return xmlSetNsProp(node, xmlns_ns, name, (*ns).href);
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_ns_compat_mark_attribute_list(
    mut mapper: *mut php_dom_libxml_ns_mapper,
    mut node: xmlNodePtr,
) {
    if php_zend_type_core::ptr_is_absent((*node).nsDef.is_null()) {
        return;
    }
    let mut attr: xmlAttrPtr = (*node).properties as xmlAttrPtr;
    (*node).properties = ::core::ptr::null_mut::<_xmlAttr>();
    let mut ns: xmlNsPtr = (*node).nsDef as xmlNsPtr;
    let mut last_added: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    loop {
        last_added = php_dom_ns_compat_mark_attribute(mapper, node, ns);
        php_dom_libxml_ns_mapper_store_and_normalize_parsed_ns(mapper, ns);
        let mut next: xmlNsPtr = (*ns).next as xmlNsPtr;
        (*ns).next = ::core::ptr::null_mut::<_xmlNs>();
        php_libxml_set_old_ns((*node).doc as xmlDocPtr, ns);
        ns = next;
        if php_zend_type_core::ptr_is_absent(ns.is_null()) {
            break;
        }
    }
    if php_zend_type_core::ptr_is_present(last_added.is_null()) {
        if php_zend_type_core::ptr_is_present(attr.is_null()) {
            (*last_added).next = attr as *mut _xmlAttr;
            (*attr).prev = last_added as *mut _xmlAttr;
        }
    } else {
        (*node).properties = attr as *mut _xmlAttr;
    }
    (*node).nsDef = ::core::ptr::null_mut::<xmlNs>();
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_ns_is_fast_ex(
    mut ns: xmlNsPtr,
    mut magic_token: *const php_dom_ns_magic_token,
) -> bool {
    if (*ns)._private == magic_token as *mut ::core::ffi::c_void {
        return true_0 != 0
    } else if php_zend_type_core::ptr_is_present((*ns)._private.is_null())
        && (*ns)._private as uintptr_t & 1 as ::core::ffi::c_int as uintptr_t
            == 0 as uintptr_t
    {
        return false_0 != 0
    }
    if xmlStrEqual((*ns).href, magic_token as *mut xmlChar) != 0 {
        if php_zend_type_core::ptr_is_absent((*ns)._private.is_null()) {
            (*ns)._private = magic_token as *mut ::core::ffi::c_void;
        }
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_ns_is_fast(
    mut nodep: *const xmlNode,
    mut magic_token: *const php_dom_ns_magic_token,
) -> bool {
    let mut ns: xmlNsPtr = (*nodep).ns as xmlNsPtr;
    if php_zend_type_core::ptr_is_present(ns.is_null()) {
        return php_dom_ns_is_fast_ex(ns, magic_token);
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_ns_is_html_and_document_is_html(
    mut nodep: *const xmlNode,
) -> bool {
    return php_zend_type_core::ptr_is_present((*nodep).doc.is_null())
        && (*(*nodep).doc).type_0 as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_dom_ns_is_fast(
            nodep,
            php_dom_ns_is_html_magic_token as *const php_dom_ns_magic_token,
        ) as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_reconcile_attribute_namespace_after_insertion(
    mut attrp: xmlAttrPtr,
) {
    if php_zend_type_core::ptr_is_present((*attrp).ns.is_null()) {
        let mut nodep: xmlNodePtr = (*attrp).parent as xmlNodePtr;
        let mut matching_ns: xmlNsPtr = xmlSearchNs(
            (*nodep).doc as xmlDocPtr,
            nodep,
            (*(*attrp).ns).prefix,
        );
        if php_zend_type_core::ptr_is_present(matching_ns.is_null())
            && xmlStrEqual((*matching_ns).href, (*(*attrp).ns).href) != 0
        {
            (*attrp).ns = matching_ns as *mut xmlNs;
        } else if !(*(*attrp).ns).prefix.is_null() {
            xmlReconciliateNs((*nodep).doc as xmlDocPtr, nodep);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn php_dom_libxml_reconcile_modern_single_node(
    mut ctx: *mut dom_libxml_reconcile_ctx,
    mut node: xmlNodePtr,
) {
    if (*node).ns == (*ctx).last_mapped_src {
        (*node).ns = (*ctx).last_mapped_dst as *mut xmlNs;
        return;
    }
    let mut new_ns: xmlNsPtr = zend_hash_index_find_ptr(
        &raw mut (*ctx).old_ns_to_new_ns_ptr,
        dom_mangle_pointer_for_key((*node).ns as *const ::core::ffi::c_void)
            as zend_ulong,
    ) as xmlNsPtr;
    if php_zend_type_core::ptr_is_absent(new_ns.is_null()) {
        let mut prefix: *const ::core::ffi::c_char = (*(*node).ns).prefix
            as *const ::core::ffi::c_char;
        let mut href: *const ::core::ffi::c_char = (*(*node).ns).href
            as *const ::core::ffi::c_char;
        new_ns = php_dom_libxml_ns_mapper_get_ns_raw_strings_nullsafe(
            (*ctx).ns_mapper,
            prefix,
            href,
        );
        zend_hash_index_add_new_ptr(
            &raw mut (*ctx).old_ns_to_new_ns_ptr,
            dom_mangle_pointer_for_key((*node).ns as *const ::core::ffi::c_void)
                as zend_ulong,
            new_ns as *mut ::core::ffi::c_void,
        );
        (*ctx).last_mapped_src = (*node).ns as xmlNsPtr;
        (*ctx).last_mapped_dst = new_ns;
        (*node).ns = new_ns as *mut xmlNs;
    } else if (*node).ns != new_ns {
        (*node).ns = new_ns as *mut xmlNs;
    }
}
#[inline(always)]
unsafe extern "C" fn dom_libxml_reconcile_fast_element_skip(
    mut node: xmlNodePtr,
) -> bool {
    return php_zend_type_core::ptr_is_absent((*node).children.is_null()) && php_zend_type_core::ptr_is_absent((*node).properties.is_null())
        && (*node).ns == (*node).nsDef;
}
#[inline(always)]
unsafe extern "C" fn php_dom_libxml_reconcile_modern_single_element_node(
    mut ctx: *mut dom_libxml_reconcile_ctx,
    mut node: xmlNodePtr,
) {
    if php_zend_type_core::ptr_is_present((*node).ns.is_null()) {
        php_dom_libxml_reconcile_modern_single_node(ctx, node);
    }
    let mut attr: xmlAttrPtr = (*node).properties as xmlAttrPtr;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if php_zend_type_core::ptr_is_present((*attr).ns.is_null()) {
            php_dom_libxml_reconcile_modern_single_node(ctx, attr as xmlNodePtr);
        }
        attr = (*attr).next as xmlAttrPtr;
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_libxml_reconcile_modern(
    mut ns_mapper: *mut php_dom_libxml_ns_mapper,
    mut node: xmlNodePtr,
) {
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ATTRIBUTE_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present((*node).ns.is_null()) {
            (*node).ns = php_dom_libxml_ns_mapper_get_ns_raw_strings_nullsafe(
                ns_mapper,
                (*(*node).ns).prefix as *const ::core::ffi::c_char,
                (*(*node).ns).href as *const ::core::ffi::c_char,
            ) as *mut xmlNs;
        }
        return;
    }
    if (*node).type_0 as ::core::ffi::c_uint
        != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        || php_zend_type_core::value_is_nonzero(dom_libxml_reconcile_fast_element_skip(node) as ::core::ffi::c_int)
    {
        return;
    }
    let mut ctx: dom_libxml_reconcile_ctx = dom_libxml_reconcile_ctx {
        old_ns_to_new_ns_ptr: _zend_array {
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
        last_mapped_src: ::core::ptr::null_mut::<xmlNs>(),
        last_mapped_dst: ::core::ptr::null_mut::<xmlNs>(),
        ns_mapper: ::core::ptr::null_mut::<php_dom_libxml_ns_mapper>(),
    };
    _zend_hash_init(
        &raw mut ctx.old_ns_to_new_ns_ptr,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    ctx.last_mapped_src = ::core::ptr::null_mut::<xmlNs>();
    ctx.last_mapped_dst = ::core::ptr::null_mut::<xmlNs>();
    ctx.ns_mapper = ns_mapper;
    php_dom_libxml_reconcile_modern_single_element_node(&raw mut ctx, node);
    let mut base: xmlNodePtr = node;
    node = (*node).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        if (*node).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            php_dom_libxml_reconcile_modern_single_element_node(&raw mut ctx, node);
        }
        node = php_dom_next_in_tree_order(
            node as *const xmlNode,
            base as *const xmlNode,
        );
    }
    zend_hash_destroy(&raw mut ctx.old_ns_to_new_ns_ptr);
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_get_in_scope_ns(
    mut ns_mapper: *mut php_dom_libxml_ns_mapper,
    mut node: *const xmlNode,
    mut ignore_elements: bool,
) -> php_dom_in_scope_ns {
    let mut in_scope_ns: php_dom_in_scope_ns = php_dom_in_scope_ns {
        list: ::core::ptr::null_mut::<xmlNsPtr>(),
        count: 0,
        origin_is_ns_compat: false,
    };
    in_scope_ns.origin_is_ns_compat = true_0 != 0;
    let mut tmp_prefix_to_ns_table: HashTable = _zend_array {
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
    };
    _zend_hash_init(
        &raw mut tmp_prefix_to_ns_table,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_real_init_mixed(&raw mut tmp_prefix_to_ns_table);
    let mut cur: *const xmlNode = node;
    while php_zend_type_core::ptr_is_present(cur.is_null()) {
        if (*cur).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if !ignore_elements && php_zend_type_core::ptr_is_present((*cur).ns.is_null()) && !(*(*cur).ns).prefix.is_null()
            {
                let mut prefix: *const ::core::ffi::c_char = (*(*cur).ns).prefix
                    as *const ::core::ffi::c_char;
                zend_hash_str_add_ptr(
                    &raw mut tmp_prefix_to_ns_table,
                    prefix,
                    strlen(prefix),
                    (*cur).ns as *mut ::core::ffi::c_void,
                );
            }
            let mut attr: *const xmlAttr = (*cur).properties;
            while php_zend_type_core::ptr_is_present(attr.is_null()) {
                if php_zend_type_core::ptr_is_present((*attr).ns.is_null()) && !(*(*attr).ns).prefix.is_null()
                    && php_dom_ns_is_fast_ex(
                        (*attr).ns as xmlNsPtr,
                        php_dom_ns_is_xmlns_magic_token as *const php_dom_ns_magic_token,
                    ) as ::core::ffi::c_int != 0 && php_zend_type_core::ptr_is_present((*attr).children.is_null())
                    && !(*(*attr).children).content.is_null()
                {
                    let mut prefix_0: *const ::core::ffi::c_char = (*attr).name
                        as *const ::core::ffi::c_char;
                    let mut ns: xmlNsPtr = php_dom_libxml_ns_mapper_get_ns_raw_strings(
                        ns_mapper,
                        prefix_0,
                        (*(*attr).children).content as *const ::core::ffi::c_char,
                    );
                    zend_hash_str_add_ptr(
                        &raw mut tmp_prefix_to_ns_table,
                        prefix_0,
                        strlen(prefix_0),
                        ns as *mut ::core::ffi::c_void,
                    );
                }
                attr = (*attr).next;
            }
        }
        cur = (*cur).parent;
    }
    in_scope_ns.count = zend_hash_num_elements(&raw mut tmp_prefix_to_ns_table)
        as size_t;
    in_scope_ns.list = _safe_emalloc(
        in_scope_ns.count,
        ::core::mem::size_of::<xmlNsPtr>() as size_t,
        0 as size_t,
    ) as *mut xmlNsPtr;
    let mut index: size_t = 0 as size_t;
    let mut ns_0: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    let mut __ht: *const HashTable = &raw mut tmp_prefix_to_ns_table;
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
            ns_0 = (*_z).value.ptr as xmlNsPtr;
            let fresh1 = index;
            index = index.wrapping_add(1);
            let ref mut fresh2 = *in_scope_ns.list.offset(fresh1 as isize);
            *fresh2 = ns_0;
        }
        _p = _p.offset(1);
    }
    zend_hash_destroy(&raw mut tmp_prefix_to_ns_table);
    return in_scope_ns;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_get_in_scope_ns_legacy(
    mut node: *const xmlNode,
) -> php_dom_in_scope_ns {
    let mut in_scope_ns: php_dom_in_scope_ns = php_dom_in_scope_ns {
        list: ::core::ptr::null_mut::<xmlNsPtr>(),
        count: 0,
        origin_is_ns_compat: false,
    };
    in_scope_ns.origin_is_ns_compat = false_0 != 0;
    in_scope_ns.list = xmlGetNsList((*node).doc, node);
    in_scope_ns.count = 0 as size_t;
    if php_zend_type_core::ptr_is_present(in_scope_ns.list.is_null()) {
        while !(*in_scope_ns.list.offset(in_scope_ns.count as isize)).is_null() {
            in_scope_ns.count = in_scope_ns.count.wrapping_add(1);
        }
    }
    return in_scope_ns;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_in_scope_ns_destroy(
    mut in_scope_ns: *mut php_dom_in_scope_ns,
) {
    if (*in_scope_ns).origin_is_ns_compat {
        _efree((*in_scope_ns).list as *mut ::core::ffi::c_void);
    } else {
        xmlFree
            .expect(
                "non-null function pointer",
            )((*in_scope_ns).list as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn dom_alloc_ns_decl(
    mut links: *mut HashTable,
    mut node: xmlNodePtr,
) -> xmlNsPtr {
    let mut ns: xmlNsPtr = xmlMalloc
        .expect("non-null function pointer")(::core::mem::size_of::<xmlNs>() as size_t)
        as xmlNsPtr;
    if php_zend_type_core::ptr_is_absent(ns.is_null()) {
        return ::core::ptr::null_mut::<xmlNs>();
    }
    let mut zv: *mut zval = zend_hash_index_lookup(links, node as zend_ulong)
        as *mut zval;
    if zval_get_type(zv) as ::core::ffi::c_int == IS_NULL {
        let mut __z: *mut zval = zv;
        (*__z).value.lval = 1 as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        (*zv).value.lval += 1;
    }
    memset(
        ns as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xmlNs>() as size_t,
    );
    (*ns).type_0 = XML_NAMESPACE_DECL;
    (*ns).next = (*node).nsDef as *mut _xmlNs;
    (*node).nsDef = ns as *mut xmlNs;
    return ns;
}
unsafe extern "C" fn dom_add_synthetic_ns_decl(
    mut links: *mut HashTable,
    mut node: xmlNodePtr,
    mut src_ns: xmlNsPtr,
) {
    let mut ns: xmlNsPtr = dom_alloc_ns_decl(links, node);
    if php_zend_type_core::ptr_is_absent(ns.is_null()) {
        return;
    }
    (*ns).href = xmlStrdup((*src_ns).href);
    (*ns).prefix = if php_zend_type_core::ptr_is_present((*src_ns).prefix.is_null()) {
        xmlStrdup((*src_ns).prefix)
    } else {
        ::core::ptr::null_mut::<xmlChar>()
    };
}
unsafe extern "C" fn dom_add_synthetic_ns_decl_for_attr(
    mut links: *mut HashTable,
    mut node: xmlNodePtr,
    mut src_ns: xmlNsPtr,
) {
    let mut existing: xmlNsPtr = (*node).nsDef as xmlNsPtr;
    while php_zend_type_core::ptr_is_present(existing.is_null()) {
        if xmlStrEqual((*existing).prefix, (*src_ns).prefix) != 0 {
            return;
        }
        existing = (*existing).next as xmlNsPtr;
    }
    dom_add_synthetic_ns_decl(links, node, src_ns);
}
unsafe extern "C" fn dom_relink_ns_decls_element(
    mut links: *mut HashTable,
    mut node: xmlNodePtr,
) {
    if (*node).type_0 as ::core::ffi::c_uint
        == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut attr: xmlAttrPtr = (*node).properties as xmlAttrPtr;
        while php_zend_type_core::ptr_is_present(attr.is_null()) {
            if php_dom_ns_is_fast(
                attr as *const xmlNode,
                php_dom_ns_is_xmlns_magic_token as *const php_dom_ns_magic_token,
            ) {
                let mut ns: xmlNsPtr = dom_alloc_ns_decl(links, node);
                if php_zend_type_core::ptr_is_absent(ns.is_null()) {
                    return;
                }
                let mut should_free: bool = false;
                let mut attr_value: *mut xmlChar = php_libxml_attr_value(
                    attr as *const xmlAttr,
                    &raw mut should_free,
                );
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
                (*ns)._private = attr as *mut ::core::ffi::c_void;
                if php_zend_type_core::ptr_is_present((*attr).prev.is_null()) {
                    (*(*attr).prev).next = (*attr).next;
                } else {
                    (*node).properties = (*attr).next;
                }
                if php_zend_type_core::ptr_is_present((*attr).next.is_null()) {
                    (*(*attr).next).prev = (*attr).prev;
                }
            }
            attr = (*attr).next as xmlAttrPtr;
        }
        if php_zend_type_core::ptr_is_present((*node).ns.is_null()) && (*(*node).ns).prefix.is_null() {
            zend_hash_index_add_new_ptr(
                links,
                node as zend_ulong | 1 as zend_ulong,
                (*node).ns as *mut ::core::ffi::c_void,
            );
            (*node).ns = xmlSearchNs(
                (*node).doc as xmlDocPtr,
                node,
                ::core::ptr::null::<xmlChar>(),
            ) as *mut xmlNs;
        } else if php_zend_type_core::ptr_is_present((*node).ns.is_null()) {
            dom_add_synthetic_ns_decl(links, node, (*node).ns as xmlNsPtr);
        }
        let mut attr_0: xmlAttrPtr = (*node).properties as xmlAttrPtr;
        while php_zend_type_core::ptr_is_present(attr_0.is_null()) {
            if php_zend_type_core::ptr_is_present((*attr_0).ns.is_null())
                && !php_dom_ns_is_fast(
                    attr_0 as *const xmlNode,
                    php_dom_ns_is_xmlns_magic_token as *const php_dom_ns_magic_token,
                )
            {
                dom_add_synthetic_ns_decl_for_attr(
                    links,
                    node,
                    (*attr_0).ns as xmlNsPtr,
                );
            }
            attr_0 = (*attr_0).next as xmlAttrPtr;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn dom_relink_ns_decls(
    mut links: *mut HashTable,
    mut root: xmlNodePtr,
) {
    dom_relink_ns_decls_element(links, root);
    let mut base: xmlNodePtr = root;
    let mut node: xmlNodePtr = (*base).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(node.is_null()) {
        dom_relink_ns_decls_element(links, node);
        node = php_dom_next_in_tree_order(
            node as *const xmlNode,
            base as *const xmlNode,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn dom_unlink_ns_decls(mut links: *mut HashTable) {
    let mut __ht: *const HashTable = links;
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
            let mut h: zend_ulong = (*_p).h;
            let mut data: *mut zval = _z;
            if h & 1 as zend_ulong != 0 {
                let mut node: xmlNodePtr = (h ^ 1 as zend_ulong) as xmlNodePtr;
                (*node).ns = (*data).value.ptr as *mut xmlNs;
            } else {
                let mut node_0: xmlNodePtr = h as xmlNodePtr;
                loop {
                    let fresh0 = (*data).value.lval;
                    (*data).value.lval = (*data).value.lval - 1;
                    if !(php_zend_type_core::value_is_positive(fresh0)) {
                        break;
                    }
                    let mut ns: xmlNsPtr = (*node_0).nsDef as xmlNsPtr;
                    (*node_0).nsDef = (*ns).next as *mut xmlNs;
                    let mut attr: xmlAttrPtr = (*ns)._private as xmlAttrPtr;
                    if php_zend_type_core::ptr_is_present(attr.is_null()) {
                        if php_zend_type_core::ptr_is_present((*attr).prev.is_null()) {
                            (*(*attr).prev).next = attr as *mut _xmlAttr;
                        } else {
                            (*node_0).properties = attr as *mut _xmlAttr;
                        }
                        if php_zend_type_core::ptr_is_present((*attr).next.is_null()) {
                            (*(*attr).next).prev = attr as *mut _xmlAttr;
                        }
                    }
                    xmlFreeNs(ns);
                }
            }
        }
        _p = _p.offset(1);
    }
}
pub const DOM_XHTML_NS_URI: [::core::ffi::c_char; 29] = unsafe {
    ::core::mem::transmute::<
        [u8; 29],
        [::core::ffi::c_char; 29],
    >(*b"http://www.w3.org/1999/xhtml\0")
};
pub const DOM_XMLNS_NS_URI: [::core::ffi::c_char; 30] = unsafe {
    ::core::mem::transmute::<
        [u8; 30],
        [::core::ffi::c_char; 30],
    >(*b"http://www.w3.org/2000/xmlns/\0")
};
#[inline(always)]
unsafe extern "C" fn dom_mangle_pointer_for_key(
    mut ptr: *const ::core::ffi::c_void,
) -> zend_long {
    let mut value: zend_ulong = ptr as uintptr_t as zend_ulong;
    let rol_amount: size_t = (if SIZEOF_ZEND_LONG == 8 as ::core::ffi::c_int {
        4 as ::core::ffi::c_int
    } else {
        3 as ::core::ffi::c_int
    }) as size_t;
    return (value >> rol_amount
        | value
            << (::core::mem::size_of::<zend_ulong>() as usize)
                .wrapping_mul(8 as usize)
                .wrapping_sub(rol_amount as usize)) as zend_long;
}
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
