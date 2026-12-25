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
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_std_get_gc(
        object: *mut zend_object,
        table: *mut *mut zval,
        n: *mut ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn zend_is_callable_ex(
        callable: *mut zval,
        object: *mut zend_object,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
        fcc: *mut zend_fcall_info_cache,
        error: *mut *mut ::core::ffi::c_char,
    ) -> bool;
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static zend_empty_array: HashTable;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_real_init_packed(ht: *mut HashTable);
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_add_new(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert_new(
        ht: *mut HashTable,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer;
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn zend_objects_store_del(object: *mut zend_object);
    fn php_dom_create_fake_namespace_decl(
        nodep: xmlNodePtr,
        original: xmlNsPtr,
        return_value: *mut zval,
        parent_intern: *mut dom_object,
    ) -> xmlNodePtr;
    fn xmlValidateNCName(
        value: *const xmlChar,
        space: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut xmlFree: xmlFreeFunc;
    fn xmlXPathFreeObject(obj: xmlXPathObjectPtr);
    fn xmlXPathCastToString(val: xmlXPathObjectPtr) -> *mut xmlChar;
    fn valuePop(ctxt: xmlXPathParserContextPtr) -> xmlXPathObjectPtr;
    fn valuePush(
        ctxt: xmlXPathParserContextPtr,
        value: xmlXPathObjectPtr,
    ) -> ::core::ffi::c_int;
    fn xmlXPathNewString(val: *const xmlChar) -> xmlXPathObjectPtr;
    fn xmlXPathNewBoolean(val: ::core::ffi::c_int) -> xmlXPathObjectPtr;
    fn xmlXPathNewNodeSet(val: xmlNodePtr) -> xmlXPathObjectPtr;
    static mut dom_node_class_entry: *mut zend_class_entry;
    fn php_dom_create_object(
        obj: xmlNodePtr,
        return_value: *mut zval,
        domobj: *mut dom_object,
    ) -> bool;
    fn dom_object_get_node(obj: *mut dom_object) -> xmlNodePtr;
    static mut dom_modern_node_class_entry: *mut zend_class_entry;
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
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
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
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_add_new_ptr(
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
    zv = zend_hash_add_new(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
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
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return (*op).value.str_0 as *mut zend_string;
    } else {
        *tmp = zval_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if php_zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut ret: *mut zend_string = (*op).value.str_0 as *mut zend_string;
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return ret;
    } else {
        *tmp = zval_try_get_string_func(op);
        return *tmp;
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
#[inline(always)]
unsafe extern "C" fn php_dom_follow_spec_node(mut node: *const xmlNode) -> bool {
    let mut _private: *mut php_libxml_node_ptr = (*node)._private
        as *mut php_libxml_node_ptr;
    if php_zend_type_core::ptr_is_present(_private.is_null()) {
        let mut object_private: *mut php_libxml_node_object = (*_private)._private
            as *mut php_libxml_node_object;
        if php_zend_type_core::ptr_is_present((*object_private).document.is_null()) {
            return php_dom_follow_spec_doc_ref((*object_private).document);
        }
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn php_dom_obj_from_obj(mut obj: *mut zend_object) -> *mut dom_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut dom_object;
}
#[inline(always)]
unsafe extern "C" fn php_dom_follow_spec_doc_ref(
    mut document: *const php_libxml_ref_obj,
) -> bool {
    return php_zend_type_core::ptr_is_present(document.is_null())
        && (*document).class_type() as ::core::ffi::c_int
            == PHP_LIBXML_CLASS_MODERN as ::core::ffi::c_int;
}
unsafe extern "C" fn xpath_callbacks_entry_dtor(mut zv: *mut zval) {
    let mut fcc: *mut zend_fcall_info_cache = (*zv).value.ptr
        as *mut zend_fcall_info_cache;
    zend_fcc_dtor(fcc);
    _efree(fcc as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callback_ns_ctor(
    mut ns: *mut php_dom_xpath_callback_ns,
) {
    _zend_hash_init(
        &raw mut (*ns).functions,
        0 as uint32_t,
        Some(xpath_callbacks_entry_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    (*ns).mode = PHP_DOM_REG_FUNC_MODE_NONE;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callback_ns_dtor(
    mut ns: *mut php_dom_xpath_callback_ns,
) {
    zend_hash_destroy(&raw mut (*ns).functions);
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callbacks_ctor(
    mut registry: *mut php_dom_xpath_callbacks,
) {
    (*registry).php_ns = ::core::ptr::null_mut::<php_dom_xpath_callback_ns>();
    (*registry).namespaces = ::core::ptr::null_mut::<HashTable>();
    (*registry).node_list = ::core::ptr::null_mut::<HashTable>();
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callbacks_clean_node_list(
    mut registry: *mut php_dom_xpath_callbacks,
) {
    if php_zend_type_core::ptr_is_present((*registry).node_list.is_null()) {
        zend_hash_destroy((*registry).node_list);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072((*registry).node_list as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    (*registry).node_list as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    (*registry).node_list as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree((*registry).node_list as *mut ::core::ffi::c_void);
        }
        (*registry).node_list = ::core::ptr::null_mut::<HashTable>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callbacks_clean_argument_stack(
    mut ctxt: xmlXPathParserContextPtr,
    mut num_args: uint32_t,
) {
    let mut i: uint32_t = 0 as uint32_t;
    while i < num_args {
        let mut obj: xmlXPathObjectPtr = valuePop(ctxt);
        xmlXPathFreeObject(obj);
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callbacks_dtor(
    mut registry: *mut php_dom_xpath_callbacks,
) {
    if php_zend_type_core::ptr_is_present((*registry).php_ns.is_null()) {
        let mut php_ns: *mut php_dom_xpath_callback_ns = (*registry).php_ns;
        (*registry).php_ns = ::core::ptr::null_mut::<php_dom_xpath_callback_ns>();
        php_dom_xpath_callback_ns_dtor(php_ns);
        _efree(php_ns as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*registry).namespaces.is_null()) {
        let mut namespaces: *mut HashTable = (*registry).namespaces;
        (*registry).namespaces = ::core::ptr::null_mut::<HashTable>();
        let mut ns: *mut php_dom_xpath_callback_ns = ::core::ptr::null_mut::<
            php_dom_xpath_callback_ns,
        >();
        let mut __ht: *const HashTable = namespaces;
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
                ns = (*_z).value.ptr as *mut php_dom_xpath_callback_ns;
                php_dom_xpath_callback_ns_dtor(ns);
                _efree(ns as *mut ::core::ffi::c_void);
            }
            _p = _p.offset(1);
        }
        zend_hash_destroy(namespaces);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072(namespaces as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    namespaces as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    namespaces as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree(namespaces as *mut ::core::ffi::c_void);
        }
    }
    php_dom_xpath_callbacks_clean_node_list(registry);
}
unsafe extern "C" fn php_dom_xpath_callback_ns_get_gc(
    mut ns: *mut php_dom_xpath_callback_ns,
    mut gc_buffer: *mut zend_get_gc_buffer,
) {
    let mut entry: *mut zend_fcall_info_cache = ::core::ptr::null_mut::<
        zend_fcall_info_cache,
    >();
    let mut __ht: *const HashTable = &raw mut (*ns).functions;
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
            entry = (*_z).value.ptr as *mut zend_fcall_info_cache;
            zend_get_gc_buffer_add_fcc(gc_buffer, entry);
        }
        _p = _p.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callbacks_get_gc(
    mut registry: *mut php_dom_xpath_callbacks,
    mut gc_buffer: *mut zend_get_gc_buffer,
) {
    if php_zend_type_core::ptr_is_present((*registry).php_ns.is_null()) {
        php_dom_xpath_callback_ns_get_gc((*registry).php_ns, gc_buffer);
    }
    if php_zend_type_core::ptr_is_present((*registry).namespaces.is_null()) {
        let mut ns: *mut php_dom_xpath_callback_ns = ::core::ptr::null_mut::<
            php_dom_xpath_callback_ns,
        >();
        let mut __ht: *const HashTable = (*registry).namespaces;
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
                ns = (*_z).value.ptr as *mut php_dom_xpath_callback_ns;
                php_dom_xpath_callback_ns_get_gc(ns, gc_buffer);
            }
            _p = _p.offset(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callbacks_get_gc_for_whole_object(
    mut registry: *mut php_dom_xpath_callbacks,
    mut object: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    if php_zend_type_core::ptr_is_present((*registry).php_ns.is_null()) || php_zend_type_core::ptr_is_present((*registry).namespaces.is_null()) {
        let mut gc_buffer: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
        php_dom_xpath_callbacks_get_gc(registry, gc_buffer);
        zend_get_gc_buffer_use(gc_buffer, table as *mut *mut zval, n);
        if php_zend_type_core::ptr_is_absent((*object).properties.is_null())
            && (*(*object).ce).default_properties_count == 0 as ::core::ffi::c_int
        {
            return ::core::ptr::null_mut::<HashTable>()
        } else {
            return zend_std_get_properties(object)
        }
    } else {
        return zend_std_get_gc(object, table as *mut *mut zval, n)
    };
}
unsafe extern "C" fn php_dom_xpath_is_callback_name_valid(
    mut name: *const zend_string,
    mut name_validation: php_dom_xpath_callback_name_validation,
) -> bool {
    if php_zend_type_core::value_is_zero((*name).len) {
        return false_0 != 0;
    }
    if name_validation as ::core::ffi::c_uint
        == PHP_DOM_XPATH_CALLBACK_NAME_VALIDATE_NULLS as ::core::ffi::c_int
            as ::core::ffi::c_uint
        || name_validation as ::core::ffi::c_uint
            == PHP_DOM_XPATH_CALLBACK_NAME_VALIDATE_NCNAME as ::core::ffi::c_int
                as ::core::ffi::c_uint
    {
        if zend_str_has_nul_byte(name) {
            return false_0 != 0;
        }
    }
    if name_validation as ::core::ffi::c_uint
        == PHP_DOM_XPATH_CALLBACK_NAME_VALIDATE_NCNAME as ::core::ffi::c_int
            as ::core::ffi::c_uint
    {
        if xmlValidateNCName(
            &raw const (*name).val as *const ::core::ffi::c_char as *mut xmlChar,
            0 as ::core::ffi::c_int,
        ) != 0 as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
unsafe extern "C" fn php_dom_xpath_is_callback_name_valid_and_throw(
    mut name: *const zend_string,
    mut name_validation: php_dom_xpath_callback_name_validation,
    mut is_array: bool,
) -> bool {
    if !php_dom_xpath_is_callback_name_valid(name, name_validation) {
        if is_array {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be an array containing valid callback names\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be a valid callback name\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callbacks_delayed_lib_registration(
    mut registry: *const php_dom_xpath_callbacks,
    mut ctxt: *mut ::core::ffi::c_void,
    mut register_func: php_dom_xpath_callbacks_register_func_ctx,
) {
    if php_zend_type_core::ptr_is_present((*registry).namespaces.is_null()) {
        let mut namespace: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut ns: *mut php_dom_xpath_callback_ns = ::core::ptr::null_mut::<
            php_dom_xpath_callback_ns,
        >();
        let mut __ht: *const HashTable = (*registry).namespaces;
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
                namespace = (*_p).key as *mut zend_string;
                ns = (*_z).value.ptr as *mut php_dom_xpath_callback_ns;
                let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                let mut __ht_0: *const HashTable = &raw mut (*ns).functions;
                let mut _p_0: *mut Bucket = (*__ht_0)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_0: *const Bucket = (*__ht_0)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_0).nNumUsed as isize);
                while _p_0 != _end_0 as *mut Bucket {
                    let mut _z_0: *mut zval = &raw mut (*_p_0).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_0 = (*_z_0).value.zv as *mut zval;
                    }
                    if !((zval_get_type(_z_0) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        name = (*_p_0).key as *mut zend_string;
                        register_func
                            .expect("non-null function pointer")(ctxt, namespace, name);
                    }
                    _p_0 = _p_0.offset(1);
                }
            }
            _p = _p.offset(1);
        }
    }
}
unsafe extern "C" fn php_dom_xpath_callback_ns_update_method_handler(
    mut ns: *mut php_dom_xpath_callback_ns,
    mut ctxt: xmlXPathContextPtr,
    mut namespace: *const zend_string,
    mut name: *mut zend_string,
    mut callable_ht: *const HashTable,
    mut name_validation: php_dom_xpath_callback_name_validation,
    mut register_func: php_dom_xpath_callbacks_register_func_ctx,
) -> zend_result {
    let mut entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut registered_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if php_zend_type_core::ptr_is_present(callable_ht.is_null()) {
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut __ht: *const HashTable = callable_ht;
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
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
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
                key = __key;
                entry = _z;
                let mut fcc: *mut zend_fcall_info_cache = (if 0 != 0 {
                    if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 8 as usize
                    {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 16 as usize
                    {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 24 as usize
                    {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 32 as usize
                    {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 40 as usize
                    {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 48 as usize
                    {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 56 as usize
                    {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 64 as usize
                    {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 80 as usize
                    {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 96 as usize
                    {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            ::core::mem::size_of::<zend_fcall_info_cache>() as size_t,
                        )
                    } else {
                        _emalloc_huge(
                            ::core::mem::size_of::<zend_fcall_info_cache>() as size_t,
                        )
                    }
                } else {
                    _emalloc(::core::mem::size_of::<zend_fcall_info_cache>() as size_t)
                }) as *mut zend_fcall_info_cache;
                let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                if !zend_is_callable_ex(
                    entry,
                    ::core::ptr::null_mut::<zend_object>(),
                    0 as uint32_t,
                    ::core::ptr::null_mut::<*mut zend_string>(),
                    fcc,
                    &raw mut error,
                ) {
                    zend_argument_type_error(
                        1 as uint32_t,
                        b"must be an array with valid callbacks as values, %s\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        error,
                    );
                    _efree(fcc as *mut ::core::ffi::c_void);
                    _efree(error as *mut ::core::ffi::c_void);
                    return FAILURE;
                }
                zend_fcc_addref(fcc);
                registered_value.value.ptr = fcc as *mut ::core::ffi::c_void;
                registered_value.u1.type_info = IS_PTR as uint32_t;
                if php_zend_type_core::ptr_is_absent(key.is_null()) {
                    let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
                    let mut str: *mut zend_string = zval_try_get_tmp_string(
                        entry as *mut zval,
                        &raw mut tmp_str,
                    );
                    if php_zend_type_core::ptr_is_present(str.is_null())
                        && php_dom_xpath_is_callback_name_valid_and_throw(
                            str,
                            name_validation,
                            true_0 != 0,
                        ) as ::core::ffi::c_int != 0
                    {
                        zend_hash_update(
                            &raw mut (*ns).functions,
                            str as *mut zend_string,
                            &raw mut registered_value,
                        );
                        if register_func.is_some() {
                            register_func
                                .expect(
                                    "non-null function pointer",
                                )(ctxt as *mut ::core::ffi::c_void, namespace, str);
                        }
                        zend_tmp_string_release(tmp_str);
                    } else {
                        zend_tmp_string_release(tmp_str);
                        zend_fcc_dtor(fcc);
                        _efree(fcc as *mut ::core::ffi::c_void);
                        return FAILURE;
                    }
                } else {
                    if !php_dom_xpath_is_callback_name_valid_and_throw(
                        key,
                        name_validation,
                        true_0 != 0,
                    ) {
                        zend_fcc_dtor(fcc);
                        _efree(fcc as *mut ::core::ffi::c_void);
                        return FAILURE;
                    }
                    zend_hash_update(
                        &raw mut (*ns).functions,
                        key as *mut zend_string,
                        &raw mut registered_value,
                    );
                    if register_func.is_some() {
                        register_func
                            .expect(
                                "non-null function pointer",
                            )(ctxt as *mut ::core::ffi::c_void, namespace, key);
                    }
                }
            }
            _count = _count.wrapping_sub(1);
        }
        (*ns).mode = PHP_DOM_REG_FUNC_MODE_SET;
    } else if php_zend_type_core::ptr_is_present(name.is_null()) {
        if !php_dom_xpath_is_callback_name_valid(name, name_validation) {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be a valid callback name\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
        let mut fcc_0: *mut zend_fcall_info_cache = (if 0 != 0 {
            if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 16 as usize
            {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 24 as usize
            {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 32 as usize
            {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 40 as usize
            {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 48 as usize
            {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 56 as usize
            {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 64 as usize
            {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 80 as usize
            {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 96 as usize
            {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<zend_fcall_info_cache>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_fcall_info_cache>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_fcall_info_cache>() as size_t)
        }) as *mut zend_fcall_info_cache;
        let mut error_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z_0: *mut zval = &raw mut tmp;
        let mut __s: *mut zend_string = name;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        if !zend_is_callable_ex(
            &raw mut tmp,
            ::core::ptr::null_mut::<zend_object>(),
            0 as uint32_t,
            ::core::ptr::null_mut::<*mut zend_string>(),
            fcc_0,
            &raw mut error_0,
        ) {
            zend_argument_type_error(
                1 as uint32_t,
                b"must be a callable, %s\0" as *const u8 as *const ::core::ffi::c_char,
                error_0,
            );
            _efree(fcc_0 as *mut ::core::ffi::c_void);
            _efree(error_0 as *mut ::core::ffi::c_void);
            return FAILURE;
        }
        zend_fcc_addref(fcc_0);
        registered_value.value.ptr = fcc_0 as *mut ::core::ffi::c_void;
        registered_value.u1.type_info = IS_PTR as uint32_t;
        zend_hash_update(
            &raw mut (*ns).functions,
            name as *mut zend_string,
            &raw mut registered_value,
        );
        if register_func.is_some() {
            register_func
                .expect(
                    "non-null function pointer",
                )(ctxt as *mut ::core::ffi::c_void, namespace, name);
        }
        (*ns).mode = PHP_DOM_REG_FUNC_MODE_SET;
    } else {
        (*ns).mode = PHP_DOM_REG_FUNC_MODE_ALL;
    }
    return SUCCESS;
}
unsafe extern "C" fn php_dom_xpath_callbacks_ensure_ns(
    mut registry: *mut php_dom_xpath_callbacks,
    mut ns: *mut zend_string,
) -> *mut php_dom_xpath_callback_ns {
    if php_zend_type_core::ptr_is_absent(ns.is_null()) {
        if php_zend_type_core::ptr_is_absent((*registry).php_ns.is_null()) {
            (*registry).php_ns = (if 0 != 0 {
                if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<php_dom_xpath_callback_ns>() as size_t,
                    )
                } else {
                    _emalloc_huge(
                        ::core::mem::size_of::<php_dom_xpath_callback_ns>() as size_t,
                    )
                }
            } else {
                _emalloc(::core::mem::size_of::<php_dom_xpath_callback_ns>() as size_t)
            }) as *mut php_dom_xpath_callback_ns;
            php_dom_xpath_callback_ns_ctor((*registry).php_ns);
        }
        return (*registry).php_ns;
    } else {
        if php_zend_type_core::ptr_is_absent((*registry).namespaces.is_null()) {
            (*registry).namespaces = if 0 != 0 {
                if 1 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
                    _zend_new_array_0()
                } else {
                    _zend_new_array(1 as uint32_t)
                }
            } else {
                _zend_new_array(1 as uint32_t)
            };
        }
        let mut namespace: *mut php_dom_xpath_callback_ns = zend_hash_find_ptr(
            (*registry).namespaces,
            ns as *mut zend_string,
        ) as *mut php_dom_xpath_callback_ns;
        if php_zend_type_core::ptr_is_absent(namespace.is_null()) {
            namespace = (if 0 != 0 {
                if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<php_dom_xpath_callback_ns>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        ::core::mem::size_of::<php_dom_xpath_callback_ns>() as size_t,
                    )
                } else {
                    _emalloc_huge(
                        ::core::mem::size_of::<php_dom_xpath_callback_ns>() as size_t,
                    )
                }
            } else {
                _emalloc(::core::mem::size_of::<php_dom_xpath_callback_ns>() as size_t)
            }) as *mut php_dom_xpath_callback_ns;
            php_dom_xpath_callback_ns_ctor(namespace);
            zend_hash_add_new_ptr(
                (*registry).namespaces,
                ns as *mut zend_string,
                namespace as *mut ::core::ffi::c_void,
            );
        }
        return namespace;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callbacks_update_method_handler(
    mut registry: *mut php_dom_xpath_callbacks,
    mut ctxt: xmlXPathContextPtr,
    mut ns: *mut zend_string,
    mut name: *mut zend_string,
    mut callable_ht: *const HashTable,
    mut name_validation: php_dom_xpath_callback_name_validation,
    mut register_func: php_dom_xpath_callbacks_register_func_ctx,
) -> zend_result {
    let mut namespace: *mut php_dom_xpath_callback_ns = php_dom_xpath_callbacks_ensure_ns(
        registry,
        ns,
    );
    return php_dom_xpath_callback_ns_update_method_handler(
        namespace,
        ctxt,
        ns,
        name,
        callable_ht,
        name_validation,
        register_func,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callbacks_update_single_method_handler(
    mut registry: *mut php_dom_xpath_callbacks,
    mut ctxt: xmlXPathContextPtr,
    mut ns: *mut zend_string,
    mut name: *mut zend_string,
    mut fcc: *const zend_fcall_info_cache,
    mut name_validation: php_dom_xpath_callback_name_validation,
    mut register_func: php_dom_xpath_callbacks_register_func_ctx,
) -> zend_result {
    if !php_dom_xpath_is_callback_name_valid_and_throw(
        name,
        name_validation,
        false_0 != 0,
    ) {
        return FAILURE;
    }
    let mut namespace: *mut php_dom_xpath_callback_ns = php_dom_xpath_callbacks_ensure_ns(
        registry,
        ns,
    );
    let mut allocated_fcc: *mut zend_fcall_info_cache = (if 0 != 0 {
        if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 16 as usize
        {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 24 as usize
        {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 32 as usize
        {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 40 as usize
        {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 48 as usize
        {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 56 as usize
        {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 64 as usize
        {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 80 as usize
        {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize <= 96 as usize
        {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 112 as usize
        {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 128 as usize
        {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 160 as usize
        {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 192 as usize
        {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 224 as usize
        {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 256 as usize
        {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 320 as usize
        {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 384 as usize
        {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 448 as usize
        {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 512 as usize
        {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 640 as usize
        {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 768 as usize
        {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 896 as usize
        {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_fcall_info_cache>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<zend_fcall_info_cache>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_fcall_info_cache>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_fcall_info_cache>() as size_t)
    }) as *mut zend_fcall_info_cache;
    zend_fcc_dup(allocated_fcc, fcc);
    let mut registered_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    registered_value.value.ptr = allocated_fcc as *mut ::core::ffi::c_void;
    registered_value.u1.type_info = IS_PTR as uint32_t;
    zend_hash_update(
        &raw mut (*namespace).functions,
        name as *mut zend_string,
        &raw mut registered_value,
    );
    if register_func.is_some() {
        register_func
            .expect(
                "non-null function pointer",
            )(ctxt as *mut ::core::ffi::c_void, ns, name);
    }
    (*namespace).mode = PHP_DOM_REG_FUNC_MODE_SET;
    return SUCCESS;
}
unsafe extern "C" fn php_dom_xpath_callback_fetch_args(
    mut ctxt: xmlXPathParserContextPtr,
    mut param_count: uint32_t,
    mut evaluation_mode: php_dom_xpath_nodeset_evaluation_mode,
    mut intern: *mut dom_object,
    mut proxy_factory: php_dom_xpath_callbacks_proxy_factory,
) -> *mut zval {
    if php_zend_type_core::value_is_zero(param_count) {
        return ::core::ptr::null_mut::<zval>();
    }
    let mut params: *mut zval = _safe_emalloc(
        param_count as size_t,
        ::core::mem::size_of::<zval>() as size_t,
        0 as size_t,
    ) as *mut zval;
    let mut param: *mut zval = params
        .offset(param_count as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    while param >= params {
        let mut obj: xmlXPathObjectPtr = valuePop(ctxt);
        match (*obj).type_0 as ::core::ffi::c_uint {
            4 => {
                let mut _s: *const ::core::ffi::c_char = (*obj).stringval
                    as *mut ::core::ffi::c_char;
                let mut __z: *mut zval = param;
                let mut __s: *mut zend_string = zend_string_init(
                    _s,
                    strlen(_s),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            }
            2 => {
                (*param).u1.type_info = (if php_zend_type_core::value_is_nonzero((*obj).boolval) {
                    IS_TRUE
                } else {
                    IS_FALSE
                }) as uint32_t;
            }
            3 => {
                let mut __z_0: *mut zval = param;
                (*__z_0).value.dval = (*obj).floatval;
                (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
            }
            1 => {
                if evaluation_mode as ::core::ffi::c_uint
                    == PHP_DOM_XPATH_EVALUATE_NODESET_TO_STRING as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    let mut str: *mut ::core::ffi::c_char = xmlXPathCastToString(obj)
                        as *mut ::core::ffi::c_char;
                    let mut _s_0: *const ::core::ffi::c_char = str;
                    let mut __z_1: *mut zval = param;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s_0,
                        strlen(_s_0),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                    xmlFree
                        .expect(
                            "non-null function pointer",
                        )(str as *mut ::core::ffi::c_void);
                } else if evaluation_mode as ::core::ffi::c_uint
                    == PHP_DOM_XPATH_EVALUATE_NODESET_TO_NODESET as ::core::ffi::c_int
                        as ::core::ffi::c_uint
                {
                    if php_zend_type_core::ptr_is_present((*obj).nodesetval.is_null())
                        && (*(*obj).nodesetval).nodeNr > 0 as ::core::ffi::c_int
                    {
                        let mut __arr: *mut zend_array = if 0 != 0 {
                            if (*(*obj).nodesetval).nodeNr as uint32_t <= 8 as uint32_t {
                                _zend_new_array_0() as *mut zend_array
                            } else {
                                _zend_new_array((*(*obj).nodesetval).nodeNr as uint32_t)
                                    as *mut zend_array
                            }
                        } else {
                            _zend_new_array((*(*obj).nodesetval).nodeNr as uint32_t)
                                as *mut zend_array
                        };
                        let mut __z_2: *mut zval = param;
                        (*__z_2).value.arr = __arr as *mut zend_array;
                        (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
                        zend_hash_real_init_packed((*param).value.arr as *mut HashTable);
                        let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        while j < (*(*obj).nodesetval).nodeNr {
                            let mut node: xmlNodePtr = *(*(*obj).nodesetval)
                                .nodeTab
                                .offset(j as isize);
                            let mut child: zval = _zval_struct {
                                value: _zend_value { lval: 0 },
                                u1: C2RustUnnamed_0 { type_info: 0 },
                                u2: C2RustUnnamed { next: 0 },
                            };
                            if ((*node).type_0 as ::core::ffi::c_uint
                                == XML_NAMESPACE_DECL as ::core::ffi::c_int
                                    as ::core::ffi::c_uint) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                let mut nsparent: xmlNodePtr = (*node)._private
                                    as xmlNodePtr;
                                let mut original: xmlNsPtr = node as xmlNsPtr;
                                let mut parent_zval: zval = _zval_struct {
                                    value: _zend_value { lval: 0 },
                                    u1: C2RustUnnamed_0 { type_info: 0 },
                                    u2: C2RustUnnamed { next: 0 },
                                };
                                php_dom_create_object(
                                    nsparent,
                                    &raw mut parent_zval,
                                    intern,
                                );
                                let mut parent_intern: *mut dom_object = php_dom_obj_from_obj(
                                    parent_zval.value.obj as *mut zend_object,
                                );
                                php_dom_create_fake_namespace_decl(
                                    nsparent,
                                    original,
                                    &raw mut child,
                                    parent_intern,
                                );
                            } else {
                                proxy_factory
                                    .expect(
                                        "non-null function pointer",
                                    )(node, &raw mut child, intern, ctxt);
                            }
                            zend_hash_next_index_insert_new(
                                (*param).value.arr as *mut HashTable,
                                &raw mut child,
                            );
                            j += 1;
                        }
                    } else {
                        let mut __z_3: *mut zval = param;
                        (*__z_3).value.arr = &raw const zend_empty_array
                            as *mut zend_array as *mut zend_array;
                        (*__z_3).u1.type_info = IS_ARRAY as uint32_t;
                    }
                }
            }
            _ => {
                let mut str_0: *mut ::core::ffi::c_char = xmlXPathCastToString(obj)
                    as *mut ::core::ffi::c_char;
                let mut _s_1: *const ::core::ffi::c_char = str_0;
                let mut __z_4: *mut zval = param;
                let mut __s_1: *mut zend_string = zend_string_init(
                    _s_1,
                    strlen(_s_1),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z_4).value.str_0 = __s_1 as *mut zend_string;
                (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
                xmlFree
                    .expect(
                        "non-null function pointer",
                    )(str_0 as *mut ::core::ffi::c_void);
            }
        }
        xmlXPathFreeObject(obj);
        param = param.offset(-1);
    }
    return params;
}
unsafe extern "C" fn php_dom_xpath_callback_cleanup_args(
    mut xpath_callbacks: *mut php_dom_xpath_callbacks,
    mut params: *mut zval,
    mut param_count: uint32_t,
) {
    if php_zend_type_core::ptr_is_present(params.is_null()) {
        let mut i: uint32_t = 0 as uint32_t;
        while i < param_count {
            let mut param: *mut zval = params.offset(i as isize) as *mut zval;
            if zval_get_type(param) as ::core::ffi::c_int == IS_OBJECT
                || zval_get_type(param) as ::core::ffi::c_int == IS_ARRAY
            {
                if php_zend_type_core::ptr_is_absent((*xpath_callbacks).node_list.is_null()) {
                    (*xpath_callbacks).node_list = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t
                        {
                            _zend_new_array_0()
                        } else {
                            _zend_new_array(0 as uint32_t)
                        }
                    } else {
                        _zend_new_array(0 as uint32_t)
                    };
                }
                zend_hash_next_index_insert_new(
                    (*xpath_callbacks).node_list,
                    param as *mut zval,
                );
            } else {
                zval_ptr_dtor(param as *mut zval);
            }
            i = i.wrapping_add(1);
        }
        _efree(params as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn php_dom_xpath_callback_dispatch(
    mut xpath_callbacks: *mut php_dom_xpath_callbacks,
    mut ns: *mut php_dom_xpath_callback_ns,
    mut ctxt: xmlXPathParserContextPtr,
    mut params: *mut zval,
    mut param_count: uint32_t,
    mut function_name: *const ::core::ffi::c_char,
    mut function_name_length: size_t,
) -> zend_result {
    let mut callback_retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (php_zend_type_core::ptr_is_absent(ns.is_null())
        || (*ns).mode as ::core::ffi::c_uint
            == PHP_DOM_REG_FUNC_MODE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"No callbacks were registered\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if (*ns).mode as ::core::ffi::c_uint
        == PHP_DOM_REG_FUNC_MODE_ALL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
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
        fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
        fci.object = ::core::ptr::null_mut::<zend_object>();
        fci.retval = &raw mut callback_retval;
        fci.param_count = param_count;
        fci.params = params;
        fci.named_params = ::core::ptr::null_mut::<HashTable>();
        let mut __z: *mut zval = &raw mut fci.function_name;
        let mut __s: *mut zend_string = zend_string_init(
            function_name,
            function_name_length,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        zend_call_function(
            &raw mut fci,
            ::core::ptr::null_mut::<zend_fcall_info_cache>(),
        );
        zend_string_release_ex(
            fci.function_name.value.str_0 as *mut zend_string,
            false_0 != 0,
        );
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return FAILURE;
        }
    } else {
        let mut fcc_wrapper: *mut zval = zend_hash_str_find(
            &raw mut (*ns).functions,
            function_name,
            function_name_length,
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(fcc_wrapper.is_null()) {
            zend_call_known_fcc(
                (*fcc_wrapper).value.ptr as *const zend_fcall_info_cache,
                &raw mut callback_retval,
                param_count,
                params,
                ::core::ptr::null_mut::<HashTable>(),
            );
        } else {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"No callback handler \"%s\" registered\0" as *const u8
                    as *const ::core::ffi::c_char,
                function_name,
            );
            return FAILURE;
        }
    }
    if zval_get_type(&raw mut callback_retval) as ::core::ffi::c_int != IS_UNDEF {
        if zval_get_type(&raw mut callback_retval) as ::core::ffi::c_int == IS_OBJECT
            && instanceof_function(
                (*callback_retval.value.obj).ce,
                dom_get_node_ce(
                    php_dom_follow_spec_node((*(*ctxt).context).doc as *const xmlNode),
                ),
            ) as ::core::ffi::c_int != 0
        {
            let mut nodep: *mut xmlNode = ::core::ptr::null_mut::<xmlNode>();
            let mut obj: *mut dom_object = ::core::ptr::null_mut::<dom_object>();
            if php_zend_type_core::ptr_is_absent((*xpath_callbacks).node_list.is_null()) {
                (*xpath_callbacks).node_list = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
                        _zend_new_array_0()
                    } else {
                        _zend_new_array(0 as uint32_t)
                    }
                } else {
                    _zend_new_array(0 as uint32_t)
                };
            }
            zval_addref_p(&raw mut callback_retval);
            zend_hash_next_index_insert_new(
                (*xpath_callbacks).node_list,
                &raw mut callback_retval,
            );
            obj = php_dom_obj_from_obj(callback_retval.value.obj as *mut zend_object);
            nodep = dom_object_get_node(obj) as *mut xmlNode;
            valuePush(ctxt, xmlXPathNewNodeSet(nodep as xmlNodePtr));
        } else if zval_get_type(&raw mut callback_retval) as ::core::ffi::c_int
            == IS_FALSE
            || zval_get_type(&raw mut callback_retval) as ::core::ffi::c_int == IS_TRUE
        {
            valuePush(
                ctxt,
                xmlXPathNewBoolean(
                    (zval_get_type(&raw mut callback_retval) as ::core::ffi::c_int
                        == IS_TRUE) as ::core::ffi::c_int,
                ),
            );
        } else if zval_get_type(&raw mut callback_retval) as ::core::ffi::c_int
            == IS_OBJECT
        {
            zend_type_error(
                b"Only objects that are instances of DOM nodes can be converted to an XPath expression\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            zval_ptr_dtor(&raw mut callback_retval);
            return FAILURE;
        } else {
            let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut str: *mut zend_string = zval_get_tmp_string(
                &raw mut callback_retval,
                &raw mut tmp_str,
            );
            valuePush(
                ctxt,
                xmlXPathNewString(
                    &raw mut (*str).val as *mut ::core::ffi::c_char as *mut xmlChar,
                ),
            );
            zend_tmp_string_release(tmp_str);
        }
        zval_ptr_dtor(&raw mut callback_retval);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callbacks_call_php_ns(
    mut xpath_callbacks: *mut php_dom_xpath_callbacks,
    mut ctxt: xmlXPathParserContextPtr,
    mut num_args: ::core::ffi::c_int,
    mut evaluation_mode: php_dom_xpath_nodeset_evaluation_mode,
    mut intern: *mut dom_object,
    mut proxy_factory: php_dom_xpath_callbacks_proxy_factory,
) -> zend_result {
    let mut function_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut function_name_length: size_t = 0;
    let mut param_count: uint32_t = 0;
    let mut params: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut obj: xmlXPathObjectPtr = ::core::ptr::null_mut::<xmlXPathObject>();
    let mut result: zend_result = FAILURE;
    if (num_args == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Function name must be passed as the first argument\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else {
        param_count = (num_args - 1 as ::core::ffi::c_int) as uint32_t;
        params = php_dom_xpath_callback_fetch_args(
            ctxt,
            param_count,
            evaluation_mode,
            intern,
            proxy_factory,
        );
        obj = valuePop(ctxt);
        if php_zend_type_core::ptr_is_absent((*obj).stringval.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_type_error(
                b"Handler name must be a string\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            function_name = (*obj).stringval as *const ::core::ffi::c_char;
            function_name_length = strlen(function_name);
            result = php_dom_xpath_callback_dispatch(
                xpath_callbacks,
                (*xpath_callbacks).php_ns,
                ctxt,
                params,
                param_count,
                function_name,
                function_name_length,
            );
        }
        xmlXPathFreeObject(obj);
        php_dom_xpath_callback_cleanup_args(xpath_callbacks, params, param_count);
    }
    if (result as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        valuePush(
            ctxt,
            xmlXPathNewString(
                b"\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar,
            ),
        );
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn php_dom_xpath_callbacks_call_custom_ns(
    mut xpath_callbacks: *mut php_dom_xpath_callbacks,
    mut ctxt: xmlXPathParserContextPtr,
    mut num_args: ::core::ffi::c_int,
    mut evaluation_mode: php_dom_xpath_nodeset_evaluation_mode,
    mut intern: *mut dom_object,
    mut proxy_factory: php_dom_xpath_callbacks_proxy_factory,
) -> zend_result {
    let mut param_count: uint32_t = num_args as uint32_t;
    let mut params: *mut zval = php_dom_xpath_callback_fetch_args(
        ctxt,
        param_count,
        evaluation_mode,
        intern,
        proxy_factory,
    );
    let mut namespace: *const ::core::ffi::c_char = (*(*ctxt).context).functionURI
        as *const ::core::ffi::c_char;
    let mut ns: *mut php_dom_xpath_callback_ns = zend_hash_str_find_ptr(
        (*xpath_callbacks).namespaces,
        namespace,
        strlen(namespace),
    ) as *mut php_dom_xpath_callback_ns;
    let mut function_name: *const ::core::ffi::c_char = (*(*ctxt).context).function
        as *const ::core::ffi::c_char;
    let mut function_name_length: size_t = strlen(function_name);
    let mut result: zend_result = php_dom_xpath_callback_dispatch(
        xpath_callbacks,
        ns,
        ctxt,
        params,
        param_count,
        function_name,
        function_name_length,
    );
    php_dom_xpath_callback_cleanup_args(xpath_callbacks, params, param_count);
    if (result as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        valuePush(
            ctxt,
            xmlXPathNewString(
                b"\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar,
            ),
        );
    }
    return result;
}
#[inline(always)]
unsafe extern "C" fn dom_get_node_ce(mut modern: bool) -> *mut zend_class_entry {
    return if php_zend_type_core::value_is_nonzero(modern as ::core::ffi::c_int) {
        dom_modern_node_class_entry
    } else {
        dom_node_class_entry
    };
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
