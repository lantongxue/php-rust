// Round 499: `zend_call_stack_position` (Zend/zend_call_stack.h static
// inline) failed to translate in this TU; same faithful stand-in as
// ext_mbstring_mbstring.rs (address of a stack slot).
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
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
pub struct _xmlBuf {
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
pub struct _xmlSaveCtxt {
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strcspn(
        __s: *const ::core::ffi::c_char,
        __reject: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_concat3(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
        str3: *const ::core::ffi::c_char,
        str3_len: size_t,
    ) -> *mut zend_string;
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
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_add_new(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert_new(
        ht: *mut HashTable,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_add_empty_element(
        ht: *mut HashTable,
        key: *mut zend_string,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    static mut executor_globals: zend_executor_globals;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn xmlStrEqual(str1: *const xmlChar, str2: *const xmlChar) -> ::core::ffi::c_int;
    fn xmlGetUTF8Char(
        utf: *const ::core::ffi::c_uchar,
        len: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xmlOutputBufferWrite(
        out: xmlOutputBufferPtr,
        len: ::core::ffi::c_int,
        buf: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn xmlOutputBufferWriteString(
        out: xmlOutputBufferPtr,
        str: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn xmlOutputBufferFlush(out: xmlOutputBufferPtr) -> ::core::ffi::c_int;
    fn xmlValidateNCName(
        value: *const xmlChar,
        space: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn __xmlSaveNoEmptyTags() -> *mut ::core::ffi::c_int;
    fn php_dom_retrieve_templated_content(
        private_data: *mut php_dom_private_data,
        template_node: *const xmlNode,
    ) -> xmlNodePtr;
    fn xmlSaveDoc(ctxt: xmlSaveCtxtPtr, doc: xmlDocPtr) -> ::core::ffi::c_long;
    fn xmlSaveTree(ctxt: xmlSaveCtxtPtr, node: xmlNodePtr) -> ::core::ffi::c_long;
    fn xmlSaveFlush(ctxt: xmlSaveCtxtPtr) -> ::core::ffi::c_int;
    static mut php_dom_ns_is_html_magic_token: *const php_dom_ns_magic_token;
    static mut php_dom_ns_is_xml_magic_token: *const php_dom_ns_magic_token;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlOutputBuffer {
    pub context: *mut ::core::ffi::c_void,
    pub writecallback: xmlOutputWriteCallback,
    pub closecallback: xmlOutputCloseCallback,
    pub encoder: xmlCharEncodingHandlerPtr,
    pub buffer: xmlBufPtr,
    pub conv: xmlBufPtr,
    pub written: ::core::ffi::c_int,
    pub error: ::core::ffi::c_int,
}
pub type xmlOutputCloseCallback = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type xmlOutputWriteCallback = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const ::core::ffi::c_char,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type xmlOutputBuffer = _xmlOutputBuffer;
pub type xmlOutputBufferPtr = *mut xmlOutputBuffer;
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
pub type xmlSaveCtxt = _xmlSaveCtxt;
pub type xmlSaveCtxtPtr = *mut xmlSaveCtxt;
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
pub struct php_libxml_private_data_header {
    pub dtor: Option<unsafe extern "C" fn(*mut php_libxml_private_data_header) -> ()>,
    pub ns_hook: Option<
        unsafe extern "C" fn(*mut php_libxml_private_data_header, xmlNodePtr) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_xml_ns_prefix_map {
    pub ht: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_xml_serialize_ctx {
    pub ctxt: xmlSaveCtxtPtr,
    pub out: xmlOutputBufferPtr,
    pub private_data: *mut php_dom_private_data,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_xml_local_prefix_map {
    pub ht: HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dom_qname_pair {
    pub prefix: *const xmlChar,
    pub name: *const xmlChar,
}
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_hash_str_add_new_ptr(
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
    zv = zend_hash_str_add_new(ht, str, len, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_call_stack_overflowed(
    mut stack_limit: *mut ::core::ffi::c_void,
) -> bool {
    return zend_call_stack_position() as uintptr_t <= stack_limit as uintptr_t;
}
pub const DOM_XML_NS_URI: [::core::ffi::c_char; 37] = unsafe {
    ::core::mem::transmute::<
        [u8; 37],
        [::core::ffi::c_char; 37],
    >(*b"http://www.w3.org/XML/1998/namespace\0")
};
pub const DOM_XMLNS_NS_URI: [::core::ffi::c_char; 30] = unsafe {
    ::core::mem::transmute::<
        [u8; 30],
        [::core::ffi::c_char; 30],
    >(*b"http://www.w3.org/2000/xmlns/\0")
};
#[inline(always)]
unsafe extern "C" fn dom_local_name_compare_ex(
    mut node: *const xmlNode,
    mut tag: *const ::core::ffi::c_char,
    mut tag_length: size_t,
    mut name_length: size_t,
) -> bool {
    return name_length == tag_length
        && memcmp(
            (*node).name as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            tag as *const ::core::ffi::c_void,
            name_length.wrapping_add(1 as size_t),
        ) == 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
unsafe extern "C" fn dom_xml_str_equals_treat_nulls_as_empty(
    mut s1: *const xmlChar,
    mut s2: *const xmlChar,
) -> bool {
    if s1 == s2 {
        return true_0 != 0;
    }
    if php_zend_type_core::ptr_is_absent(s1.is_null()) {
        return php_zend_type_core::ptr_is_absent(s2.is_null()) || *s2 as ::core::ffi::c_int == '\0' as i32;
    }
    if php_zend_type_core::ptr_is_absent(s2.is_null()) {
        return *s1 as ::core::ffi::c_int == '\0' as i32;
    }
    return strcmp(s1 as *const ::core::ffi::c_char, s2 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn dom_xml_str_equals_treat_nulls_as_nulls(
    mut s1: *const xmlChar,
    mut s2: *const xmlChar,
) -> bool {
    if s1 == s2 {
        return true_0 != 0;
    }
    if php_zend_type_core::ptr_is_absent(s1.is_null()) || php_zend_type_core::ptr_is_absent(s2.is_null()) {
        return false_0 != 0;
    }
    return strcmp(s1 as *const ::core::ffi::c_char, s2 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn dom_xml_ns_prefix_map_ctor(mut map: *mut dom_xml_ns_prefix_map) {
    (*map).ht = (if 0 != 0 {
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
    _zend_hash_init((*map).ht, 8 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
}
unsafe extern "C" fn dom_xml_ns_prefix_map_destroy(mut map: *mut dom_xml_ns_prefix_map) {
    let mut list: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut __ht: *const HashTable = (*map).ht;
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
            list = (*_z).value.ptr as *mut HashTable;
            if zend_gc_delref(&raw mut (*list).gc) == 0 as uint32_t {
                let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut __ht_0: *const HashTable = list;
                let mut _idx: zend_ulong = 0 as zend_ulong;
                let mut _z_0: *mut zval = (*__ht_0)
                    .c2rust_unnamed
                    .arPacked
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_0: *mut zval = (*__ht_0)
                    .c2rust_unnamed
                    .arPacked
                    .offset((*__ht_0).nNumUsed as isize);
                while _z_0 != _end_0 {
                    if !((zval_get_type(_z_0) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        tmp = _z_0;
                        if zval_get_type(tmp) as ::core::ffi::c_int == IS_PTR {
                            _efree((*tmp).value.ptr);
                        }
                    }
                    _z_0 = _z_0.offset(1);
                    _idx = _idx.wrapping_add(1);
                }
                zend_hash_destroy(list);
                _efree(list as *mut ::core::ffi::c_void);
            }
        }
        _p = _p.offset(1);
    }
    zend_hash_destroy((*map).ht);
    _efree((*map).ht as *mut ::core::ffi::c_void);
    (*map).ht = ::core::ptr::null_mut::<HashTable>();
}
#[inline(always)]
unsafe extern "C" fn dom_xml_ns_prefix_map_dtor(mut map: *mut dom_xml_ns_prefix_map) {
    if zend_gc_delref(&raw mut (*(*map).ht).gc) == 0 as uint32_t {
        dom_xml_ns_prefix_map_destroy(map);
    }
}
#[inline(always)]
unsafe extern "C" fn dom_xml_ns_prefix_map_copy(
    mut dst: *mut dom_xml_ns_prefix_map,
    mut src: *const dom_xml_ns_prefix_map,
) {
    (*dst).ht = (*src).ht;
    zend_gc_addref(&raw mut (*(*dst).ht).gc);
}
#[inline(always)]
unsafe extern "C" fn dom_xml_local_prefix_map_ctor(
    mut map: *mut dom_xml_local_prefix_map,
) {
    _zend_hash_init(
        &raw mut (*map).ht,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
}
#[inline(always)]
unsafe extern "C" fn dom_xml_local_prefix_map_dtor(
    mut map: *mut dom_xml_local_prefix_map,
) {
    zend_hash_destroy(&raw mut (*map).ht);
}
#[inline(always)]
unsafe extern "C" fn dom_xml_local_prefix_map_add(
    mut map: *mut dom_xml_local_prefix_map,
    mut prefix: *const xmlChar,
    mut prefix_len: size_t,
    mut ns: *const xmlChar,
) {
    zend_hash_str_add_ptr(
        &raw mut (*map).ht,
        prefix as *const ::core::ffi::c_char,
        prefix_len,
        ns as *mut ::core::ffi::c_void,
    );
}
#[inline(always)]
unsafe extern "C" fn dom_xml_local_prefix_map_find(
    mut map: *const dom_xml_local_prefix_map,
    mut prefix: *const xmlChar,
    mut prefix_len: size_t,
) -> *const xmlChar {
    return zend_hash_str_find_ptr(
        &raw const (*map).ht,
        prefix as *const ::core::ffi::c_char,
        prefix_len,
    ) as *const xmlChar;
}
#[inline(always)]
unsafe extern "C" fn dom_xml_local_prefix_map_conflicts(
    mut map: *const dom_xml_local_prefix_map,
    mut prefix: *const xmlChar,
    mut prefix_len: size_t,
    mut ns: *const xmlChar,
) -> bool {
    let mut result: *const xmlChar = dom_xml_local_prefix_map_find(
        map,
        prefix,
        prefix_len,
    );
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        return false_0 != 0;
    }
    return !dom_xml_str_equals_treat_nulls_as_empty(result, ns);
}
#[inline(always)]
unsafe extern "C" fn dom_xml_local_prefix_map_contains(
    mut map: *const dom_xml_local_prefix_map,
    mut prefix: *const xmlChar,
    mut prefix_len: size_t,
) -> bool {
    return !dom_xml_local_prefix_map_find(map, prefix, prefix_len).is_null();
}
unsafe extern "C" fn dom_xml_ns_prefix_map_add(
    mut map: *mut dom_xml_ns_prefix_map,
    mut prefix: *const xmlChar,
    mut prefix_owned: bool,
    mut ns: *const xmlChar,
    mut ns_length: size_t,
) {
    if php_zend_type_core::ptr_is_absent(ns.is_null()) {
        ns = b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar;
    }
    if zend_gc_refcount(&raw mut (*(*map).ht).gc) > 1 as uint32_t {
        zend_gc_delref(&raw mut (*(*map).ht).gc);
        (*map).ht = zend_array_dup((*map).ht);
        let mut list: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        let mut __ht: *const HashTable = (*map).ht;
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
                list = (*_z).value.ptr as *mut HashTable;
                zend_gc_addref(&raw mut (*list).gc);
            }
            _p = _p.offset(1);
        }
    }
    let mut list_0: *mut HashTable = zend_hash_str_find_ptr(
        (*map).ht,
        ns as *const ::core::ffi::c_char,
        ns_length,
    ) as *mut HashTable;
    if php_zend_type_core::ptr_is_absent(list_0.is_null()) {
        list_0 = (if 0 != 0 {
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
        _zend_hash_init(list_0, 8 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
        zend_hash_str_add_new_ptr(
            (*map).ht,
            ns as *const ::core::ffi::c_char,
            ns_length,
            list_0 as *mut ::core::ffi::c_void,
        );
    } else if zend_gc_refcount(&raw mut (*list_0).gc) > 1 as uint32_t {
        zend_gc_delref(&raw mut (*list_0).gc);
        list_0 = zend_array_dup(list_0);
        let mut __ht_0: *const HashTable = list_0;
        let mut _idx: zend_ulong = 0 as zend_ulong;
        let mut _z_0: *mut zval = (*__ht_0)
            .c2rust_unnamed
            .arPacked
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *mut zval = (*__ht_0)
            .c2rust_unnamed
            .arPacked
            .offset((*__ht_0).nNumUsed as isize);
        while _z_0 != _end_0 {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                let mut val: *mut zval = _z_0;
                (*val).value.zv = (*val).value.ptr as *mut zval;
                (*val).u1.type_info = IS_INDIRECT as uint32_t;
            }
            _z_0 = _z_0.offset(1);
            _idx = _idx.wrapping_add(1);
        }
        zend_hash_str_update_ptr(
            (*map).ht,
            ns as *const ::core::ffi::c_char,
            ns_length,
            list_0 as *mut ::core::ffi::c_void,
        );
    }
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if prefix_owned {
        tmp.value.ptr = prefix as *mut ::core::ffi::c_void;
        tmp.u1.type_info = IS_PTR as uint32_t;
    } else {
        tmp.value.zv = prefix as *mut ::core::ffi::c_void as *mut zval;
        tmp.u1.type_info = IS_INDIRECT as uint32_t;
    }
    zend_hash_next_index_insert_new(list_0, &raw mut tmp);
}
#[inline(always)]
unsafe extern "C" fn dom_get_candidates_list(
    mut map: *mut dom_xml_ns_prefix_map,
    mut ns: *const xmlChar,
    mut ns_length: size_t,
) -> *mut HashTable {
    return zend_hash_str_find_ptr((*map).ht, ns as *const ::core::ffi::c_char, ns_length)
        as *mut HashTable;
}
#[inline(always)]
unsafe extern "C" fn dom_prefix_in_candidate_list(
    mut list: *const HashTable,
    mut prefix: *const xmlChar,
) -> bool {
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return false_0 != 0;
    }
    let mut tmp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut __ht: *const HashTable = list;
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
            tmp = (*_z).value.ptr as *const ::core::ffi::c_char;
            if dom_xml_str_equals_treat_nulls_as_empty(tmp as *mut xmlChar, prefix) {
                return true_0 != 0;
            }
        }
        _z = _z.offset(1);
        _idx = _idx.wrapping_add(1);
    }
    return false_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn dom_prefix_found_in_ns_prefix_map(
    mut map: *mut dom_xml_ns_prefix_map,
    mut prefix: *const xmlChar,
    mut ns: *const xmlChar,
    mut ns_length: size_t,
) -> bool {
    let mut list: *mut HashTable = dom_get_candidates_list(map, ns, ns_length);
    return dom_prefix_in_candidate_list(list, prefix);
}
#[inline(always)]
unsafe extern "C" fn dom_get_attribute_value(
    mut attr: *const xmlAttr,
) -> *const xmlChar {
    if php_zend_type_core::ptr_is_absent((*attr).children.is_null()) {
        return b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar;
    }
    return if !(*(*attr).children).content.is_null() {
        (*(*attr).children).content
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar
    };
}
unsafe extern "C" fn dom_recording_the_namespace_information(
    mut namespace_prefix_map: *mut dom_xml_ns_prefix_map,
    mut local_prefixes_map: *mut dom_xml_local_prefix_map,
    mut element: xmlNodePtr,
) -> *const xmlChar {
    let mut default_namespace_attr_value: *const xmlChar = ::core::ptr::null::<
        xmlChar,
    >();
    let mut attr: xmlAttrPtr = (*element).properties as xmlAttrPtr;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if php_dom_ns_is_fast(
            attr as xmlNodePtr as *const xmlNode,
            php_dom_ns_is_xmlns_magic_token,
        ) {
            if (*(*attr).ns).prefix.is_null() {
                default_namespace_attr_value = dom_get_attribute_value(
                    attr as *const xmlAttr,
                );
            } else {
                let mut prefix_definition: *const xmlChar = (*attr).name;
                let mut namespace_definition: *const xmlChar = dom_get_attribute_value(
                    attr as *const xmlAttr,
                );
                if !(strcmp(
                    namespace_definition as *const ::core::ffi::c_char,
                    DOM_XML_NS_URI.as_ptr(),
                ) == 0 as ::core::ffi::c_int)
                {
                    let mut namespace_definition_length: size_t = strlen(
                        namespace_definition as *const ::core::ffi::c_char,
                    );
                    if !dom_prefix_found_in_ns_prefix_map(
                        namespace_prefix_map,
                        prefix_definition,
                        namespace_definition,
                        namespace_definition_length,
                    ) {
                        if *namespace_definition as ::core::ffi::c_int == '\0' as i32 {
                            namespace_definition = ::core::ptr::null::<xmlChar>();
                        }
                        dom_xml_ns_prefix_map_add(
                            namespace_prefix_map,
                            prefix_definition,
                            false_0 != 0,
                            namespace_definition,
                            namespace_definition_length,
                        );
                        let mut prefix_definition_length: size_t = strlen(
                            prefix_definition as *const ::core::ffi::c_char,
                        );
                        namespace_definition = if php_zend_type_core::ptr_is_absent(namespace_definition.is_null()) {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut xmlChar as *const xmlChar
                        } else {
                            namespace_definition
                        };
                        dom_xml_local_prefix_map_add(
                            local_prefixes_map,
                            prefix_definition,
                            prefix_definition_length,
                            namespace_definition,
                        );
                    }
                }
            }
        }
        attr = (*attr).next as xmlAttrPtr;
    }
    return default_namespace_attr_value;
}
unsafe extern "C" fn dom_retrieve_a_preferred_prefix_string(
    mut namespace_prefix_map: *mut dom_xml_ns_prefix_map,
    mut local_prefixes_map: *mut dom_xml_local_prefix_map,
    mut preferred_prefix: *const xmlChar,
    mut ns: *const xmlChar,
    mut ns_length: size_t,
) -> *const xmlChar {
    if php_zend_type_core::ptr_is_absent(ns.is_null()) {
        ns = b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar;
    }
    let mut list: *mut HashTable = dom_get_candidates_list(
        namespace_prefix_map,
        ns,
        ns_length,
    );
    if php_zend_type_core::ptr_is_absent(list.is_null()) {
        return ::core::ptr::null::<xmlChar>();
    }
    let mut prefix: *const xmlChar = ::core::ptr::null::<xmlChar>();
    let mut last_non_conflicting_in_list: *const xmlChar = ::core::ptr::null::<
        xmlChar,
    >();
    let mut __ht: *const HashTable = list;
    let mut _idx: zend_ulong = (*__ht).nNumUsed as zend_ulong;
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked.offset(_idx as isize);
    while php_zend_type_core::value_is_positive(_idx) {
        _z = _z.offset(-1);
        _idx = _idx.wrapping_sub(1);
        if (php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            continue;
        }
        prefix = (*_z).value.ptr as *const xmlChar;
        if !dom_xml_local_prefix_map_conflicts(
            local_prefixes_map,
            prefix,
            strlen(prefix as *const ::core::ffi::c_char),
            ns,
        ) {
            if dom_xml_str_equals_treat_nulls_as_empty(preferred_prefix, prefix) {
                return prefix;
            }
            if php_zend_type_core::ptr_is_absent(last_non_conflicting_in_list.is_null()) {
                last_non_conflicting_in_list = prefix;
            }
        }
    }
    return last_non_conflicting_in_list;
}
unsafe extern "C" fn dom_xml_generate_a_prefix(
    mut map: *mut dom_xml_ns_prefix_map,
    mut local_prefixes_map: *mut dom_xml_local_prefix_map,
    mut new_namespace: *const xmlChar,
    mut new_namespace_length: size_t,
    mut prefix_index: *mut ::core::ffi::c_uint,
) -> *mut xmlChar {
    let mut buffer: [::core::ffi::c_char; 32] = [0; 32];
    buffer[0 as ::core::ffi::c_int as usize] = 'n' as i32 as ::core::ffi::c_char;
    buffer[1 as ::core::ffi::c_int as usize] = 's' as i32 as ::core::ffi::c_char;
    let mut length: size_t = 0;
    loop {
        length = (ap_php_snprintf(
            (&raw mut buffer as *mut ::core::ffi::c_char)
                .offset(2 as ::core::ffi::c_int as isize),
            (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
                .wrapping_sub(2 as size_t),
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            *prefix_index,
        ) + 2 as ::core::ffi::c_int) as size_t;
        *prefix_index = (*prefix_index).wrapping_add(1);
        if !dom_xml_local_prefix_map_contains(
            local_prefixes_map,
            &raw mut buffer as *mut ::core::ffi::c_char as *const xmlChar,
            length,
        ) {
            break;
        }
    }
    let mut generated_prefix: *mut xmlChar = (if 0 != 0 {
        if length.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if length.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if length.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if length.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if length.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if length.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if length.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if length.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if length.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if length.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if length.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if length.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if length.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if length.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if length.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if length.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if length.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if length.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if length.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if length.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if length.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if length.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if length.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if length.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if length.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if length.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if length.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if length.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if length.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if length.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if length.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(length.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(length.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(length.wrapping_add(1 as size_t))
    }) as *mut xmlChar;
    memcpy(
        generated_prefix as *mut ::core::ffi::c_void,
        &raw mut buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        length.wrapping_add(1 as size_t),
    );
    dom_xml_ns_prefix_map_add(
        map,
        generated_prefix,
        true_0 != 0,
        new_namespace,
        new_namespace_length,
    );
    dom_xml_local_prefix_map_add(
        local_prefixes_map,
        generated_prefix,
        length,
        new_namespace,
    );
    return generated_prefix;
}
unsafe extern "C" fn dom_xml_output_qname(
    mut out: xmlOutputBufferPtr,
    mut qname: *const dom_qname_pair,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present((*qname).prefix.is_null()) {
        if (xmlOutputBufferWriteString(
            out,
            (*qname).prefix as *const ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        if (xmlOutputBufferWrite(
            out,
            strlen(b":\0" as *const u8 as *const ::core::ffi::c_char)
                as ::core::ffi::c_int,
            b":\0" as *const u8 as *const ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return xmlOutputBufferWriteString(out, (*qname).name as *const ::core::ffi::c_char);
}
unsafe extern "C" fn dom_xml_common_text_serialization(
    mut out: xmlOutputBufferPtr,
    mut content: *const ::core::ffi::c_char,
    mut attribute_mode: bool,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(content.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    let mut last_output: *const ::core::ffi::c_char = content;
    let mut mask: *const ::core::ffi::c_char = if attribute_mode as ::core::ffi::c_int
        != 0
    {
        b"&<>\"\t\n\r\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"&<>\0" as *const u8 as *const ::core::ffi::c_char
    };
    loop {
        let mut chunk_length: size_t = strcspn(content, mask) as size_t;
        content = content.offset(chunk_length as isize);
        if *content as ::core::ffi::c_int == '\0' as i32 {
            break;
        }
        if (xmlOutputBufferWrite(
            out,
            content.offset_from(last_output) as ::core::ffi::c_long
                as ::core::ffi::c_int,
            last_output,
        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        match *content as ::core::ffi::c_int {
            38 => {
                if (xmlOutputBufferWrite(
                    out,
                    strlen(b"&amp;\0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b"&amp;\0" as *const u8 as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            60 => {
                if (xmlOutputBufferWrite(
                    out,
                    strlen(b"&lt;\0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b"&lt;\0" as *const u8 as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            62 => {
                if (xmlOutputBufferWrite(
                    out,
                    strlen(b"&gt;\0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b"&gt;\0" as *const u8 as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            34 => {
                if (xmlOutputBufferWrite(
                    out,
                    strlen(b"&quot;\0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b"&quot;\0" as *const u8 as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            9 => {
                if (xmlOutputBufferWrite(
                    out,
                    strlen(b"&#9;\0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b"&#9;\0" as *const u8 as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            10 => {
                if (xmlOutputBufferWrite(
                    out,
                    strlen(b"&#10;\0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b"&#10;\0" as *const u8 as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            13 => {
                if (xmlOutputBufferWrite(
                    out,
                    strlen(b"&#13;\0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b"&#13;\0" as *const u8 as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            _ => {}
        }
        content = content.offset(1);
        last_output = content;
    }
    return xmlOutputBufferWrite(
        out,
        content.offset_from(last_output) as ::core::ffi::c_long as ::core::ffi::c_int,
        last_output,
    );
}
unsafe extern "C" fn dom_xml_check_char_production(
    mut content: *const xmlChar,
) -> ::core::ffi::c_int {
    let mut ptr: *const xmlChar = content;
    while *ptr as ::core::ffi::c_int != '\0' as i32 {
        let mut len: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
        let mut c: ::core::ffi::c_int = xmlGetUTF8Char(
            ptr as *const ::core::ffi::c_uchar,
            &raw mut len,
        );
        if c < 0 as ::core::ffi::c_int
            || (if c < 0x100 as ::core::ffi::c_int {
                (0x9 as ::core::ffi::c_int <= c && c <= 0xa as ::core::ffi::c_int
                    || c == 0xd as ::core::ffi::c_int || 0x20 as ::core::ffi::c_int <= c)
                    as ::core::ffi::c_int
            } else {
                (0x100 as ::core::ffi::c_int <= c && c <= 0xd7ff as ::core::ffi::c_int
                    || 0xe000 as ::core::ffi::c_int <= c
                        && c <= 0xfffd as ::core::ffi::c_int
                    || 0x10000 as ::core::ffi::c_int <= c
                        && c <= 0x10ffff as ::core::ffi::c_int) as ::core::ffi::c_int
            }) == 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        ptr = ptr.offset(len as isize);
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn dom_xml_serialize_text_node(
    mut out: xmlOutputBufferPtr,
    mut text: xmlNodePtr,
    mut require_well_formed: bool,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(require_well_formed as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*text).content.is_null()) {
        if (dom_xml_check_char_production((*text).content) < 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return dom_xml_common_text_serialization(
        out,
        (*text).content as *const ::core::ffi::c_char,
        false_0 != 0,
    );
}
#[inline(always)]
unsafe extern "C" fn dom_xml_attribute_namespace(
    mut attr: *const xmlAttr,
) -> *const xmlChar {
    return if php_zend_type_core::ptr_is_absent((*attr).ns.is_null()) {
        ::core::ptr::null::<xmlChar>()
    } else {
        (*(*attr).ns).href
    };
}
unsafe extern "C" fn dom_xml_serialize_attribute_node_value(
    mut out: xmlOutputBufferPtr,
    mut attr: xmlAttrPtr,
) -> ::core::ffi::c_int {
    if (xmlOutputBufferWriteString(out, (*attr).name as *const ::core::ffi::c_char)
        < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if (xmlOutputBufferWrite(
        out,
        strlen(b"=\"\0" as *const u8 as *const ::core::ffi::c_char)
            as ::core::ffi::c_int,
        b"=\"\0" as *const u8 as *const ::core::ffi::c_char,
    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut child: xmlNodePtr = (*attr).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(child.is_null()) {
        if (*child).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if php_zend_type_core::ptr_is_present((*child).content.is_null()) {
                if (dom_xml_common_text_serialization(
                    out,
                    (*child).content as *const ::core::ffi::c_char,
                    1 as ::core::ffi::c_int != 0,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
        } else if (*child).type_0 as ::core::ffi::c_uint
            == XML_ENTITY_REF_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if (xmlOutputBufferWrite(
                out,
                strlen(b"&\0" as *const u8 as *const ::core::ffi::c_char)
                    as ::core::ffi::c_int,
                b"&\0" as *const u8 as *const ::core::ffi::c_char,
            ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            if (dom_xml_common_text_serialization(
                out,
                (*child).name as *const ::core::ffi::c_char,
                1 as ::core::ffi::c_int != 0,
            ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            if (xmlOutputBufferWrite(
                out,
                strlen(b";\0" as *const u8 as *const ::core::ffi::c_char)
                    as ::core::ffi::c_int,
                b";\0" as *const u8 as *const ::core::ffi::c_char,
            ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
        child = (*child).next as xmlNodePtr;
    }
    return xmlOutputBufferWrite(
        out,
        strlen(b"\"\0" as *const u8 as *const ::core::ffi::c_char) as ::core::ffi::c_int,
        b"\"\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[inline(always)]
unsafe extern "C" fn dom_xml_check_xmlns_attribute_requirements(
    mut attr: *const xmlAttr,
    mut candidate_prefix: *const xmlChar,
) -> ::core::ffi::c_int {
    let mut attr_value: *const xmlChar = dom_get_attribute_value(attr);
    if strcmp(attr_value as *const ::core::ffi::c_char, DOM_XMLNS_NS_URI.as_ptr())
        == 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    if *attr_value as ::core::ffi::c_int == '\0' as i32 && php_zend_type_core::ptr_is_present(candidate_prefix.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn dom_xml_serialize_attribute_node(
    mut out: xmlOutputBufferPtr,
    mut attr: xmlNodePtr,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present((*attr).ns.is_null()) && !(*(*attr).ns).prefix.is_null() {
        if (xmlOutputBufferWriteString(
            out,
            (*(*attr).ns).prefix as *const ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        if (xmlOutputBufferWrite(
            out,
            strlen(b":\0" as *const u8 as *const ::core::ffi::c_char)
                as ::core::ffi::c_int,
            b":\0" as *const u8 as *const ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return dom_xml_serialize_attribute_node_value(out, attr as xmlAttrPtr);
}
unsafe extern "C" fn dom_xml_serialize_comment_node(
    mut out: xmlOutputBufferPtr,
    mut comment: xmlNodePtr,
    mut require_well_formed: bool,
) -> ::core::ffi::c_int {
    if require_well_formed {
        let mut ptr: *const xmlChar = (*comment).content;
        if php_zend_type_core::ptr_is_present(ptr.is_null()) {
            if (dom_xml_check_char_production(ptr) < 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            if !strstr(
                    ptr as *const ::core::ffi::c_char,
                    b"--\0" as *const u8 as *const ::core::ffi::c_char,
                )
                .is_null()
            {
                return -(1 as ::core::ffi::c_int);
            }
            let mut len: size_t = strlen(ptr as *const ::core::ffi::c_char);
            if php_zend_type_core::value_is_positive(len)
                && *ptr.offset(len.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_int == '-' as i32
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
    }
    if (xmlOutputBufferWrite(
        out,
        strlen(b"<!--\0" as *const u8 as *const ::core::ffi::c_char)
            as ::core::ffi::c_int,
        b"<!--\0" as *const u8 as *const ::core::ffi::c_char,
    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*comment).content.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (xmlOutputBufferWriteString(
            out,
            (*comment).content as *const ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return xmlOutputBufferWrite(
        out,
        strlen(b"-->\0" as *const u8 as *const ::core::ffi::c_char)
            as ::core::ffi::c_int,
        b"-->\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn dom_xml_serialize_processing_instruction(
    mut out: xmlOutputBufferPtr,
    mut pi: xmlNodePtr,
    mut require_well_formed: bool,
) -> ::core::ffi::c_int {
    if require_well_formed {
        if !strchr((*pi).name as *const ::core::ffi::c_char, ':' as i32).is_null()
            || strcasecmp(
                (*pi).name as *const ::core::ffi::c_char,
                b"xml\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        if php_zend_type_core::ptr_is_present((*pi).content.is_null()) {
            if (dom_xml_check_char_production((*pi).content) < 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            if !strstr(
                    (*pi).content as *const ::core::ffi::c_char,
                    b"?>\0" as *const u8 as *const ::core::ffi::c_char,
                )
                .is_null()
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
    }
    if (xmlOutputBufferWrite(
        out,
        strlen(b"<?\0" as *const u8 as *const ::core::ffi::c_char) as ::core::ffi::c_int,
        b"<?\0" as *const u8 as *const ::core::ffi::c_char,
    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if (xmlOutputBufferWriteString(out, (*pi).name as *const ::core::ffi::c_char)
        < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if (xmlOutputBufferWrite(
        out,
        strlen(b" \0" as *const u8 as *const ::core::ffi::c_char) as ::core::ffi::c_int,
        b" \0" as *const u8 as *const ::core::ffi::c_char,
    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*pi).content.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (xmlOutputBufferWriteString(out, (*pi).content as *const ::core::ffi::c_char)
            < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return xmlOutputBufferWrite(
        out,
        strlen(b"?>\0" as *const u8 as *const ::core::ffi::c_char) as ::core::ffi::c_int,
        b"?>\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn dom_xml_serialize_cdata_section_node(
    mut out: xmlOutputBufferPtr,
    mut cdata: xmlNodePtr,
) -> ::core::ffi::c_int {
    if (xmlOutputBufferWrite(
        out,
        strlen(b"<![CDATA[\0" as *const u8 as *const ::core::ffi::c_char)
            as ::core::ffi::c_int,
        b"<![CDATA[\0" as *const u8 as *const ::core::ffi::c_char,
    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present((*cdata).content.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (xmlOutputBufferWriteString(
            out,
            (*cdata).content as *const ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return xmlOutputBufferWrite(
        out,
        strlen(b"]]>\0" as *const u8 as *const ::core::ffi::c_char)
            as ::core::ffi::c_int,
        b"]]>\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn dom_xml_create_localname_set_key(
    mut attr: *const xmlAttr,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_absent((*attr).ns.is_null()) || (*(*attr).ns).href.is_null() {
        return zend_string_init(
            (*attr).name as *const ::core::ffi::c_char,
            strlen((*attr).name as *const ::core::ffi::c_char),
            false_0 != 0,
        ) as *mut zend_string;
    }
    return zend_string_concat3(
        (*(*attr).ns).href as *const ::core::ffi::c_char,
        strlen((*(*attr).ns).href as *const ::core::ffi::c_char),
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        1 as size_t,
        (*attr).name as *const ::core::ffi::c_char,
        strlen((*attr).name as *const ::core::ffi::c_char),
    ) as *mut zend_string;
}
unsafe extern "C" fn dom_xml_serialize_attributes(
    mut out: xmlOutputBufferPtr,
    mut element: xmlNodePtr,
    mut map: *mut dom_xml_ns_prefix_map,
    mut local_prefixes_map: *mut dom_xml_local_prefix_map,
    mut prefix_index: *mut ::core::ffi::c_uint,
    mut ignore_namespace_definition_attribute: bool,
    mut require_well_formed: bool,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut localname_set: HashTable = _zend_array {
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
    };
    _zend_hash_init(
        &raw mut localname_set,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    let mut attr: xmlAttrPtr = (*element).properties as xmlAttrPtr;
    loop {
        if php_zend_type_core::ptr_is_absent(attr.is_null()) {
            current_block = 981995395831942902;
            break;
        }
        if require_well_formed {
            let mut key: *mut zend_string = dom_xml_create_localname_set_key(
                attr as *const xmlAttr,
            );
            let mut duplicate: bool = zend_hash_add_empty_element(
                    &raw mut localname_set,
                    key as *mut zend_string,
                )
                .is_null();
            zend_string_release_ex(key as *mut zend_string, false_0 != 0);
            if duplicate {
                current_block = 4540680201270246145;
                break;
            }
        }
        let mut attribute_namespace: *const xmlChar = dom_xml_attribute_namespace(
            attr as *const xmlAttr,
        );
        let mut candidate_prefix: *const xmlChar = ::core::ptr::null::<xmlChar>();
        if php_zend_type_core::ptr_is_present(attribute_namespace.is_null()) {
            candidate_prefix = dom_retrieve_a_preferred_prefix_string(
                map,
                local_prefixes_map,
                (*(*attr).ns).prefix,
                attribute_namespace,
                strlen(attribute_namespace as *const ::core::ffi::c_char),
            );
            if php_dom_ns_is_fast(
                attr as xmlNodePtr as *const xmlNode,
                php_dom_ns_is_xmlns_magic_token,
            ) {
                let mut attr_value: *const xmlChar = dom_get_attribute_value(
                    attr as *const xmlAttr,
                );
                if strcmp(
                    attr_value as *const ::core::ffi::c_char,
                    DOM_XML_NS_URI.as_ptr(),
                ) == 0 as ::core::ffi::c_int
                {
                    current_block = 12237857397564741460;
                } else {
                    if php_zend_type_core::value_is_nonzero(ignore_namespace_definition_attribute as ::core::ffi::c_int)
                        && (*(*attr).ns).prefix.is_null()
                    {
                        if !dom_xml_str_equals_treat_nulls_as_empty(
                            if php_zend_type_core::ptr_is_absent((*element).ns.is_null()) {
                                ::core::ptr::null::<xmlChar>()
                            } else {
                                (*(*element).ns).href
                            },
                            attr_value,
                        ) {
                            current_block = 12237857397564741460;
                        } else {
                            current_block = 3512920355445576850;
                        }
                    } else {
                        current_block = 3512920355445576850;
                    }
                    match current_block {
                        12237857397564741460 => {}
                        _ => {
                            if !(*(*attr).ns).prefix.is_null() {
                                let mut value: *const xmlChar = dom_xml_local_prefix_map_find(
                                    local_prefixes_map,
                                    (*attr).name,
                                    strlen((*attr).name as *const ::core::ffi::c_char),
                                );
                                if php_zend_type_core::ptr_is_absent(value.is_null())
                                    || strcmp(
                                        value as *const ::core::ffi::c_char,
                                        attr_value as *const ::core::ffi::c_char,
                                    ) != 0 as ::core::ffi::c_int
                                {
                                    if dom_prefix_found_in_ns_prefix_map(
                                        map,
                                        (*attr).name,
                                        attr_value,
                                        strlen(attr_value as *const ::core::ffi::c_char),
                                    ) {
                                        current_block = 12237857397564741460;
                                    } else {
                                        current_block = 15904375183555213903;
                                    }
                                } else {
                                    current_block = 15904375183555213903;
                                }
                            } else {
                                current_block = 15904375183555213903;
                            }
                            match current_block {
                                12237857397564741460 => {}
                                _ => {
                                    if !(*(*attr).ns).prefix.is_null()
                                        && strcmp(
                                            (*(*attr).ns).prefix as *const ::core::ffi::c_char,
                                            b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                                        ) == 0 as ::core::ffi::c_int
                                    {
                                        candidate_prefix = b"xmlns\0" as *const u8
                                            as *const ::core::ffi::c_char as *mut xmlChar;
                                    }
                                    if require_well_formed {
                                        if (dom_xml_check_xmlns_attribute_requirements(
                                            attr as *const xmlAttr,
                                            candidate_prefix,
                                        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                            as ::core::ffi::c_long != 0
                                        {
                                            current_block = 4540680201270246145;
                                            break;
                                        }
                                        current_block = 14220266465818359136;
                                    } else {
                                        current_block = 14220266465818359136;
                                    }
                                }
                            }
                        }
                    }
                }
            } else if php_zend_type_core::ptr_is_absent(candidate_prefix.is_null()) {
                if (*(*attr).ns).prefix.is_null()
                    || dom_xml_local_prefix_map_contains(
                        local_prefixes_map,
                        (*(*attr).ns).prefix,
                        strlen((*(*attr).ns).prefix as *const ::core::ffi::c_char),
                    ) as ::core::ffi::c_int != 0
                {
                    candidate_prefix = dom_xml_generate_a_prefix(
                        map,
                        local_prefixes_map,
                        attribute_namespace,
                        strlen(attribute_namespace as *const ::core::ffi::c_char),
                        prefix_index,
                    );
                } else {
                    candidate_prefix = (*(*attr).ns).prefix;
                    dom_xml_ns_prefix_map_add(
                        map,
                        candidate_prefix,
                        false_0 != 0,
                        attribute_namespace,
                        strlen(attribute_namespace as *const ::core::ffi::c_char),
                    );
                    dom_xml_local_prefix_map_add(
                        local_prefixes_map,
                        candidate_prefix,
                        strlen(candidate_prefix as *const ::core::ffi::c_char),
                        attribute_namespace,
                    );
                }
                if (xmlOutputBufferWrite(
                    out,
                    strlen(b" xmlns:\0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b" xmlns:\0" as *const u8 as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    current_block = 4540680201270246145;
                    break;
                }
                if (xmlOutputBufferWriteString(
                    out,
                    candidate_prefix as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    current_block = 4540680201270246145;
                    break;
                }
                if (xmlOutputBufferWrite(
                    out,
                    strlen(b"=\"\0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b"=\"\0" as *const u8 as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    current_block = 4540680201270246145;
                    break;
                }
                if (dom_xml_common_text_serialization(
                    out,
                    attribute_namespace as *const ::core::ffi::c_char,
                    1 as ::core::ffi::c_int != 0,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    current_block = 4540680201270246145;
                    break;
                }
                if (xmlOutputBufferWrite(
                    out,
                    strlen(b"\"\0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b"\"\0" as *const u8 as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    current_block = 4540680201270246145;
                    break;
                }
                current_block = 14220266465818359136;
            } else {
                current_block = 14220266465818359136;
            }
        } else {
            current_block = 14220266465818359136;
        }
        match current_block {
            14220266465818359136 => {
                if (xmlOutputBufferWrite(
                    out,
                    strlen(b" \0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b" \0" as *const u8 as *const ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    current_block = 4540680201270246145;
                    break;
                }
                if php_zend_type_core::ptr_is_present(candidate_prefix.is_null()) {
                    if (xmlOutputBufferWriteString(
                        out,
                        candidate_prefix as *const ::core::ffi::c_char,
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 4540680201270246145;
                        break;
                    }
                    if (xmlOutputBufferWrite(
                        out,
                        strlen(b":\0" as *const u8 as *const ::core::ffi::c_char)
                            as ::core::ffi::c_int,
                        b":\0" as *const u8 as *const ::core::ffi::c_char,
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 4540680201270246145;
                        break;
                    }
                }
                if require_well_formed {
                    if xmlValidateNCName((*attr).name, 0 as ::core::ffi::c_int)
                        != 0 as ::core::ffi::c_int
                        || strcmp(
                            (*attr).name as *const ::core::ffi::c_char,
                            b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                            && dom_xml_attribute_namespace(attr as *const xmlAttr)
                                .is_null()
                    {
                        current_block = 4540680201270246145;
                        break;
                    }
                }
                if (dom_xml_serialize_attribute_node_value(out, attr)
                    < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    current_block = 4540680201270246145;
                    break;
                }
            }
            _ => {}
        }
        attr = (*attr).next as xmlAttrPtr;
    }
    match current_block {
        4540680201270246145 => {
            zend_hash_destroy(&raw mut localname_set);
            return -(1 as ::core::ffi::c_int);
        }
        _ => {
            zend_hash_destroy(&raw mut localname_set);
            return 0 as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn dom_xml_should_format_element(mut element: xmlNodePtr) -> bool {
    let mut child: xmlNodePtr = (*element).children as xmlNodePtr;
    loop {
        if (*child).type_0 as ::core::ffi::c_uint
            == XML_TEXT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*child).type_0 as ::core::ffi::c_uint
                == XML_ENTITY_REF_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*child).type_0 as ::core::ffi::c_uint
                == XML_CDATA_SECTION_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return false_0 != 0;
        }
        child = (*child).next as xmlNodePtr;
        if php_zend_type_core::ptr_is_absent(child.is_null()) {
            break;
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn dom_xml_output_indents(
    mut out: xmlOutputBufferPtr,
    mut indent: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if (xmlOutputBufferWrite(
        out,
        strlen(b"\n\0" as *const u8 as *const ::core::ffi::c_char) as ::core::ffi::c_int,
        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < indent {
        if (xmlOutputBufferWrite(
            out,
            strlen(b"  \0" as *const u8 as *const ::core::ffi::c_char)
                as ::core::ffi::c_int,
            b"  \0" as *const u8 as *const ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn dom_xml_serialize_element_node(
    mut ctx: *mut dom_xml_serialize_ctx,
    mut namespace: *const xmlChar,
    mut namespace_prefix_map: *mut dom_xml_ns_prefix_map,
    mut element: xmlNodePtr,
    mut prefix_index: *mut ::core::ffi::c_uint,
    mut indent: ::core::ffi::c_int,
    mut require_well_formed: bool,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    if require_well_formed {
        if xmlValidateNCName((*element).name, 0 as ::core::ffi::c_int)
            != 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    let mut should_format: bool = indent >= 0 as ::core::ffi::c_int
        && php_zend_type_core::ptr_is_present((*element).children.is_null())
        && php_zend_type_core::value_is_nonzero(dom_xml_should_format_element(element) as ::core::ffi::c_int);
    if (xmlOutputBufferWrite(
        (*ctx).out,
        strlen(b"<\0" as *const u8 as *const ::core::ffi::c_char) as ::core::ffi::c_int,
        b"<\0" as *const u8 as *const ::core::ffi::c_char,
    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut qualified_name: dom_qname_pair = dom_qname_pair {
        prefix: ::core::ptr::null::<xmlChar>(),
        name: ::core::ptr::null::<xmlChar>(),
    };
    let mut skip_end_tag: bool = false_0 != 0;
    let mut ignore_namespace_definition_attribute: bool = false_0 != 0;
    let mut map: dom_xml_ns_prefix_map = dom_xml_ns_prefix_map {
        ht: ::core::ptr::null_mut::<HashTable>(),
    };
    dom_xml_ns_prefix_map_copy(&raw mut map, namespace_prefix_map);
    let mut local_prefixes_map: dom_xml_local_prefix_map = dom_xml_local_prefix_map {
        ht: _zend_array {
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
    };
    dom_xml_local_prefix_map_ctor(&raw mut local_prefixes_map);
    let mut local_default_namespace: *const xmlChar = dom_recording_the_namespace_information(
        &raw mut map,
        &raw mut local_prefixes_map,
        element,
    );
    let mut inherited_ns: *const xmlChar = namespace;
    let ns: *const xmlChar = if php_zend_type_core::ptr_is_absent((*element).ns.is_null()) {
        ::core::ptr::null::<xmlChar>()
    } else {
        (*(*element).ns).href
    };
    if dom_xml_str_equals_treat_nulls_as_nulls(inherited_ns, ns) {
        if php_zend_type_core::ptr_is_present(local_default_namespace.is_null()) {
            ignore_namespace_definition_attribute = true_0 != 0;
        }
        if php_dom_ns_is_fast(element as *const xmlNode, php_dom_ns_is_xml_magic_token) {
            qualified_name.prefix = b"xml\0" as *const u8 as *const ::core::ffi::c_char
                as *mut xmlChar;
            qualified_name.name = (*element).name;
        } else {
            qualified_name.name = (*element).name;
        }
        if (dom_xml_output_qname((*ctx).out, &raw mut qualified_name)
            < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            current_block = 6804055127596479137;
        } else {
            current_block = 6712462580143783635;
        }
    } else {
        let mut prefix: *const xmlChar = if php_zend_type_core::ptr_is_absent((*element).ns.is_null()) {
            ::core::ptr::null::<xmlChar>()
        } else {
            (*(*element).ns).prefix
        };
        let mut candidate_prefix: *const xmlChar = ::core::ptr::null::<xmlChar>();
        if php_zend_type_core::ptr_is_absent(prefix.is_null())
            && dom_xml_str_equals_treat_nulls_as_empty(ns, local_default_namespace)
                as ::core::ffi::c_int != 0
        {
            candidate_prefix = ::core::ptr::null::<xmlChar>();
        } else {
            let mut ns_length: size_t = if php_zend_type_core::ptr_is_absent(ns.is_null()) {
                0 as size_t
            } else {
                strlen(ns as *const ::core::ffi::c_char)
            };
            candidate_prefix = dom_retrieve_a_preferred_prefix_string(
                &raw mut map,
                &raw mut local_prefixes_map,
                prefix,
                ns,
                ns_length,
            );
        }
        if php_zend_type_core::ptr_is_present(prefix.is_null())
            && strcmp(
                prefix as *const ::core::ffi::c_char,
                b"xmlns\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
        {
            if require_well_formed {
                current_block = 6804055127596479137;
            } else {
                candidate_prefix = prefix;
                current_block = 3275366147856559585;
            }
        } else {
            current_block = 3275366147856559585;
        }
        match current_block {
            6804055127596479137 => {}
            _ => {
                if php_zend_type_core::ptr_is_present(candidate_prefix.is_null()) {
                    qualified_name.prefix = candidate_prefix;
                    qualified_name.name = (*element).name;
                    if php_zend_type_core::ptr_is_present(local_default_namespace.is_null())
                        && strcmp(
                            local_default_namespace as *const ::core::ffi::c_char,
                            DOM_XML_NS_URI.as_ptr(),
                        ) != 0 as ::core::ffi::c_int
                    {
                        if *local_default_namespace as ::core::ffi::c_int == '\0' as i32
                        {
                            inherited_ns = ::core::ptr::null::<xmlChar>();
                        } else {
                            inherited_ns = local_default_namespace;
                        }
                    }
                    if (dom_xml_output_qname((*ctx).out, &raw mut qualified_name)
                        < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else {
                        current_block = 6712462580143783635;
                    }
                } else if php_zend_type_core::ptr_is_present(prefix.is_null()) {
                    let mut ns_length_0: size_t = if php_zend_type_core::ptr_is_absent(ns.is_null()) {
                        0 as size_t
                    } else {
                        strlen(ns as *const ::core::ffi::c_char)
                    };
                    let mut prefix_length: size_t = strlen(
                        prefix as *const ::core::ffi::c_char,
                    );
                    if dom_xml_local_prefix_map_contains(
                        &raw mut local_prefixes_map,
                        prefix,
                        prefix_length,
                    ) {
                        prefix = dom_xml_generate_a_prefix(
                            &raw mut map,
                            &raw mut local_prefixes_map,
                            ns,
                            ns_length_0,
                            prefix_index,
                        );
                    } else {
                        dom_xml_ns_prefix_map_add(
                            &raw mut map,
                            prefix,
                            false_0 != 0,
                            ns,
                            ns_length_0,
                        );
                        dom_xml_local_prefix_map_add(
                            &raw mut local_prefixes_map,
                            prefix,
                            prefix_length,
                            ns,
                        );
                    }
                    qualified_name.prefix = prefix;
                    qualified_name.name = (*element).name;
                    if (dom_xml_output_qname((*ctx).out, &raw mut qualified_name)
                        < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else if (xmlOutputBufferWrite(
                        (*ctx).out,
                        strlen(b" xmlns:\0" as *const u8 as *const ::core::ffi::c_char)
                            as ::core::ffi::c_int,
                        b" xmlns:\0" as *const u8 as *const ::core::ffi::c_char,
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else if (xmlOutputBufferWriteString(
                        (*ctx).out,
                        prefix as *const ::core::ffi::c_char,
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else if (xmlOutputBufferWrite(
                        (*ctx).out,
                        strlen(b"=\"\0" as *const u8 as *const ::core::ffi::c_char)
                            as ::core::ffi::c_int,
                        b"=\"\0" as *const u8 as *const ::core::ffi::c_char,
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else if (dom_xml_common_text_serialization(
                        (*ctx).out,
                        ns as *const ::core::ffi::c_char,
                        1 as ::core::ffi::c_int != 0,
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else if (xmlOutputBufferWrite(
                        (*ctx).out,
                        strlen(b"\"\0" as *const u8 as *const ::core::ffi::c_char)
                            as ::core::ffi::c_int,
                        b"\"\0" as *const u8 as *const ::core::ffi::c_char,
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else {
                        if php_zend_type_core::ptr_is_present(local_default_namespace.is_null()) {
                            if *local_default_namespace as ::core::ffi::c_int
                                == '\0' as i32
                            {
                                inherited_ns = ::core::ptr::null::<xmlChar>();
                            } else {
                                inherited_ns = local_default_namespace;
                            }
                        }
                        current_block = 6712462580143783635;
                    }
                } else if php_zend_type_core::ptr_is_absent(local_default_namespace.is_null())
                    || !dom_xml_str_equals_treat_nulls_as_empty(
                        local_default_namespace,
                        ns,
                    )
                {
                    ignore_namespace_definition_attribute = true_0 != 0;
                    qualified_name.name = (*element).name;
                    inherited_ns = ns;
                    if (dom_xml_output_qname((*ctx).out, &raw mut qualified_name)
                        < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else if (xmlOutputBufferWrite(
                        (*ctx).out,
                        strlen(b" xmlns=\"\0" as *const u8 as *const ::core::ffi::c_char)
                            as ::core::ffi::c_int,
                        b" xmlns=\"\0" as *const u8 as *const ::core::ffi::c_char,
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else if (dom_xml_common_text_serialization(
                        (*ctx).out,
                        ns as *const ::core::ffi::c_char,
                        1 as ::core::ffi::c_int != 0,
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else if (xmlOutputBufferWrite(
                        (*ctx).out,
                        strlen(b"\"\0" as *const u8 as *const ::core::ffi::c_char)
                            as ::core::ffi::c_int,
                        b"\"\0" as *const u8 as *const ::core::ffi::c_char,
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else {
                        current_block = 6712462580143783635;
                    }
                } else {
                    qualified_name.name = (*element).name;
                    inherited_ns = ns;
                    if (dom_xml_output_qname((*ctx).out, &raw mut qualified_name)
                        < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else {
                        current_block = 6712462580143783635;
                    }
                }
            }
        }
    }
    match current_block {
        6712462580143783635 => {
            if !((dom_xml_serialize_attributes(
                (*ctx).out,
                element,
                &raw mut map,
                &raw mut local_prefixes_map,
                prefix_index,
                ignore_namespace_definition_attribute,
                require_well_formed,
            ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                if php_zend_type_core::ptr_is_absent((*element).children.is_null()) {
                    let mut saveNoEmptyTags: ::core::ffi::c_int = *__xmlSaveNoEmptyTags();
                    if php_zend_type_core::value_is_nonzero(saveNoEmptyTags) {
                        current_block = 14612007084265645573;
                    } else if php_dom_ns_is_fast(
                        element as *const xmlNode,
                        php_dom_ns_is_html_magic_token,
                    ) {
                        let mut name_length: size_t = strlen(
                            (*element).name as *const ::core::ffi::c_char,
                        );
                        if dom_local_name_compare_ex(
                            element as *const xmlNode,
                            b"area\0" as *const u8 as *const ::core::ffi::c_char,
                            strlen(b"area\0" as *const u8 as *const ::core::ffi::c_char),
                            name_length,
                        ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"base\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"base\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"basefont\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"basefont\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"bgsound\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"bgsound\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"br\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(b"br\0" as *const u8 as *const ::core::ffi::c_char),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"col\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(b"col\0" as *const u8 as *const ::core::ffi::c_char),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"embed\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"embed\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"frame\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"frame\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"hr\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(b"hr\0" as *const u8 as *const ::core::ffi::c_char),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"img\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(b"img\0" as *const u8 as *const ::core::ffi::c_char),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"input\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"input\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"keygen\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"keygen\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"link\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"link\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"menuitem\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"menuitem\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"meta\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"meta\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"param\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"param\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"source\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"source\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"track\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(
                                    b"track\0" as *const u8 as *const ::core::ffi::c_char,
                                ),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                            || dom_local_name_compare_ex(
                                element as *const xmlNode,
                                b"wbr\0" as *const u8 as *const ::core::ffi::c_char,
                                strlen(b"wbr\0" as *const u8 as *const ::core::ffi::c_char),
                                name_length,
                            ) as ::core::ffi::c_int != 0
                        {
                            if (xmlOutputBufferWrite(
                                (*ctx).out,
                                strlen(b" /\0" as *const u8 as *const ::core::ffi::c_char)
                                    as ::core::ffi::c_int,
                                b" /\0" as *const u8 as *const ::core::ffi::c_char,
                            ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block = 6804055127596479137;
                            } else {
                                skip_end_tag = true_0 != 0;
                                current_block = 14612007084265645573;
                            }
                        } else {
                            current_block = 14612007084265645573;
                        }
                    } else if (xmlOutputBufferWrite(
                        (*ctx).out,
                        strlen(b"/\0" as *const u8 as *const ::core::ffi::c_char)
                            as ::core::ffi::c_int,
                        b"/\0" as *const u8 as *const ::core::ffi::c_char,
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        current_block = 6804055127596479137;
                    } else {
                        skip_end_tag = true_0 != 0;
                        current_block = 14612007084265645573;
                    }
                } else {
                    current_block = 14612007084265645573;
                }
                match current_block {
                    6804055127596479137 => {}
                    _ => {
                        if !((xmlOutputBufferWrite(
                            (*ctx).out,
                            strlen(b">\0" as *const u8 as *const ::core::ffi::c_char)
                                as ::core::ffi::c_int,
                            b">\0" as *const u8 as *const ::core::ffi::c_char,
                        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            if !skip_end_tag {
                                if should_format {
                                    indent += 1;
                                } else {
                                    indent = -(1 as ::core::ffi::c_int);
                                }
                                let mut child: xmlNodePtr = ::core::ptr::null_mut::<
                                    xmlNode,
                                >();
                                if php_dom_ns_is_fast(
                                    element as *const xmlNode,
                                    php_dom_ns_is_html_magic_token,
                                ) as ::core::ffi::c_int != 0
                                    && xmlStrEqual(
                                        (*element).name,
                                        b"template\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut xmlChar,
                                    ) != 0
                                {
                                    if php_zend_type_core::ptr_is_present((*ctx).private_data.is_null()) {
                                        child = php_dom_retrieve_templated_content(
                                            (*ctx).private_data,
                                            element as *const xmlNode,
                                        );
                                    }
                                } else {
                                    child = (*element).children as xmlNodePtr;
                                }
                                loop {
                                    if php_zend_type_core::ptr_is_absent(child.is_null()) {
                                        current_block = 5431927413890720344;
                                        break;
                                    }
                                    if should_format {
                                        if (dom_xml_output_indents((*ctx).out, indent)
                                            < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                            as ::core::ffi::c_long != 0
                                        {
                                            current_block = 6804055127596479137;
                                            break;
                                        }
                                    }
                                    if (dom_xml_serialization_algorithm(
                                        ctx,
                                        &raw mut map,
                                        child,
                                        inherited_ns,
                                        prefix_index,
                                        indent,
                                        require_well_formed,
                                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block = 6804055127596479137;
                                        break;
                                    }
                                    child = (*child).next as xmlNodePtr;
                                }
                                match current_block {
                                    6804055127596479137 => {}
                                    _ => {
                                        if should_format {
                                            indent -= 1;
                                            if (dom_xml_output_indents((*ctx).out, indent)
                                                < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block = 6804055127596479137;
                                            } else {
                                                current_block = 11227437541145425351;
                                            }
                                        } else {
                                            current_block = 11227437541145425351;
                                        }
                                        match current_block {
                                            6804055127596479137 => {}
                                            _ => {
                                                if (xmlOutputBufferWrite(
                                                    (*ctx).out,
                                                    strlen(b"</\0" as *const u8 as *const ::core::ffi::c_char)
                                                        as ::core::ffi::c_int,
                                                    b"</\0" as *const u8 as *const ::core::ffi::c_char,
                                                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    current_block = 6804055127596479137;
                                                } else if (dom_xml_output_qname(
                                                    (*ctx).out,
                                                    &raw mut qualified_name,
                                                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    current_block = 6804055127596479137;
                                                } else if (xmlOutputBufferWrite(
                                                    (*ctx).out,
                                                    strlen(b">\0" as *const u8 as *const ::core::ffi::c_char)
                                                        as ::core::ffi::c_int,
                                                    b">\0" as *const u8 as *const ::core::ffi::c_char,
                                                ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    current_block = 6804055127596479137;
                                                } else {
                                                    current_block = 11735322225073324345;
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 11735322225073324345;
                            }
                            match current_block {
                                6804055127596479137 => {}
                                _ => {
                                    dom_xml_ns_prefix_map_dtor(&raw mut map);
                                    dom_xml_local_prefix_map_dtor(&raw mut local_prefixes_map);
                                    return 0 as ::core::ffi::c_int;
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    dom_xml_ns_prefix_map_dtor(&raw mut map);
    dom_xml_local_prefix_map_dtor(&raw mut local_prefixes_map);
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn dom_xml_serializing_a_document_fragment_node(
    mut ctx: *mut dom_xml_serialize_ctx,
    mut namespace_prefix_map: *mut dom_xml_ns_prefix_map,
    mut node: xmlNodePtr,
    mut namespace: *const xmlChar,
    mut prefix_index: *mut ::core::ffi::c_uint,
    mut indent: ::core::ffi::c_int,
    mut require_well_formed: bool,
) -> ::core::ffi::c_int {
    let mut child: xmlNodePtr = (*node).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(child.is_null()) {
        if (dom_xml_serialization_algorithm(
            ctx,
            namespace_prefix_map,
            child,
            namespace,
            prefix_index,
            indent,
            require_well_formed,
        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        child = (*child).next as xmlNodePtr;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn dom_xml_serializing_a_document_node(
    mut ctx: *mut dom_xml_serialize_ctx,
    mut namespace_prefix_map: *mut dom_xml_ns_prefix_map,
    mut node: xmlNodePtr,
    mut namespace: *const xmlChar,
    mut prefix_index: *mut ::core::ffi::c_uint,
    mut indent: ::core::ffi::c_int,
    mut require_well_formed: bool,
) -> ::core::ffi::c_int {
    if (xmlOutputBufferFlush((*ctx).out) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut declaration_doc: xmlDoc = *(node as xmlDocPtr);
    declaration_doc.last = ::core::ptr::null_mut::<_xmlNode>();
    declaration_doc.children = declaration_doc.last;
    if (xmlSaveDoc((*ctx).ctxt, &raw mut declaration_doc) < 0 as ::core::ffi::c_long)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if (xmlSaveFlush((*ctx).ctxt) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut child: xmlNodePtr = (*node).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(child.is_null()) {
        if (dom_xml_serialization_algorithm(
            ctx,
            namespace_prefix_map,
            child,
            namespace,
            prefix_index,
            indent,
            require_well_formed,
        ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        child = (*child).next as xmlNodePtr;
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn dom_xml_serialize_check_stack_limit() -> bool {
    return zend_call_stack_overflowed(executor_globals.stack_limit);
}
unsafe extern "C" fn dom_xml_serialization_algorithm(
    mut ctx: *mut dom_xml_serialize_ctx,
    mut namespace_prefix_map: *mut dom_xml_ns_prefix_map,
    mut node: xmlNodePtr,
    mut namespace: *const xmlChar,
    mut prefix_index: *mut ::core::ffi::c_uint,
    mut indent: ::core::ffi::c_int,
    mut require_well_formed: bool,
) -> ::core::ffi::c_int {
    if dom_xml_serialize_check_stack_limit() as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Maximum call stack size reached. Infinite recursion?\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    match (*node).type_0 as ::core::ffi::c_uint {
        1 => {
            return dom_xml_serialize_element_node(
                ctx,
                namespace,
                namespace_prefix_map,
                node,
                prefix_index,
                indent,
                require_well_formed,
            );
        }
        11 => {
            return dom_xml_serializing_a_document_fragment_node(
                ctx,
                namespace_prefix_map,
                node,
                namespace,
                prefix_index,
                indent,
                require_well_formed,
            );
        }
        13 | 9 => {
            return dom_xml_serializing_a_document_node(
                ctx,
                namespace_prefix_map,
                node,
                namespace,
                prefix_index,
                indent,
                require_well_formed,
            );
        }
        3 => return dom_xml_serialize_text_node((*ctx).out, node, require_well_formed),
        8 => return dom_xml_serialize_comment_node((*ctx).out, node, require_well_formed),
        7 => {
            return dom_xml_serialize_processing_instruction(
                (*ctx).out,
                node,
                require_well_formed,
            );
        }
        4 => return dom_xml_serialize_cdata_section_node((*ctx).out, node),
        2 => return dom_xml_serialize_attribute_node((*ctx).out, node),
        _ => {
            if (xmlOutputBufferFlush((*ctx).out) < 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            if (xmlSaveTree((*ctx).ctxt, node) < 0 as ::core::ffi::c_long)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            if (xmlSaveFlush((*ctx).ctxt) < 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return -(1 as ::core::ffi::c_int);
            }
            if (*node).type_0 as ::core::ffi::c_uint
                == XML_DTD_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                return xmlOutputBufferWrite(
                    (*ctx).out,
                    strlen(b"\n\0" as *const u8 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return 0 as ::core::ffi::c_int;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn dom_xml_serialize(
    mut ctxt: xmlSaveCtxtPtr,
    mut out: xmlOutputBufferPtr,
    mut node: xmlNodePtr,
    mut format: bool,
    mut require_well_formed: bool,
    mut private_data: *mut php_dom_private_data,
) -> ::core::ffi::c_int {
    let mut namespace: *const xmlChar = ::core::ptr::null::<xmlChar>();
    let mut namespace_prefix_map: dom_xml_ns_prefix_map = dom_xml_ns_prefix_map {
        ht: ::core::ptr::null_mut::<HashTable>(),
    };
    dom_xml_ns_prefix_map_ctor(&raw mut namespace_prefix_map);
    dom_xml_ns_prefix_map_add(
        &raw mut namespace_prefix_map,
        b"xml\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        false_0 != 0,
        DOM_XML_NS_URI.as_ptr() as *mut xmlChar,
        strlen(DOM_XML_NS_URI.as_ptr()),
    );
    let mut prefix_index: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
    let mut ctx: dom_xml_serialize_ctx = dom_xml_serialize_ctx {
        ctxt: ::core::ptr::null_mut::<xmlSaveCtxt>(),
        out: ::core::ptr::null_mut::<xmlOutputBuffer>(),
        private_data: ::core::ptr::null_mut::<php_dom_private_data>(),
    };
    ctx.out = out;
    ctx.ctxt = ctxt;
    ctx.private_data = private_data;
    let mut indent: ::core::ffi::c_int = if php_zend_type_core::value_is_nonzero(format as ::core::ffi::c_int) {
        0 as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    };
    let mut result: ::core::ffi::c_int = dom_xml_serialization_algorithm(
        &raw mut ctx,
        &raw mut namespace_prefix_map,
        node,
        namespace,
        &raw mut prefix_index,
        indent,
        require_well_formed,
    );
    dom_xml_ns_prefix_map_dtor(&raw mut namespace_prefix_map);
    return result;
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
